//! Software semantics of AVX-512 instructions (EVEX-encoded instructions and opmask instructions).
//!
//! Every form is checked against a real AVX-512 CPU by `hwtest`: same registers, masks, flags and memory, bit for bit.
//! That includes the exception flags in MXCSR, which only accumulate. Exceptions themselves are taken to be masked, as they are by default.
//!
//! Layout: this file decodes operands and writes results; `int` and `fp` hold the per-element arithmetic.
use crate::state::*;
use iced_x86::{EncodingKind, Instruction, OpKind, Register, RoundingControl};

mod fp;
/// The lines `vrcp14` and `vrsqrt14` are made of, which the translation reads from a table of its own.
pub(crate) use fp::{RCP14, RSQRT14};
mod int;

/// One instruction with its operands resolved.
pub struct Ctx<'a> {
    pub c: &'a mut Cpu,
    pub i: &'a Instruction,
    pub m: &'a mut dyn Mem,
    /// Vector length in bytes: 16, 32 or 64. For scalar forms, 16.
    pub vl: usize,
    /// The writemask, with every bit set when the instruction has none.
    pub mask: u64,
    /// Rounding mode in effect (0 nearest, 1 down, 2 up, 3 toward zero) and the flush/denormal bits, as an MXCSR value with all exceptions masked.
    pub mxcsr: u32,
    pub shape: Shape,
    /// Exception flags raised so far (MXCSR bits 0-5).
    pub flags: u32,
}

/// `Ok(true)`: executed. `Ok(false)`: this form is not modelled; nothing was changed.
pub type R = Result<bool, Fault>;

/// Execute one instruction on `c`. The caller advances the instruction pointer.
pub fn step(c: &mut Cpu, i: &Instruction, m: &mut dyn Mem) -> R { step_shaped(c, i, m, Shape::of(i)) }

/// Properties of an instruction form that need a table lookup. Kept apart so that code running inside another process, where tables that
/// are built on first use are out of bounds, can be handed them.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Shape { /// vector length in bytes, 16 for scalar forms
    pub vl: u8, pub scalar: bool, /// elements in memory are doubles
    pub double: bool, /// `rcpps` and the like: whose approximation is wanted, see `approx`
    pub approx: u8 }
impl Shape { pub fn of(i: &Instruction) -> Shape { if crate::approx::is(i.code()) { return Shape { vl: 16, scalar: false, double: false, approx: crate::approx::source() } } let o = i.code().op_code(); let scalar = o.is_lig(); Shape { vl: if scalar { 16 } else { 16 << o.l() }, scalar, double: matches!(o.memory_size().element_type(), iced_x86::MemorySize::Float64), approx: 0 } } }

pub fn step_shaped(c: &mut Cpu, i: &Instruction, m: &mut dyn Mem, shape: Shape) -> R {
    if shape.approx != 0 { return crate::approx::step(c, i, m, shape.approx) } let vl = shape.vl as usize;
    let mask = if i.op_mask() == Register::None { !0 } else { c.k[i.op_mask().number()] };
    let mut mxcsr = (c.mxcsr & 0xe040) | 0x1f80;
    match i.rounding_control() {
        RoundingControl::None => {}
        rc => mxcsr = (mxcsr & !0x6000) | match rc { RoundingControl::RoundToNearest => 0, RoundingControl::RoundDown => 0x2000, RoundingControl::RoundUp => 0x4000, _ => 0x6000 },
    }
    let mut x = Ctx { c, i, m, vl, mask, mxcsr, shape, flags: 0 };
    // Embedded rounding is only encodable on 512-bit and scalar forms; the length bits then hold the rounding mode.
    if int::step(&mut x)? { return Ok(true); }
    let done = fp::step(&mut x)?; let raised = x.flags; if done && !i.suppress_all_exceptions() && i.rounding_control() == RoundingControl::None { c.mxcsr |= raised }
    Ok(done)
}

/// Effective address of the memory operand, including segment bases.
pub fn address(c: &Cpu, i: &Instruction) -> u64 {
    let g = |r: Register| -> u64 { if r == Register::None { 0 } else if r.is_gpr64() { c.gpr[r.number()] } else if r.is_gpr32() { c.gpr[r.number()] & 0xffff_ffff } else { 0 } };
    let a = if i.is_ip_rel_memory_operand() { i.ip_rel_memory_address() } else {
        let index = if i.memory_index().is_vector_register() { 0 } else { g(i.memory_index()).wrapping_mul(i.memory_index_scale() as u64) };
        let mut a = g(i.memory_base()).wrapping_add(index).wrapping_add(i.memory_displacement64());
        if i.memory_base().is_gpr32() || i.memory_index().is_gpr32() { a &= 0xffff_ffff }
        a
    };
    a.wrapping_add(match i.memory_segment() { Register::FS => c.fs_base, Register::GS => c.gs_base, _ => 0 })
}

impl Ctx<'_> {
    pub fn evex(&self) -> bool { self.i.encoding() == EncodingKind::EVEX }
    /// Effective address of the memory operand, including segment bases.
    pub fn addr(&self) -> u64 { address(self.c, self.i) }
    /// Read operand `n` as a vector of `len` bytes made of `es`-byte elements. Handles registers, plain memory and embedded broadcast.
    /// Memory elements whose mask bit is clear in `live` are not accessed and read as zero (AVX-512 fault suppression).
    pub fn src(&mut self, n: u32, len: usize, es: usize, live: u64) -> Result<[u8; 64], Fault> {
        let mut v = [0u8; 64];
        match self.i.op_kind(n) {
            OpKind::Register => { let r = self.i.op_register(n); if r.is_vector_register() { v[..len].copy_from_slice(&self.c.z[r.number()][..len]) } }
            OpKind::Memory => {
                let a = self.addr();
                if self.i.is_broadcast() {
                    if live & ones(len / es) != 0 { let mut e = [0u8; 8]; self.m.read(a, &mut e[..es])?; for d in v[..len].chunks_mut(es) { d.copy_from_slice(&e[..es]) } }
                } else if live & ones(len / es) == ones(len / es) { self.m.read(a, &mut v[..len])? }
                else { for j in 0..len / es { if live >> j & 1 != 0 { self.m.read(a.wrapping_add((j * es) as u64), &mut v[j * es..][..es])? } } }
            }
            _ => {}
        }
        Ok(v)
    }
    /// Store `v` into destination operand 0 as a vector: `es`-byte elements, merge or zero masking, upper bits cleared for registers.
    /// Memory destinations only touch elements whose mask bit is set.
    pub fn put(&mut self, v: &[u8; 64], len: usize, es: usize) -> R {
        let (mask, z) = (self.mask, self.i.zeroing_masking());
        if self.i.op0_kind() == OpKind::Memory {
            let a = self.addr();
            if mask & ones(len / es) == ones(len / es) { self.m.write(a, &v[..len])? }
            else {
                // Across a page boundary the second page can fault after the first was written: keep the old bytes to undo that.
                let live = move || (0..len / es).filter(move |j| mask >> j & 1 != 0); let at = |j: usize| a.wrapping_add((j * es) as u64);
                let mut old = [0u8; 64]; if a & 0xfff > 0x1000 - len as u64 { for j in live() { self.m.read(at(j), &mut old[j * es..][..es])? } }
                for j in live() { if let Err(f) = self.m.write(at(j), &v[j * es..][..es]) { for u in live().take_while(|&u| u < j) { self.m.write(at(u), &old[u * es..][..es])? } return Err(f) } }
            }
        } else {
            let d = &mut self.c.z[self.i.op0_register().number()]; let old = *d; *d = [0; 64];
            for j in 0..len / es { let s = j * es..(j + 1) * es; if mask >> j & 1 != 0 { d[s.clone()].copy_from_slice(&v[s]) } else if !z { d[s.clone()].copy_from_slice(&old[s]) } }
        }
        Ok(true)
    }
    /// Write a comparison result into opmask operand 0. Bits beyond `n` are cleared; the instruction's own mask is applied.
    pub fn putk(&mut self, bits: u64, n: usize) -> R { let k = self.i.op0_register().number(); self.c.k[k] = bits & self.mask & ones(n); Ok(true) }
    pub fn old_dst(&self) -> [u8; 64] { self.c.z[self.i.op0_register().number()] }
    pub fn imm(&self) -> u8 { self.i.immediate8() }
}

pub fn ones(n: usize) -> u64 { if n >= 64 { !0 } else { (1u64 << n) - 1 } }
pub fn u32s(v: &[u8; 64]) -> [u32; 16] { std::array::from_fn(|i| u32::from_le_bytes(v[i * 4..][..4].try_into().unwrap())) }
pub fn u64s(v: &[u8; 64]) -> [u64; 8] { std::array::from_fn(|i| u64::from_le_bytes(v[i * 8..][..8].try_into().unwrap())) }
pub fn u16s(v: &[u8; 64]) -> [u16; 32] { std::array::from_fn(|i| u16::from_le_bytes(v[i * 2..][..2].try_into().unwrap())) }
pub fn of32(v: [u32; 16]) -> [u8; 64] { let mut o = [0; 64]; for (i, x) in v.iter().enumerate() { o[i * 4..][..4].copy_from_slice(&x.to_le_bytes()) } o }
pub fn of64(v: [u64; 8]) -> [u8; 64] { let mut o = [0; 64]; for (i, x) in v.iter().enumerate() { o[i * 8..][..8].copy_from_slice(&x.to_le_bytes()) } o }
pub fn of16(v: [u16; 32]) -> [u8; 64] { let mut o = [0; 64]; for (i, x) in v.iter().enumerate() { o[i * 2..][..2].copy_from_slice(&x.to_le_bytes()) } o }
