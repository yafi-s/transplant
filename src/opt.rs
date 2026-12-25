//! Second pass over a translated function: decide what lives in registers.
//!
//! Lowerings are written as if there were no limit on scratch registers (they use `ymm16..31`, which AVX2 does not have) and as if every
//! upper half, and every register above 15, were in memory. This pass
//!  - gives the slots that loops use most a home in low registers the function never touches,
//!  - removes copies, so that `t = slot; t = op(t, x); slot = t` becomes one instruction,
//!  - assigns real registers to the scratch values, borrowing registers in use where nothing is free,
//!  - and notes, for every stretch of code, how to get back to the state before the original instruction if a memory access faults.
//!
//! Homes are only valid between `ENTER` and `LEAVE`. At every other point (calls, returns, instructions left to the model) all state is in the
//! real registers and the area, exactly as it would be without this pass.
use crate::xlate::area::*;
use iced_x86::{Code, FlowControl, Instruction, InstructionInfoFactory, MemoryOperand, OpAccess, OpKind, Register};
use std::collections::{BTreeMap, HashMap};

/// Marks in the instruction stream, written as `db n`.
pub mod mark {
    /// The registers the function does not use are about to be used: save them. Homes are not loaded yet.
    pub const SAVE: u8 = 1;
    /// Load the homes from their slots.
    pub const LOAD: u8 = 2;
    /// Put homes back into their slots and give the registers their own values back.
    pub const LEAVE: u8 = 3;
    /// `vzeroupper` follows: it clears the upper halves of our registers too, so homes go to their slots.
    pub const CLEARING: u8 = 7;
    /// It has been executed: take note in the saved values, and load the homes again.
    pub const CLEARED: u8 = 4;
    /// In the middle of a lowering: `LEAVE`, and return borrowed registers as well.
    pub const OUT: u8 = 5;
    /// The opposite of `OUT`.
    pub const BACK: u8 = 6;
}
/// An error of our own; the library offers no way to make one with a text.
pub fn refuse(why: &str) -> iced_x86::IcedError { if std::env::var_os("TRANSPLANT_STATS").is_some() { eprintln!("transplant: {why}") } iced_x86::code_asm::CodeAssembler::new(0).err().unwrap() }
pub fn marker(m: u8) -> Instruction { Instruction::with_declare_byte_1(m) }
fn is_mark(i: &Instruction) -> Option<u8> { (i.code() == Code::DeclareByte && i.declare_data_len() == 1).then(|| i.get_declare_byte_value(0)) }

/// A slot that lives in a register: register, offset in the area, and whether the function changes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Home { pub reg: u8, pub slot: i64, pub written: bool }
impl Home { /// Which original register, and which half of it.
    pub fn place(&self) -> (usize, usize) { if self.slot < HI { ((self.slot / 32) as usize, 1) } else { (16 + ((self.slot - HI) / 64) as usize, ((self.slot - HI) % 64 / 32) as usize) } } }

/// Part of the output with one recovery rule.
#[derive(Clone, Debug)]
pub struct Segment { /// index of its first instruction in the output
    pub first: usize, /// which original instruction
    pub ins: usize, /// all state is outside: nothing to undo
    pub clean: bool, /// registers of the program that are borrowed somewhere in it, and those of them that were borrowed before it began
    pub vec: Vec<u8>, pub held: Vec<u8> }

pub struct Output { pub code: Vec<Instruction>, pub free: Vec<usize>, pub homes: Vec<Home>, pub segments: Vec<Segment> }

fn gs(o: i64) -> MemoryOperand { MemoryOperand::new(Register::None, Register::None, 1, o, 8, false, Register::GS) }
fn y(n: usize) -> Register { Register::YMM0 + n as u32 }
fn st(o: i64, r: usize) -> Instruction { Instruction::with2(Code::VEX_Vmovdqu_ymmm256_ymm, gs(o), y(r)).unwrap() }
fn ld(r: usize, o: i64) -> Instruction { Instruction::with2(Code::VEX_Vmovdqu_ymm_ymmm256, y(r), gs(o)).unwrap() }
/// Save and return a borrowed register, all of it.
fn spill(r: usize) -> Instruction { if crate::native() { Instruction::with2(Code::EVEX_Vmovdqu64_zmmm512_k1z_zmm, gs(S_FULL + 64 * r as i64), Register::ZMM0 + r as u32).unwrap() } else { st(SPILL + 32 * r as i64, r) } }
fn fill(r: usize) -> Instruction { if crate::native() { Instruction::with2(Code::EVEX_Vmovdqu64_zmm_k1z_zmmm512, Register::ZMM0 + r as u32, gs(S_FULL + 64 * r as i64)).unwrap() } else { ld(r, SPILL + 32 * r as i64) } }
fn mv(d: usize, s: usize) -> Instruction { Instruction::with2(Code::VEX_Vmovdqa_ymm_ymmm256, y(d), y(s)).unwrap() }
/// The first scratch register number. Numbers from here on are not real.
pub const VIRTUAL: usize = 16;

/// The half-register slot an instruction touches through `gs`: its base offset, and whether the access is the plain start of the slot.
fn slot_of(i: &Instruction) -> Option<(i64, bool)> {
    if i.segment_prefix() != Register::GS || i.memory_base() != Register::None || i.memory_index() != Register::None || !i.op_kinds().any(|k| k == OpKind::Memory) { return None }
    let o = i.memory_displacement64() as i64; if !(UP..HI + 1024).contains(&o) { return None } Some((o & !31, o & 31 == 0))
}

/// Marks, and AVX-512 instructions left to the software model: those mean the original registers 16..31, not our scratch registers.
fn foreign(i: &Instruction) -> bool { is_mark(i).is_some() || i.encoding() == iced_x86::EncodingKind::EVEX }

/// Vector registers read and written, by number.
#[derive(Clone, Copy, Default, Debug)]
struct Use { r: u64, w: u64 }
fn uses(f: &mut InstructionInfoFactory, i: &Instruction) -> Use {
    let mut u = Use::default(); if foreign(i) { return u }
    for r in f.info_options(i, iced_x86::InstructionInfoOptions::NO_MEMORY_USAGE).used_registers() { let g = r.register(); if !g.is_vector_register() { continue } let b = 1u64 << g.number(); match r.access() { OpAccess::Write => u.w |= b, OpAccess::Read => u.r |= b, OpAccess::ReadWrite | OpAccess::CondWrite | OpAccess::ReadCondWrite => { u.r |= b; u.w |= b } OpAccess::CondRead => u.r |= b, _ => {} } } u
}
/// An instruction with what the pass keeps asking about it.
#[derive(Clone, Copy)]
struct Op { i: Instruction, u: Use, /// the vector register the first operand names, and whether its old value matters
    t: Option<(usize, bool)>, faults: bool }
impl Op {
    fn new(f: &mut InstructionInfoFactory, i: Instruction, pool: (u64, u64)) -> Op { Op { i, u: uses(f, &i), t: target(f, &i), faults: faults(&i, pool) } }
    fn swap(&mut self, f: &mut InstructionInfoFactory, a: usize, b: usize, which: impl Fn(u32) -> bool) { swap(&mut self.i, a, b, which); self.u = uses(f, &self.i); self.t = target(f, &self.i) }
}
/// Does this instruction access memory of the program? The area and the constants never fault.
fn faults(i: &Instruction, pool: (u64, u64)) -> bool {
    if is_mark(i).is_some() || !i.op_kinds().any(|k| !matches!(k, OpKind::Register | OpKind::Immediate8 | OpKind::Immediate8_2nd | OpKind::Immediate16 | OpKind::Immediate32 | OpKind::Immediate64 | OpKind::Immediate8to16 | OpKind::Immediate8to32 | OpKind::Immediate8to64 | OpKind::Immediate32to64 | OpKind::NearBranch16 | OpKind::NearBranch32 | OpKind::NearBranch64)) { return matches!(i.mnemonic(), iced_x86::Mnemonic::Pushfq | iced_x86::Mnemonic::Popfq) }
    if i.segment_prefix() == Register::GS { return false } !(i.is_ip_rel_memory_operand() && (pool.0..pool.1).contains(&i.ip_rel_memory_address()))
}
/// Replace vector register `a` by `b` in the operands `which` selects.
fn swap(i: &mut Instruction, a: usize, b: usize, which: impl Fn(u32) -> bool) {
    if foreign(i) { return }
    for n in 0..i.op_count() { if i.op_kind(n) == OpKind::Register && which(n) { let r = i.op_register(n); if r.is_vector_register() && r.number() == a { let c = if r.is_xmm() { Register::XMM0 } else { Register::YMM0 }; i.set_op_register(n, c + b as u32) } } }
    if i.memory_index().is_vector_register() && i.memory_index().number() == a { let c = if i.memory_index().is_xmm() { Register::XMM0 } else { Register::YMM0 }; i.set_memory_index(c + b as u32) }
}
/// Would the encoder accept it? Numbers above 15 are folded down first; whether a combination exists does not depend on the number.
pub fn encodable(i: &Instruction, at: u64) -> bool {
    let mut i = *i; for n in 0..i.op_count() { if i.op_kind(n) == OpKind::Register { let r = i.op_register(n); if r.is_vector_register() && r.number() >= VIRTUAL { i.set_op_register(n, r - 16) } } }
    if i.memory_index().is_vector_register() && i.memory_index().number() >= VIRTUAL { let r = i.memory_index(); i.set_memory_index(r - 16) } thread_local! { static E: std::cell::RefCell<iced_x86::Encoder> = std::cell::RefCell::new(iced_x86::Encoder::new(64)) }
    E.with(|e| { let mut e = e.borrow_mut(); let ok = e.encode(&i, at).is_ok(); let mut b = e.take_buffer(); b.clear(); e.set_buffer(b); ok })
}
/// The same instruction with its memory operand (a slot) replaced by a register, if there is such a form.
fn to_register(i: &Instruction, r: usize, at: u64) -> Option<Instruction> {
    let n = (0..i.op_count()).find(|n| i.op_kind(*n) == OpKind::Memory)?;
    if n == 0 { return (i.code() == Code::VEX_Vmovdqu_ymmm256_ymm).then(|| mv(r, i.op1_register().number())) }
    if i.code() == Code::VEX_Vmovdqu_ymm_ymmm256 { return Some(mv(i.op0_register().number(), r)) }
    let bytes = i.memory_size().size(); let mut o = *i; let info = i.code().op_code(); if info.op_kind(n).to_string_is_gpr_or_mem() { return None }
    for c in if bytes == 32 { [Register::YMM0, Register::XMM0] } else { [Register::XMM0, Register::YMM0] } { o.set_op_kind(n, OpKind::Register); o.set_op_register(n, c + r as u32); o.set_memory_base(Register::None); o.set_memory_displacement64(0); o.set_memory_displ_size(0); o.set_segment_prefix(Register::None); if encodable(&o, at) { return Some(o) } } None
}
trait Kind { fn to_string_is_gpr_or_mem(&self) -> bool; }
impl Kind for iced_x86::OpCodeOperandKind { fn to_string_is_gpr_or_mem(&self) -> bool { let s = format!("{self:?}"); !(s.starts_with("xmm_or_mem") || s.starts_with("ymm_or_mem")) } }

pub struct Input<'a> {
    pub code: Vec<Instruction>, /// where each piece begins, and which original instruction it belongs to
    pub starts: &'a [(usize, usize)], /// from here on: exits from the function, then data
    pub tail: usize, pub data: usize, /// how deep in loops each original instruction is
    pub depth: &'a [u32], /// registers 0..16 the function never touches
    pub low: &'a [usize], pub pool: (u64, u64),
}

#[derive(Default)]
struct Work { ops: Vec<Op>, straight: bool, /// scratch registers needed, registers of the program in use, and which of the wished-for slots it touches
    asks: usize, real: u64, slots: u64, /// nothing in it concerns this pass
    plain: bool }

pub fn run(inp: Input) -> Result<Output, iced_x86::IcedError> {
    let mut f = InstructionInfoFactory::new(); let Input { code, starts, tail, data, depth, low, pool } = inp; let n = starts.len(); let at = pool.0;
    // Pieces: what precedes the first instruction, each original instruction, the exits.
    let mut bounds: Vec<(usize, usize, u32)> = vec![(0, starts.first().map_or(tail, |s| s.0), 0)]; for j in 0..n { bounds.push((starts[j].0, starts.get(j + 1).map_or(tail, |s| s.0), depth[starts[j].1])) } bounds.push((tail, data, 0));
    let straight = |ops: &[Instruction]| ops.iter().enumerate().all(|(k, i)| (k == 0 || i.ip() == 0) && is_mark(i).is_none() && (i.flow_control() == FlowControl::Next || k + 1 == ops.len()));
    let plain: Vec<bool> = bounds.iter().map(|(a, b, _)| code[*a..*b].iter().all(|i| is_mark(i).is_none() && slot_of(i).is_none() && uses(&mut f, i).r >> VIRTUAL == 0 && uses(&mut f, i).w >> VIRTUAL == 0)).collect();
    // What each slot would gain from a register, against what loading and storing it around calls would cost.
    let freq = |d: u32| 8f64.powi(d.min(4) as i32); let (mut gain, mut sync): (BTreeMap<i64, f64>, f64) = (BTreeMap::new(), 0.0); let mut written = std::collections::HashSet::new();
    for (a, b, d) in &bounds { let mut inside = *a != 0; for i in &code[*a..*b] { match is_mark(i) { Some(mark::LOAD | mark::BACK | mark::CLEARED) => { inside = true; sync += 2.0 * freq(*d) } Some(mark::LEAVE | mark::OUT | mark::CLEARING) => { inside = false; sync += 2.0 * freq(*d) } _ => {} } if inside { if let Some((s, _)) = slot_of(i) { *gain.entry(s).or_default() += 2.0 * freq(*d); if stores(i) { written.insert(s); } } } } }
    let mut wish: Vec<(i64, f64)> = gain.into_iter().filter(|g| g.1 > sync).collect(); wish.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut count = wish.len().min(low.len().saturating_sub(1)); let rank: HashMap<i64, usize> = wish.iter().take(count).enumerate().map(|(k, w)| (w.0, k)).collect(); let mut work: Vec<Work> = vec![]; let mut before = count;
    loop {
        // Homes take the last of the unused registers, scratch values the first. With fewer homes, only code that used the lost ones changes.
        let homes: Vec<Home> = wish[..count].iter().enumerate().map(|(k, (s, _))| Home { reg: low[low.len() - 1 - k] as u8, slot: *s, written: written.contains(s) }).collect(); let temps = &low[..low.len() - count]; let lost = if before == count { 0 } else { (1u64 << before) - (1u64 << count) }; let first = work.is_empty();
        for (p, (a, b, _)) in bounds.iter().enumerate() {
            if !first && work[p].slots & lost == 0 { continue } let ops = &code[*a..*b]; let w = if plain[p] { Work { ops: ops.iter().map(|i| Op { i: *i, u: Use::default(), t: None, faults: false }).collect(), straight: true, plain: true, ..Default::default() } } else {
                let slots = ops.iter().filter_map(slot_of).filter_map(|s| rank.get(&s.0)).fold(0u64, |a, k| a | 1 << k); let st = straight(ops); let mut ops: Vec<Op> = house(ops, &homes, at, *a != 0).into_iter().map(|i| Op::new(&mut f, i, pool)).collect(); if st { tidy(&mut ops, &mut f, pool) }
                let asks = demand(&ops, st, &mut f); let real = ops.iter().fold(0, |a, o| a | o.u.r | o.u.w); Work { ops, straight: st, plain: false, asks, real, slots } };
            if first { work.push(w) } else { work[p] = w }
        }
        let mut need = 0; for (w, (_, _, d)) in work.iter().zip(&bounds) { if *d > 0 { need = need.max(w.asks) }
            // Outside loops an instruction may borrow registers, but there must be enough that it does not use itself.
            if w.asks > temps.len() && count > 0 { let spare = (0..16usize).filter(|r| w.real >> r & 1 == 0 && !temps.contains(r) && !homes.iter().any(|h| h.reg as usize == *r)).count(); if w.asks > temps.len() + spare { need = need.max(w.asks - spare) } } }
        if count > 0 && need > temps.len() { before = count; count -= (need - temps.len()).min(count); continue }
        return finish(work, homes, temps, starts, &mut f, code[data..].to_vec());
    }
}
/// Does it write to its memory operand?
fn stores(i: &Instruction) -> bool { i.op0_kind() == OpKind::Memory && !matches!(i.mnemonic(), iced_x86::Mnemonic::Cmp | iced_x86::Mnemonic::Test) }

/// Send accesses to slots that have a home to that register.
fn house(ops: &[Instruction], homes: &[Home], at: u64, mut inside: bool) -> Vec<Instruction> {
    let mut o = Vec::with_capacity(ops.len() + 4);
    for i in ops {
        match is_mark(i) { Some(mark::LOAD | mark::BACK | mark::CLEARED) => inside = true, Some(mark::LEAVE | mark::OUT | mark::CLEARING) => inside = false, _ => {} }
        let h = if inside { slot_of(i).and_then(|(s, exact)| homes.iter().position(|h| h.slot == s).map(|k| (k, exact))) } else { None }; let Some((k, exact)) = h else { o.push(*i); continue };
        let write = stores(i); let (r, s) = (homes[k].reg as usize, homes[k].slot);
        if let Some(mut x) = if exact { to_register(i, r, at) } else { None } { x.set_ip(i.ip()); o.push(x); continue }
        let mut a = st(s, r); a.set_ip(i.ip()); let mut b = *i; b.set_ip(0); o.push(a); o.push(b); if write { o.push(ld(r, s)) }
    }
    o
}

/// `ymm = ymm`, as (destination, source).
fn copy(i: &Instruction) -> Option<(usize, usize)> { (i.code() == Code::VEX_Vmovdqa_ymm_ymmm256 && i.op1_kind() == OpKind::Register).then(|| (i.op0_register().number(), i.op1_register().number())) }
/// The register the first operand names, and whether its old value matters.
fn target(f: &mut InstructionInfoFactory, i: &Instruction) -> Option<(usize, bool)> {
    if foreign(i) || i.op_count() == 0 || i.op0_kind() != OpKind::Register || !i.op0_register().is_vector_register() { return None } match f.info_options(i, iced_x86::InstructionInfoOptions::NO_MEMORY_USAGE | iced_x86::InstructionInfoOptions::NO_REGISTER_USAGE).op0_access() { OpAccess::Write => Some((i.op0_register().number(), false)), OpAccess::ReadWrite | OpAccess::CondWrite | OpAccess::ReadCondWrite => Some((i.op0_register().number(), true)), _ => None }
}
/// Is scratch register `v` read in `ops` before it is written again?
fn wanted(ops: &[Op], v: usize) -> bool { for o in ops { if o.u.r >> v & 1 != 0 { return true } if o.u.w >> v & 1 != 0 { return false } } false }

/// Remove copies from straight-line code. Scratch registers are dead at its end.
fn tidy(ops: &mut Vec<Op>, f: &mut InstructionInfoFactory, pool: (u64, u64)) {
    for _ in 0..4 { let mut changed = false;
        // t = s; ... t ...   becomes   ... s ...
        let mut k = 0; 'next: while k < ops.len() {
            let Some((v, s)) = copy(&ops[k].i).filter(|c| c.0 >= VIRTUAL && ops[k].i.ip() == 0) else { k += 1; continue }; if v == s { ops.remove(k); changed = true; continue }
            let mut end = ops.len(); let mut dead = false; // `dead`: s no longer holds the value
            for l in k + 1..ops.len() { let u = ops[l].u; let t = ops[l].t; if u.r >> v & 1 != 0 { if dead || t == Some((v, true)) { k += 1; continue 'next } if u.w >> v & 1 != 0 && t != Some((v, false)) { k += 1; continue 'next } } if u.w >> v & 1 != 0 { end = l + 1; break } if u.w >> s & 1 != 0 { dead = true } }
            for l in k + 1..end { let first = matches!(ops[l].t, Some((r, _)) if r == v); ops[l].swap(f, v, s, |n| n > 0 || !first) } ops.remove(k); changed = true;
        }
        // t = ...; d = t   becomes   d = ...
        let mut k = 0; 'then: while k < ops.len() {
            let Some((d, v)) = copy(&ops[k].i).filter(|c| c.0 < VIRTUAL && c.1 >= VIRTUAL && ops[k].i.ip() == 0) else { k += 1; continue }; if wanted(&ops[k + 1..], v) { k += 1; continue }
            let mut s = None; for l in (0..k).rev() { let u = ops[l].u; let t = ops[l].t; let begins = t == Some((v, false)); if u.w >> d & 1 != 0 || (u.r >> d & 1 != 0 && !begins) { k += 1; continue 'then } if begins { s = Some(l); break } if u.w >> v & 1 != 0 && t != Some((v, true)) { k += 1; continue 'then } }
            let Some(s) = s else { k += 1; continue };
            // From the moment d changes, nothing may fault any more: the original instruction could not be repeated. A gather is the one
            // instruction that has written part of its target when it faults, so its own fault counts too.
            let same = copy(&ops[s].i) == Some((v, d)); let c = if same { (s + 1..k).find(|l| ops[*l].t == Some((v, true))).unwrap_or(k) } else { s }; if (c + 1..k).any(|l| ops[l].faults) || (s..k).any(|l| ops[l].faults && ops[l].i.memory_index().is_vector_register() && ops[l].u.w >> v & 1 != 0) { k += 1; continue }
            // `t = t ^ t` does not read t, so there all of its operands are renamed.
            for l in s..k { let old = l == s && ops[l].u.r >> v & 1 != 0; ops[l].swap(f, v, d, |n| !old || n == 0) } if ops[s].i.ip() != 0 && same { k += 1; ops[k - 1] = Op::new(f, mv(d, d), pool); changed = true; continue } ops.remove(k); if same { ops.remove(s); } changed = true;
        }
        // results nobody uses
        let mut k = 0; while k < ops.len() { if ops[k].i.ip() == 0 { if let Some((v, _)) = ops[k].t { let u = ops[k].u; if v >= VIRTUAL && u.w == 1 << v && !ops[k].faults && !wanted(&ops[k + 1..], v) { ops.remove(k); changed = true; continue } } } k += 1 }
        if !changed { break }
    }
}

/// How many scratch registers are needed at once.
fn demand(ops: &[Op], straight: bool, f: &mut InstructionInfoFactory) -> usize {
    if !straight { let mut all = 0u64; for o in ops { all |= o.u.r | o.u.w } return (all >> VIRTUAL).count_ones() as usize }
    static FAKE: [usize; 40] = [0; 40]; let mut most = 0; let mut o = ops.to_vec(); assign(&mut o, f, &FAKE, &mut most, true); most
}

/// Give scratch registers real numbers, in order of `regs`. With `count`, only find out how many are used.
fn assign(ops: &mut [Op], f: &mut InstructionInfoFactory, regs: &[usize], used: &mut usize, count: bool) {
    let _ = f; const NONE: u8 = 255; let mut map = [NONE; 64]; let mut idle = if regs.len() >= 64 { !0u64 } else { (1u64 << regs.len()) - 1 };
    let mut take = |idle: &mut u64| -> u8 { let k = idle.trailing_zeros(); assert!(k < 64, "scratch registers"); *idle &= !(1 << k); *used = (*used).max(k as usize + 1); k as u8 };
    for l in 0..ops.len() {
        let u = ops[l].u; let t = ops[l].t.filter(|t| t.0 >= VIRTUAL); let over = t.filter(|t| !t.1).map(|t| t.0); let mut here = (u.r | u.w) >> VIRTUAL << VIRTUAL; if here == 0 { continue } if let Some(v) = over { if u.r >> v & 1 == 0 { here &= !(1 << v) } }
        let spread = ops[l].i.memory_index().is_vector_register(); let mut after = 0u64; let mut out = ops[l].i;
        while here != 0 { let v = here.trailing_zeros() as usize; here &= here - 1; if map[v] == NONE { map[v] = take(&mut idle) } let k = map[v]; if !count { swap(&mut out, v, regs[k as usize], |n| n > 0 || over != Some(v)) }
            if over == Some(v) || !wanted(&ops[l + 1..], v) { map[v] = NONE; if spread { after |= 1 << k } else { idle |= 1 << k } } }
        if let Some(v) = over { if map[v] != NONE { idle |= 1 << map[v]; map[v] = NONE } let k = take(&mut idle); if !count { // op0 only: the reads have been renamed already
                let r = out.op0_register(); out.set_op0_register(if r.is_xmm() { Register::XMM0 } else { Register::YMM0 } + regs[k as usize] as u32); swap(&mut out, v, regs[k as usize], |_| true) } if wanted(&ops[l + 1..], v) { map[v] = k } else { idle |= 1 << k } }
        idle |= after; if !count { ops[l].i = out }
    }
}

/// Code of one piece with real registers: what it borrows, what goes back at its end, and what was borrowed already.
struct Piece { ops: Vec<Instruction>, new: Vec<usize>, back: Vec<usize>, held: Vec<usize> }
fn finish(work: Vec<Work>, homes: Vec<Home>, temps: &[usize], starts: &[(usize, usize)], f: &mut InstructionInfoFactory, data: Vec<Instruction>) -> Result<Output, iced_x86::IcedError> {
    // First the registers, then the marks: which registers have to be saved is known only when all are assigned.
    let mut most = 0; let mut pieces: Vec<Piece> = vec![]; let last = work.len() - 1;
    // A register that one instruction has borrowed can stay borrowed for the next ones, as long as the program goes straight on and does not need it. Where every
    // instruction borrows one, saving and returning it each time is most of the work, and each waits for the one before.
    let aims: std::collections::HashSet<u64> = work.iter().flat_map(|w| &w.ops).map(|o| o.i.near_branch_target()).filter(|t| *t != 0).collect(); let mut touch = vec![!0u16; work.len()]; let mut shut = vec![true; work.len()]; let mut met = vec![true; work.len()];
    if !crate::native() { for (p, w) in work.iter().enumerate().take(last).skip(1) {
        let own: std::collections::HashSet<u64> = w.ops.iter().map(|o| o.i.ip()).filter(|a| *a != 0).collect(); let n = w.ops.len(); met[p] = w.ops.first().is_none_or(|o| o.i.ip() == 0 || aims.contains(&o.i.ip()));
        shut[p] = n == 0 || w.ops.iter().enumerate().any(|(k, o)| foreign(&o.i) || match o.i.flow_control() { FlowControl::Next => false, FlowControl::ConditionalBranch | FlowControl::UnconditionalBranch => k + 1 == n || !own.contains(&o.i.near_branch_target()), _ => true });
        touch[p] = if w.plain { w.ops.iter().fold(0, |a, o| { let u = uses(f, &o.i); a | u.r | u.w }) } else { w.real } as u16 } }
    // How far ahead a register is wanted by the program, and whether anything before that would like to borrow one.
    let borrows = |w: &Work| !w.plain && w.asks > temps.len(); let wants: Vec<bool> = work.iter().map(borrows).collect(); let ahead = |p: usize, r: usize| -> (usize, bool) { let mut any = false; for q in p + 1..(p + 40).min(last) { if met[q] || shut[q] || touch[q] >> r & 1 != 0 { return (q - p, any) } any |= wants[q] } (40, any) }; let mut held: Vec<usize> = vec![];
    for (p, w) in work.into_iter().enumerate() {
        if w.plain { let was = held.clone(); held.retain(|r| ahead(p, *r).1); let back = was.iter().filter(|r| !held.contains(r)).copied().collect(); pieces.push(Piece { ops: w.ops.into_iter().map(|o| o.i).collect(), new: vec![], back, held: was }); continue }
        let (mut ops, need, real) = (w.ops, w.asks, w.real); let mut regs: Vec<usize> = temps.to_vec();
        let was = held.clone(); let mut vec = vec![]; if regs.len() < need { regs.extend(&held); let mut can: Vec<usize> = (0..16usize).rev().filter(|r| real >> r & 1 == 0 && !regs.contains(r) && !homes.iter().any(|h| h.reg as usize == *r)).collect(); can.sort_by_cached_key(|r| std::cmp::Reverse(ahead(p, *r).0)); for r in can { if regs.len() >= need { break } regs.push(r); vec.push(r) } } if regs.len() < need { return Err(refuse("not enough registers")) }
        let mut used = 0; if w.straight { assign(&mut ops, f, &regs, &mut used, false) } else {
            let vs: Vec<usize> = (VIRTUAL..64).filter(|v| real >> v & 1 != 0).collect(); used = vs.len();
            // Settling upper halves compares registers that may be ours by now; their own values are in the area.
            for i in ops.iter_mut().map(|o| &mut o.i) { if i.code() == Code::VEX_Vpcmpeqb_ymm_ymm_ymmm256 && i.op2_kind() == OpKind::Register && regs[..used].contains(&i.op2_register().number()) { let o = SPILL + 32 * i.op2_register().number() as i64; let ip = i.ip(); *i = Instruction::with3(i.code(), i.op0_register(), i.op1_register(), gs(o))?; i.set_ip(ip) } for (k, v) in vs.iter().enumerate() { swap(i, *v, regs[k], |_| true) } } }
        most = most.max(used.min(temps.len())); held.extend(&vec); let all = held.clone(); held.retain(|r| ahead(p, *r).1); let back = all.iter().filter(|r| !held.contains(r)).copied().collect(); pieces.push(Piece { ops: ops.into_iter().map(|o| o.i).collect(), new: vec, back, held: was });
    }
    let mut free: Vec<usize> = temps[..most].to_vec(); free.extend(homes.iter().map(|h| h.reg as usize)); let mut out: Vec<Instruction> = vec![]; let mut segments: Vec<Segment> = vec![];
    for (p, Piece { ops, new: vec, back, held }) in pieces.into_iter().enumerate() {
        let real = p > 0 && p < last; let ins = if real { starts[p - 1].1 } else { 0 }; let h8: Vec<u8> = held.iter().map(|r| *r as u8).collect(); let v8: Vec<u8> = held.iter().chain(&vec).map(|r| *r as u8).collect(); let mut clean = false;
        if real { segments.push(Segment { first: out.len(), ins, clean: false, vec: v8.clone(), held: h8 }) }
        for (k, i) in ops.iter().enumerate() {
            if k == 1 && !vec.is_empty() { for r in &vec { out.push(spill(*r)) } }
            let Some(m) = is_mark(i) else { out.push(*i); continue }; assert_eq!(i.ip(), 0, "label on a mark");
            let turn = |out: &Vec<Instruction>, segments: &mut Vec<Segment>, c: bool| if real { segments.push(Segment { first: out.len(), ins, clean: c, vec: if c { vec![] } else { v8.clone() }, held: vec![] }) };
            if matches!(m, mark::SAVE | mark::BACK) { for r in free.iter().chain(if m == mark::BACK { &vec[..] } else { &[] }) { out.push(spill(*r)) } }
            if m == mark::CLEARED { if let Some(r) = free.first() { let x = Register::XMM0 + *r as u32; out.push(Instruction::with3(Code::VEX_Vpxor_xmm_xmm_xmmm128, x, x, x)?); for r in &free { out.push(Instruction::with2(Code::VEX_Vmovdqu_xmmm128_xmm, gs(SPILL + 32 * *r as i64 + 16), x)?) } } }
            if matches!(m, mark::LOAD | mark::BACK | mark::CLEARED) { for h in &homes { out.push(ld(h.reg as usize, h.slot)) } if clean { turn(&out, &mut segments, false); clean = false } } // only now: whoever continues at the saving above has everything outside
            if matches!(m, mark::LEAVE | mark::OUT | mark::CLEARING) { for h in homes.iter().filter(|h| h.written) { out.push(st(h.slot, h.reg as usize)) } }
            if matches!(m, mark::LEAVE | mark::OUT) { for r in free.iter().chain(if m == mark::OUT { &vec[..] } else { &[] }) { out.push(fill(*r)) } turn(&out, &mut segments, true); clean = true }
        }
        for r in &back { out.push(fill(*r)) }
    }
    out.extend(data); Ok(Output { code: out, free, homes, segments })
}
