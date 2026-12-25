//! Translate one function from AVX-512 to AVX2, in place.
//!
//! The state this CPU has no registers for lives in a per-thread area addressed through `gs`. A 512-bit register `zmm0..15` keeps its
//! lower half in the real `ymm` register; `zmm16..31` live entirely in the area. Instructions without a lowering are kept as they are:
//! they trap, and the supervisor executes them in software, so an incomplete table costs speed and never correctness.
//!
//! One subtlety decides correctness. On an AVX-512 CPU a VEX instruction that writes `ymm3` also clears the upper half of `zmm3`; here
//! nothing happens. The area therefore holds a validity byte per register: `V[n] == 0` means the upper half is zero. Translated code keeps
//! it exact for every VEX write in the function. For VEX writes in untranslated code, `LOW[n]` remembers the lower half at the moment
//! control left translated code; if it has changed since, the upper half was cleared.
use crate::{foreign, state::Cpu};
use crate::opt::{self, mark, Home};
use iced_x86::code_asm::{eax, ptr, rax, rsp, CodeAssembler, CodeLabel};
use iced_x86::{BlockEncoderOptions, Code, FlowControl, IcedError, Instruction, InstructionInfoFactory, MemoryOperand, Mnemonic, OpAccess, OpKind, Register};
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;
mod approx;
mod more;

/// Offsets in the per-thread area.
pub mod area {
    pub const UP: i64 = 0; // upper halves of zmm0-15
    pub const HI: i64 = 512; // zmm16-31
    pub const K: i64 = 1536;
    pub const LOW: i64 = 1600;
    pub const SPILL: i64 = 2112;
    pub const GPR: i64 = 2624;
    pub const MX: i64 = GPR + 112; // MXCSR before an instruction that may fault after raising exception flags
    pub const FLAGS: i64 = GPR + 120;
    pub const V: i64 = 2752; // 32 bytes
    pub const BUF: i64 = 2816; // 192 bytes for work that needs memory
    // Used while the software model runs inside the program, see `soft`.
    pub const S_GPR: i64 = 3072;
    pub const S_FLAGS: i64 = 3200;
    pub const S_MXCSR: i64 = 3208;
    pub const S_RAX: i64 = 3216;
    pub const S_RET: i64 = 3224;
    pub const S_REC: i64 = 3232;
    pub const S_SELF: i64 = 3240; // address of this area
    pub const S_FN: i64 = 3248; // address of `soft::transplant_soft_entry`
    pub const S_TAB: i64 = 3256; // address of the tables in `approx`
    pub const S_YMM: i64 = 3264;
    pub const S_FS: i64 = 3776; // the thread's fs base
    pub const S_FSOK: i64 = 3784; // 1 if this system lets programs read it
    /// The part of an area that holds state; the rest is a stack.
    pub const STATE: usize = 4096;
    /// Full registers, on a CPU that has them.
    pub const S_ZMM: i64 = 4096;
    /// Borrowed registers there, in full.
    pub const S_FULL: i64 = 5120;
    pub const SIZE: usize = 32768;
    pub const USED: usize = 2784;
    /// The contents of an area for a given state: every slot exact and marked valid (code entered in the middle of a function may rely on
    /// a byte it set earlier being 1), scratch slots holding the current lower halves.
    pub fn pack(z: &[[u8; 64]], k: &[u64; 8]) -> [u8; USED] {
        let mut b = [0u8; USED];
        for n in 0..16 { b[UP as usize + n * 32..][..32].copy_from_slice(&z[n][32..]); b[LOW as usize + n * 32..][..32].copy_from_slice(&z[n][..32]); b[SPILL as usize + n * 32..][..32].copy_from_slice(&z[n][..32]) }
        for n in 16..32 { b[HI as usize + (n - 16) * 64..][..64].copy_from_slice(&z[n]) } b[V as usize..][..32].fill(1); for n in 0..8 { b[K as usize + n * 8..][..8].copy_from_slice(&k[n].to_le_bytes()) } b
    }
    /// The state an area stands for. The lower halves of 0..16 are those last seen by translated code.
    pub fn unpack(b: &[u8; USED]) -> (Vec<[u8; 64]>, [u64; 8]) {
        let mut z = vec![[0u8; 64]; 32]; let mut k = [0u64; 8];
        for n in 0..16 { if b[V as usize + n] != 0 { z[n][32..].copy_from_slice(&b[UP as usize + n * 32..][..32]) } z[n][..32].copy_from_slice(&b[LOW as usize + n * 32..][..32]) }
        for n in 16..32 { z[n].copy_from_slice(&b[HI as usize + (n - 16) * 64..][..64]); if b[V as usize + n] == 0 { z[n][32..].fill(0) } } for n in 0..8 { k[n] = u64::from_le_bytes(b[K as usize + n * 8..][..8].try_into().unwrap()) } (z, k)
    }
}
use area::*;

/// Constants the generated code refers to, placed at the start of every code region.
pub struct Pool { pub bytes: Vec<u8>, map: HashMap<[u8; 32], u64>, pub base: u64 }
impl Pool {
    pub const SIZE: usize = 16384;
    pub fn new(base: u64) -> Self { Pool { bytes: vec![], map: HashMap::new(), base } }
    /// Take over constants that are already in place.
    pub fn fill(&mut self, b: &[u8]) { for c in b.chunks_exact(32) { let a = self.base + self.bytes.len() as u64; self.map.entry(c.try_into().unwrap()).or_insert(a); self.bytes.extend_from_slice(c); } assert!(self.bytes.len() <= Self::SIZE); }
    /// A table longer than a register: its 32-byte pieces one after another, wherever equal pieces may lie already.
    pub fn table(&mut self, t: &[u8]) -> u64 {
        assert!(!t.is_empty() && t.len() % 32 == 0); if let Some(n) = (0..self.bytes.len()).step_by(32).find(|n| self.bytes[*n..].starts_with(t)) { return self.base + n as u64 }
        let a = self.base + self.bytes.len() as u64; for (k, c) in t.chunks_exact(32).enumerate() { self.map.entry(c.try_into().unwrap()).or_insert(a + 32 * k as u64); } self.bytes.extend_from_slice(t); assert!(self.bytes.len() <= Self::SIZE); a
    }
    pub fn at(&mut self, v: [u8; 32]) -> u64 { let b = &mut self.bytes; let base = self.base; *self.map.entry(v).or_insert_with(|| { b.extend_from_slice(&v); assert!(b.len() <= Self::SIZE); base + b.len() as u64 - 32 }) }
}
fn c32(f: impl Fn(usize) -> u32) -> [u8; 32] { let mut o = [0; 32]; for i in 0..8 { o[i * 4..][..4].copy_from_slice(&f(i).to_le_bytes()) } o }
fn c64(f: impl Fn(usize) -> u64) -> [u8; 32] { let mut o = [0; 32]; for i in 0..4 { o[i * 8..][..8].copy_from_slice(&f(i).to_le_bytes()) } o }
fn c16(f: impl Fn(usize) -> u16) -> [u8; 32] { let mut o = [0; 32]; for i in 0..16 { o[i * 2..][..2].copy_from_slice(&f(i).to_le_bytes()) } o }
fn c8(f: impl Fn(usize) -> u8) -> [u8; 32] { std::array::from_fn(f) }

pub struct Translation { pub code: Vec<u8>, /// original address -> translated address
    pub map: BTreeMap<u64, u64>, pub entry: u64, pub fast: usize, pub slow: usize, pub slow_forms: BTreeMap<String, usize>, /// for each stretch of translated code: where it ends, what it stands for, and how to get back to the state before it
    pub back: BTreeMap<u64, Back>, /// scratch registers, and per AVX-512 instruction the upper halves that must be exact when entering there
    pub free: Vec<usize>, pub homes: std::sync::Arc<Vec<Home>>, pub live: HashMap<u64, u32>, /// where calls return to in the original code, and where to go on from there in the translation
    pub returns: Vec<(u64, u64)>, /// validity bytes that code entered there takes to be 1
    pub valid: HashMap<u64, u32>, /// would a second version save much, and which registers it should settle
    pub worth: Option<u32>, /// for generated code, what it is compared with at every entry: original address, length, where the copy is
    pub copies: Vec<(u64, u64, u64)>, /// ways in, by original address, for somebody who has just made the comparison
    pub passed: Vec<(u64, u64)>, /// where the comparison was called, and which original instruction it stood for
    pub sites: Vec<(u64, u64)>, /// where it traps if the code has changed
    pub stale: Vec<u64>, /// where the second version begins
    pub second: Option<usize> }

/// Up to sixteen register numbers. A large function has a hundred thousand records with four such lists each: too many to ask the allocator for every one.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Few { n: u8, r: [u8; 16] }
impl std::ops::Deref for Few { type Target = [u8]; fn deref(&self) -> &[u8] { &self.r[..self.n as usize] } }
impl From<&[u8]> for Few { fn from(v: &[u8]) -> Few { let mut f = Few { n: v.len() as u8, r: [0; 16] }; f.r[..v.len()].copy_from_slice(v); f } }
impl std::fmt::Debug for Few { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { (**self).fmt(f) } }
/// How to undo a partly executed lowering: the original instruction, and the registers it had borrowed when it started.
#[derive(Clone, Debug, Default)]
pub struct Back { pub end: u64, pub ip: u64, pub vec: Few, pub gpr: Few, /// scratch registers saved for the whole function
    pub free: Few, /// slots that live in registers here
    pub homes: std::sync::Arc<Vec<Home>>, /// all state is in the real registers and the area: nothing to undo
    pub clean: bool, pub next: u64, /// registers 0..16 whose upper half this function has settled. For the others the area says what was true when some earlier code left
    pub exact: u32, /// the program's flags are in the area
    pub flags: bool, /// and so is its MXCSR
    pub mx: bool, /// at its beginning, validity bytes that are out of date because they are about to be written again, and what they should say
    pub ones: u32, pub zeros: u32, /// but for some it depends on the way the program has come
    pub vague: bool, /// registers of the program that are borrowed already when it begins
    pub held: Few }
impl Back {
    /// Complete the state of a thread that stopped inside this stretch. On entry `c` holds the thread's real registers and the upper
    /// halves and masks from `area::unpack`; afterwards it holds the state before the original instruction.
    /// This is for a thread that a memory access has stopped. For one that stands at the beginning, before it has borrowed anything, see `begin`.
    pub fn recover(&self, c: &mut Cpu, b: &[u8; USED]) {
        for h in self.homes.iter() { let v: [u8; 32] = c.z[h.reg as usize][..32].try_into().unwrap(); let (n, k) = h.place(); if k == 0 || b[V as usize + n] != 0 { c.z[n][32 * k..][..32].copy_from_slice(&v) } }
        for v in self.free.iter().chain(self.vec.iter()) { c.z[*v as usize][..32].copy_from_slice(&b[SPILL as usize + 32 * *v as usize..][..32]) }
        for (n, g) in self.gpr.iter().enumerate() { c.gpr[*g as usize] = u64::from_le_bytes(b[GPR as usize + 8 + 8 * n..][..8].try_into().unwrap()) }
        if self.flags { c.rflags = c.rflags & !0xcd5 | u64::from_le_bytes(b[FLAGS as usize..][..8].try_into().unwrap()) & 0xcd5 }
        if self.mx { c.mxcsr = u32::from_le_bytes(b[MX as usize..][..4].try_into().unwrap()) }
        self.settle(c, b);
    }
    /// How to complete the state of a thread that has not begun with this instruction yet; the validity bytes come first. `None` if that cannot be known.
    pub fn begin(&self, v: &mut [u8; 32]) -> Option<Back> {
        if self.clean || self.vague { return None } for (n, x) in v.iter_mut().enumerate() { if self.ones >> n & 1 != 0 { *x = 1 } if self.zeros >> n & 1 != 0 { *x = 0 } } Some(Back { vec: self.held.clone(), gpr: Few::default(), flags: false, mx: false, ..self.clone() })
    }
    /// The opposite, for a thread that is about to continue here: `c` is the program's state, already written to the area by `area::pack`.
    /// Puts into the registers what the code expects to find in them.
    pub fn dress(&self, c: &mut Cpu) { let old = c.z.clone(); for h in self.homes.iter() { let (n, k) = h.place(); c.z[h.reg as usize][..32].copy_from_slice(&old[n][32 * k..][..32]) } }
    /// Registers this function has not settled: their lower half tells whether untranslated code has cleared the upper one.
    pub fn settle(&self, c: &mut Cpu, b: &[u8]) {
        for n in (0..16).filter(|n| self.exact >> n & 1 == 0) { if c.z[n][..32] != b[LOW as usize + 32 * n..][..32] { c.z[n][32..].fill(0) } }
    }
}

type E = Result<(), IcedError>;
fn gs(o: i64) -> MemoryOperand { MemoryOperand::new(Register::None, Register::None, 1, o, 8, false, Register::GS) }
fn rip(a: u64) -> MemoryOperand { MemoryOperand::with_base_displ(Register::RIP, a as i64) }
fn y(n: usize) -> Register { Register::YMM0 + n as u32 }
fn x(n: usize) -> Register { Register::XMM0 + n as u32 }

/// VEX instruction that does the same thing on 128 or 256 bits, for operations that work within 128-bit lanes.
fn twin(c: Code) -> Option<Code> {
    static T: OnceLock<HashMap<Code, Code>> = OnceLock::new();
    T.get_or_init(|| {
        use Mnemonic::*;
        let lanewise = |m: Mnemonic| matches!(m, Vaddps | Vaddpd | Vsubps | Vsubpd | Vmulps | Vmulpd | Vdivps | Vdivpd | Vminps | Vminpd | Vmaxps | Vmaxpd | Vsqrtps | Vsqrtpd | Vandps | Vandpd | Vandnps | Vandnpd | Vorps | Vorpd | Vxorps | Vxorpd
            | Vpaddb | Vpaddw | Vpaddd | Vpaddq | Vpsubb | Vpsubw | Vpsubd | Vpsubq | Vpaddsb | Vpaddsw | Vpaddusb | Vpaddusw | Vpsubsb | Vpsubsw | Vpsubusb | Vpsubusw | Vpmulld | Vpmullw | Vpmulhw | Vpmulhuw | Vpmulhrsw | Vpmuludq | Vpmuldq | Vpmaddwd | Vpmaddubsw | Vpsadbw
            | Vpminub | Vpminuw | Vpminud | Vpminsb | Vpminsw | Vpminsd | Vpmaxub | Vpmaxuw | Vpmaxud | Vpmaxsb | Vpmaxsw | Vpmaxsd | Vpavgb | Vpavgw | Vpabsb | Vpabsw | Vpabsd
            | Vpshufb | Vpshufd | Vpshufhw | Vpshuflw | Vshufps | Vshufpd | Vpermilps | Vpermilpd | Vpalignr | Vpunpcklbw | Vpunpcklwd | Vpunpckldq | Vpunpcklqdq | Vpunpckhbw | Vpunpckhwd | Vpunpckhdq | Vpunpckhqdq | Vunpcklps | Vunpckhps | Vunpcklpd | Vunpckhpd
            | Vpackssdw | Vpacksswb | Vpackusdw | Vpackuswb | Vpslld | Vpsllq | Vpsllw | Vpsrld | Vpsrlq | Vpsrlw | Vpsrad | Vpsraw | Vpsllvd | Vpsllvq | Vpsrlvd | Vpsrlvq | Vpsravd | Vpslldq | Vpsrldq | Vcvtdq2ps | Vcvtps2dq | Vcvttps2dq | Vmovshdup | Vmovsldup | Vmovddup | Vpermq | Vpermpd | Vaddss | Vaddsd | Vsubss | Vsubsd | Vmulss | Vmulsd | Vdivss | Vdivsd | Vminss | Vminsd | Vmaxss | Vmaxsd | Vsqrtss | Vsqrtsd | Vcvtss2sd | Vcvtsd2ss)
            || format!("{m:?}").starts_with("Vfmadd") || format!("{m:?}").starts_with("Vfmsub") || format!("{m:?}").starts_with("Vfnm");
        let names: HashMap<String, Code> = Code::values().filter(|c| c.encoding() == iced_x86::EncodingKind::VEX).map(|c| (format!("{c:?}"), c)).collect();
        let mut t = HashMap::new();
        for c in Code::values().filter(|c| c.encoding() == iced_x86::EncodingKind::EVEX) {
            let m = c.mnemonic(); let n = format!("{c:?}"); let alias = [("Vpandd", "Vpand"), ("Vpandq", "Vpand"), ("Vpandnd", "Vpandn"), ("Vpandnq", "Vpandn"), ("Vpord", "Vpor"), ("Vporq", "Vpor"), ("Vpxord", "Vpxor"), ("Vpxorq", "Vpxor")];
            let mn = format!("{m:?}"); let al = alias.iter().find(|a| a.0 == mn); if !lanewise(m) && al.is_none() { continue } if matches!(m, Vpermq | Vpermpd) && !n.ends_with("imm8") { continue }
            let mut v = n.replacen("EVEX_", "VEX_", 1).replace("_k1z", "").replace("_er", "").replace("_sae", "").replace("xmmm32b32", "xmmm32").replace("xmmm64b64", "xmmm64").replace("zmmm512", "ymmm256").replace("zmm", "ymm"); for b in ["b16", "b32", "b64"] { v = v.replace(&format!("m256{b}"), "m256").replace(&format!("m128{b}"), "m128") }
            if let Some(a) = al { v = v.replacen(&format!("_{}_", a.0), &format!("_{}_", a.1), 1) }
            if let Some(w) = names.get(&v) { t.insert(c, *w); }
        }
        t
    }).get(&c).copied()
}

/// Size of the elements a writemask bit covers.
fn mask_size(i: &Instruction) -> usize {
    use Mnemonic::*;
    match i.mnemonic() { Vpmaddwd | Vpslld | Vpsrld | Vpsrad => 4, Vpmaddubsw | Vpackssdw | Vpackusdw | Vpsllw | Vpsrlw | Vpsraw => 2, Vpacksswb | Vpackuswb => 1, Vpmuludq | Vpmuldq | Vpsllq | Vpsrlq => 8, _ => i.code().op_code().memory_size().element_size() }
}

/// What the function does to vector registers, per instruction.
#[derive(Clone, Copy, Default)]
struct Fx { /// zmm registers whose bits 256.. are read
    rd: u32, /// written with possibly non-zero bits 256..
    wr: u32, /// bits 256.. cleared
    clr: u32, /// lower half written by a legacy SSE instruction, which leaves the upper half alone
    sse: u32 }

struct Gen<'a> { a: CodeAssembler, pool: &'a mut Pool, /// low registers the function never touches
    low: Vec<usize>, /// scratch registers handed out for the current instruction; they get real numbers in `opt`
    taken: usize, gp: Vec<Register>, log: (Vec<u8>, bool, bool), /// may the model run inside the program, and what it is to run
    soft: bool, loose: bool, recs: Vec<(CodeLabel, Vec<u8>)>, /// code of lowerings that gave up half way
    drop: Vec<(usize, usize)>, /// the current lowering may hand over to the model
    asked: bool, /// no byte of its second operand is above 128
    small: bool, /// second half of the memory operand, loaded before anything is written
    early: Option<Register>, /// nothing looks at the flags this instruction leaves behind, see `flags_dead`
    dead: bool, /// this instruction does not use `rax`, so the flags can be brought back through it, see `restore_flags`
    rax: bool }

pub fn translate(ins: &[Instruction], entry: u64, at: u64, pool: &mut Pool, dispatch: impl Fn(u64) -> bool) -> Result<Translation, IcedError> { translate_as(ins, entry, at, pool, dispatch, false, &Room::new(ins)) }
/// `loose`: the code was generated at run time, and its generator may still change constants in it. `room`: where jumps may stand.
pub fn translate_as(ins: &[Instruction], entry: u64, at: u64, pool: &mut Pool, dispatch: impl Fn(u64) -> bool, loose: bool, room: &Room) -> Result<Translation, IcedError> {
    // Which instructions need the model shows only when they are translated, but the analysis depends on it.
    let mut slow = Set::new(); let mut t = loop { let (t, met) = attempt(ins, entry, at, pool, &dispatch, &slow, loose, room, None)?; if let Some(t) = t { break t } slow = met };
    // Where it pays, a second version for the common case that no upper half is in use when the function is called.
    if let Some(both) = t.worth {
        let from = (t.code.len() + 63) & !63; if let Ok((Some(q), _)) = attempt(ins, entry, at + from as u64, pool, &dispatch, &slow, loose, room, Some(Quick { other: &t, both })) {
            t.code.resize(from, 0xcc); t.second = Some(from); t.code.extend(q.code); t.entry = q.entry; t.returns = q.returns; t.back.extend(q.back); t.copies.extend(q.copies); t.sites.extend(q.sites); t.stale.extend(q.stale); }
    }
    Ok(t)
}
/// What the second version of a function is made with. It is entered only where a function is called or a call returns, and only if all upper
/// halves of `zmm0..15` are marked zero; otherwise the first version takes over. So everything that is true at its beginning stays true on
/// every path inside it: a loop does not have to say in every round that a register it writes has a zero upper half. All other ways in, such
/// as indirect jumps and returns from signal handlers, lead to the first version.
#[derive(Clone, Copy)]
struct Quick<'a> { other: &'a Translation, /// registers whose upper half is made exact at the beginning, because loops write all 512 bits
    both: u32 }
fn touches_memory(i: &Instruction) -> bool { thread_local! { static F: std::cell::RefCell<InstructionInfoFactory> = std::cell::RefCell::new(InstructionInfoFactory::new()) } F.with(|f| !f.borrow_mut().info(i).used_memory().is_empty()) }
/// Instructions that need the model: always (`true`), or for some operand values.
type Set = BTreeMap<usize, bool>;

/// Which places in the original code can take a five-byte jump. Nothing may arrive at an instruction whose bytes are overwritten: no jump, no
/// return, no exception handler, and not our own code, which goes back to the original for every call.
pub struct Room { at: HashMap<u64, (u64, bool)>, targets: std::collections::BTreeSet<u64>, /// executed where they are, so never to be covered at all
    calls: std::collections::HashSet<u64>, /// there is a jump whose targets cannot be read off the code: any instruction may be one
    table: bool, /// loads of constants, which no jump may cover if they are read where they are, see `loose`
    constants: std::collections::HashSet<u64> }
impl Room {
    pub fn new(ins: &[Instruction]) -> Room { Room::with(ins, &[], &[]) }
    /// `rest`: instructions of the same function that are not among `ins`, if only a piece of it is translated: they jump into the piece like any
    /// other, also through tables. `others`: places in this function that code elsewhere is known to go to, such as the way back from its cold
    /// part, or an exception handler.
    pub fn with(ins: &[Instruction], rest: &[Instruction], others: &[u64]) -> Room {
        let mut targets: std::collections::BTreeSet<u64> = others.iter().copied().collect(); let mut calls = std::collections::HashSet::new(); let mut table = false;
        for i in ins.iter().chain(rest) {
            let t = i.near_branch_target(); if t != 0 { targets.insert(t); } if i.mnemonic() == Mnemonic::Endbr64 { targets.insert(i.ip()); }
            if matches!(i.flow_control(), FlowControl::Call | FlowControl::IndirectCall) { targets.extend([i.ip(), i.next_ip()]); calls.insert(i.ip()); }
            if i.is_ip_rel_memory_operand() { targets.insert(i.ip_rel_memory_address()); } // the address of a label, or data between the code
            table |= i.flow_control() == FlowControl::IndirectBranch && !(i.op0_kind() == OpKind::Memory && (i.is_ip_rel_memory_operand() || i.memory_base() == Register::None && i.memory_index() == Register::None)); // a jump through a fixed slot is a call at the end
        }
        Room { at: ins.iter().map(|i| (i.ip(), (i.next_ip(), i.flow_control() == FlowControl::Next))).collect(), targets, calls, table, constants: Default::default() }
    }
    /// For code generated at run time, whose translation reads constants from the original (`constant`): a jump over them would be read as one.
    pub fn loose(mut self, ins: &[Instruction]) -> Room { self.constants = ins.iter().filter(|i| constant(i).is_some()).map(|i| i.ip()).collect(); self }
    pub fn fits(&self, at: u64) -> bool {
        if self.calls.contains(&at) || self.targets.range(at + 1..at + 5).next().is_some() { return false }
        let mut p = at; loop { let Some((next, plain)) = self.at.get(&p) else { return false }; if self.constants.contains(&p) { return false } p = *next; if p >= at + 5 { return true } if self.table || !plain { return false } }
    }
}
/// Loads of constants that a translation of generated code reads from the original: with what, and how long the constant is.
fn constant(i: &Instruction) -> Option<(Code, u64)> { match i.code() { Code::Mov_r64_imm64 => Some((Code::Mov_r64_rm64, 8)), Code::Mov_r32_imm32 => Some((Code::Mov_r32_rm32, 4)), Code::Mov_rm64_imm32 if i.op0_kind() == OpKind::Register => Some((Code::Movsxd_r64_rm32, 4)), _ => None } }
/// Every place this code names as a target or an address: what `Room::with` wants to know about code outside the function.
pub fn aims<'a>(ins: impl Iterator<Item = &'a Instruction>) -> Vec<u64> { let mut v = vec![]; for i in ins { let t = i.near_branch_target(); if t != 0 { v.push(t) } if i.is_ip_rel_memory_operand() { v.push(i.ip_rel_memory_address()) } } v }
/// Would a jump at `at` overlap one that is there already?
pub fn clash<T>(jumps: &BTreeMap<u64, T>, at: u64) -> bool { jumps.range(at.saturating_sub(4)..at + 5).any(|j| *j.0 != at) }
/// The jumps that overwrite the instruction at `ip` without beginning there. They have to go before the program continues at `ip`.
pub fn covering<T>(jumps: &BTreeMap<u64, T>, ip: u64) -> Vec<u64> { jumps.range(ip.saturating_sub(4)..ip).map(|x| *x.0).collect() }
/// Calls after which translated code can go on at once: there is a next instruction, and room for a jump at it.
pub fn returns(ins: &[Instruction], room: &Room) -> Vec<usize> { (0..ins.len()).filter(|j| matches!(ins[*j].flow_control(), FlowControl::Call | FlowControl::IndirectCall) && ins.get(j + 1).is_some_and(|x| x.ip() == ins[*j].next_ip()) && room.fits(ins[*j].next_ip())).collect() }
fn attempt(ins: &[Instruction], entry: u64, at: u64, pool: &mut Pool, dispatch: &impl Fn(u64) -> bool, slow: &Set, loose: bool, room: &Room, quick: Option<Quick>) -> Result<(Option<Translation>, Set), IcedError> {
    let mut recs: Vec<(CodeLabel, Vec<u8>)> = vec![]; let mut inf = InstructionInfoFactory::new(); let n = ins.len();  let idx: HashMap<u64, usize> = ins.iter().enumerate().map(|(i, x)| (x.ip(), i)).collect();
    let mut used = 0u32; let mut fx = vec![Fx::default(); n];
    for (j, i) in ins.iter().enumerate() {
        let vz = matches!(i.mnemonic(), Mnemonic::Vzeroupper | Mnemonic::Vzeroall); if vz { fx[j].clr = 0xffff; if i.mnemonic() == Mnemonic::Vzeroall { used |= 0xffff } continue }
        let vex = i.encoding() == iced_x86::EncodingKind::VEX; let evex = i.encoding() == iced_x86::EncodingKind::EVEX;
        for r in inf.info(i).used_registers() {
            let g = r.register(); if !g.is_vector_register() { continue } let m = 1u32 << g.number(); if g.number() < 16 { used |= m }
            let w = matches!(r.access(), OpAccess::Write | OpAccess::ReadWrite | OpAccess::CondWrite | OpAccess::ReadCondWrite); let rd = !matches!(r.access(), OpAccess::Write);
            if evex { if g.is_zmm() && rd { fx[j].rd |= m } if w { let d = i.op0_register(); let wide = d.is_zmm() && d.number() == g.number(); if wide { fx[j].wr |= m } else { fx[j].clr |= m } } }
            else if vex && w { fx[j].clr |= m } else if w { fx[j].sse |= m; fx[j].rd |= m } // keeps the upper half, so that has to be known: LOW is taken anew on leaving
        }
        fx[j].clr &= !fx[j].wr;
    }
    if crate::native() { fx = vec![Fx::default(); n]; used = 0xffff } // no upper halves to look after, no registers to spare
    // Which upper halves are read later inside the function (so the slot itself must hold the right bytes)?
    let succ = |j: usize| -> (Vec<usize>, bool) { let i = &ins[j]; let t = || idx.get(&i.near_branch_target()).copied(); let nx = if j + 1 < n && ins[j + 1].ip() == i.next_ip() { Some(j + 1) } else { None };
        match i.flow_control() { FlowControl::Next | FlowControl::Call | FlowControl::IndirectCall | FlowControl::Interrupt | FlowControl::XbeginXabortXend => (nx.into_iter().collect(), false), FlowControl::ConditionalBranch => (nx.into_iter().chain(t()).collect(), t().is_none()), FlowControl::UnconditionalBranch => (t().into_iter().collect(), t().is_none()), FlowControl::IndirectBranch => (vec![], true), _ => (vec![], false) } };
    let next: Vec<(Vec<usize>, bool)> = (0..n).map(succ).collect(); let succ = |j: usize| &next[j];
    // An indirect jump leaves the translation, even if it goes to this same function: from there, the next AVX-512 instruction comes back in
    // through an entry that settles what is needed.
    let mut live = vec![0u32; n]; let mut ch = true;
    while ch { ch = false; for j in (0..n).rev() { let (s, _) = succ(j); let o = s.iter().fold(0, |a, k| a | live[*k]); let v = fx[j].rd | (o & !(fx[j].wr | fx[j].clr)); if v != live[j] { live[j] = v; ch = true } } }
    let live_out: Vec<u32> = (0..n).map(|j| succ(j).0.iter().fold(0, |a, k| a | live[*k])).collect();
    // How deep in loops: every backward jump spans one.
    let mut depth = vec![0u32; n]; for j in 0..n { if matches!(ins[j].flow_control(), FlowControl::ConditionalBranch | FlowControl::UnconditionalBranch) { if let Some(t) = idx.get(&ins[j].near_branch_target()).filter(|t| **t <= j) { for d in &mut depth[*t..=j] { *d += 1 } } } }
    let freq = |j: usize| 8f64.powi(depth[j].min(4) as i32);
    // Leaving, LOW must be taken anew for registers this function has changed (`dirty`), and must be left alone for those it has not settled
    // (`exact`): there it is the only evidence that untranslated code cleared the upper half. A register that is changed on one path and
    // not settled on another would need both. Such a register is either settled at every entry (`both`), or its LOW is taken right after
    // every change (`soon`), whichever is less work; for `soon` the evidence in LOW is then always up to date.
    let ei = idx[&entry]; let assume: u32 = if quick.is_some() { 0xffff } else { 0 }; let (mut both, mut soon) = (quick.map_or(0, |q| q.both), 0u32); let (mut exact, mut dirty); let is_call = |j: usize| matches!(ins[j].flow_control(), FlowControl::Call | FlowControl::IndirectCall); let mut pred = vec![vec![]; n]; for j in 0..n { for s in &succ(j).0 { pred[*s].push(j) } }
    loop {
        (exact, dirty) = (vec![0xffffu32; n], vec![0u32; n]); let mut ch = true;
        while ch { ch = false; for j in 0..n { let mut a = if j == ei || pred[j].is_empty() { live[j] | both | assume } else { !0 } & 0xffff; let mut d = 0;
            for p in &pred[j] { let f = fx[*p]; if is_call(*p) { a &= live_out[*p] | both | assume } else { a &= exact[*p] | f.wr | f.clr; d |= dirty[*p] | f.wr | f.clr | f.sse } } let d = d & 0xffff; if (a, d) != (exact[j], dirty[j]) { (exact[j], dirty[j]) = (a, d); ch = true } } }
        for j in 0..n { exact[j] &= !soon; dirty[j] &= !soon }
        let more = (0..n).fold(0, |m, j| { let f = fx[j]; m | dirty[j] & !exact[j] | if is_call(j) { 0 } else { (dirty[j] | f.wr | f.clr | f.sse) & !(exact[j] | f.wr | f.clr) } }) & 0xffff & !both & !soon; if more == 0 { break }
        let entries = 1.0 + (0..n).filter(|j| is_call(*j)).map(freq).sum::<f64>(); for r in (0..16).filter(|r| more >> r & 1 != 0) { let writes: f64 = (0..n).filter(|j| (fx[*j].wr | fx[*j].clr | fx[*j].sse) >> r & 1 != 0).map(freq).sum(); if writes < 8.0 * entries { soon |= 1 << r } else { both |= 1 << r } }
    }
    // Who looks at the validity bytes: whatever can leave the function or fault. A byte that is written again before that need not be written.
    let reach: Vec<bool> = ins.iter().map(touches_memory).collect(); let watches = |j: usize| slow.contains_key(&j) || !matches!(ins[j].flow_control(), FlowControl::Next | FlowControl::ConditionalBranch | FlowControl::UnconditionalBranch) || matches!(ins[j].mnemonic(), Mnemonic::Div | Mnemonic::Idiv) || reach[j];
    let mut seen = vec![0u32; n]; let after_of = |seen: &Vec<u32>, j: usize| { let (s, out) = succ(j); if *out || s.is_empty() || matches!(ins[j].flow_control(), FlowControl::Next | FlowControl::ConditionalBranch) && ins.get(j + 1).map(|x| x.ip()) != Some(ins[j].next_ip()) { !0 } else { s.iter().fold(0, |a, k| a | seen[*k]) } };
    let mut ch = true; while ch { ch = false; for j in (0..n).rev() { let v = if watches(j) { !0 } else { after_of(&seen, j) & !(fx[j].wr | fx[j].clr) }; if v != seen[j] { seen[j] = v; ch = true } } } let note: Vec<u32> = (0..n).map(|j| after_of(&seen, j)).collect();
    // Signals can stop the program between any two instructions, and there such a byte may be out of date. What it should say follows from the last
    // change, unless that is not the same on all paths. For each register, on some path to here: the byte is right, and 1; right, and 0; right; a full write
    // was not noted; a cleared upper half was not noted. Whoever comes in at an AVX-512 instruction, or back from the model, finds all bytes 1 and all slots right.
    let settled = |l: u32| { let one = l | both; let zero = assume & !one; [one, zero, !(one | zero), 0, 0] }; let mut last = vec![[0u32; 5]; n]; let mut ch = true; while ch { ch = false; for j in 0..n {
        let mut a = if j == ei { settled(live[ei]) } else if pred[j].is_empty() { [0, 0, !0, 0, 0] } else { [0; 5] }; if assume == 0 && foreign(ins[j].code()) { a[0] = !0 }
        for p in &pred[j] { let (f, w, l) = (fx[*p], note[*p], last[*p]); let c = f.wr | f.clr; let x = if is_call(*p) { settled(live_out[*p]) } else if slow.get(p) == Some(&true) { [!0, 0, 0, 0, 0] } else { [l[0] & !c | f.wr & w, l[1] & !c | f.clr & w, l[2] & !c, l[3] & !c | f.wr & !w, l[4] & !c | f.clr & !w] }; for k in 0..5 { a[k] |= x[k] } }
        if a != last[j] { last[j] = a; ch = true } } }
    let stale: Vec<(u32, u32, bool)> = (0..n).map(|j| { let [one, zero, right, set, cleared] = last[j]; let old = live[j] & !seen[j]; let vague = set & (zero | cleared | right) | cleared & (one | set | right); (old & set & !vague, old & cleared & !vague, old & vague != 0) }).collect();
    // What is known on every path: k1: the byte in memory is 1; m0: it is 0, or the slot itself is zero: so the supervisor leaves it when it has completed an
    // instruction after a fault. Either way a store can be skipped. k0: the upper half is zero.
    let know = |both: u32, assume: u32| -> (Vec<u32>, Vec<u32>, Vec<u32>) {
        let (mut k1, mut k0, mut m0) = (vec![!0u32; n], vec![!0u32; n], vec![!0u32; n]); let enter = |l: u32| (l | both, assume, assume & !(l | both)); (k1[ei], k0[ei], m0[ei]) = enter(live[ei]); let mut ch = true;
        while ch { ch = false; for j in 0..n { let (mut a, mut b, mut c) = if j == ei { enter(live[ei]) } else if pred[j].is_empty() { (0, 0, 0) } else { (!0u32, !0u32, !0u32) };
            for p in &pred[j] { let f = fx[*p]; let w = note[*p]; let x = if is_call(*p) { enter(live_out[*p]) } else if slow.get(p) == Some(&true) { (!0, (k0[*p] | f.clr) & !f.wr, 0) } else { ((k1[*p] | f.wr & w) & !(f.clr & w), (k0[*p] | f.clr) & !f.wr, if slow.contains_key(p) { 0 } else { (m0[*p] | f.clr & w) & !f.wr }) }; a &= x.0; b &= x.1; c &= x.2 }
            if assume == 0 && foreign(ins[j].code()) { (b, c) = (0, 0) } // code may be entered here with any upper half
            if (a, b, c) != (k1[j], k0[j], m0[j]) { (k1[j], k0[j], m0[j]) = (a, b, c); ch = true } } } (k1, k0, m0) };
    let (k1, k0, m0) = know(both, assume); let small = bounded(ins, &fx, &pred, ei, &is_call);
    // Would a version that knows more at the beginning have less to do?
    let worth = if quick.is_some() || crate::native() { None } else {
        let stores = |k: &(Vec<u32>, Vec<u32>, Vec<u32>), j: usize| if slow.get(&j) == Some(&true) || !matches!(ins[j].flow_control(), FlowControl::Next) { (0, 0) } else { (fx[j].wr & !k.0[j] & note[j], fx[j].clr & !k.2[j] & note[j]) }; let count = |v: u32| (0..4).map(|q| match v >> (8 * q) & 0xff { 0xff => 1, b => b.count_ones() }).sum::<u32>() as f64;
        let cost = |k: &(Vec<u32>, Vec<u32>, Vec<u32>)| (0..n).map(|j| { let (a, b) = stores(k, j); freq(j) * (count(a) + count(b)) }).sum::<f64>(); let entries = 1.0 + (0..n).filter(|j| is_call(*j)).map(freq).sum::<f64>();
        let first = know(0, 0xffff); let set = (0..32).filter(|r| (0..n).filter(|j| stores(&first, *j).0 >> r & 1 != 0).map(freq).sum::<f64>() > 4.0 * entries && !(0..n).any(|j| depth[j] > 0 && fx[j].clr >> r & 1 != 0)).fold(0u32, |a, r| a | 1 << r);
        let less = cost(&(k1.clone(), k0.clone(), m0.clone())) - cost(&know(set, 0xffff)) + (0..n).filter(|j| small[*j]).map(|j| 6.0 * freq(j)).sum::<f64>(); (less > 4.0 * entries).then_some(set) };

    if ins.iter().any(|i| i.segment_prefix() == Register::GS) { return Err(opt::refuse("the function uses gs itself")) }
    // Keeping registers for the whole function means saving them around every call. Where AVX-512 is rare, each instruction borrows its own.
    let own = (0..n).filter(|j| foreign(ins[*j].code())).map(freq).sum::<f64>() >= 1.0 + (0..n).filter(|j| is_call(*j) || slow.get(j) == Some(&true) || matches!(ins[*j].flow_control(), FlowControl::Return | FlowControl::IndirectBranch)).map(freq).sum::<f64>();
    let low: Vec<usize> = (0..16).rev().filter(|r| own && used >> r & 1 == 0).collect(); let mut g = Gen { a: CodeAssembler::new(64)?, pool, low: low.clone(), taken: 0, gp: vec![], log: (vec![], false, false), soft: dispatch(entry), loose, recs: vec![], drop: vec![], asked: false, small: false, early: None, dead: false, rax: false };
    let mut lab: Vec<CodeLabel> = (0..n).map(|_| g.a.create_label()).collect(); let mut start = g.a.create_label(); let mut marks: Vec<(u64, CodeLabel)> = vec![]; let mut exits: Vec<(CodeLabel, u64, u32)> = vec![];
    let mut borrowed: Vec<(Vec<u8>, bool, bool)> = vec![]; let mut starts = vec![]; let mut met = Set::new(); let back_in = returns(ins, room); let mut landing: Vec<(u64, CodeLabel)> = vec![]; let mut out = Translation { worth, copies: vec![], passed: vec![], sites: vec![], stale: vec![], second: None, free: vec![], homes: Default::default(), returns: vec![], live: ins.iter().enumerate().filter(|(_, i)| foreign(i.code())).map(|(j, i)| (i.ip(), live[j] | exact[j])).collect(), valid: ins.iter().enumerate().map(|(j, i)| (i.ip(), k1[j])).collect(), back: BTreeMap::new(), code: vec![], map: BTreeMap::new(), entry: 0, fast: 0, slow: 0, slow_forms: BTreeMap::new() };
    let mut leave: HashMap<usize, CodeLabel> = HashMap::new(); // where an instruction whose successor is not in the list goes on
    // Function entry: save scratch registers, bring live upper halves up to date.
    let checks = if loose { comparisons(ins, &next, &std::iter::once(ei).chain(back_in.iter().map(|j| j + 1)).collect::<Vec<_>>()) } else { Default::default() }; let mut same: Vec<CodeLabel> = checks.0.iter().map(|_| g.a.create_label()).collect(); let mut sites: Vec<((CodeLabel, CodeLabel), u64)> = vec![];
    let other = |to: u64, plain: u64| quick.as_ref().map_or(plain, |q| q.other.passed.iter().find(|r| r.0 == to).map_or(plain, |r| r.1));
    g.a.set_label(&mut start)?; g.a.zero_bytes()?; if loose { sites.push((g.unchanged(same[checks.1[&ei]])?, entry)) } if let Some(q) = &quick { g.unless_zero(other(entry, q.other.entry))? } g.save_free()?; if quick.is_some() { g.settle_zero(live[ei] | both)? } else { g.guard(live[ei] | both, None)? } g.mark(mark::LOAD)?; { let l = lab[ei]; g.a.jmp(l)? }
    for (j, i) in ins.iter().enumerate() {
        starts.push((g.a.instructions().len(), j)); g.a.set_label(&mut lab[j])?; g.a.zero_bytes()?; marks.push((i.ip(), lab[j])); borrowed.push(Default::default()); g.log = Default::default(); g.asked = false; g.small = quick.is_some() && small[j]; g.dead = foreign(i.code()) && flags_dead(ins, j, slow); g.rax = foreign(i.code()) && !operands_use(i, Register::RAX); let f = fx[j]; let maybe = dirty[j] & !k0[j]; let after = if is_call(j) { 0 } else { (dirty[j] | f.wr | f.sse) & !f.clr & !(k0[j] & !f.wr) & !soon & 0xffff }; let now = (f.wr | f.clr | f.sse) & soon; // changed here, with upper halves that may be non-zero
        match i.flow_control() {
            FlowControl::Next | FlowControl::Interrupt | FlowControl::XbeginXabortXend | FlowControl::Exception => {
                if !foreign(i.code()) { let z = i.mnemonic() == Mnemonic::Vzeroupper; if z { g.mark(mark::CLEARING)? } g.same(i)?; if z { g.mark(mark::CLEARED)? } } else {
                    let ok = g.lower(i, live_out[j])?; if ok { *borrowed.last_mut().unwrap() = std::mem::take(&mut g.log) } if g.asked { met.insert(j, false); } if ok { out.fast += 1 } else { met.insert(j, true); out.slow += 1; *out.slow_forms.entry(format!("{:?}", i.code())).or_default() += 1; g.restore_free()?; if dispatch(i.ip()) && crate::soft::covers(i) { recs.push(g.call_soft(i)?) } else if !crate::needs_avx512(i.code()) { return Err(opt::refuse("an instruction that does not trap needs the model in the program")) } else { g.same(i)? } g.save_free()?; g.mark(mark::LOAD)?; g.lows(now)?; if ins.get(j + 1).map(|x| x.ip()) != Some(i.next_ip()) { let mut l = g.a.create_label(); starts.push((g.a.instructions().len(), j)); g.a.set_label(&mut l)?; g.a.zero_bytes()?; leave.insert(j, l); g.restore_free()?; g.lows(after)?; g.a.jmp(i.next_ip())? } continue }
                }
                g.valid(f.wr & !k1[j] & note[j], 1)?; g.valid(f.clr & !m0[j] & note[j], 0)?; g.clear(f.clr & live_out[j])?; g.lows(now)?;
            }
            // The original call is executed, so that the address on the stack is one that the program knows: exceptions, stack traces and garbage
            // collectors look at it. A jump at the place it returns to leads back here.
            FlowControl::Call | FlowControl::IndirectCall => { g.restore_free()?; g.lows(maybe)?; g.a.jmp(i.ip())?; if back_in.contains(&j) { let mut l = g.a.create_label(); g.a.set_label(&mut l)?; g.a.zero_bytes()?; landing.push((i.next_ip(), l)); if loose { sites.push((g.unchanged(same[checks.1[&(j + 1)]])?, i.next_ip())) } let lv = live_out[j] | both; if let Some(q) = &quick { g.unless_zero(other(i.next_ip(), q.other.returns.iter().find(|r| r.0 == i.next_ip()).unwrap().1))? } g.save_free()?; if quick.is_some() { g.settle_zero(lv)? } else { g.guard(lv, None)? } g.mark(mark::LOAD)? } }
            FlowControl::Return => { g.restore_free()?; g.lows(maybe)?; g.same(i)? }
            FlowControl::UnconditionalBranch => match idx.get(&i.near_branch_target()) { Some(t) => { let l = lab[*t]; g.a.jmp(l)? } None => { g.restore_free()?; g.lows(maybe)?; g.same(i)? } },
            FlowControl::ConditionalBranch => { let l = match idx.get(&i.near_branch_target()) { Some(t) => lab[*t], None => { let l = g.a.create_label(); exits.push((l, i.near_branch_target(), maybe)); l } }; g.jcc(i, l)? }
            // A jump table or an indirect tail call: go to the original address. If it is inside this function the next AVX-512 instruction traps and re-enters.
            FlowControl::IndirectBranch => { g.restore_free()?; g.lows(maybe)?; g.same(i)? }
        }
        let falls = !is_call(j) && !matches!(i.flow_control(), FlowControl::Return | FlowControl::UnconditionalBranch | FlowControl::IndirectBranch); if falls && ins.get(j + 1).map(|x| x.ip()) != Some(i.next_ip()) { let mut l = g.a.create_label(); starts.push((g.a.instructions().len(), j)); g.a.set_label(&mut l)?; g.a.zero_bytes()?; leave.insert(j, l); g.restore_free()?; g.lows(after)?; g.a.jmp(i.next_ip())? }
    }
    let tail = g.a.instructions().len(); g.a.ud2()?; for (mut l, t, m) in exits { g.a.set_label(&mut l)?; g.a.zero_bytes()?; g.restore_free()?; g.lows(m)?; g.a.jmp(t)? }
    let mut copies: Vec<(CodeLabel, u64, u64)> = vec![]; let mut changed: Vec<CodeLabel> = vec![]; for (set, l) in checks.0.iter().zip(&mut same) { g.a.set_label(l)?; let some: Vec<Instruction> = ins.iter().zip(set).filter(|x| *x.1).map(|x| *x.0).collect(); let mut stale = g.a.create_label(); copies.extend(g.checker(&some, &mut stale)?); changed.push(stale) }
    let data = g.a.instructions().len(); recs.append(&mut g.recs); for (l, ..) in &copies { recs.push((*l, vec![0u8; 32])) } for (mut l, b) in recs { g.a.set_label(&mut l)?; g.a.db(&b)? }
    if met != *slow { return Ok((None, met)) } // the analysis was made for other assumptions
    let pool = (g.pool.base, g.pool.base + Pool::SIZE as u64); let mut raw = g.a.take_instructions(); let (mut starts, mut tail, mut data) = (starts, tail, data);
    for (a, b) in g.drop.iter().rev() { raw.drain(a..b); let n = b - a; for x in starts.iter_mut().map(|s| &mut s.0).chain([&mut tail, &mut data]) { if *x >= *b { *x -= n } } } if std::env::var_os("TRANSPLANT_SHOW").is_some_and(|x| x == "raw") { for i in &raw { eprintln!("    raw {} {i}", i.ip()) } } let o = opt::run(opt::Input { code: raw, starts: &starts, tail, data, depth: &depth, low: &low, pool })?;
    let r = iced_x86::BlockEncoder::encode(64, iced_x86::InstructionBlock::new(&o.code, at), BlockEncoderOptions::RETURN_NEW_INSTRUCTION_OFFSETS)?; let end = at + r.code_buffer.len() as u64;
    let place = |k: usize| r.new_instruction_offsets[k..].iter().find(|x| **x != u32::MAX).map_or(end, |x| at + *x as u64); let labels: HashMap<u64, u64> = o.code.iter().enumerate().filter(|(_, i)| i.ip() != 0).map(|(k, i)| (i.ip(), place(k))).collect();
    // A label's number is what the assembler gave the instruction it stands on as its address.
    let namer = std::cell::RefCell::new(CodeAssembler::new(64)?); let find = |l: &CodeLabel| { let mut a = namer.borrow_mut(); a.jmp(*l).unwrap(); labels[&a.instructions().last().unwrap().near_branch_target()] }; for (ip, l) in &marks { out.map.insert(*ip, find(l)); } out.entry = find(&start); out.returns = landing.iter().map(|(a, l)| (*a, find(l))).collect(); if loose { out.copies = copies.iter().map(|(l, a, n)| (*a, *n, find(l))).collect(); out.sites = sites.iter().map(|(l, a)| (find(&l.0), *a)).collect(); out.passed = sites.iter().map(|(l, a)| (*a, find(&l.1))).collect(); out.stale = changed.iter().map(find).collect(); } out.free = o.free; out.homes = std::sync::Arc::new(o.homes); let freev: Vec<u8> = out.free.iter().map(|r| *r as u8).collect(); let none = std::sync::Arc::new(vec![]);
    for (k, g) in o.segments.iter().enumerate() { let j = g.ins; let from = place(g.first); let to = o.segments.get(k + 1).map_or(end, |x| place(x.first)); if from == to { continue } let next = match leave.get(&j) { Some(l) => find(l), None => marks.get(j + 1).map_or(end, |m| find(&m.1)) }; let b = &borrowed[j];
        out.back.insert(from, if g.clean { Back { end: to, ip: ins[j].ip(), next, exact: exact[j], clean: true, homes: none.clone(), ..Default::default() } } else { Back { end: to, ip: ins[j].ip(), held: g.held[..].into(), vec: g.vec[..].into(), gpr: b.0[..].into(), flags: b.1, mx: b.2, free: freev[..].into(), next, exact: exact[j], homes: out.homes.clone(), clean: false, ones: stale[j].0, zeros: stale[j].1, vague: stale[j].2 } }); }
    if show() { let mut f = iced_x86::GasFormatter::new(); let mut t = String::new(); use iced_x86::Formatter; let mut j = 0; let mut seg = 0; eprintln!("--- {entry:#x} -> {at:#x}: free {:?} homes {:?} start {:#x}", out.free, out.homes, out.entry);
        for i in iced_x86::Decoder::with_ip(64, &r.code_buffer, at, 0) { if place(data.min(o.code.len() - 1)) <= i.ip() && o.code.len() > data { break } while seg < o.segments.len() && place(o.segments[seg].first) <= i.ip() { if o.segments[seg].ins >= j { j = o.segments[seg].ins; t.clear(); f.format(&ins[j], &mut t); eprintln!("{:x}  {t}{}", ins[j].ip(), if o.segments[seg].clean { "   (outside)" } else { "" }); } seg += 1 } t.clear(); f.format(&i, &mut t); eprintln!("        {:x}  {t}", i.ip()) } }
    out.code = r.code_buffer; Ok((Some(out), met))
}
/// Is `r` among the registers the instruction names, directly or for an address?
fn operands_use(i: &Instruction, r: Register) -> bool { let mut f = InstructionInfoFactory::new(); let info = f.info(i); info.used_registers().iter().any(|u| u.register().full_register() == r) || info.used_memory().iter().any(|m| m.base().full_register() == r || m.index().full_register() == r) }
/// Is every status flag written again, after instruction `j`, before anything could see the old value? Only straight on, and nothing on the
/// way may fault: at a fault the program's handler sees the flags. Nor may anything on the way go to the model (`slow`), which is handed the
/// whole state. A signal that arrives in between sees flags nothing was going to use.
fn flags_dead(ins: &[Instruction], j: usize, slow: &Set) -> bool {
    use iced_x86::RflagsBits as F; use Mnemonic::*; let all = F::OF | F::SF | F::ZF | F::AF | F::CF | F::PF; let mut at = ins[j].next_ip();
    for (k, i) in ins.iter().enumerate().skip(j + 1) {
        if slow.contains_key(&k) || i.ip() != at || i.rflags_read() & all != 0 || i.flow_control() != FlowControl::Next || i.mnemonic() != Lea && touches_memory(i) || matches!(i.mnemonic(), Div | Idiv) { return false }
        // these leave none of the flags as they were
        if matches!(i.mnemonic(), Add | Sub | Cmp | Neg | And | Or | Xor | Test | Popcnt | Kortestb | Kortestw | Kortestd | Kortestq | Ktestb | Ktestw | Ktestd | Ktestq | Vcomiss | Vcomisd | Vucomiss | Vucomisd | Vptest) { return true }
        at = i.next_ip();
    }
    false
}
/// Which instructions to compare with what was translated, for each way in (`starts`): those that can run before the next comparison, which is behind
/// the next call. Returns the different sets, and which one belongs to which way in.
fn comparisons(ins: &[Instruction], next: &[(Vec<usize>, bool)], starts: &[usize]) -> (Vec<Vec<bool>>, HashMap<usize, usize>) {
    let n = ins.len(); let size = |s: &[bool]| s.iter().zip(ins).filter(|x| *x.0).map(|x| x.1.len()).sum::<usize>(); let all = size(&vec![true; n]); let mut spare = 4 * all + 1024; let mut sets: Vec<Vec<bool>> = vec![]; let mut which = HashMap::new();
    for from in starts {
        let mut set = vec![false; n]; let mut todo = vec![*from]; while let Some(j) = todo.pop() { if std::mem::replace(&mut set[j], true) || matches!(ins[j].flow_control(), FlowControl::Call | FlowControl::IndirectCall) { continue } todo.extend(&next[j].0) }
        // A small gap costs less than two ends.
        let mut j = 0; while j < n { if set[j] { j += 1; continue } let a = j; while j < n && !set[j] { j += 1 } if a > 0 && j < n && (a..=j).all(|k| ins[k].ip() == ins[k - 1].next_ip()) && ins[j].ip() - ins[a].ip() < 32 { set[a..j].fill(true) } }
        let bytes = size(&set); if bytes * 4 > all * 3 { set.fill(true) } let k = sets.iter().position(|s| *s == set).unwrap_or_else(|| { if bytes > spare { set.fill(true) } else { spare -= bytes } sets.iter().position(|s| *s == set).unwrap_or_else(|| { sets.push(set); sets.len() - 1 }) }); which.insert(*from, k);
    } (sets, which)
}
/// For each `vpdpbusd`: is it certain that no byte of its unsigned operand is above 128? Quantized models feed it absolute values. Only paths
/// inside the function count, so this holds in a version that has no other ways in.
fn bounded(ins: &[Instruction], fx: &[Fx], pred: &[Vec<usize>], ei: usize, is_call: &impl Fn(usize) -> bool) -> Vec<bool> {
    let n = ins.len(); if !ins.iter().any(|i| i.code().mnemonic() == Mnemonic::Vpdpbusd) { return vec![false; n] }
    let after = |j: usize, k: u32| -> u32 {
        use Mnemonic::*; let i = &ins[j]; let f = fx[j]; let kept = k & !(f.wr | f.clr | f.sse); if i.op_count() < 2 || i.op0_kind() != OpKind::Register || !i.op0_register().is_vector_register() { return kept } let d = 1u32 << i.op0_register().number();
        let is = |o: u32| i.op_kind(o) == OpKind::Register && i.op_register(o).is_vector_register() && k >> i.op_register(o).number() & 1 != 0; let good = match i.mnemonic() {
            Vpabsb => true, Vpsignb => i.op_count() == 3 && i.op2_kind() == OpKind::Register && i.op1_register() == i.op2_register(),
            Vmovdqa | Vmovdqu | Vmovdqa32 | Vmovdqa64 | Vmovdqu8 | Vmovdqu16 | Vmovdqu32 | Vmovdqu64 | Vmovaps | Vmovups | Vmovapd | Vmovupd | Vpshufd | Vpbroadcastd | Vpbroadcastq | Vextracti128 | Vextracti32x4 | Vextracti64x4 | Vextracti32x8 | Vextracti64x2 => is(1),
            // with the order in a register, that comes first and the data second
            Vpermq | Vpermpd => is(if i.op_kind(2) == OpKind::Immediate8 { 1 } else { 2 }),
            Vpshufb => is(1), Vpand | Vpandd | Vpandq | Vpminub => is(1) || is(2), Vpunpcklbw | Vpunpckhbw | Vpunpcklwd | Vpunpckhwd | Vpunpckldq | Vpunpckhdq | Vpunpcklqdq | Vpunpckhqdq | Vinserti128 | Vinserti32x4 | Vinserti64x4 | Vshufi32x4 | Vshufi64x2 => is(1) && is(2), _ => false };
        kept | if good && i.encoding() != iced_x86::EncodingKind::Legacy && (i.op_mask() == Register::None || i.zeroing_masking() || k & d != 0) { d } else { 0 }
    };
    let mut known = vec![!0u32; n]; let mut ch = true; while ch { ch = false; for j in 0..n { let mut a = if j == ei || pred[j].is_empty() { 0 } else { !0 }; for p in &pred[j] { a &= if is_call(*p) { 0 } else { after(*p, known[*p]) } } if a != known[j] { known[j] = a; ch = true } } }
    (0..n).map(|j| ins[j].mnemonic() == Mnemonic::Vpdpbusd && ins[j].op1_kind() == OpKind::Register && known[j] >> ins[j].op1_register().number() & 1 != 0).collect()
}
/// Build the tables that translating needs. Takes several milliseconds the first time.
pub fn warm() {
    let mut b = [0u8; 128]; let mut n = 0; for i in [&[0x62u8, 0xf1, 0x74, 0x48, 0x58, 0xc2][..], &[0x62, 0xf2, 0x7d, 0x48, 0x30, 0x0f], &[0xc3]] { b[n..n + i.len()].copy_from_slice(i); n += i.len() } // vaddps, vpmovzxbw, ret
    let ins: Vec<Instruction> = iced_x86::Decoder::with_ip(64, &b[..n], 0x10000, 0).into_iter().collect(); let _ = translate(&ins, 0x10000, 0x21000, &mut Pool::new(0x20000), |_| false);
}
/// Can this instruction raise floating-point exceptions?
fn raises(m: Mnemonic) -> bool { let n = format!("{m:?}"); ["Vadd", "Vsub", "Vmul", "Vdiv", "Vsqrt", "Vmin", "Vmax", "Vfm", "Vfnm", "Vcvt", "Vcmp", "Vrndscale", "Vscalef"].iter().any(|p| n.starts_with(p)) }
/// Print every translation?
fn show() -> bool { static S: OnceLock<bool> = OnceLock::new(); *S.get_or_init(|| std::env::var_os("TRANSPLANT_SHOW").is_some()) }

/// Code that enters a translated function in the middle, coming from untranslated code.
pub fn side_entry(free: &[usize], homes: &[Home], live: u32, valid: u32, target: u64, at: u64, pool: &mut Pool) -> Result<Vec<u8>, IcedError> {
    let mut g = Gen { a: CodeAssembler::new(64)?, pool, low: vec![], taken: 0, gp: vec![], log: (vec![], false, false), soft: false, loose: false, recs: vec![], drop: vec![], asked: false, small: false, early: None, dead: false, rax: false };
    for r in free { g.st(gs(SPILL + 32 * *r as i64), y(*r))? } g.guard(live | valid, Some(free))?; for h in homes { g.ld(y(h.reg as usize), gs(h.slot))? } g.a.jmp(target)?; g.a.assemble(at)
}

impl Gen<'_> {
    /// Emit an original instruction. Its old address is dropped, or the block encoder would redirect references to places in this function
    /// (a `lea` of a label, a recursive call) into the middle of the translation.
    fn same(&mut self, i: &Instruction) -> E {
        // Constants in generated code may be replaced later (HotSpot keeps object addresses there): read them where they are.
        if self.loose { let r = i.op0_register(); let n = i.next_ip(); if let Some((c, b)) = constant(i) { let i = Instruction::with2(c, r, rip(n - b))?; return self.a.add_instruction(i) } }
        let mut i = *i; i.set_ip(0); self.a.add_instruction(i)
    }
    /// Emit one instruction. It is encoded once on trial, so that a combination of operands that does not exist is found here, where the
    /// lowering can still be given up, and not when the whole function is assembled.
    fn i(&mut self, i: Result<Instruction, IcedError>) -> E { let i = i?; if !opt::encodable(&i, self.pool.base) { return Err(CodeAssembler::new(0).err().unwrap()) } self.a.add_instruction(i) }
    fn mark(&mut self, m: u8) -> E { self.a.add_instruction(opt::marker(m)) }
    fn i3(&mut self, c: Code, d: Register, s: Register, t: impl Into<Src>) -> E { match t.into() { Src::R(r) => self.i(Instruction::with3(c, d, s, r)), Src::M(m) => self.i(Instruction::with3(c, d, s, m)) } }
    fn ld(&mut self, d: Register, m: impl Into<Src>) -> E { match m.into() { Src::R(r) if r == d => Ok(()), Src::R(r) => self.i(Instruction::with2(Code::VEX_Vmovdqa_ymm_ymmm256, d, r)), Src::M(m) => self.i(Instruction::with2(Code::VEX_Vmovdqu_ymm_ymmm256, d, m)) } }
    fn st(&mut self, m: MemoryOperand, s: Register) -> E { self.i(Instruction::with2(Code::VEX_Vmovdqu_ymmm256_ymm, m, s)) }
    fn save_free(&mut self) -> E { self.mark(mark::SAVE) }
    fn restore_free(&mut self) -> E { self.mark(mark::LEAVE) }
    fn valid(&mut self, set: u32, v: u32) -> E {
        // A run of eight zero bytes at once covers vzeroupper; full groups of four go together as well.
        for q in 0..4 { let b = set >> (q * 8) & 0xff; let at = V + q as i64 * 8; if b == 0xff && v == 0 { self.i(Instruction::with2(Code::Mov_rm64_imm32, gs(at), 0))?; continue }
            for h in 0..2 { let four = b >> (4 * h) & 0xf; if four == 0xf { self.i(Instruction::with2(Code::Mov_rm32_imm32, gs(at + 4 * h), v * 0x0101_0101))? } else { for n in 0..4 { if four >> n & 1 != 0 { self.i(Instruction::with2(Code::Mov_rm8_imm8, gs(at + 4 * h + n), v))? } } } } } Ok(())
    }
    fn zero_slots(&mut self, set: u32) -> E { for n in 0..32 { if set >> n & 1 != 0 { for q in 0..4 { self.i(Instruction::with2(Code::Mov_rm64_imm32, gs(half(n, 1) + q * 8), 0))? } } } Ok(()) }
    /// The same inside a function, where a slot may live in a register, unless there are none to spare.
    fn clear(&mut self, set: u32) -> E { if set == 0 { return Ok(()) } if self.low.is_empty() { return self.zero_slots(set) } let t = 16 + self.taken; self.i3(Code::VEX_Vpxor_ymm_ymm_ymmm256, y(t), y(t), y(t))?; for n in 0..32 { if set >> n & 1 != 0 { self.st(gs(half(n, 1)), y(t))? } } Ok(()) }
    fn lows(&mut self, set: u32) -> E { for n in 0..16 { if set >> n & 1 != 0 { self.st(gs(LOW + 32 * n as i64), y(n))? } } Ok(()) }
    /// Make the slots of these registers hold their true upper halves: zero if marked zero, or if untranslated code has changed the lower half.
    /// `saved`: registers whose own value is in the area already, the first of which may be used; else `opt` finds one. The flags are not touched:
    /// saving them and bringing them back would take longer than all the rest.
    fn guard(&mut self, set: u32, saved: Option<&[usize]>) -> E {
        if set == 0 || crate::native() { return Ok(()) } let saved = saved.unwrap_or(&[]); let own = saved.first().copied().or((!self.low.is_empty()).then_some(opt::VIRTUAL)); let t = own.unwrap_or(15);
        self.i(Instruction::with2(Code::Mov_rm64_r64, gs(GPR), Register::RCX))?;
        if own.is_none() { self.st(gs(SPILL + 32 * t as i64), y(t))? }
        for n in 0..32usize { if set >> n & 1 == 0 { continue }
            let mut zero = self.a.create_label(); let mut ok = self.a.create_label(); self.i(Instruction::with2(Code::Movzx_r32_rm8, Register::ECX, gs(V + n as i64)))?; self.a.jrcxz(zero)?;
            if n < 16 { let cur: Src = if n == t || saved.contains(&n) { gs(SPILL + 32 * n as i64).into() } else { y(n).into() }; self.ld(y(t), gs(LOW + 32 * n as i64))?; self.i3(Code::VEX_Vpcmpeqb_ymm_ymm_ymmm256, y(t), y(t), cur)?; self.i(Instruction::with2(Code::VEX_Vpmovmskb_r32_ymm, Register::ECX, y(t)))?; self.i(Instruction::with1(Code::Not_rm32, Register::ECX))?; self.a.jrcxz(ok)?; } else { self.a.jmp(ok)? }
            self.a.set_label(&mut zero)?; self.zero_slots(1 << n)?; self.a.set_label(&mut ok)?; self.a.nop()?; }
        self.valid(set, 1)?; // the slots are right now, also those that are zero
        if own.is_none() { self.ld(y(t), gs(SPILL + 32 * t as i64))? }
        self.i(Instruction::with2(Code::Mov_r64_rm64, Register::RCX, gs(GPR)))
    }
    /// Generated code may be changed by its generator while our jumps into the translation stay in place. So the translation begins with a comparison.
    /// Returns a label right behind the call of it, and one where all is done.
    fn unchanged(&mut self, same: CodeLabel) -> Result<(CodeLabel, CodeLabel), IcedError> { let (mut l, mut m) = (self.a.create_label(), self.a.create_label()); self.a.lea(rsp, rsp - 128)?; self.a.call(same)?; self.a.set_label(&mut l)?; self.a.lea(rsp, rsp + 128)?; self.a.set_label(&mut m)?; self.a.zero_bytes()?; Ok((l, m)) }
    /// The comparison itself. It leaves all registers and flags alone. If there is a difference it notes where it was called from and traps, with
    /// everything as it was before.
    fn checker(&mut self, ins: &[Instruction], stale: &mut CodeLabel) -> Result<Vec<(CodeLabel, u64, u64)>, IcedError> {
        use Code::*; let mut from: Vec<(u64, u64)> = vec![]; for i in ins { match from.last_mut() { Some(r) if r.1 == i.ip() => r.1 = i.next_ip(), _ => from.push((i.ip(), i.next_ip())) } }
        let mut parts: Vec<(u64, u64)> = vec![]; for (a, b) in from { let n = b - a; let size = [32, 16, 8, 4, 1].into_iter().find(|z| n >= *z).unwrap(); let mut p = a; while p + size <= b { parts.push((p, size)); p += size } if p < b { parts.push((b - size, size)) } }
        let (t, d) = (y(15), y(14)); let slot = |r: Register| gs(SPILL + 32 * r.number() as i64); self.st(slot(t), t)?; self.st(slot(d), d)?; self.i3(VEX_Vpxor_ymm_ymm_ymmm256, d, d, d)?; let mut out = vec![];
        for (a, n) in parts { let l = self.a.create_label(); if n == 1 { self.i3(VEX_Vpxor_ymm_ymm_ymmm256, t, t, t)? } let load = match n { 32 => Instruction::with2(VEX_Vmovdqu_ymm_ymmm256, t, rip(a)), 16 => Instruction::with2(VEX_Vmovdqu_xmm_xmmm128, x(15), rip(a)), 8 => Instruction::with2(VEX_Vmovq_xmm_xmmm64, x(15), rip(a)), 4 => Instruction::with2(VEX_Vmovd_xmm_rm32, x(15), rip(a)), _ => Instruction::with4(VEX_Vpinsrb_xmm_xmm_r32m8_imm8, x(15), x(15), rip(a), 0u32) }; self.i(load)?;
            self.a.vpxor(iced_x86::code_asm::ymm15, iced_x86::code_asm::ymm15, iced_x86::code_asm::ymmword_ptr(l))?; self.i3(VEX_Vpor_ymm_ymm_ymmm256, d, d, t)?; out.push((l, a, n)) }
        let (mut fine, c) = (self.a.create_label(), Register::RCX); self.i3(VEX_Vpxor_ymm_ymm_ymmm256, t, t, t)?; self.i3(VEX_Vpcmpeqb_ymm_ymm_ymmm256, d, d, t)?; self.i(Instruction::with2(Mov_rm64_r64, gs(GPR), c))?; self.i(Instruction::with2(VEX_Vpmovmskb_r32_ymm, Register::ECX, d))?; self.i(Instruction::with1(Not_rm32, Register::ECX))?; self.a.jrcxz(fine)?;
        self.i(Instruction::with2(Mov_r64_rm64, c, MemoryOperand::with_base(Register::RSP)))?; self.i(Instruction::with2(Mov_rm64_r64, gs(BUF), c))?; self.i(Instruction::with2(Mov_r64_rm64, c, gs(GPR)))?; self.ld(d, slot(d))?; self.ld(t, slot(t))?; self.a.lea(rsp, rsp + 136)?; self.a.set_label(stale)?; self.a.ud2()?;
        self.a.set_label(&mut fine)?; self.i(Instruction::with2(Mov_r64_rm64, c, gs(GPR)))?; self.ld(d, slot(d))?; self.ld(t, slot(t))?; self.a.ret()?; Ok(out)
    }
    /// Go to `other` unless the upper halves of `zmm0..15` are all marked zero. Neither registers nor flags are changed.
    fn unless_zero(&mut self, other: u64) -> E {
        let mut ok = self.a.create_label(); let (a, c) = (Register::RAX, Register::RCX); self.i(Instruction::with2(Code::Mov_rm64_r64, gs(GPR), a))?; self.i(Instruction::with2(Code::Mov_rm64_r64, gs(GPR + 8), c))?; self.i(Instruction::with2(Code::Mov_r64_rm64, c, gs(V)))?; self.i(Instruction::with2(Code::Mov_r64_rm64, a, gs(V + 8)))?;
        self.i(Instruction::with2(Code::Lea_r64_m, c, MemoryOperand::with_base_index(c, a)))?; self.i(Instruction::with2(Code::Mov_r64_rm64, a, gs(GPR)))?; self.a.jrcxz(ok)?; self.i(Instruction::with2(Code::Mov_r64_rm64, c, gs(GPR + 8)))?; self.a.jmp(other)?; self.a.set_label(&mut ok)?; self.i(Instruction::with2(Code::Mov_r64_rm64, c, gs(GPR + 8)))
    }
    /// `guard` after `unless_zero`: the slots of `zmm0..15` have to be zero.
    fn settle_zero(&mut self, set: u32) -> E {
        let few = set & 0xffff; if few != 0 { if self.low.is_empty() { self.zero_slots(few)? } else { let t = y(opt::VIRTUAL); self.i3(Code::VEX_Vpxor_ymm_ymm_ymmm256, t, t, t)?; for n in 0..16 { if few >> n & 1 != 0 { self.st(gs(half(n, 1)), t)? } } } self.valid(few, 1)? } self.guard(set & !0xffff, None)
    }
    /// Hand one instruction to the software model without leaving the program. No stack is used here: the function may have a red zone.
    fn call_soft(&mut self, i: &Instruction) -> Result<(CodeLabel, Vec<u8>), IcedError> {
        let rec = self.a.create_label(); let mut after = self.a.create_label(); self.i(Instruction::with2(Code::Mov_rm64_r64, gs(S_RAX), Register::RAX))?; self.a.lea(rax, ptr(after))?; self.i(Instruction::with2(Code::Mov_rm64_r64, gs(S_RET), Register::RAX))?; self.a.lea(rax, ptr(rec))?; self.i(Instruction::with1(Code::Jmp_rm64, gs(S_FN)))?; self.a.set_label(&mut after)?; self.a.nop()?;
        Ok((rec, crate::soft::Record { ins: *i, shape: crate::interp::Shape::of(i) }.bytes()))
    }
    fn jcc(&mut self, i: &Instruction, l: CodeLabel) -> E {
        use iced_x86::ConditionCode as C; let a = &mut self.a; if matches!(i.code(), Code::Loop_rel8_64_ECX | Code::Loope_rel8_64_ECX | Code::Loopne_rel8_64_ECX) { return Err(opt::refuse("a loop that counts in ecx")) } // the assembler only knows the form with rcx
        match i.condition_code() { C::o => a.jo(l), C::no => a.jno(l), C::b => a.jb(l), C::ae => a.jae(l), C::e => a.je(l), C::ne => a.jne(l), C::be => a.jbe(l), C::a => a.ja(l), C::s => a.js(l), C::ns => a.jns(l), C::p => a.jp(l), C::np => a.jnp(l), C::l => a.jl(l), C::ge => a.jge(l), C::le => a.jle(l), C::g => a.jg(l),
            C::None => match i.mnemonic() { Mnemonic::Jrcxz => a.jrcxz(l), Mnemonic::Jecxz => a.jecxz(l), Mnemonic::Loop => a.loop_(l), Mnemonic::Loope => a.loope(l), _ => a.loopne(l) } }
    }
    /// Take `n` scratch vector registers. There is no limit here; `opt` finds real ones.
    fn take(&mut self, _i: &Instruction, n: usize) -> Result<Vec<Register>, IcedError> { let v = (0..n).map(|k| y(opt::VIRTUAL + self.taken + k)).collect(); self.taken += n; if self.taken > 16 { return Err(opt::refuse("too many scratch registers")) } Ok(v) }
    /// `take`, and load the second half of a 512-bit memory source right away. If that faults, no part of the destination may have been
    /// written yet: the instruction is going to be executed again. `es`: load only the elements the writemask selects.
    fn take_early(&mut self, i: &Instruction, n: usize, es: Option<usize>) -> Result<Vec<Register>, IcedError> {
        let wide = !i.code().op_code().is_lig() && i.code().op_code().l() == 2 && !i.is_broadcast() && (1..i.op_count()).any(|k| i.op_kind(k) == OpKind::Memory); let t = self.take(i, n + wide as usize)?; if !wide { return Ok(t) } let (p, m) = (t[n], mem(i, 32).unwrap());
        match es { Some(es) => { self.mask(i.op_mask().number(), es, 1, p)?; self.i(Instruction::with3(if es == 8 { Code::VEX_Vpmaskmovq_ymm_ymm_m256 } else { Code::VEX_Vpmaskmovd_ymm_ymm_m256 }, p, p, m))? } None => self.ld(p, m)? }
        self.early = Some(p); Ok(t)
    }
    /// `mask` for both halves of a dword or qword instruction: the bits are fetched only once. `b` keeps them.
    fn masks(&mut self, k: usize, es: usize, halves: usize) -> Result<[Register; 2], IcedError> {
        use Code::*; let t = y(opt::VIRTUAL + self.taken); let u = y(opt::VIRTUAL + self.taken + 1); let b = y(opt::VIRTUAL + self.taken + 2); self.taken += 3; if halves == 1 { self.mask(k, es, 0, t)?; return Ok([t, t]) }
        let (bc, eq) = if es == 4 { (VEX_Vpbroadcastd_ymm_xmmm32, VEX_Vpcmpeqd_ymm_ymm_ymmm256) } else { (VEX_Vpbroadcastq_ymm_xmmm64, VEX_Vpcmpeqq_ymm_ymm_ymmm256) }; self.i(Instruction::with2(bc, b, gs(K + 8 * k as i64)))?;
        for (h, d) in [t, u].into_iter().enumerate() { let c = self.pool.at(if es == 4 { c32(|j| 1 << (j + 8 * h)) } else { c64(|j| 1 << (j + 4 * h)) }); self.i3(VEX_Vpand_ymm_ymm_ymmm256, d, b, rip(c))?; self.i3(eq, d, d, rip(c))? } Ok([t, u])
    }
    /// `d = m ? s : fill`. Floating-point instructions run on all elements here, but only active ones may raise exception flags: the others
    /// are given a value that raises none.
    fn calm(&mut self, d: Register, m: Register, s: impl Into<Src>, one: Option<usize>) -> E {
        use Code::*; self.i3(VEX_Vpand_ymm_ymm_ymmm256, d, m, s)?; let Some(es) = one else { return Ok(()) }; self.ones(d, m, es)
    }
    /// Put 1.0 into the elements of `d` that `m` leaves out, which are zero.
    fn ones(&mut self, d: Register, m: Register, es: usize) -> E {
        use Code::*; let c = self.pool.at(if es == 8 { c64(|_| 1f64.to_bits()) } else { c32(|_| 1f32.to_bits()) }); let u = y(opt::VIRTUAL + self.taken); self.taken += 1; self.i3(VEX_Vpandn_ymm_ymm_ymmm256, u, m, rip(c))?; self.i3(VEX_Vpor_ymm_ymm_ymmm256, d, d, u)
    }
    /// Around code that changes the flags. If memory of the program is accessed in between, this must come before the first access, and rsp
    /// must be back in place: a fault there has to find everything (see `Back`).
    fn save_flags(&mut self) -> E {
        self.log.1 = true;
        // borrowed here, before any memory of the program is accessed, so that a fault finds it in the area
        if self.rax && !self.gp.contains(&Register::RAX) { let s = self.gp.len() as i64; self.gp.push(Register::RAX); self.log.0.push(0); self.i(Instruction::with2(Code::Mov_rm64_r64, gs(GPR + 8 + 8 * s), Register::RAX))? }
        self.a.lea(rsp, rsp - 128)?; self.a.pushfq()?; self.i(Instruction::with1(Code::Pop_rm64, gs(FLAGS)))?; self.a.lea(rsp, rsp + 128) }
    /// Left out where nothing looks: `popfq` is slow. The saving stays, for a fault inside the lowering.
    fn restore_flags(&mut self) -> E {
        if self.dead { return Ok(()) }
        if self.rax && self.gp.contains(&Register::RAX) {
            // `popfq` is slow. OF is bit 3 of the second byte of the saved flags: `add al, al` sets it from 0x40, and `sahf` brings the rest
            use Code::*; let (al, keep) = (Register::AL, gs(BUF + 184));
            // (both bytes are read from where they were stored, and swapped here)
            self.i(Instruction::with2(Mov_rm64_r64, keep, Register::RAX))?; self.i(Instruction::with2(Movzx_r32_rm16, Register::EAX, gs(FLAGS)))?; self.i(Instruction::with2(Ror_rm16_imm8, Register::AX, 8u32))?;
            self.i(Instruction::with2(And_AL_imm8, al, 8u32))?; self.i(Instruction::with2(Shl_rm8_imm8, al, 3u32))?; self.i(Instruction::with2(Add_r8_rm8, al, al))?;
            self.i(Ok(Instruction::with(Sahf)))?; return self.i(Instruction::with2(Mov_r64_rm64, Register::RAX, keep));
        }
        self.a.lea(rsp, rsp - 128)?; self.i(Instruction::with1(Code::Push_rm64, gs(FLAGS)))?; self.a.popfq()?; self.a.lea(rsp, rsp + 128) }
    /// A scratch general register, saved in the area. Its 64-bit name.
    fn gpr(&mut self, i: &Instruction) -> Result<Register, IcedError> {
        let mut inf = InstructionInfoFactory::new(); let info = inf.info(i); let used: Vec<Register> = info.used_registers().iter().map(|r| r.register().full_register()).chain(info.used_memory().iter().flat_map(|m| [m.base().full_register(), m.index().full_register()])).collect();
        let r = [Register::RAX, Register::RCX, Register::RDX, Register::RSI, Register::RDI, Register::R8, Register::R9, Register::R10, Register::R11].into_iter().find(|r| !used.contains(r) && !self.gp.contains(r)).unwrap(); let s = self.gp.len() as i64; self.gp.push(r); self.log.0.push(r.number() as u8); self.i(Instruction::with2(Code::Mov_rm64_r64, gs(GPR + 8 + 8 * s), r))?; Ok(r)
    }
    fn done(&mut self) -> E { self.taken = 0; self.early = None; for (s, r) in std::mem::take(&mut self.gp).into_iter().enumerate() { self.i(Instruction::with2(Code::Mov_r64_rm64, r, gs(GPR + 8 + 8 * s as i64)))? } Ok(()) }

    /// Half `h` of vector operand `n`: a real register, a slot, or the instruction's own memory operand. `None` for broadcasts.
    fn src(&self, i: &Instruction, n: u32, h: usize) -> Option<Src> {
        if i.op_kind(n) == OpKind::Memory { if i.is_broadcast() { return None } if let Some(p) = self.early.filter(|_| h == 1) { return Some(p.into()) } return Some(mem(i, 32 * h as i64)?.into()) }
        let r = i.op_register(n).number(); Some(if r < 16 && h == 0 { y(r).into() } else { gs(half(r, h)).into() })
    }
    /// Like `src`, but always in a register, and with broadcasts expanded.
    fn reg(&mut self, i: &Instruction, n: u32, h: usize, t: Register) -> Result<Register, IcedError> {
        match self.src(i, n, h) { Some(Src::R(r)) => Ok(r),
            // no more than the instruction itself reads: what follows may be another page
            Some(Src::M(m)) if i.op_kind(n) == OpKind::Memory && i.memory_size().size() < 32 => { let c = match i.memory_size().size() { 16 => Code::VEX_Vmovdqu_xmm_xmmm128, 8 => Code::VEX_Vmovq_xmm_xmmm64, 4 => Code::VEX_Vmovss_xmm_m32, _ => Code::VEX_Vmovdqu_ymm_ymmm256 }; self.i(Instruction::with2(c, if c == Code::VEX_Vmovdqu_ymm_ymmm256 { t } else { x(t.number()) }, m))?; Ok(t) }
            Some(m) => { self.ld(t, m)?; Ok(t) }
            None => { let m = mem(i, 0).unwrap(); self.i(Instruction::with2(if i.memory_size().size() == 8 { Code::VEX_Vbroadcastsd_ymm_m64 } else { Code::VEX_Vbroadcastss_ymm_m32 }, t, m))?; Ok(t) } }
    }
    /// All-ones in the elements of half `h` whose mask bit is set.
    fn mask(&mut self, k: usize, es: usize, h: usize, t: Register) -> E {
        let kb = K + 8 * k as i64;
        match es {
            4 => { let c = self.pool.at(c32(|j| 1 << (j + 8 * h))); self.i(Instruction::with2(Code::VEX_Vpbroadcastd_ymm_xmmm32, t, gs(kb)))?; self.i3(Code::VEX_Vpand_ymm_ymm_ymmm256, t, t, rip(c))?; self.i3(Code::VEX_Vpcmpeqd_ymm_ymm_ymmm256, t, t, rip(c)) }
            8 => { let c = self.pool.at(c64(|j| 1 << (j + 4 * h))); self.i(Instruction::with2(Code::VEX_Vpbroadcastq_ymm_xmmm64, t, gs(kb)))?; self.i3(Code::VEX_Vpand_ymm_ymm_ymmm256, t, t, rip(c))?; self.i3(Code::VEX_Vpcmpeqq_ymm_ymm_ymmm256, t, t, rip(c)) }
            2 => { let c = self.pool.at(c16(|j| 1 << j)); self.i(Instruction::with2(Code::VEX_Vpbroadcastw_ymm_xmmm16, t, gs(kb + 2 * h as i64)))?; self.i3(Code::VEX_Vpand_ymm_ymm_ymmm256, t, t, rip(c))?; self.i3(Code::VEX_Vpcmpeqw_ymm_ymm_ymmm256, t, t, rip(c)) }
            _ => { let (s, c) = (self.pool.at(c8(|j| (j / 8) as u8)), self.pool.at(c8(|j| 1 << (j % 8)))); self.i(Instruction::with2(Code::VEX_Vpbroadcastd_ymm_xmmm32, t, gs(kb + 4 * h as i64)))?; self.i3(Code::VEX_Vpshufb_ymm_ymm_ymmm256, t, t, rip(s))?; self.i3(Code::VEX_Vpand_ymm_ymm_ymmm256, t, t, rip(c))?; self.i3(Code::VEX_Vpcmpeqb_ymm_ymm_ymmm256, t, t, rip(c)) }
        }
    }
    /// Write half `h` of the destination register, applying the instruction's mask. `r` holds the result; `t` is scratch.
    fn put(&mut self, i: &Instruction, h: usize, r: Register, es: usize, t: Register) -> E { self.put_masked(i, h, r, es, t, None) }
    /// `known`: the mask of this half as a vector, if there is one already.
    fn put_masked(&mut self, i: &Instruction, h: usize, r: Register, es: usize, t: Register, known: Option<Register>) -> E {
        let d = i.op0_register().number(); let slot = gs(half(d, h)); let k = i.op_mask(); let mut r = r; let narrow = i.op0_register().is_xmm();
        if k != Register::None {
            let m = match known { Some(m) => m, None => { self.mask(k.number(), es, h, t)?; t } };
            if i.zeroing_masking() { self.i3(Code::VEX_Vpand_ymm_ymm_ymmm256, t, m, r)?; } else { // t = mask ? r : old
                if d < 16 && h == 0 { self.i(Instruction::with4(Code::VEX_Vpblendvb_ymm_ymm_ymmm256_ymm, y(d), y(d), r, m))?; return if narrow { self.i(Instruction::with2(Code::VEX_Vmovdqa_xmm_xmmm128, x(d), x(d))) } else { Ok(()) } }
                let old = y(opt::VIRTUAL + self.taken); self.taken += 1; self.ld(old, slot)?; self.i(Instruction::with4(Code::VEX_Vpblendvb_ymm_ymm_ymmm256_ymm, t, old, r, m))?; }
            r = t; if narrow { self.i(Instruction::with2(Code::VEX_Vmovdqa_xmm_xmmm128, x(t.number()), x(t.number())))? }
        }
        if d < 16 && h == 0 { self.ld(y(d), r) } else { self.st(slot, r) }
    }
    fn lower(&mut self, i: &Instruction, live: u32) -> Result<bool, IcedError> {
        let from = self.a.instructions().len(); let quiet = i.suppress_all_exceptions() && i.rounding_control() == iced_x86::RoundingControl::None; if quiet { self.i(Instruction::with1(Code::VEX_Vstmxcsr_m32, gs(BUF + 168)))? }
        let r = if crate::approx::is(i.code()) { self.approximate(i) } else { self.lower1(i, live) }.unwrap_or(false); if r && quiet { self.i(Instruction::with1(Code::VEX_Vldmxcsr_m32, gs(BUF + 168)))? } self.done()?; if !r { self.log = Default::default(); let to = self.a.instructions().len(); if to > from { self.drop.push((from, to)) } } if r { return Ok(true) } self.lower_more(i)
    }
    fn lower1(&mut self, i: &Instruction, live: u32) -> Result<bool, IcedError> {
        use Mnemonic::*; let oc = i.code().op_code(); let vl = if oc.is_lig() { 16 } else { 16usize << oc.l() }; let halves = if vl == 64 { 2 } else { 1 }; let m = i.mnemonic(); let nm = format!("{m:?}"); let masked = i.op_mask() != Register::None; let _ = live;
        if i.op_kinds().any(|k| k == OpKind::Memory) && (mem(i, 0).is_none() || mem(i, 63).is_none()) { return Ok(false) }
        // Same operation, one half at a time.
        if let Some(c) = twin(i.code()).filter(|_| !(oc.is_lig() && masked)) {
            let es = if masked { mask_size(i) } else { 4 }; if masked && (![1, 2, 4, 8].contains(&es) || i.is_broadcast() || (i.op_kinds().any(|k| k == OpKind::Memory) && es != oc.memory_size().element_size())) { return Ok(false) }
            let fma = format!("{m:?}").starts_with("Vfm") || format!("{m:?}").starts_with("Vfnm"); let nop = i.op_count(); let imm = nop > 1 && i.op_kind(nop - 1) == OpKind::Immediate8; let nv = if imm { nop - 1 } else { nop }; let count = matches!(m, Vpslld | Vpsllq | Vpsllw | Vpsrld | Vpsrlq | Vpsrlw | Vpsrad | Vpsraw) && !imm;
            let moves = matches!(m, Vpshufb | Vpshufd | Vpshufhw | Vpshuflw | Vshufps | Vshufpd | Vpermilps | Vpermilpd | Vpermq | Vpermpd | Vpalignr | Vmovshdup | Vmovsldup | Vmovddup | Vpackssdw | Vpacksswb | Vpackusdw | Vpackuswb) || nm.starts_with("Vpunpck") || nm.starts_with("Vunpck");
            let small = vl == 16; let guarded = masked && !moves && !count; let partial = guarded && i.op_kind(nv - 1) == OpKind::Memory && !i.is_broadcast(); if partial && es < 4 { return Ok(false) } let calm = masked && raises(m); let one = matches!(m, Vdivps | Vdivpd).then_some(es);
            let t = if count { self.take(i, 4)? } else { self.take_early(i, 4, partial.then_some(es))? }; let kms = if calm { Some(self.masks(i.op_mask().number(), es, halves)?) } else { None };
            // where 0 op 0 is +0 in every rounding mode, masked-off elements are zero already
            let zeroed = calm && i.zeroing_masking() && (matches!(m, Vaddps | Vaddpd | Vmulps | Vmulpd | Vdivps | Vdivpd | Vsqrtps | Vsqrtpd | Vminps | Vminpd | Vmaxps | Vmaxpd) || nm.starts_with("Vfmadd2") && !nm.contains("sub") || nm.starts_with("Vcvt"));
            // a shift count comes from the low quadword of a register that half 0 of the result may overwrite
            if count && i.op_kind(nv - 1) == OpKind::Register { let r = i.op_register(nv - 1).number(); self.i(if r < 16 { Instruction::with2(Code::VEX_Vmovdqa_xmm_xmmm128, x(t[1].number()), x(r)) } else { Instruction::with2(Code::VEX_Vmovdqu_xmm_xmmm128, x(t[1].number()), gs(half(r, 0))) })? }
            for h in 0..halves {
                let sz = |r: Register| if small { x(r.number()) } else { r }; let fix = |s: Src| match s { Src::R(r) => Src::R(sz(r)), s => s };
                let km = kms.map(|k| k[h]);
                let (d, first) = if let Some(k) = km.filter(|_| fma) { let o = self.src(i, 0, h).unwrap(); self.calm(t[0], k, o, None)?; (t[0], 1) } else if fma { let o = self.reg(i, 0, h, t[0])?; if o != t[0] { self.ld(t[0], o)? } (t[0], 1) } else { (t[0], 1) }; let last = nv - 1;
                // the last source may stay in memory; broadcasts and masked loads (which may touch pages the program must not) are handled apart
                if partial && h == 0 { let k = match km { Some(k) => k, None => { self.mask(i.op_mask().number(), es, h, t[1])?; t[1] } }; let mm = mem(i, 32 * h as i64).unwrap(); self.i(Instruction::with3(if small { if es == 8 { Code::VEX_Vpmaskmovq_xmm_xmm_m128 } else { Code::VEX_Vpmaskmovd_xmm_xmm_m128 } } else if es == 8 { Code::VEX_Vpmaskmovq_ymm_ymm_m256 } else { Code::VEX_Vpmaskmovd_ymm_ymm_m256 }, sz(t[1]), sz(k), mm))?; if let Some(es) = one.filter(|_| calm) { self.ones(t[1], k, es)? } }
                let lastop: Src = if let Some(k) = km.filter(|_| !(partial && h == 0)) { let s = self.src(i, last, h).unwrap(); self.calm(t[1], k, s, one)?; sz(t[1]).into() } else if count { if i.op_kind(last) == OpKind::Memory { mem(i, 0).unwrap().into() } else { x(t[1].number()).into() } } else if i.is_broadcast() { sz(self.reg(i, last, h, t[1])?).into() } else if partial && h == 0 { sz(t[1]).into() } else { fix(self.src(i, last, h).unwrap()) };
                let im = if matches!(m, Vshufpd | Vpermilpd) { i.immediate8() as u32 >> (4 * h) } else { i.immediate8() as u32 };
                let ins = if last == first { match (lastop, imm) { (Src::R(r), false) => Instruction::with2(c, sz(d), r), (Src::M(r), false) => Instruction::with2(c, sz(d), r), (Src::R(r), true) => Instruction::with3(c, sz(d), r, im), (Src::M(r), true) => Instruction::with3(c, sz(d), r, im) } }
                    else { let a = if let Some(k) = km { let s = self.src(i, first, h).unwrap(); self.calm(t[2], k, s, None)?; sz(t[2]) } else { sz(self.reg(i, first, h, t[2])?) }; match (lastop, imm) { (Src::R(r), false) => Instruction::with3(c, sz(d), a, r), (Src::M(r), false) => Instruction::with3(c, sz(d), a, r), (Src::R(r), true) => Instruction::with4(c, sz(d), a, r, im), (Src::M(r), true) => Instruction::with4(c, sz(d), a, r, im) } };
                let rc = match i.rounding_control() { iced_x86::RoundingControl::None => None, iced_x86::RoundingControl::RoundToNearest => Some(0u32), iced_x86::RoundingControl::RoundDown => Some(0x20), iced_x86::RoundingControl::RoundUp => Some(0x40), _ => Some(0x60) };
                if let Some(rc) = rc { let g = self.gpr(i)?; if h == 0 { self.i(Instruction::with1(Code::VEX_Vstmxcsr_m32, gs(BUF + 160)))?; self.i(Instruction::with2(Code::Mov_r32_rm32, g.full_register32(), gs(BUF + 160)))?; self.i(Instruction::with2(Code::Mov_rm32_r32, gs(BUF + 164), g.full_register32()))?; self.a.lea(rsp, rsp - 128)?; self.a.pushfq()?; self.i(Instruction::with2(Code::And_rm8_imm8, gs(BUF + 165), 0x9fu32))?; if rc != 0 { self.i(Instruction::with2(Code::Or_rm8_imm8, gs(BUF + 165), rc))? } self.a.popfq()?; self.a.lea(rsp, rsp + 128)?; } self.i(Instruction::with1(Code::VEX_Vldmxcsr_m32, gs(BUF + 164)))? }
                self.i(ins)?; if rc.is_some() { self.i(Instruction::with1(Code::VEX_Vldmxcsr_m32, gs(BUF + 160)))? } if zeroed { let n = i.op0_register().number(); if n < 16 && h == 0 { self.ld(y(n), d)? } else { self.st(gs(half(n, h)), d)? } } else { self.put_masked(i, h, d, es, t[3], km)? }
            }
            return self.commit(i, halves);
        }
        match m {
            Vmovdqu8 | Vmovdqu16 | Vmovdqu32 | Vmovdqu64 | Vmovdqa32 | Vmovdqa64 | Vmovups | Vmovupd | Vmovaps | Vmovapd | Vmovntdq | Vmovntps | Vmovntpd | Vmovntdqa => {
                let es = oc.memory_size().element_size().max(1); let part = masked && i.op1_kind() == OpKind::Memory && es >= 4; let t = self.take_early(i, 3, part.then_some(es))?; let small = vl == 16; let sz = |r: Register| if small { x(r.number()) } else { r };
                if i.op0_kind() == OpKind::Memory {
                    if masked && es < 4 { return self.store_bytes(i, vl, es, &t) }
                    for h in 0..halves { let mm = mem(i, 32 * h as i64).unwrap(); let s = self.reg(i, 1, h, t[0])?;
                        if masked { self.mask(i.op_mask().number(), es, h, t[1])?; self.i(Instruction::with3(if small { if es == 8 { Code::VEX_Vpmaskmovq_m128_xmm_xmm } else { Code::VEX_Vpmaskmovd_m128_xmm_xmm } } else if es == 8 { Code::VEX_Vpmaskmovq_m256_ymm_ymm } else { Code::VEX_Vpmaskmovd_m256_ymm_ymm }, mm, sz(t[1]), sz(s)))? }
                        else { self.i(Instruction::with2(if small { Code::VEX_Vmovdqu_xmmm128_xmm } else { Code::VEX_Vmovdqu_ymmm256_ymm }, mm, sz(s)))? } }
                    return Ok(true);
                }
                for h in 0..halves {
                    if part && h == 0 { self.mask(i.op_mask().number(), es, h, t[0])?; let mm = mem(i, 32 * h as i64).unwrap(); self.i(Instruction::with3(if small { if es == 8 { Code::VEX_Vpmaskmovq_xmm_xmm_m128 } else { Code::VEX_Vpmaskmovd_xmm_xmm_m128 } } else if es == 8 { Code::VEX_Vpmaskmovq_ymm_ymm_m256 } else { Code::VEX_Vpmaskmovd_ymm_ymm_m256 }, sz(t[0]), sz(t[0]), mm))? }
                    else { match self.src(i, 1, h).unwrap() { Src::R(r) => self.i(Instruction::with2(if small { Code::VEX_Vmovdqa_xmm_xmmm128 } else { Code::VEX_Vmovdqa_ymm_ymmm256 }, sz(t[0]), sz(r)))?, Src::M(q) => self.i(Instruction::with2(if small { Code::VEX_Vmovdqu_xmm_xmmm128 } else { Code::VEX_Vmovdqu_ymm_ymmm256 }, sz(t[0]), q))? } }
                    self.hold(i, h, t[0], es, t[1])?;
                }
                self.commit(i, halves)
            }
            Vpbroadcastb | Vpbroadcastw | Vpbroadcastd | Vpbroadcastq | Vbroadcastss | Vbroadcastsd => {
                let es = match m { Vpbroadcastb => 1, Vpbroadcastw => 2, Vpbroadcastd | Vbroadcastss => 4, _ => 8 };
                let t = self.take(i, 3)?; let c = match es { 1 => Code::VEX_Vpbroadcastb_ymm_xmmm8, 2 => Code::VEX_Vpbroadcastw_ymm_xmmm16, 4 => Code::VEX_Vpbroadcastd_ymm_xmmm32, _ => Code::VEX_Vpbroadcastq_ymm_xmmm64 };
                if i.op1_kind() == OpKind::Memory { self.i(Instruction::with2(c, t[0], mem(i, 0).unwrap()))? } else { let r = i.op1_register();
                    if r.is_gpr() { let g = r.full_register(); if es == 8 { self.i(Instruction::with2(Code::VEX_Vmovq_xmm_rm64, x(t[0].number()), g))? } else { self.i(Instruction::with2(Code::VEX_Vmovd_xmm_rm32, x(t[0].number()), r.full_register32()))? } self.i(Instruction::with2(c, t[0], x(t[0].number())))? }
                    else if r.number() < 16 { self.i(Instruction::with2(c, t[0], x(r.number())))? } else { self.i(Instruction::with2(c, t[0], gs(half(r.number(), 0))))? } }
                if vl == 16 { self.i(Instruction::with2(Code::VEX_Vmovdqa_xmm_xmmm128, x(t[0].number()), x(t[0].number())))? }
                for h in 0..halves { self.ld(t[1], t[0])?; self.hold(i, h, t[1], es, t[2])? } self.commit(i, halves)
            }
            Vmovd | Vmovq => {
                let (d, s) = (i.op0_kind(), i.op1_kind()); let q = m == Vmovq; use Code::*;
                if d == OpKind::Register && i.op0_register().is_vector_register() {
                    let t = self.take(i, 1)?; let w = x(t[0].number()); let v = if s == OpKind::Register { let r = i.op1_register(); if r.is_gpr() { Instruction::with2(if q { VEX_Vmovq_xmm_rm64 } else { VEX_Vmovd_xmm_rm32 }, w, r) } else if r.number() < 16 { Instruction::with2(VEX_Vmovq_xmm_xmmm64, w, x(r.number())) } else { Instruction::with2(VEX_Vmovq_xmm_xmmm64, w, gs(half(r.number(), 0))) } } else { Instruction::with2(if q { VEX_Vmovq_xmm_xmmm64 } else { VEX_Vmovd_xmm_rm32 }, w, mem(i, 0).unwrap()) };
                    self.i(v)?; self.hold(i, 0, t[0], 4, t[0])?; return Ok(true) }
                let r = i.op1_register().number(); if d == OpKind::Register { let g = i.op0_register(); return self.i(if r < 16 { Instruction::with2(if q { VEX_Vmovq_rm64_xmm } else { VEX_Vmovd_rm32_xmm }, g, x(r)) } else { Instruction::with2(if q { Mov_r64_rm64 } else { Mov_r32_rm32 }, g, gs(half(r, 0))) }).map(|_| true) }
                let t = self.take(i, 1)?; let w = x(t[0].number()); self.i(Instruction::with2(VEX_Vmovdqu_xmm_xmmm128, w, if r < 16 { return self.i(Instruction::with2(if q { VEX_Vmovq_xmmm64_xmm } else { VEX_Vmovd_rm32_xmm }, mem(i, 0).unwrap(), x(r))).map(|_| true) } else { gs(half(r, 0)) }))?; self.i(Instruction::with2(if q { VEX_Vmovq_xmmm64_xmm } else { VEX_Vmovd_rm32_xmm }, mem(i, 0).unwrap(), w))?; Ok(true)
            }
            Vpternlogd | Vpternlogq => {
                let es = if m == Vpternlogd { 4 } else { 8 }; if masked && i.op_kind(2) == OpKind::Memory && !i.is_broadcast() { return Ok(false) } let t = self.take_early(i, 5, None)?; let f = i.immediate8();
                for h in 0..halves { let a = self.reg(i, 0, h, t[0])?; let b = self.reg(i, 1, h, t[1])?; let c = self.reg(i, 2, h, t[2])?; self.logic3(f, a, b, c, t[3], t[4])?; if vl == 16 { self.i(Instruction::with2(Code::VEX_Vmovdqa_xmm_xmmm128, x(t[3].number()), x(t[3].number())))? } self.hold(i, h, t[3], es, t[4])? } self.commit(i, halves)
            }
            Vbroadcastf32x2 | Vbroadcastf32x4 | Vbroadcastf32x8 | Vbroadcastf64x2 | Vbroadcastf64x4 | Vbroadcasti32x2 | Vbroadcasti32x4 | Vbroadcasti32x8 | Vbroadcasti64x2 | Vbroadcasti64x4 => {
                let es = if nm.contains("64x") { 8 } else { 4 }; let t = self.take(i, 3)?; let Some(s) = self.src(i, 1, 0) else { return Ok(false) };
                match &nm[nm.len() - 4..] { "32x2" => { if vl == 16 { return Ok(false) } self.i(match s { Src::R(r) => Instruction::with2(Code::VEX_Vpbroadcastq_ymm_xmmm64, t[0], x(r.number())), Src::M(q) => Instruction::with2(Code::VEX_Vpbroadcastq_ymm_xmmm64, t[0], q) })? } "32x4" | "64x2" => match s { Src::M(q) => self.i(Instruction::with2(Code::VEX_Vbroadcastf128_ymm_m128, t[0], q))?, _ => return Ok(false) }, _ => self.ld(t[0], s)? }
                for h in 0..halves { self.ld(t[1], t[0])?; self.hold(i, h, t[1], es, t[2])? } Ok(true)
            }
            Vpminsq | Vpmaxsq | Vpminuq | Vpmaxuq => {
                if masked && i.op_kind(2) == OpKind::Memory { return Ok(false) } let t = self.take_early(i, 5, None)?; let small = vl == 16;
                for h in 0..halves { let a = self.reg(i, 1, h, t[0])?; let b = self.reg(i, 2, h, t[1])?; let (mut p, mut q) = (a, b); if nm.starts_with("Vpminu") || nm.starts_with("Vpmaxu") { let c = self.pool.at(c64(|_| 1 << 63)); self.i3(Code::VEX_Vpxor_ymm_ymm_ymmm256, t[2], a, rip(c))?; self.i3(Code::VEX_Vpxor_ymm_ymm_ymmm256, t[3], b, rip(c))?; (p, q) = (t[2], t[3]) }
                    self.i3(Code::VEX_Vpcmpgtq_ymm_ymm_ymmm256, t[4], p, q)?; let (p, q) = if nm.starts_with("Vpmin") { (a, b) } else { (b, a) }; self.i(Instruction::with4(Code::VEX_Vpblendvb_ymm_ymm_ymmm256_ymm, t[2], p, q, t[4]))?; if small { self.i(Instruction::with2(Code::VEX_Vmovdqa_xmm_xmmm128, x(t[2].number()), x(t[2].number())))? } self.hold(i, h, t[2], 8, t[3])? } Ok(true)
            }
            Vshuff32x4 | Vshuff64x2 | Vshufi32x4 | Vshufi64x2 => {
                let es = if nm.ends_with("64x2") { 8 } else { 4 }; if i.is_broadcast() || (masked && i.op_kind(2) == OpKind::Memory) { return Ok(false) } let t = self.take(i, 3)?; let f = i.immediate8() as u32;
                if halves == 1 { let a = self.reg(i, 1, 0, t[0])?; let b = self.src(i, 2, 0).unwrap(); let sel = (f & 1) | ((f >> 1 & 1) + 2) << 4; self.i(match b { Src::R(r) => Instruction::with4(Code::VEX_Vperm2i128_ymm_ymm_ymmm256_imm8, t[1], a, r, sel), Src::M(q) => Instruction::with4(Code::VEX_Vperm2i128_ymm_ymm_ymmm256_imm8, t[1], a, q, sel) })?; self.hold(i, 0, t[1], es, t[2])?; return Ok(true) }
                for h in [1usize, 0] { let o = if h == 0 { 1 } else { 2 }; let a = self.reg(i, o, 0, t[0])?; let b = self.src(i, o, 1).unwrap(); let l = f >> (4 * h); let sel = (l & 3) | (l >> 2 & 3) << 4; self.i(match b { Src::R(r) => Instruction::with4(Code::VEX_Vperm2i128_ymm_ymm_ymmm256_imm8, t[1], a, r, sel), Src::M(q) => Instruction::with4(Code::VEX_Vperm2i128_ymm_ymm_ymmm256_imm8, t[1], a, q, sel) })?;
                    if h == 1 { self.st(gs(BUF), t[1])? } else { self.hold(i, 0, t[1], es, t[2])?; self.ld(t[1], gs(BUF))?; self.hold(i, 1, t[1], es, t[2])? } } Ok(true)
            }
            Vextractf32x4 | Vextractf64x2 | Vextracti32x4 | Vextracti64x2 | Vextractf32x8 | Vextractf64x4 | Vextracti32x8 | Vextracti64x4 => {
                let es = if nm.contains("64x") { 8 } else { 4 }; let wide = nm.ends_with("x8") || nm.ends_with("64x4"); let n = i.immediate8() as usize; let s = i.op1_register(); let r = s.number(); let t = self.take(i, 3)?; if masked && i.op0_kind() == OpKind::Memory { return Ok(false) }
                let (h, lane) = if wide { (n & 1, 0) } else { let n = n & if s.is_zmm() { 3 } else { 1 }; (n / 2, n % 2) };
                if wide { let v = if r < 16 && h == 0 { y(r) } else { self.ld(t[0], gs(half(r, h)))?; t[0] }; if i.op0_kind() == OpKind::Memory { let q = mem(i, 0).unwrap(); self.i(Instruction::with2(Code::VEX_Vmovdqu_ymmm256_ymm, q, v))? } else { self.ld(t[0], v)?; self.hold(i, 0, t[0], es, t[1])? } }
                else { let w = x(t[0].number()); if r < 16 && h == 0 { self.i(if lane == 0 { Instruction::with2(Code::VEX_Vmovdqa_xmm_xmmm128, w, x(r)) } else { Instruction::with3(Code::VEX_Vextracti128_xmmm128_ymm_imm8, w, y(r), 1u32) })? } else { self.i(Instruction::with2(Code::VEX_Vmovdqu_xmm_xmmm128, w, gs(half(r, h) + 16 * lane as i64)))? }
                    if i.op0_kind() == OpKind::Memory { let q = mem(i, 0).unwrap(); self.i(Instruction::with2(Code::VEX_Vmovdqu_xmmm128_xmm, q, w))? } else { self.hold(i, 0, t[0], es, t[1])? } } Ok(true)
            }
            Vinsertf32x4 | Vinsertf64x2 | Vinserti32x4 | Vinserti64x2 | Vinsertf32x8 | Vinsertf64x4 | Vinserti32x8 | Vinserti64x4 => {
                let es = if nm.contains("64x") { 8 } else { 4 }; let wide = nm.ends_with("x8") || nm.ends_with("64x4"); if masked && i.op_kind(2) == OpKind::Memory { return Ok(false) } let t = self.take(i, 4)?; let n = i.immediate8() as usize; let (hh, lane) = if wide { (n & 1, 0) } else { let n = n & if vl == 64 { 3 } else { 1 }; (n / 2, n % 2) };
                // the inserted part first: the destination may overlap it
                if wide { let s = self.src(i, 2, 0).unwrap(); self.ld(t[0], s)? } else { let w = x(t[0].number()); self.i(match self.src(i, 2, 0).unwrap() { Src::R(r) => Instruction::with2(Code::VEX_Vmovdqa_xmm_xmmm128, w, x(r.number())), Src::M(q) => Instruction::with2(Code::VEX_Vmovdqu_xmm_xmmm128, w, q) })? }
                for h in 0..halves { if h == hh { if wide { self.ld(t[1], t[0])? } else { let a = self.reg(i, 1, h, t[1])?; self.i(Instruction::with4(Code::VEX_Vinserti128_ymm_ymm_xmmm128_imm8, t[1], a, x(t[0].number()), lane as u32))? } } else { let a = self.src(i, 1, h).unwrap(); self.ld(t[1], a)? } self.hold(i, h, t[1], es, t[2])? } Ok(true)
            }
            Vblendmps | Vblendmpd | Vpblendmd | Vpblendmq | Vpblendmb | Vpblendmw => {
                // a fault on an element that is masked off is undone by the supervisor, see `Back`
                let es = match m { Vblendmps | Vpblendmd => 4, Vblendmpd | Vpblendmq => 8, Vpblendmb => 1, _ => 2 }; let t = self.take_early(i, 4, None)?;
                for h in 0..halves { let b = self.reg(i, 2, h, t[0])?; self.ld(t[0], b)?; if masked { self.mask(i.op_mask().number(), es, h, t[1])?; if i.zeroing_masking() { self.i3(Code::VEX_Vpand_ymm_ymm_ymmm256, t[0], t[0], t[1])? } else { let a = self.reg(i, 1, h, t[2])?; self.i(Instruction::with4(Code::VEX_Vpblendvb_ymm_ymm_ymmm256_ymm, t[0], a, t[0], t[1]))? } }
                    if vl == 16 { self.i(Instruction::with2(Code::VEX_Vmovdqa_xmm_xmmm128, x(t[0].number()), x(t[0].number())))? } let d = i.op0_register().number(); if d < 16 && h == 0 { self.ld(y(d), t[0])? } else { self.st(gs(half(d, h)), t[0])? } } Ok(true)
            }
            Vcvtph2ps | Vcvtps2pd | Vcvtdq2pd | Vpmovzxbw | Vpmovzxbd | Vpmovzxbq | Vpmovzxwd | Vpmovzxwq | Vpmovzxdq | Vpmovsxbw | Vpmovsxbd | Vpmovsxbq | Vpmovsxwd | Vpmovsxwq | Vpmovsxdq => {
                // widening: half h of the result comes from the h-th part of the source
                let (from, to) = match &nm[nm.len() - 2..] { "bw" => (1, 2), "bd" => (1, 4), "bq" => (1, 8), "wd" => (2, 4), "wq" => (2, 8), _ if m == Vcvtph2ps => (2, 4), _ => (4, 8) }; if masked || i.is_broadcast() { return Ok(false) } let part = 32 * from / to; let t = self.take(i, 3)?;
                let want = format!("VEX_{nm}_{}_xmmm{}", if vl == 16 { "xmm" } else { "ymm" }, if vl == 16 { part * 4 } else { part * 8 }); static N: OnceLock<HashMap<String, Code>> = OnceLock::new(); let Some(c) = N.get_or_init(|| Code::values().map(|c| (format!("{c:?}"), c)).collect()).get(&want).copied() else { return Ok(false) };
                let wide = |r: Register| if vl == 16 { x(r.number()) } else { r };
                if i.op1_kind() == OpKind::Memory && halves == 2 && raises(m) { // no exception flags from the first half if the second one faults
                    let v = x(t[1].number()); self.i(Instruction::with2(Code::VEX_Vmovdqu_xmm_xmmm128, v, mem(i, part as i64).unwrap()))?; self.i(Instruction::with2(c, t[0], mem(i, 0).unwrap()))?; self.i(Instruction::with2(c, t[1], v))?
                } else if i.op1_kind() == OpKind::Memory { for h in 0..halves { let Some(q) = mem(i, (part * h) as i64) else { return Ok(false) }; self.i(Instruction::with2(c, wide(t[h]), q))? } } else {
                    let r = self.reg(i, 1, 0, t[2])?; let low = x(r.number()); let high = x(t[1].number());
                    if halves == 2 { self.i(if part == 16 { Instruction::with3(Code::VEX_Vextracti128_xmmm128_ymm_imm8, high, r, 1u32) } else { Instruction::with3(Code::VEX_Vpsrldq_xmm_xmm_imm8, high, low, part as u32) })?; self.i(Instruction::with2(c, t[1], high))? }
                    self.i(Instruction::with2(c, wide(t[0]), low))?
                }
                for h in 0..halves { self.hold(i, h, t[h], to, t[2])? } Ok(true) // only after both loads
            }
            Vpslld | Vpsllq | Vpsllw | Vpsrld | Vpsrlq | Vpsrlw | Vpsrad | Vpsraw if i.op_kind(2) == OpKind::Immediate8 => {
                // the VEX forms take only a register source
                let es = mask_size(i); if i.is_broadcast() && masked { return Ok(false) } let t = self.take_early(i, 3, None)?; let c = { use Code::*; match m { Vpslld => VEX_Vpslld_ymm_ymm_imm8, Vpsllq => VEX_Vpsllq_ymm_ymm_imm8, Vpsllw => VEX_Vpsllw_ymm_ymm_imm8, Vpsrld => VEX_Vpsrld_ymm_ymm_imm8, Vpsrlq => VEX_Vpsrlq_ymm_ymm_imm8, Vpsrlw => VEX_Vpsrlw_ymm_ymm_imm8, Vpsrad => VEX_Vpsrad_ymm_ymm_imm8, _ => VEX_Vpsraw_ymm_ymm_imm8 } };
                if masked && i.op1_kind() == OpKind::Memory { return Ok(false) }
                for h in 0..halves { let a = self.reg(i, 1, h, t[0])?; self.i(Instruction::with3(c, t[1], a, i.immediate8() as u32))?; if vl == 16 { self.i(Instruction::with2(Code::VEX_Vmovdqa_xmm_xmmm128, x(t[1].number()), x(t[1].number())))? } self.hold(i, h, t[1], es, t[2])? } Ok(true)
            }
            Vpmovm2b | Vpmovm2w | Vpmovm2d | Vpmovm2q => {
                let es = match m { Vpmovm2b => 1, Vpmovm2w => 2, Vpmovm2d => 4, _ => 8 }; let t = self.take(i, 1)?; let k = i.op1_register().number(); let d = i.op0_register().number();
                for h in 0..halves { self.mask(k, es, h, t[0])?; if vl == 16 { self.i(Instruction::with2(Code::VEX_Vmovdqa_xmm_xmmm128, x(t[0].number()), x(t[0].number())))? } if d < 16 && h == 0 { self.ld(y(d), t[0])? } else { self.st(gs(half(d, h)), t[0])? } } Ok(true)
            }
            Vpmullq => {
                if masked && i.op_kind(2) == OpKind::Memory { return Ok(false) } let t = self.take_early(i, 5, None)?; use Code::*;
                for h in 0..halves { let a = self.reg(i, 1, h, t[0])?; let b = self.reg(i, 2, h, t[1])?; // lo*lo + ((hi*lo + lo*hi) << 32)
                    self.i(Instruction::with3(VEX_Vpsrlq_ymm_ymm_imm8, t[2], a, 32u32))?; self.i3(VEX_Vpmuludq_ymm_ymm_ymmm256, t[2], t[2], b)?; self.i(Instruction::with3(VEX_Vpsrlq_ymm_ymm_imm8, t[3], b, 32u32))?; self.i3(VEX_Vpmuludq_ymm_ymm_ymmm256, t[3], t[3], a)?; self.i3(VEX_Vpaddq_ymm_ymm_ymmm256, t[2], t[2], t[3])?; self.i(Instruction::with3(VEX_Vpsllq_ymm_ymm_imm8, t[2], t[2], 32u32))?; self.i3(VEX_Vpmuludq_ymm_ymm_ymmm256, t[3], a, b)?; self.i3(VEX_Vpaddq_ymm_ymm_ymmm256, t[2], t[2], t[3])?;
                    if vl == 16 { self.i(Instruction::with2(VEX_Vmovdqa_xmm_xmmm128, x(t[2].number()), x(t[2].number())))? } self.hold(i, h, t[2], 8, t[4])? } Ok(true)
            }
            Vpdpbusd | Vpdpwssd => {
                // Sum of four u8*s8 products. vpmaddubsw would saturate; splitting even and odd bytes into words keeps every product exact.
                if masked && i.op_kind(2) == OpKind::Memory { return Ok(false) } let t = self.take_early(i, 5, None)?; use Code::*;
                for h in 0..halves { let a = self.reg(i, 1, h, t[0])?; let b = self.reg(i, 2, h, t[1])?; let acc = self.reg(i, 0, h, t[4])?;
                    if m == Vpdpwssd { self.i3(VEX_Vpmaddwd_ymm_ymm_ymmm256, t[2], a, b)?; self.i3(VEX_Vpaddd_ymm_ymm_ymmm256, t[2], t[2], acc)? }
                    // With unsigned bytes up to 128 a pair of products lies between -32768 and 32512, so it cannot saturate.
                    else if self.small { let one = self.pool.at(c16(|_| 1)); self.i3(VEX_Vpmaddubsw_ymm_ymm_ymmm256, t[2], a, b)?; self.i3(VEX_Vpmaddwd_ymm_ymm_ymmm256, t[2], t[2], rip(one))?; self.i3(VEX_Vpaddd_ymm_ymm_ymmm256, t[2], t[2], acc)? } else {
                        self.i(Instruction::with3(VEX_Vpsrlw_ymm_ymm_imm8, t[2], a, 8u32))?; self.i(Instruction::with3(VEX_Vpsraw_ymm_ymm_imm8, t[3], b, 8u32))?; self.i3(VEX_Vpmaddwd_ymm_ymm_ymmm256, t[2], t[2], t[3])?; self.i3(VEX_Vpaddd_ymm_ymm_ymmm256, t[2], t[2], acc)?;
                        let lo = self.pool.at(c16(|_| 0xff)); self.i(Instruction::with3(VEX_Vpsllw_ymm_ymm_imm8, t[3], b, 8u32))?; self.i(Instruction::with3(VEX_Vpsraw_ymm_ymm_imm8, t[3], t[3], 8u32))?; let e = self.pick(i, &[t[2], t[3], a, b], &t); self.i3(VEX_Vpand_ymm_ymm_ymmm256, e, a, rip(lo))?; self.i3(VEX_Vpmaddwd_ymm_ymm_ymmm256, t[3], t[3], e)?; self.i3(VEX_Vpaddd_ymm_ymm_ymmm256, t[2], t[2], t[3])? }
                    if vl == 16 { self.i(Instruction::with2(VEX_Vmovdqa_xmm_xmmm128, x(t[2].number()), x(t[2].number())))? } self.hold(i, h, t[2], 4, t[3])? } Ok(true)
            }
            Vrndscaless | Vrndscalesd if i.immediate8() >> 4 == 0 && !masked => {
                let t = self.take(i, 3)?; let a = self.reg(i, 1, 0, t[0])?; let c = if m == Vrndscalesd { Code::VEX_Vroundsd_xmm_xmm_xmmm64_imm8 } else { Code::VEX_Vroundss_xmm_xmm_xmmm32_imm8 }; let (d, a, f) = (x(t[1].number()), x(a.number()), i.immediate8() as u32);
                self.i(match self.src(i, 2, 0).unwrap() { Src::R(r) => Instruction::with4(c, d, a, x(r.number()), f), Src::M(q) => Instruction::with4(c, d, a, q, f) })?; self.hold(i, 0, t[1], 4, t[2])?; Ok(true)
            }
            // an unsigned 32-bit integer is a signed 64-bit one
            Vcvtusi2ss | Vcvtusi2sd if i.memory_size().size() == 4 && i.op2_kind() == OpKind::Memory || i.op2_kind() == OpKind::Register && i.op2_register().is_gpr32() => {
                let t = self.take(i, 3)?; let a = self.reg(i, 1, 0, t[0])?; let g = self.gpr(i)?; self.i(if i.op2_kind() == OpKind::Memory { Instruction::with2(Code::Mov_r32_rm32, g.full_register32(), mem(i, 0).unwrap()) } else { Instruction::with2(Code::Mov_r32_rm32, g.full_register32(), i.op2_register()) })?;
                let c = if m == Vcvtusi2sd { Code::VEX_Vcvtsi2sd_xmm_xmm_rm64 } else { Code::VEX_Vcvtsi2ss_xmm_xmm_rm64 }; let rc = self.round_in(i)?; self.i(Instruction::with3(c, x(t[1].number()), x(a.number()), g))?; self.round_out(rc)?; self.hold(i, 0, t[1], 4, t[2])?; Ok(true)
            }
            // Through a signed 64-bit integer, if the value is in 0..2^32 for sure. Anything else is left to the model, before it can raise the wrong flag.
            Vcvttss2usi | Vcvttsd2usi | Vcvtss2usi | Vcvtsd2usi if i.op0_register().is_gpr32() => {
                use Code::*; let t = self.take(i, 3)?; let c = match m { Vcvttss2usi => VEX_Vcvttss2si_r64_xmmm32, Vcvttsd2usi => VEX_Vcvttsd2si_r64_xmmm64, Vcvtss2usi => VEX_Vcvtss2si_r64_xmmm32, _ => VEX_Vcvtsd2si_r64_xmmm64 }; let d = matches!(m, Vcvttsd2usi | Vcvtsd2usi); let Some(k) = self.gpr_rcx(i)? else { return Ok(false) }; let rg = if i.rounding_control() == iced_x86::RoundingControl::None { None } else { Some(self.gpr(i)?) };
                let (v, w, o) = (x(t[0].number()), x(t[1].number()), x(t[2].number())); match self.src(i, 1, 0).unwrap() { Src::R(r) => self.ld(t[0], r)?, Src::M(q) => self.i(if d { Instruction::with2(VEX_Vmovq_xmm_xmmm64, v, q) } else { Instruction::with2(VEX_Vmovd_xmm_rm32, v, q) })? }
                let top = self.pool.at(if d { c64(|_| 0x41ef_ffff_ffe0_0000 - 1) } else { c32(|_| 0x4f7f_ffff) }); self.i3(if d { VEX_Vpcmpgtq_xmm_xmm_xmmm128 } else { VEX_Vpcmpgtd_xmm_xmm_xmmm128 }, w, v, rip(top))?; self.i(Instruction::with3(VEX_Vpsrad_xmm_xmm_imm8, o, v, 31u32))?; if d { self.i(Instruction::with3(VEX_Vpshufd_xmm_xmmm128_imm8, o, o, 0x55u32))? }
                self.i3(VEX_Vpor_xmm_xmm_xmmm128, w, w, o)?; self.i(Instruction::with2(VEX_Vmovd_rm32_xmm, k.full_register32(), w))?; let (mut slow, mut end, mut ok) = (self.a.create_label(), self.a.create_label(), self.a.create_label()); self.a.jrcxz(ok)?; self.a.jmp(slow)?; self.a.set_label(&mut ok)?; self.a.nop()?;
                let rc = self.round_with(i, rg)?; self.i(Instruction::with2(c, i.op0_register().full_register(), v))?; self.round_out(rc)?; self.ask(i, &mut slow, &mut end)?; Ok(true)
            }
            Vscalefps if !(masked && i.op_kind(2) == OpKind::Memory) => {
                // x * 2^floor(y) in double precision: every step is exact until the one conversion back, which rounds as the instruction does.
                use Code::*; let t = self.take(i, 5)?; let ab = self.take(i, 4)?; let g = self.gpr_rcx(i)?; let Some(g) = g else { return Ok(false) }; /* borrowed before the branch to `slow`, which gives every borrowed register back */ let rg = if i.rounding_control() == iced_x86::RoundingControl::None { None } else { Some(self.gpr(i)?) }; let small = vl == 16; let (inf, abs, hi, lo, bias) = (self.pool.at(c32(|_| 0x7f80_0000)), self.pool.at(c32(|_| 0x7fff_ffff)), self.pool.at(c32(|_| 300f32.to_bits())), self.pool.at(c32(|_| (-300f32).to_bits())), self.pool.at(c64(|_| 1023)));
                // Infinite or NaN inputs have rules of their own: leave the whole instruction to the software model.
                let mut slow = self.a.create_label(); let mut end = self.a.create_label();
                for h in 0..halves { let (mut a, mut b) = (self.reg(i, 1, h, t[0])?, self.reg(i, 2, h, t[1])?);
                    // only active elements take part
                    if masked { self.mask(i.op_mask().number(), 4, h, t[4])?; self.calm(ab[2 * h], t[4], a, None)?; self.calm(ab[2 * h + 1], t[4], b, None)?; (a, b) = (ab[2 * h], ab[2 * h + 1]) }
                    if small { for (n, r) in [a, b].into_iter().enumerate() { self.i(Instruction::with2(VEX_Vmovdqa_xmm_xmmm128, x(ab[n].number()), x(r.number())))? } (a, b) = (ab[0], ab[1]) } else if !masked { self.ld(ab[2 * h], a)?; self.ld(ab[2 * h + 1], b)? }
                    for (n, r) in [a, b].into_iter().enumerate() { let d = t[2 + n]; self.i3(VEX_Vpand_ymm_ymm_ymmm256, d, r, rip(abs))?; self.i3(VEX_Vpcmpgtd_ymm_ymm_ymmm256, t[4], d, rip(inf))?; self.i3(VEX_Vpcmpeqd_ymm_ymm_ymmm256, d, d, rip(inf))?; self.i3(VEX_Vpor_ymm_ymm_ymmm256, d, d, t[4])? } self.i3(VEX_Vpor_ymm_ymm_ymmm256, t[2], t[2], t[3])?; if small { self.i(Instruction::with2(VEX_Vmovdqa_xmm_xmmm128, x(t[2].number()), x(t[2].number())))? } self.i(Instruction::with2(VEX_Vmovmskps_r32_ymm, g.full_register32(), t[2]))?; let mut ok = self.a.create_label(); self.a.jrcxz(ok)?; self.a.jmp(slow)?; self.a.set_label(&mut ok)?; self.a.nop()? }
                let rc = self.round_with(i, rg)?;
                for h in 0..halves { let (a, b) = (ab[2 * h], ab[2 * h + 1]); /* first, because a denormal here raises nothing */ self.i(Instruction::with3(VEX_Vroundps_ymm_ymmm256_imm8, t[1], b, 9u32))?; self.i3(VEX_Vminps_ymm_ymm_ymmm256, t[1], t[1], rip(hi))?; self.i3(VEX_Vmaxps_ymm_ymm_ymmm256, t[1], t[1], rip(lo))?; self.i(Instruction::with2(VEX_Vcvtps2dq_ymm_ymmm256, t[1], t[1]))?; self.ld(t[0], a)?; self.st(gs(BUF), t[0])?; self.st(gs(BUF + 32), t[1])?;
                    for q in 0..2i64 { self.i(Instruction::with2(VEX_Vpmovsxdq_ymm_xmmm128, t[2], gs(BUF + 32 + 16 * q)))?; self.i3(VEX_Vpaddq_ymm_ymm_ymmm256, t[2], t[2], rip(bias))?; self.i(Instruction::with3(VEX_Vpsllq_ymm_ymm_imm8, t[2], t[2], 52u32))?; self.i(Instruction::with2(VEX_Vcvtps2pd_ymm_xmmm128, t[3], gs(BUF + 16 * q)))?; self.i3(VEX_Vmulpd_ymm_ymm_ymmm256, t[2], t[2], t[3])?; self.i(Instruction::with2(VEX_Vcvtpd2ps_xmm_ymmm256, x(t[2].number()), t[2]))?; self.i(Instruction::with2(VEX_Vmovdqu_xmmm128_xmm, gs(BUF + 64 + 32 * h as i64 + 16 * q), x(t[2].number())))? } }
                self.round_out(rc)?;
                for h in 0..halves { self.ld(t[0], gs(BUF + 64 + 32 * h as i64))?; if small { self.i(Instruction::with2(VEX_Vmovdqa_xmm_xmmm128, x(t[0].number()), x(t[0].number())))? } self.hold(i, h, t[0], 4, t[1])? }
                self.ask(i, &mut slow, &mut end)?; Ok(true)
            }
            Vmovhlps | Vmovlhps => {
                let t = self.take(i, 3)?; let a = self.reg(i, 1, 0, t[0])?; let b = self.reg(i, 2, 0, t[1])?; let c = if m == Vmovhlps { Code::VEX_Vmovhlps_xmm_xmm_xmm } else { Code::VEX_Vmovlhps_xmm_xmm_xmm };
                self.i(Instruction::with3(c, x(t[2].number()), x(a.number()), x(b.number())))?; self.hold(i, 0, t[2], 4, t[0])?; Ok(true)
            }
            Vcvtps2ph if vl >= 32 => {
                if masked { return Ok(false) } let t = self.take(i, 3)?; use Code::*; let imm = i.immediate8() as u32; if i.op0_kind() == OpKind::Memory { self.log.2 = true; self.i(Instruction::with1(VEX_Vstmxcsr_m32, gs(MX)))? }
                for h in 0..halves { let a = self.reg(i, 1, h, t[0])?; self.i(Instruction::with3(VEX_Vcvtps2ph_xmmm128_ymm_imm8, x(t[1].number()), a, imm))?; self.i(Instruction::with2(VEX_Vmovdqu_xmmm128_xmm, gs(BUF + 16 * h as i64), x(t[1].number())))? }
                if i.op0_kind() == OpKind::Memory { let q = mem(i, 0).unwrap(); if halves == 2 { self.ld(t[0], gs(BUF))?; self.i(Instruction::with2(VEX_Vmovdqu_ymmm256_ymm, q, t[0]))? } else { self.i(Instruction::with2(VEX_Vmovdqu_xmmm128_xmm, q, x(t[1].number())))? } }
                else { if halves == 2 { self.ld(t[0], gs(BUF))? } else { self.i(Instruction::with2(VEX_Vmovdqa_xmm_xmmm128, x(t[0].number()), x(t[1].number())))? } self.hold(i, 0, t[0], 2, t[2])? } Ok(true)
            }
            Vrndscaleps | Vrndscalepd if i.immediate8() >> 4 == 0 => {
                if masked && i.op1_kind() == OpKind::Memory { return Ok(false) } let t = self.take_early(i, 4, None)?; let (d, small) = (m == Vrndscalepd, vl == 16); let es = if d { 8 } else { 4 }; use Code::*;
                let c = match (d, small) { (true, true) => VEX_Vroundpd_xmm_xmmm128_imm8, (true, _) => VEX_Vroundpd_ymm_ymmm256_imm8, (_, true) => VEX_Vroundps_xmm_xmmm128_imm8, _ => VEX_Vroundps_ymm_ymmm256_imm8 }; let sz = |r: Register| if small { x(r.number()) } else { r };
                for h in 0..halves { let a = if masked { self.mask(i.op_mask().number(), es, h, t[3])?; let s = self.src(i, 1, h); let s = match s { Some(s) => s, None => self.reg(i, 1, h, t[0])?.into() }; self.calm(t[0], t[3], s, None)?; t[0] } else { self.reg(i, 1, h, t[0])? };
                    self.i(Instruction::with3(c, sz(t[1]), sz(a), i.immediate8() as u32))?; self.put_masked(i, h, t[1], es, t[2], masked.then_some(t[3]))? } Ok(true)
            }
            Vpsraq if i.op_kind(2) == OpKind::Immediate8 => {
                if masked && i.op1_kind() == OpKind::Memory { return Ok(false) } let t = self.take_early(i, 4, None)?; let n = (i.immediate8() as u32).min(63); use Code::*;
                for h in 0..halves { let a = self.reg(i, 1, h, t[0])?; self.i3(VEX_Vpxor_ymm_ymm_ymmm256, t[1], t[1], t[1])?; self.i3(VEX_Vpcmpgtq_ymm_ymm_ymmm256, t[1], t[1], a)?; self.i(Instruction::with3(VEX_Vpsllq_ymm_ymm_imm8, t[1], t[1], 64 - n))?; self.i(Instruction::with3(VEX_Vpsrlq_ymm_ymm_imm8, t[2], a, n))?; self.i3(VEX_Vpor_ymm_ymm_ymmm256, t[2], t[2], t[1])?; if vl == 16 { self.i(Instruction::with2(VEX_Vmovdqa_xmm_xmmm128, x(t[2].number()), x(t[2].number())))? } self.hold(i, h, t[2], 8, t[3])? } Ok(true)
            }
            Vpcompressd | Vpcompressq | Vcompressps | Vcompresspd if masked => self.compress_by_table(i),
            Vpcompressd | Vpcompressq | Vcompressps | Vcompresspd | Vpexpandd | Vpexpandq | Vexpandps | Vexpandpd => self.compress(i, vl, halves),
            Vpermd | Vpermps | Vpermq | Vpermpd | Vpermt2d | Vpermt2ps | Vpermt2q | Vpermt2pd | Vpermi2d | Vpermi2ps | Vpermi2q | Vpermi2pd => self.permute(i, vl, halves),
            Vpcmpeqb | Vpcmpeqw | Vpcmpeqd | Vpcmpeqq | Vpcmpgtb | Vpcmpgtw | Vpcmpgtd | Vpcmpgtq | Vpcmpb | Vpcmpw | Vpcmpd | Vpcmpq | Vpcmpub | Vpcmpuw | Vpcmpud | Vpcmpuq | Vptestmb | Vptestmw | Vptestmd | Vptestmq | Vptestnmb | Vptestnmw | Vptestnmd | Vptestnmq | Vcmpps | Vcmppd => self.compare(i, vl, halves),
            _ => self.opmask(i),
        }
    }
    /// Masked store of bytes or words. Bytes that are masked off must not be written, not even with their old value, because another thread
    /// may be writing them: whole dwords go through vpmaskmovd, the rest one byte at a time.
    fn store_bytes(&mut self, i: &Instruction, vl: usize, es: usize, t: &[Register]) -> Result<bool, IcedError> {
        use Code::*; let Some(mm) = mem(i, 0) else { return Ok(false) }; let halves = if vl == 64 { 2 } else { 1 }; let k = i.op_mask().number(); let src = i.op1_register().number(); let m = self.gpr(i)?; let g = self.gpr(i)?; let a = self.gpr(i)?; let b = self.gpr(i)?; let ge = g.full_register32();
        self.save_flags()?; self.i(Instruction::with2(Lea_r64_m, a, mm))?; let seg = i.segment_prefix(); let at = move |r: Register, off: i64| in_segment(seg, MemoryOperand::with_base_displ(r, off)); let ones = self.pool.at([0xff; 32]);
        for h in 0..halves { // t0 = byte mask, t1 = dwords that are written completely, t2 = data
            self.mask(k, es, h, t[0])?; if vl == 16 { self.i(Instruction::with2(VEX_Vmovdqa_xmm_xmmm128, x(t[0].number()), x(t[0].number())))? }
            self.i3(VEX_Vpcmpeqd_ymm_ymm_ymmm256, t[1], t[0], rip(ones))?; let d: Src = if src < 16 && h == 0 { y(src).into() } else { gs(half(src, h)).into() }; self.ld(t[2], d)?; self.st(gs(BUF + 32 * h as i64), t[2])?; self.i(Instruction::with3(VEX_Vpmaskmovd_m256_ymm_ymm, at(a, 32 * h as i64), t[1], t[2]))?;
            self.i3(VEX_Vpandn_ymm_ymm_ymmm256, t[1], t[1], t[0])?; self.st(gs(BUF + 64 + 32 * h as i64), t[1])?; }
        // the bytes that are left, by position
        for h in 0..halves { self.ld(t[1], gs(BUF + 64 + 32 * h as i64))?; self.i(Instruction::with2(VEX_Vpmovmskb_r32_ymm, m.full_register32(), t[1]))?; let mut top = self.a.create_label(); let mut end = self.a.create_label();
            self.i(Instruction::with2(Test_rm32_r32, m.full_register32(), m.full_register32()))?; self.a.je(end)?; self.a.set_label(&mut top)?; self.i(Instruction::with2(Tzcnt_r32_rm32, ge, m.full_register32()))?;
            let bl = low8(b); self.i(Instruction::with2(Movzx_r32_rm8, b.full_register32(), MemoryOperand::new(g, Register::None, 1, BUF + 32 * h as i64, 8, false, Register::GS)))?; self.i(Instruction::with2(Mov_rm8_r8, MemoryOperand::new(a, g, 1, 32 * h as i64, 1, false, seg), bl))?;
            self.i(Instruction::with2(VEX_Blsr_r32_rm32, m.full_register32(), m.full_register32()))?; self.a.jne(top)?; self.a.set_label(&mut end)?; self.a.nop()?; }
        self.restore_flags()?; Ok(true)
    }

    /// Element permutation of a 512-bit (or 256-bit) table by the index vector `ix` (half `h`), for dwords. `tab` lists the table's halves.
    fn pick32(&mut self, ix: Register, tab: &[Src], d: Register, t: Register, u: Register) -> E {
        use Code::*; let one = |s: &mut Self, r: Register, q: Src| s.i3(VEX_Vpermd_ymm_ymm_ymmm256, r, ix, q);
        one(self, d, tab[0])?; if tab.len() == 1 { return Ok(()) }
        one(self, t, tab[1])?; let sel = |s: &mut Self, bit: u32| s.i(Instruction::with3(VEX_Vpslld_ymm_ymm_imm8, u, ix, 31 - bit)); sel(self, 3)?; self.i(Instruction::with4(VEX_Vblendvps_ymm_ymm_ymmm256_ymm, d, d, t, u))?;
        if tab.len() == 4 { // second table: chosen by index bit 4
            self.st(gs(BUF), d)?; one(self, d, tab[2])?; one(self, t, tab[3])?; self.i(Instruction::with4(VEX_Vblendvps_ymm_ymm_ymmm256_ymm, d, d, t, u))?; self.ld(t, gs(BUF))?; sel(self, 4)?; self.i(Instruction::with4(VEX_Vblendvps_ymm_ymm_ymmm256_ymm, d, t, d, u))?; }
        Ok(())
    }
    /// Table permutes: vpermd/ps/q/pd with a register index, vpermt2*, vpermi2*.
    fn permute(&mut self, i: &Instruction, vl: usize, halves: usize) -> Result<bool, IcedError> {
        use Code::*; use Mnemonic::*; let m = i.mnemonic(); if vl == 16 { return Ok(false) } let q = matches!(m, Vpermq | Vpermpd | Vpermt2q | Vpermt2pd | Vpermi2q | Vpermi2pd); let es = if q { 8 } else { 4 }; let two = !matches!(m, Vpermq | Vpermpd | Vpermd | Vpermps); let i2 = matches!(m, Vpermi2q | Vpermi2pd | Vpermi2d | Vpermi2ps);
        if i.is_broadcast() || (i.op_mask() != Register::None && i.op_kind(2) == OpKind::Memory) { return Ok(false) } let t = self.take(i, 4)?;
        // Copy the operands first: results of half 0 may overwrite them.
        let (ixo, tabs): (u32, Vec<u32>) = if two { if i2 { (0, vec![1, 2]) } else { (1, vec![0, 2]) } } else { (1, vec![2]) };
        let mut tab: Vec<Src> = vec![]; for (n, o) in tabs.iter().enumerate() { for h in 0..halves { let s = self.src(i, *o, h).unwrap(); let own = matches!(s, Src::R(_)) && *o == 0; let s = if own { self.st(gs(BUF + 32), y(i.op_register(*o).number()))?; Src::M(gs(BUF + 32)) } else { s }; let _ = n; tab.push(s) } }
        let mut done = vec![];
        for h in 0..halves {
            let mut ix = self.reg(i, ixo, h, t[0])?; if q { let c = self.pool.at(c32(|j| (j % 2) as u32)); self.i(Instruction::with3(VEX_Vpsllq_ymm_ymm_imm8, t[0], ix, 1u32))?; self.i(Instruction::with3(VEX_Vpshufd_ymm_ymmm256_imm8, t[0], t[0], 0xa0u32))?; self.i3(VEX_Vpaddd_ymm_ymm_ymmm256, t[0], t[0], rip(c))?; ix = t[0] }
            // with a 256-bit table the second table is chosen by the bit above the 8 dwords, which `pick32` reads as bit 3
            self.pick32(ix, &tab, t[1], t[2], t[3])?; if h + 1 < halves { self.st(gs(BUF + 64), t[1])?; done.push(h) } else { self.hold(i, h, t[1], es, t[2])? }
        }
        for h in done { self.ld(t[1], gs(BUF + 64))?; self.hold(i, h, t[1], es, t[2])? } Ok(true)
    }

    /// Compress or expand dwords/qwords through a small table in memory: the elements' positions are computed from the mask with vector
    /// compares, the moves are done one element at a time in the scratch buffer. Not fast, but far faster than a trap.
    fn compress(&mut self, i: &Instruction, vl: usize, halves: usize) -> Result<bool, IcedError> {
        use Code::*; use Mnemonic::*; let m = i.mnemonic(); let es: usize = if matches!(m, Vpcompressd | Vcompressps | Vpexpandd | Vexpandps) { 4 } else { 8 }; let expand = matches!(m, Vpexpandd | Vpexpandq | Vexpandps | Vexpandpd); if i.op_mask() == Register::None || (expand && i.op1_kind() == OpKind::Memory) { return Ok(false) }
        let tomem = i.op0_kind() == OpKind::Memory; let (k, src) = (i.op_mask().number() as i64, i.op1_register().number()); let t = self.take(i, 2)?; let a = self.gpr(i)?; let g = self.gpr(i)?; let c = self.gpr(i)?; let v = self.gpr(i)?; let r32 = |r: Register| r.full_register32(); let n = (vl / es) as u32;
        if tomem { self.i(Instruction::with2(Lea_r64_m, a, mem(i, 0).unwrap()))? }
        for h in 0..halves { if src < 16 && h == 0 { self.st(gs(BUF), y(src))? } else { self.ld(t[0], gs(half(src, h)))?; self.st(gs(BUF + 32 * h as i64), t[0])? } }
        // the other buffer starts as what is kept: zero, or the old destination
        if !tomem { let d = i.op0_register().number(); for h in 0..halves { if i.zeroing_masking() { self.i3(VEX_Vpxor_ymm_ymm_ymmm256, t[0], t[0], t[0])? } else { let s: Src = if d < 16 && h == 0 { y(d).into() } else { gs(half(d, h)).into() }; self.ld(t[0], s)? } self.st(gs(BUF + 64 + 32 * h as i64), t[0])? } }
        self.save_flags()?; self.i(Instruction::with2(Mov_r32_rm32, r32(g), gs(K + 8 * k)))?; if n < 32 { self.i(Instruction::with2(And_rm32_imm32, r32(g), (1u32 << n) - 1))? } self.i(Instruction::with2(Xor_r32_rm32, r32(c), r32(c)))?; self.i(Instruction::with2(Test_rm32_r32, r32(g), r32(g)))?;
        let mut top = self.a.create_label(); let mut end = self.a.create_label(); self.a.je(end)?; self.a.set_label(&mut top)?; let s = es as u32; let b = |r: Register, o: i64| MemoryOperand::new(Register::None, r, s, o, 8, false, Register::GS); let load = |v: Register, q| if es == 4 { Instruction::with2(Mov_r32_rm32, v.full_register32(), q) } else { Instruction::with2(Mov_r64_rm64, v, q) }; let store = |q, v: Register| if es == 4 { Instruction::with2(Mov_rm32_r32, q, v.full_register32()) } else { Instruction::with2(Mov_rm64_r64, q, v) };
        // v = index of the lowest set bit; c counts the elements done
        self.i(Instruction::with2(Tzcnt_r32_rm32, r32(v), r32(g)))?;
        if expand { self.i(Instruction::with2(Mov_rm64_r64, gs(BUF + 128), v))?; self.i(load(v, b(c, BUF)))?; self.i(Instruction::with2(Mov_rm64_r64, gs(BUF + 136), v))?; self.i(Instruction::with2(Mov_rm64_r64, gs(BUF + 144), a))?; self.i(Instruction::with2(Mov_r64_rm64, a, gs(BUF + 128)))?; self.i(Instruction::with2(Mov_r64_rm64, v, gs(BUF + 136)))?; self.i(store(b(a, BUF + 64), v))?; self.i(Instruction::with2(Mov_r64_rm64, a, gs(BUF + 144)))? }
        else { self.i(load(v, b(v, BUF)))?; if tomem { self.i(store(in_segment(i.segment_prefix(), MemoryOperand::with_base_index_scale(a, c, s)), v))? } else { self.i(store(b(c, BUF + 64), v))? } }
        self.i(Instruction::with1(Inc_rm32, r32(c)))?; self.i(Instruction::with2(VEX_Blsr_r32_rm32, r32(g), r32(g)))?; self.a.jne(top)?; self.a.set_label(&mut end)?; self.a.nop()?;
        if !tomem { let d = i.op0_register().number();
            if !expand && i.zeroing_masking() { /* elements past the count are already zero */ }
            for h in 0..halves { self.ld(t[0], gs(BUF + 64 + 32 * h as i64))?; if vl == 16 { self.i(Instruction::with2(VEX_Vmovdqa_xmm_xmmm128, x(t[0].number()), x(t[0].number())))? } if d < 16 && h == 0 { self.ld(y(d), t[0])? } else { self.st(gs(half(d, h)), t[0])? } } }
        self.restore_flags()?; Ok(true)
    }

    /// rcx as a scratch register, for `jrcxz`, the one branch that neither reads nor changes flags.
    fn gpr_rcx(&mut self, i: &Instruction) -> Result<Option<Register>, IcedError> {
        let mut inf = InstructionInfoFactory::new(); let info = inf.info(i); if info.used_registers().iter().any(|r| r.register().full_register() == Register::RCX) || info.used_memory().iter().any(|m| [m.base().full_register(), m.index().full_register()].contains(&Register::RCX)) || self.gp.contains(&Register::RCX) { return Ok(None) }
        let s = self.gp.len() as i64; self.gp.push(Register::RCX); self.log.0.push(1); self.i(Instruction::with2(Code::Mov_rm64_r64, gs(GPR + 8 + 8 * s), Register::RCX))?; Ok(Some(Register::RCX))
    }
    /// Close a lowering that jumps to `slow` for operands it does not handle: there the model executes the instruction.
    fn ask(&mut self, i: &Instruction, slow: &mut CodeLabel, end: &mut CodeLabel) -> E {
        self.a.jmp(*end)?; self.a.set_label(slow)?; self.a.nop()?; let keep = self.gp.clone(); self.asked = true; self.unborrow()?; self.mark(mark::OUT)?; if self.soft && crate::soft::covers(i) { let r = self.call_soft(i)?; self.recs.push(r) } else { self.same(i)? } self.mark(mark::BACK)?; self.reborrow(&keep)?; self.a.set_label(end)?; self.a.nop()
    }
    /// Give borrowed registers back without forgetting them, so that the original instruction can run (and trap) in the true state.
    fn unborrow(&mut self) -> E { for (s, r) in self.gp.clone().into_iter().enumerate() { self.i(Instruction::with2(Code::Mov_r64_rm64, r, gs(GPR + 8 + 8 * s as i64)))? } Ok(()) }
    /// Borrow them again: `done` will put back what is saved now.
    fn reborrow(&mut self, k: &[Register]) -> E { for (s, r) in k.iter().enumerate() { self.i(Instruction::with2(Code::Mov_rm64_r64, gs(GPR + 8 + 8 * s as i64), *r))? } Ok(()) }
    /// Install the instruction's embedded rounding mode, if it has one, and remember to undo it.
    fn round_in(&mut self, i: &Instruction) -> Result<bool, IcedError> { let g = if i.rounding_control() == iced_x86::RoundingControl::None { None } else { Some(self.gpr(i)?) }; self.round_with(i, g) }
    fn round_with(&mut self, i: &Instruction, g: Option<Register>) -> Result<bool, IcedError> {
        use iced_x86::RoundingControl as RC; let rc = match i.rounding_control() { RC::None => return Ok(false), RC::RoundToNearest => 0u32, RC::RoundDown => 0x20, RC::RoundUp => 0x40, _ => 0x60 }; let g = g.unwrap();
        self.i(Instruction::with1(Code::VEX_Vstmxcsr_m32, gs(BUF + 160)))?; self.i(Instruction::with2(Code::Mov_r32_rm32, g.full_register32(), gs(BUF + 160)))?; self.i(Instruction::with2(Code::Mov_rm32_r32, gs(BUF + 164), g.full_register32()))?; self.a.lea(rsp, rsp - 128)?; self.a.pushfq()?; self.i(Instruction::with2(Code::And_rm8_imm8, gs(BUF + 165), 0x9fu32))?; if rc != 0 { self.i(Instruction::with2(Code::Or_rm8_imm8, gs(BUF + 165), rc))? } self.a.popfq()?; self.a.lea(rsp, rsp + 128)?; self.i(Instruction::with1(Code::VEX_Vldmxcsr_m32, gs(BUF + 164)))?; Ok(true)
    }
    fn round_out(&mut self, was: bool) -> E { if was { self.i(Instruction::with1(Code::VEX_Vldmxcsr_m32, gs(BUF + 160)))? } Ok(()) }
    /// A scratch register that is not among `busy`.
    fn pick(&self, _i: &Instruction, busy: &[Register], t: &[Register]) -> Register { *t.iter().find(|r| !busy.contains(r)).unwrap() }

    /// Undo bookkeeping when a lowering gives up before emitting anything that matters: borrowed registers are simply put back.
    fn undo(&mut self) { }

    /// Results of half 0 must not be written before half 1 has read its sources, unless they cannot overlap: slots and real registers are disjoint between halves, so writing at once is safe.
    fn hold(&mut self, i: &Instruction, h: usize, r: Register, es: usize, t: Register) -> E { self.put(i, h, r, es, t) }
    fn commit(&mut self, _i: &Instruction, _halves: usize) -> Result<bool, IcedError> { Ok(true) }

    /// d = f(a, b, c) for any three-input truth table (bit index = a<<2 | b<<1 | c).
    fn logic3(&mut self, f: u8, a: Register, b: Register, c: Register, d: Register, u: Register) -> E {
        use Code::{VEX_Vpand_ymm_ymm_ymmm256 as AND, VEX_Vpandn_ymm_ymm_ymmm256 as ANDN, VEX_Vpcmpeqd_ymm_ymm_ymmm256 as EQ, VEX_Vpor_ymm_ymm_ymmm256 as OR, VEX_Vpxor_ymm_ymm_ymmm256 as XOR};
        match f { 0x96 => { self.i3(XOR, d, a, b)?; return self.i3(XOR, d, d, c) } 0xfe => { self.i3(OR, d, a, b)?; return self.i3(OR, d, d, c) } 0x80 => { self.i3(AND, d, a, b)?; return self.i3(AND, d, d, c) } 0xff => return self.i3(EQ, d, d, d), 0 => return self.i3(XOR, d, d, d), _ => {} }
        // g(b, c) for a 4-bit table, into r
        let g = |s: &mut Self, t: u8, r: Register| -> E { let not = |s: &mut Self| -> E { let o = s.pool.at([0xff; 32]); s.i3(XOR, r, r, rip(o)) };
            match t & 15 { 0 => s.i3(XOR, r, r, r), 15 => s.i3(EQ, r, r, r), 8 => s.i3(AND, r, b, c), 14 => s.i3(OR, r, b, c), 6 => s.i3(XOR, r, b, c), 12 => s.ld(r, b), 10 => s.ld(r, c), 2 => s.i3(ANDN, r, b, c), 4 => s.i3(ANDN, r, c, b), 7 => { s.i3(AND, r, b, c)?; not(s) } 1 => { s.i3(OR, r, b, c)?; not(s) } 9 => { s.i3(XOR, r, b, c)?; not(s) } 3 => { s.ld(r, b)?; not(s) } 5 => { s.ld(r, c)?; not(s) } 13 => { s.i3(ANDN, r, b, c)?; not(s) } _ => { s.i3(ANDN, r, c, b)?; not(s) } } };
        let (f1, f0) = (f >> 4, f & 15); if f1 == f0 { return g(self, f1, d) } if f1 == (!f0 & 15) { g(self, f0, d)?; return self.i3(XOR, d, d, a) }
        if f0 == 0 { g(self, f1, d)?; return self.i3(AND, d, d, a) } if f1 == 0 { g(self, f0, d)?; return self.i3(ANDN, d, a, d) } if f1 == 15 { g(self, f0, d)?; return self.i3(OR, d, d, a) }
        g(self, f1, d)?; self.i3(AND, d, d, a)?; g(self, f0, u)?; self.i3(ANDN, u, a, u)?; self.i3(OR, d, d, u)
    }

    fn compare(&mut self, i: &Instruction, vl: usize, halves: usize) -> Result<bool, IcedError> {
        use Mnemonic::*; let m = i.mnemonic(); let nm = format!("{m:?}"); let fp = matches!(m, Vcmpps | Vcmppd); let es: usize = match nm.as_bytes()[nm.len() - 1] { b'b' => 1, b'w' => 2, b'd' if m != Vcmppd => 4, b's' => 4, _ => 8 };
        // A masked load must not fault on elements that are masked off. This one may; the supervisor then rewinds (see `Back`) and redoes it in software.
        // General registers are borrowed before the first load: if that faults, they must have been saved.
        let join = halves == 2 && es < 8; let g0 = self.gpr(i)?; let g1 = if halves == 2 && !join { self.gpr(i)? } else { g0 }; let bits_in = x(self.take(i, 1)?[0].number()); let t = if fp { self.take_early(i, 5, None)? } else { self.take(i, 4)? }; let (e0, e1) = (g0.full_register32(), g1.full_register32());
        use Code::*; let eq = [VEX_Vpcmpeqb_ymm_ymm_ymmm256, VEX_Vpcmpeqw_ymm_ymm_ymmm256, VEX_Vpcmpeqd_ymm_ymm_ymmm256, VEX_Vpcmpeqq_ymm_ymm_ymmm256][es.trailing_zeros() as usize]; let gt = [VEX_Vpcmpgtb_ymm_ymm_ymmm256, VEX_Vpcmpgtw_ymm_ymm_ymmm256, VEX_Vpcmpgtd_ymm_ymm_ymmm256, VEX_Vpcmpgtq_ymm_ymm_ymmm256][es.trailing_zeros() as usize];
        // predicate 0 eq 1 lt 2 le 3 false 4 ne 5 ge 6 gt 7 true; `test` compares a&b with zero
        let test = nm.starts_with("Vptest"); let uns = nm.starts_with("Vpcmpu"); let p = if nm.starts_with("Vpcmpeq") { 0 } else if nm.starts_with("Vpcmpgt") { 6 } else if nm.starts_with("Vptestm") { 4 } else if nm.starts_with("Vptestnm") { 0 } else { i.immediate8() & 7 }; let bits = (vl / es) as u32; let mut inv = false;
        for h in 0..halves {
            let a = self.reg(i, 1, h, t[0])?; let b = self.reg(i, 2, h, t[1])?; let r = t[2];
            if fp {
                let (a, b) = if i.op_mask() != Register::None { self.mask(i.op_mask().number(), es, h, t[4])?; self.calm(t[0], t[4], a, None)?; self.calm(t[1], t[4], b, None)?; (t[0], t[1]) } else { (a, b) }; let small = vl == 16; let sz = |r: Register| if small { x(r.number()) } else { r };
                self.i(Instruction::with4(match (es, small) { (4, false) => VEX_Vcmpps_ymm_ymm_ymmm256_imm8, (4, _) => VEX_Vcmpps_xmm_xmm_xmmm128_imm8, (_, false) => VEX_Vcmppd_ymm_ymm_ymmm256_imm8, _ => VEX_Vcmppd_xmm_xmm_xmmm128_imm8 }, sz(r), sz(a), sz(b), i.immediate8() as u32))? }
            else if test { self.i3(VEX_Vpand_ymm_ymm_ymmm256, r, a, b)?; self.i3(VEX_Vpxor_ymm_ymm_ymmm256, t[3], t[3], t[3])?; self.i3(eq, r, r, t[3])?; inv = p == 4 }
            else { let (mut a, mut b) = (a, b); if uns && !matches!(p, 0 | 3 | 4 | 7) { let c = self.pool.at(match es { 1 => [0x80; 32], 2 => c16(|_| 0x8000), 4 => c32(|_| 1 << 31), _ => c64(|_| 1 << 63) }); self.i3(VEX_Vpxor_ymm_ymm_ymmm256, t[2], a, rip(c))?; self.i3(VEX_Vpxor_ymm_ymm_ymmm256, t[3], b, rip(c))?; (a, b) = (t[2], t[3]) }
                match p { 0 => self.i3(eq, r, a, b)?, 4 => { self.i3(eq, r, a, b)?; inv = true } 6 => self.i3(gt, r, a, b)?, 2 => { self.i3(gt, r, a, b)?; inv = true } 1 => self.i3(gt, r, b, a)?, 5 => { self.i3(gt, r, b, a)?; inv = true } 3 => self.i3(VEX_Vpxor_ymm_ymm_ymmm256, r, r, r)?, _ => self.i3(eq, r, r, r)? } }
            let e = if h == 0 { e0 } else { e1 };
            match es { 1 => self.i(Instruction::with2(VEX_Vpmovmskb_r32_ymm, e, r))?, 4 => self.i(Instruction::with2(VEX_Vmovmskps_r32_ymm, e, r))?, 8 => self.i(Instruction::with2(VEX_Vmovmskpd_r32_ymm, e, r))?,
                _ => { self.i3(VEX_Vpxor_ymm_ymm_ymmm256, t[3], t[3], t[3])?; self.i3(VEX_Vpacksswb_ymm_ymm_ymmm256, r, r, t[3])?; self.i(Instruction::with3(VEX_Vpermq_ymm_ymmm256_imm8, r, r, 0xd8u32))?; self.i(Instruction::with2(VEX_Vpmovmskb_r32_ymm, e, r))? } }
            // one general register is enough: the bits of the halves meet in a vector register
            if join { if h == 0 { self.i(Instruction::with2(VEX_Vmovd_xmm_rm32, bits_in, e0))? } else { self.i(Instruction::with4(match es { 4 => VEX_Vpinsrb_xmm_xmm_r32m8_imm8, 2 => VEX_Vpinsrw_xmm_xmm_r32m16_imm8, _ => VEX_Vpinsrd_xmm_xmm_rm32_imm8 }, bits_in, bits_in, e0, 1u32))? } }
        }
        let half_bits = 32 / es as u32; if halves == 2 && !join { self.i(Instruction::with3(VEX_Rorx_r64_rm64_imm8, g1, g1, 64 - half_bits))?; self.i(Instruction::with2(Lea_r64_m, g0, MemoryOperand::with_base_index(g0, g1)))? }
        // Keep `bits` bits, invert if needed, apply the writemask: done on vector registers, because integer logic would change the flags.
        let w = if join { bits_in } else { let w = x(t[0].number()); self.i(Instruction::with2(VEX_Vmovq_xmm_rm64, w, g0))?; w }; let full = if bits == 64 { !0u64 } else { (1 << bits) - 1 };
        if inv { let c = self.pool.at(c64(|j| if j == 0 { full } else { 0 })); self.i3(VEX_Vpxor_xmm_xmm_xmmm128, w, w, rip(c))? } if vl < 32 { let c = self.pool.at(c64(|j| if j == 0 { full } else { 0 })); self.i3(VEX_Vpand_xmm_xmm_xmmm128, w, w, rip(c))? }
        if i.op_mask() != Register::None { self.i3(VEX_Vpand_xmm_xmm_xmmm128, w, w, gs(K + 8 * i.op_mask().number() as i64))? }
        self.i(Instruction::with2(VEX_Vmovq_xmmm64_xmm, gs(K + 8 * i.op0_register().number() as i64), w))?; Ok(true)
    }

    fn opmask(&mut self, i: &Instruction) -> Result<bool, IcedError> {
        use Code::*; use Mnemonic::*; let m = i.mnemonic(); let nm = format!("{m:?}"); let k = |r: Register| gs(K + 8 * r.number() as i64);
        let bits = match nm.as_bytes()[nm.len() - 1] { b'b' => 8u32, b'w' => 16, b'd' => 32, _ => 64 }; let full = if bits == 64 { !0u64 } else { (1 << bits) - 1 }; let keep = c64(|j| if j == 0 { full } else { 0 });
        // A vector register for a few mask bits costs a spill and a reload where the function uses them all: then general registers.
        let tight = self.low.is_empty();
        match m {
            Kmovb | Kmovw | Kmovd | Kmovq => {
                let (d, s) = (i.op0_kind(), i.op1_kind());
                if d == OpKind::Register && i.op0_register().is_gpr() { let (g, s) = (i.op0_register(), k(i.op1_register())); return self.i(match bits { 8 => Instruction::with2(Movzx_r32_rm8, g, s), 16 => Instruction::with2(Movzx_r32_rm16, g, s), 32 => Instruction::with2(Mov_r32_rm32, g, s), _ => Instruction::with2(Mov_r64_rm64, g, s) }).map(|_| true) }
                if s == OpKind::Register && i.op1_register().is_gpr() && bits >= 32 { // the high half of the slot must be cleared for kmovd
                    let (g, d) = (i.op1_register(), i.op0_register().number() as i64 * 8 + K); if bits == 64 { self.i(Instruction::with2(Mov_rm64_r64, gs(d), g))? } else { let t = self.take(i, 1)?; let w = x(t[0].number()); self.i(Instruction::with2(VEX_Vmovd_xmm_rm32, w, g))?; self.i(Instruction::with2(VEX_Vmovq_xmmm64_xmm, gs(d), w))? } return Ok(true) }
                let g = self.gpr(i)?; let e = g.full_register32();
                if d == OpKind::Memory { self.i(Instruction::with2(Mov_r64_rm64, g, k(i.op1_register())))?; let mm = mem(i, 0).unwrap(); self.i(match bits { 8 => { if !matches!(g, Register::RAX | Register::RCX | Register::RDX) { return Ok(false) } Instruction::with2(Mov_rm8_r8, mm, Register::AL + (g.number() as u32)) } 16 => Instruction::with2(Mov_rm16_r16, mm, Register::AX + g.number() as u32), 32 => Instruction::with2(Mov_rm32_r32, mm, e), _ => Instruction::with2(Mov_rm64_r64, mm, g) })?; return Ok(true) }
                let src: Src = if s == OpKind::Memory { mem(i, 0).unwrap().into() } else if i.op1_register().is_k() { k(i.op1_register()).into() } else { i.op1_register().into() };
                match (bits, src) { (8, Src::M(q)) => self.i(Instruction::with2(Movzx_r32_rm8, e, q))?, (16, Src::M(q)) => self.i(Instruction::with2(Movzx_r32_rm16, e, q))?, (32, Src::M(q)) => self.i(Instruction::with2(Mov_r32_rm32, e, q))?, (_, Src::M(q)) => self.i(Instruction::with2(Mov_r64_rm64, g, q))?,
                    (16, Src::R(r)) => self.i(Instruction::with2(Movzx_r32_rm16, e, Register::AX + r.number() as u32))?, (_, Src::R(r)) => self.i(Instruction::with2(Movzx_r32_rm8, e, if r.number() < 4 { Register::AL + r.number() as u32 } else { [Register::SPL, Register::BPL, Register::SIL, Register::DIL, Register::R8L, Register::R9L, Register::R10L, Register::R11L, Register::R12L, Register::R13L, Register::R14L, Register::R15L][r.number() - 4] }))? }
                self.i(Instruction::with2(Mov_rm64_r64, k(i.op0_register()), g))?; Ok(true)
            }
            // whatever the register holds: zero, and all ones
            Kxorb | Kxorw | Kxord | Kxorq | Kandnb | Kandnw | Kandnd | Kandnq if i.op1_register() == i.op2_register() => { self.i(Instruction::with2(Mov_rm64_imm32, k(i.op0_register()), 0))?; Ok(true) }
            Kxnorb | Kxnorw | Kxnorq if i.op1_register() == i.op2_register() => { self.i(Instruction::with2(Mov_rm64_imm32, k(i.op0_register()), full as i32))?; Ok(true) }
            // `not` leaves the flags alone, the others do not
            Kandb | Kandw | Kandd | Kandq | Korb | Korw | Kord | Korq | Kxorb | Kxorw | Kxord | Kxorq | Kxnorb | Kxnorw | Kxnord | Kxnorq | Kandnb | Kandnw | Kandnd | Kandnq | Knotb | Knotw | Knotd | Knotq if tight && (self.dead || nm.starts_with("Knot")) => {
                let g = self.gpr(i)?; self.i(Instruction::with2(Mov_r64_rm64, g, k(i.op1_register())))?; if nm.starts_with("Knot") || nm.starts_with("Kandn") { self.i(Instruction::with1(Not_rm64, g))? }
                if !nm.starts_with("Knot") { let c = if nm.starts_with("Kand") { And_r64_rm64 } else if nm.starts_with("Kor") { Or_r64_rm64 } else { Xor_r64_rm64 }; self.i(Instruction::with2(c, g, k(i.op2_register())))?; if nm.starts_with("Kxnor") { self.i(Instruction::with1(Not_rm64, g))? } }
                self.narrow_gpr(g, bits)?; self.i(Instruction::with2(Mov_rm64_r64, k(i.op0_register()), g))?; Ok(true)
            }
            Kandb | Kandw | Kandd | Kandq | Korb | Korw | Kord | Korq | Kxorb | Kxorw | Kxord | Kxorq | Kxnorb | Kxnorw | Kxnord | Kxnorq | Kandnb | Kandnw | Kandnd | Kandnq | Knotb | Knotw | Knotd | Knotq => {
                let t = self.take(i, 1)?; let w = x(t[0].number()); self.i(Instruction::with2(VEX_Vmovq_xmm_xmmm64, w, k(i.op1_register())))?; let c = if nm.starts_with("Kandn") { VEX_Vpandn_xmm_xmm_xmmm128 } else if nm.starts_with("Kand") { VEX_Vpand_xmm_xmm_xmmm128 } else if nm.starts_with("Kor") { VEX_Vpor_xmm_xmm_xmmm128 } else { VEX_Vpxor_xmm_xmm_xmmm128 };
                if !nm.starts_with("Knot") { self.i3(c, w, w, k(i.op2_register()))? } let kc = self.pool.at(keep); if nm.starts_with("Knot") || nm.starts_with("Kxnor") { self.i3(VEX_Vpxor_xmm_xmm_xmmm128, w, w, rip(kc))? } self.i3(VEX_Vpand_xmm_xmm_xmmm128, w, w, rip(kc))?; self.i(Instruction::with2(VEX_Vmovq_xmmm64_xmm, k(i.op0_register()), w))?; Ok(true)
            }
            Kshiftlb | Kshiftlw | Kshiftld | Kshiftlq | Kshiftrb | Kshiftrw | Kshiftrd | Kshiftrq if i.immediate8() as u32 >= bits => { self.i(Instruction::with2(Mov_rm64_imm32, k(i.op0_register()), 0))?; Ok(true) }
            // `shlx` and `shrx` leave the flags alone
            Kshiftlb | Kshiftlw | Kshiftld | Kshiftlq | Kshiftrb | Kshiftrw | Kshiftrd | Kshiftrq if tight => {
                let g = self.gpr(i)?; let c = self.gpr(i)?; self.load_mask(g, k(i.op1_register()), bits)?; self.i(Instruction::with2(Mov_r32_imm32, c.full_register32(), i.immediate8() as u32))?;
                self.i(Instruction::with3(if nm.starts_with("Kshiftl") { VEX_Shlx_r64_rm64_r64 } else { VEX_Shrx_r64_rm64_r64 }, g, g, c))?; self.narrow_gpr(g, bits)?; self.i(Instruction::with2(Mov_rm64_r64, k(i.op0_register()), g))?; Ok(true)
            }
            Kshiftlb | Kshiftlw | Kshiftld | Kshiftlq | Kshiftrb | Kshiftrw | Kshiftrd | Kshiftrq => {
                let t = self.take(i, 1)?; let w = x(t[0].number()); let kc = self.pool.at(keep); let n = i.immediate8() as u32; self.i(Instruction::with2(VEX_Vmovq_xmm_xmmm64, w, k(i.op1_register())))?; self.i3(VEX_Vpand_xmm_xmm_xmmm128, w, w, rip(kc))?; self.i(Instruction::with3(if nm.starts_with("Kshiftl") { VEX_Vpsllq_xmm_xmm_imm8 } else { VEX_Vpsrlq_xmm_xmm_imm8 }, w, w, n))?; self.i3(VEX_Vpand_xmm_xmm_xmmm128, w, w, rip(kc))?; self.i(Instruction::with2(VEX_Vmovq_xmmm64_xmm, k(i.op0_register()), w))?; Ok(true)
            }
            // the two parts do not overlap, so `lea` adds them
            Kunpckbw | Kunpckwd | Kunpckdq if tight => {
                let n = bits / 2; let g = self.gpr(i)?; let c = self.gpr(i)?; self.load_mask(g, k(i.op1_register()), n)?; self.i(Instruction::with3(VEX_Rorx_r64_rm64_imm8, g, g, 64 - n))?; self.load_mask(c, k(i.op2_register()), n)?;
                self.i(Instruction::with2(Lea_r64_m, g, MemoryOperand::with_base_index(g, c)))?; self.i(Instruction::with2(Mov_rm64_r64, k(i.op0_register()), g))?; Ok(true)
            }
            Kunpckbw | Kunpckwd | Kunpckdq => {
                let n = bits / 2; let lo = self.pool.at(c64(|j| if j == 0 { (1 << n) - 1 } else { 0 })); let t = self.take(i, 2)?; let (w, v) = (x(t[0].number()), x(t[1].number())); self.i(Instruction::with2(VEX_Vmovq_xmm_xmmm64, w, k(i.op1_register())))?; self.i3(VEX_Vpand_xmm_xmm_xmmm128, w, w, rip(lo))?; self.i(Instruction::with3(VEX_Vpsllq_xmm_xmm_imm8, w, w, n))?; self.i(Instruction::with2(VEX_Vmovq_xmm_xmmm64, v, k(i.op2_register())))?; self.i3(VEX_Vpand_xmm_xmm_xmmm128, v, v, rip(lo))?; self.i3(VEX_Vpor_xmm_xmm_xmmm128, w, w, v)?; self.i(Instruction::with2(VEX_Vmovq_xmmm64_xmm, k(i.op0_register()), w))?; Ok(true)
            }
            Kortestb | Kortestw | Kortestd | Kortestq => {
                // ZF = (a|b == 0), CF = (a|b == all ones), the other status flags are cleared.
                // rax is the first scratch register handed out here, because kortest itself uses no general register.
                let ra = self.gpr(i)?; assert_eq!(ra, Register::RAX); let g0 = self.gpr(i)?; let g1 = self.gpr(i)?; let (e0, e1) = (g0.full_register32(), g1.full_register32());
                let ld = |r: Register, e: Register, q: MemoryOperand| match bits { 8 => Instruction::with2(Movzx_r32_rm8, e, q), 16 => Instruction::with2(Movzx_r32_rm16, e, q), 32 => Instruction::with2(Mov_r32_rm32, e, q), _ => Instruction::with2(Mov_r64_rm64, r, q) };
                self.i(ld(g0, e0, k(i.op0_register())))?; if i.op0_register() != i.op1_register() { self.i(ld(g1, e1, k(i.op1_register())))?; self.i(Instruction::with2(Or_r64_rm64, g0, g1))? }
                self.i(Instruction::with2(Xor_r32_rm32, Register::EAX, Register::EAX))?; if bits == 64 { self.i(Instruction::with2(Cmp_rm64_imm8, g0, -1))? } else if bits == 32 { self.i(Instruction::with2(Cmp_rm32_imm8, e0, -1))? } else { self.i(Instruction::with2(Cmp_rm32_imm32, e0, full as u32))? } self.i(Instruction::with1(Sete_rm8, Register::AL))?;
                self.i(Instruction::with2(Test_rm64_r64, g0, g0))?; self.i(Instruction::with1(Sete_rm8, Register::AH))?; self.i(Instruction::with2(Shl_rm8_imm8, Register::AH, 6u32))?; self.i(Instruction::with2(Or_r8_rm8, Register::AH, Register::AL))?; self.i(Ok(Instruction::with(Code::Sahf)))?; Ok(true)
            }
            _ => Ok(false),
        }
    }
}

impl Gen<'_> {
    /// The low `bits` of a general register, the rest zero. Flags are left alone.
    fn narrow_gpr(&mut self, g: Register, bits: u32) -> E {
        use Code::*; let e = g.full_register32(); match bits { 8 => self.i(Instruction::with2(Movzx_r32_rm8, e, low8(g))), 16 => self.i(Instruction::with2(Movzx_r32_rm16, e, Register::AX + g.number() as u32)), 32 => self.i(Instruction::with2(Mov_r32_rm32, e, e)), _ => Ok(()) }
    }
    /// The same of a mask register's slot.
    fn load_mask(&mut self, g: Register, q: MemoryOperand, bits: u32) -> E {
        use Code::*; let e = g.full_register32(); match bits { 8 => self.i(Instruction::with2(Movzx_r32_rm8, e, q)), 16 => self.i(Instruction::with2(Movzx_r32_rm16, e, q)), 32 => self.i(Instruction::with2(Mov_r32_rm32, e, q)), _ => self.i(Instruction::with2(Mov_r64_rm64, g, q)) }
    }
}

fn low8(r: Register) -> Register { match r { Register::RAX => Register::AL, Register::RCX => Register::CL, Register::RDX => Register::DL, Register::RBX => Register::BL, Register::RSI => Register::SIL, Register::RDI => Register::DIL, _ => Register::R8L + (r.number() as u32 - 8) } }
fn half(r: usize, h: usize) -> i64 { if r < 16 { UP + 32 * r as i64 } else { HI + 64 * (r as i64 - 16) + 32 * h as i64 } }

/// `lea` computes an address without the base of a segment. What is accessed through such a register needs the prefix again.
fn in_segment(seg: Register, mut m: MemoryOperand) -> MemoryOperand { m.segment_prefix = seg; m }

#[derive(Clone, Copy)]
enum Src { R(Register), M(MemoryOperand) }
impl From<Register> for Src { fn from(r: Register) -> Self { Src::R(r) } }
impl From<MemoryOperand> for Src { fn from(m: MemoryOperand) -> Self { Src::M(m) } }

/// The instruction's memory operand moved by `off` bytes.
fn mem(i: &Instruction, off: i64) -> Option<MemoryOperand> {
    if i.is_ip_rel_memory_operand() { return Some(MemoryOperand::with_base_displ(Register::RIP, i.ip_rel_memory_address().wrapping_add_signed(off) as i64)) }
    let short = i.memory_base().is_gpr32() || i.memory_index().is_gpr32(); let d = if short { i.memory_displacement32() as i32 as i64 } else { i.memory_displacement64() as i64 } + off; if d != d as i32 as i64 { return None }
    let size = if i.memory_base() == Register::None && i.memory_index() == Register::None { 8 } else if d == 0 && i.memory_base() != Register::None && !matches!(i.memory_base(), Register::RBP | Register::R13) { 0 } else { 1 };
    Some(MemoryOperand::new(i.memory_base(), i.memory_index(), i.memory_index_scale(), d, size, false, if i.segment_prefix() == Register::None { Register::None } else { i.segment_prefix() }))
}
