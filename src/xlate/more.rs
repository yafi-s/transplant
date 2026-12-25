//! Lowerings for the forms `lower1` does not take.
//!
//! The rules are those of the rest of the translator (see `Back`): everything is loaded from program memory before anything the program can
//! see is written; every borrowed register is borrowed before the first access to program memory and before any branch; flags are saved
//! around whatever changes them. The software model in `interp` says what each form does.
use super::*;

type R = Result<bool, IcedError>;

fn shape(i: &Instruction) -> (usize, usize) { let o = i.code().op_code(); let vl = if o.is_lig() { 16 } else { 16usize << o.l() }; (vl, if vl == 64 { 2 } else { 1 }) }
/// Is operand `n` in program memory?
fn in_mem(i: &Instruction, n: u32) -> bool { i.op_kind(n) == OpKind::Memory }
fn kslot(i: &Instruction) -> MemoryOperand { gs(K + 8 * i.op_mask().number() as i64) }
/// The first `n` bytes set.
fn first(n: usize) -> [u8; 32] { c8(|j| if j < n { 0xff } else { 0 }) }

impl Gen<'_> {
    /// Called when `lower1` declined. What either attempt emitted before giving up is dropped.
    pub(super) fn lower_more(&mut self, i: &Instruction) -> R {
        let from = self.a.instructions().len(); let r = self.lower2(i).unwrap_or(false); self.done()?; if !r { self.log = Default::default(); let to = self.a.instructions().len(); if to > from { self.drop.push((from, to)) } } Ok(r)
    }

    fn lower2(&mut self, i: &Instruction) -> R {
        use Mnemonic::*;
        if i.op_kinds().any(|k| k == OpKind::Memory) && (mem(i, 0).is_none() || mem(i, 63).is_none()) { return Ok(false) }
        match i.mnemonic() {
            Vpmovwb => self.narrow(i, 2, 1, Sat::No), Vpmovdb => self.narrow(i, 4, 1, Sat::No), Vpmovqb => self.narrow(i, 8, 1, Sat::No), Vpmovdw => self.narrow(i, 4, 2, Sat::No), Vpmovqw => self.narrow(i, 8, 2, Sat::No), Vpmovqd => self.narrow(i, 8, 4, Sat::No),
            Vpmovswb => self.narrow(i, 2, 1, Sat::Signed), Vpmovsdb => self.narrow(i, 4, 1, Sat::Signed), Vpmovsqb => self.narrow(i, 8, 1, Sat::Signed), Vpmovsdw => self.narrow(i, 4, 2, Sat::Signed), Vpmovsqw => self.narrow(i, 8, 2, Sat::Signed), Vpmovsqd => self.narrow(i, 8, 4, Sat::Signed),
            Vpmovuswb => self.narrow(i, 2, 1, Sat::Unsigned), Vpmovusdb => self.narrow(i, 4, 1, Sat::Unsigned), Vpmovusqb => self.narrow(i, 8, 1, Sat::Unsigned), Vpmovusdw => self.narrow(i, 4, 2, Sat::Unsigned), Vpmovusqw => self.narrow(i, 8, 2, Sat::Unsigned), Vpmovusqd => self.narrow(i, 8, 4, Sat::Unsigned),
            _ => Ok(false),
        }
    }

    // ---- shared pieces ----
    /// A constant of eight bytes repeated over the register.
    fn k64(&mut self, v: u64) -> MemoryOperand { let a = self.pool.at(c64(|_| v)); rip(a) }
    fn kbytes(&mut self, v: [u8; 32]) -> MemoryOperand { let a = self.pool.at(v); rip(a) }
    /// Clear bits 128.. of a scratch register.
    fn low128(&mut self, r: Register) -> E { self.i(Instruction::with2(Code::VEX_Vmovdqa_xmm_xmmm128, x(r.number()), x(r.number()))) }
    /// Write a register result of `bytes` bytes (the rest of `r` must not matter), applying a mask of `es`-byte elements. Everything above
    /// the result becomes zero: bits 256.. are the caller's business, as for every destination narrower than 512 bits.
    fn finish(&mut self, i: &Instruction, r: Register, bytes: usize, es: usize, t: Register, u: Register) -> E {
        use Code::*; let d = i.op0_register().number();
        if i.op_mask() != Register::None {
            self.mask(i.op_mask().number(), es, 0, t)?; let valid = self.kbytes(first(bytes)); self.i3(VEX_Vpand_ymm_ymm_ymmm256, t, t, valid)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, r, r, t)?;
            if !i.zeroing_masking() { self.i3(VEX_Vpandn_ymm_ymm_ymmm256, u, t, valid)?; let old: Src = if d < 16 { y(d).into() } else { gs(half(d, 0)).into() }; self.i3(VEX_Vpand_ymm_ymm_ymmm256, u, u, old)?; self.i3(VEX_Vpor_ymm_ymm_ymmm256, r, r, u)? }
        }
        if d < 16 { self.ld(y(d), r) } else { self.st(gs(half(d, 0)), r) }
    }
    /// Store the low `bytes` (2, 4, 8, 16 or 32) of a scratch register with one instruction, which either happens completely or faults.
    fn store(&mut self, m: MemoryOperand, r: Register, bytes: usize) -> E {
        use Code::*; let w = x(r.number());
        match bytes { 32 => self.st(m, r), 16 => self.i(Instruction::with2(VEX_Vmovdqu_xmmm128_xmm, m, w)), 8 => self.i(Instruction::with2(VEX_Vmovq_xmmm64_xmm, m, w)), 4 => self.i(Instruction::with2(VEX_Vmovd_rm32_xmm, m, w)), _ => self.i(Instruction::with3(VEX_Vpextrw_r32m16_xmm_imm8, m, w, 0u32)) }
    }
    /// Masked store of the `n` elements of `es` bytes (1 or 2) in BUF, one at a time. The first and the last element that is selected are
    /// probed before anything is written, so an inaccessible page is found while memory is still untouched: the two can only lie on two
    /// pages, and every other element lies on one of those.
    fn store_elements(&mut self, i: &Instruction, es: usize, n: usize, g: [Register; 4]) -> E {
        use Code::*; let [m, j, a, v] = g; let (m32, j32) = (m.full_register32(), j.full_register32()); let Some(mm) = mem(i, 0) else { unreachable!() };
        self.save_flags()?; self.i(Instruction::with2(Lea_r64_m, a, mm))?; self.i(Instruction::with2(Mov_r32_rm32, m32, kslot(i)))?; if n < 32 { self.i(Instruction::with2(And_rm32_imm32, m32, (1u32 << n) - 1))? }
        let mut top = self.a.create_label(); let mut end = self.a.create_label(); self.i(Instruction::with2(Test_rm32_r32, m32, m32))?; self.a.je(end)?;
        for (scan, last) in [(Bsr_r32_rm32, es - 1), (Bsf_r32_rm32, 0)] { self.i(Instruction::with2(scan, j32, m32))?; let mut p = Instruction::with2(Or_rm8_imm8, MemoryOperand::new(a, j, es as u32, last as i64, 1, false, Register::None), 0u32)?; p.set_has_lock_prefix(true); self.i(Ok(p))? }
        self.a.set_label(&mut top)?; self.i(Instruction::with2(Bsf_r32_rm32, j32, m32))?; let from = MemoryOperand::new(Register::None, j, es as u32, BUF, 8, false, Register::GS); let to = MemoryOperand::with_base_index_scale(a, j, es as u32);
        if es == 1 { self.i(Instruction::with2(Movzx_r32_rm8, v.full_register32(), from))?; self.i(Instruction::with2(Mov_rm8_r8, to, low8(v)))? } else { self.i(Instruction::with2(Movzx_r32_rm16, v.full_register32(), from))?; self.i(Instruction::with2(Mov_rm16_r16, to, Register::AX + v.number() as u32))? }
        self.i(Instruction::with2(VEX_Blsr_r32_rm32, m32, m32))?; self.a.jne(top)?; self.a.set_label(&mut end)?; self.a.nop()?; self.restore_flags()
    }

    // ---- narrowing moves ----
    /// vpmov{,s,us}{wb,dw,db,qd,qw,qb}: saturate in place, gather the low bytes of each lane, then join lanes and halves.
    fn narrow(&mut self, i: &Instruction, from: usize, to: usize, sat: Sat) -> R {
        use Code::*; let (vl, halves) = shape(i); let src = i.op1_register().number(); let tomem = in_mem(i, 0); let bytes = vl / from * to; let masked = i.op_mask() != Register::None;
        let t = self.take(i, 4)?; let g = if tomem && masked && to < 4 { Some([self.gpr(i)?, self.gpr(i)?, self.gpr(i)?, self.gpr(i)?]) } else { None };
        // bytes of one source lane that are kept: the first `keep` of each result lane, placed behind the other lane's in the upper one
        let keep = 16 * to / from; let ctl = c8(|j| { let (lane, b) = (j / 16, j % 16); let b = b.wrapping_sub(lane * keep); if b < keep { (b / to * from + b % to) as u8 } else { 0x80 } });
        for h in 0..halves {
            let a: Register = if src < 16 && h == 0 { y(src) } else { self.ld(t[h], gs(half(src, h)))?; t[h] };
            let bits = to * 8; let max = (1u64 << bits) - 1; let rep = |v: u64| if from == 8 { v } else if from == 4 { v & 0xffff_ffff | v << 32 } else { let v = v & 0xffff; v | v << 16 | v << 32 | v << 48 };
            let out = t[h];
            match sat {
                Sat::No => self.ld(out, a)?,
                Sat::Signed => { let (hi, lo) = (self.k64(rep(max >> 1)), self.k64(rep(!(max >> 1))));
                    if from == 8 { self.i3(VEX_Vpcmpgtq_ymm_ymm_ymmm256, t[2], a, hi)?; self.i(Instruction::with4(VEX_Vpblendvb_ymm_ymm_ymmm256_ymm, out, a, hi, t[2]))?; self.ld(t[3], lo)?; self.i3(VEX_Vpcmpgtq_ymm_ymm_ymmm256, t[2], t[3], out)?; self.i(Instruction::with4(VEX_Vpblendvb_ymm_ymm_ymmm256_ymm, out, out, t[3], t[2]))? }
                    else { let (mn, mx) = if from == 4 { (VEX_Vpminsd_ymm_ymm_ymmm256, VEX_Vpmaxsd_ymm_ymm_ymmm256) } else { (VEX_Vpminsw_ymm_ymm_ymmm256, VEX_Vpmaxsw_ymm_ymm_ymmm256) }; self.i3(mn, out, a, hi)?; self.i3(mx, out, out, lo)? } }
                Sat::Unsigned => {
                    if from == 8 { self.i(Instruction::with3(VEX_Vpsrlq_ymm_ymm_imm8, t[2], a, bits as u32))?; self.i3(VEX_Vpxor_ymm_ymm_ymmm256, t[3], t[3], t[3])?; self.i3(VEX_Vpcmpeqq_ymm_ymm_ymmm256, t[2], t[2], t[3])?; let ones = self.kbytes([0xff; 32]); self.i3(VEX_Vpandn_ymm_ymm_ymmm256, t[2], t[2], ones)?; self.i3(VEX_Vpor_ymm_ymm_ymmm256, out, a, t[2])? }
                    else { let m = self.k64(rep(max)); self.i3(if from == 4 { VEX_Vpminud_ymm_ymm_ymmm256 } else { VEX_Vpminuw_ymm_ymm_ymmm256 }, out, a, m)? } }
            }
            let c = self.kbytes(ctl);
            if vl == 16 { self.i3(VEX_Vpshufb_xmm_xmm_xmmm128, x(out.number()), x(out.number()), c)? }
            else { self.i3(VEX_Vpshufb_ymm_ymm_ymmm256, out, out, c)?; self.i(Instruction::with3(VEX_Vextracti128_xmmm128_ymm_imm8, x(t[2].number()), out, 1u32))?; self.i3(VEX_Vpor_xmm_xmm_xmmm128, x(out.number()), x(out.number()), x(t[2].number()))? }
        }
        let r = t[0];
        if halves == 2 { let (a, b) = (x(t[0].number()), x(t[1].number()));
            match 32 * to / from { 16 => self.i(Instruction::with4(VEX_Vinserti128_ymm_ymm_xmmm128_imm8, r, r, b, 1u32))?, 8 => self.i3(VEX_Vpunpcklqdq_xmm_xmm_xmmm128, a, a, b)?, _ => self.i3(VEX_Vpunpckldq_xmm_xmm_xmmm128, a, a, b)? } }
        if !tomem { self.finish(i, r, bytes, to, t[2], t[3])?; return Ok(true) }
        if !masked { self.store(mem(i, 0).unwrap(), r, bytes)? }
        else if to == 4 {
            self.mask(i.op_mask().number(), 4, 0, t[2])?; let valid = self.kbytes(first(bytes)); self.i3(VEX_Vpand_ymm_ymm_ymmm256, t[2], t[2], valid)?; let (small, m) = (bytes <= 16, mem(i, 0).unwrap());
            self.i(if small { Instruction::with3(VEX_Vpmaskmovd_m128_xmm_xmm, m, x(t[2].number()), x(r.number())) } else { Instruction::with3(VEX_Vpmaskmovd_m256_ymm_ymm, m, t[2], r) })?
        } else { self.st(gs(BUF), r)?; self.store_elements(i, to, bytes / to, g.unwrap())? }
        Ok(true)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Sat { No, Signed, Unsigned }
