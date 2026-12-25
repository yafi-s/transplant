//! Adversarial test of the translator: random functions, entered and left in every way the supervisor can produce, compared state by
//! state with the hardware-checked model.
//!
//! usage: seqtest SEED COUNT [FIRST]     run COUNT random programs (each is a function of SEED and its index)
//!        seqtest replay LINE            run one program printed by an earlier failure
//!        seqtest regress                run the recorded programs in tests/seq.txt
//!
//! A program is a few functions. Function 0 plays code that is never translated; others are translated, or are untranslated helpers.
//! First the reference steps the whole program: the model for AVX-512 instructions, everything else executed by this CPU one
//! instruction at a time on the lower halves, plus the architectural rule for the upper halves (a VEX write clears them, a legacy SSE
//! write keeps them). Then the same program runs through `translate`. The original code is all breakpoints, so whenever control
//! leaves translated code the test sees it, compares the complete state with the reference at that instruction, and goes on as
//! `trace.rs` would. The supervisor's handling of traps and faults is replayed here line for line.
//!
//! The state includes the exception flags in MXCSR. An instruction that faults on memory leaves them as they were: page faults are precise,
//! so nothing of the abandoned attempt may show, neither when the fault is delivered nor after the instruction has been repeated.
//! (hwtest with HWTEST_FAULTS=1 counts the forms for which a real CPU does otherwise.)
//!
//! Two things untranslated code can do are invisible to the translator by design: a VEX write that leaves the lower half as it was,
//! and an SSE write that changes it under a non-zero upper half. The reference skips such instructions (on both sides) and counts them.
use iced_x86::*;
use std::arch::global_asm;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use transplant::xlate::{self, area, Back, Pool};
use transplant::{approx, foreign, interp, needs_avx512, soft, state::*};

// ---- address space: everything at fixed places below 2 GB, so a program is the same bytes in every run ----
const ORIG: u64 = 0x2000_0000; // original code, one 4 KB slot per function, filled with int3
const SLOT: u64 = 0x1000;
const END: u64 = ORIG + 0xf000; // where function 0 returns to
const JIT: u64 = 0x2100_0000;
const JIT_SIZE: u64 = 1 << 20;
const STEP: u64 = 0x2200_0000; // one instruction at a time, followed by a jump back
const DATA: u64 = 0x2300_1000; // one page of data and one of stack, with inaccessible pages around them
const STACK: u64 = 0x2300_3000;
const AREA: u64 = 0x2400_0000;
const PAGE: u64 = 4096;
const GATE: u64 = STEP + 0x1f000; // stands for the entry of the in-program model when the test wants to look at every call

global_asm!(
    ".globl seq_enter", "seq_enter:",
    "push rbx; push rbp; push r12; push r13; push r14; push r15",
    "mov [rip + SQ_RSP], rsp; mov [rip + SQ_CPU], rdi; mov [rip + SQ_TARGET], rsi; stmxcsr [rip + SQ_MXCSR]; ldmxcsr [rdi + {MX}]",
    ".irp i,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15", "vmovups ymm\\i, [rdi + 64*\\i]", ".endr", "push qword ptr [rdi + {FL}]; popfq",
    "mov rax,[rdi+{G}+0]; mov rcx,[rdi+{G}+8]; mov rdx,[rdi+{G}+16]; mov rbx,[rdi+{G}+24]; mov rsp,[rdi+{G}+32]; mov rbp,[rdi+{G}+40]; mov rsi,[rdi+{G}+48]",
    "mov r8,[rdi+{G}+64]; mov r9,[rdi+{G}+72]; mov r10,[rdi+{G}+80]; mov r11,[rdi+{G}+88]; mov r12,[rdi+{G}+96]; mov r13,[rdi+{G}+104]; mov r14,[rdi+{G}+112]; mov r15,[rdi+{G}+120]; mov rdi,[rdi+{G}+56]",
    "jmp qword ptr [rip + SQ_TARGET]",
    ".globl seq_exit", "seq_exit:", "mov [rip + SQ_TMP], rdi; mov rdi, [rip + SQ_CPU]",
    "mov [rdi+{G}+0],rax; mov [rdi+{G}+8],rcx; mov [rdi+{G}+16],rdx; mov [rdi+{G}+24],rbx; mov [rdi+{G}+32],rsp; mov [rdi+{G}+40],rbp; mov [rdi+{G}+48],rsi; mov rsp, [rip + SQ_RSP]",
    "mov [rdi+{G}+64],r8; mov [rdi+{G}+72],r9; mov [rdi+{G}+80],r10; mov [rdi+{G}+88],r11; mov [rdi+{G}+96],r12; mov [rdi+{G}+104],r13; mov [rdi+{G}+112],r14; mov [rdi+{G}+120],r15; mov rax,[rip + SQ_TMP]; mov [rdi+{G}+56],rax",
    "pushfq; pop qword ptr [rdi + {FL}]; cld", ".irp i,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15", "vmovups [rdi + 64*\\i], ymm\\i", ".endr", "stmxcsr [rdi + {MX}]; xor eax, eax",
    ".globl seq_out", "seq_out:", "ldmxcsr [rip + SQ_MXCSR]; vzeroupper; pop r15; pop r14; pop r13; pop r12; pop rbp; pop rbx; ret",
    ".bss", ".balign 8", ".globl SQ_RSP", "SQ_RSP: .quad 0", "SQ_CPU: .quad 0", "SQ_TARGET: .quad 0", "SQ_TMP: .quad 0", "SQ_MXCSR: .quad 0", ".text",
    G = const std::mem::offset_of!(Cpu, gpr), FL = const std::mem::offset_of!(Cpu, rflags), MX = const std::mem::offset_of!(Cpu, mxcsr),
);
extern "C" { fn seq_enter(c: *mut Cpu, at: u64) -> i32; fn seq_exit(); fn seq_out(); static SQ_RSP: u64; }

/// Registers at the last signal, and bookkeeping for the watchdog.
static mut CTX: ([i64; 23], [u8; 832]) = ([0; 23], [0; 832]); static mut GUEST: bool = false; static mut TICKS: u32 = 0; static mut NOW: (u64, u64) = (0, 0);
/// Single steps through translated code: whether we do that, the places to stop at (sorted), one of them to pass by the next time, the instruction
/// that is being executed, and where the model is to return to while it runs without steps.
struct Walk { on: bool, at: *const u64, n: usize, skip: u64, now: u64, back: u64 }
static mut WALK: Walk = Walk { on: false, at: std::ptr::null(), n: 0, skip: 0, now: 0, back: 0 };
const TF: i64 = 0x100; /// what `walk` returns at one of the places
const ARRIVED: i32 = 99;
/// A trap while walking. True if the program is to go on.
unsafe fn walked(m: &mut libc::mcontext_t, code: i32, sig: &mut i32) -> bool {
    let w = &mut *(&raw mut WALK); let (ip, fl) = (libc::REG_RIP as usize, libc::REG_EFL as usize); let slot = (AREA + area::S_RET as u64) as *mut u64; let entry = soft::transplant_soft_entry as *const () as u64; let stop = entry + soft::Blob::stop();
    if *sig == libc::SIGTRAP {
        let rip = m.gregs[ip] as u64;
        if code == 2 { // TRAP_TRACE: one instruction is done. `pushfq` has saved our flag, and `popfq` has cleared it
            if w.now != 0 && *(w.now as *const u8) == 0x9c { *(m.gregs[libc::REG_RSP as usize] as *mut u64) &= !(TF as u64) } w.now = rip;
            if rip == entry { w.back = *slot; *slot = stop; m.gregs[fl] &= !TF; return true }
        } else if w.back != 0 && rip == stop + 1 { *slot = w.back; w.now = w.back; m.gregs[ip] = w.back as i64; w.back = 0 }
        if code == 2 || rip == stop + 1 && w.now == m.gregs[ip] as u64 {
            let rip = m.gregs[ip] as u64; let here = std::slice::from_raw_parts(w.at, w.n).binary_search(&rip).is_ok(); if !here || w.skip == rip { if here { w.skip = 0 } m.gregs[fl] |= TF; return true } *sig = ARRIVED }
    }
    if w.back != 0 { *slot = w.back; w.back = 0 } m.gregs[fl] &= !TF; false
}
/// `enter` with single steps. Stops at the places in `at`, but not at `skip` before anything else has been executed.
fn walk(c: &mut Cpu, to: u64, at: &[u64], skip: u64) -> i32 {
    unsafe { WALK = Walk { on: true, at: at.as_ptr(), n: at.len(), skip, now: 0, back: 0 }; c.rflags |= TF as u64; let s = enter(c, to); WALK.on = false; c.rflags &= !(TF as u64); s }
}
extern "C" fn on_signal(sig: i32, i: *mut libc::siginfo_t, u: *mut libc::c_void) {
    unsafe {
        let m = &mut (*(u as *mut libc::ucontext_t)).uc_mcontext; let mut sig = sig; if sig != libc::SIGALRM && GUEST && WALK.on && walked(m, (*i).si_code, &mut sig) { return }
        if sig == libc::SIGALRM { TICKS += 1; if TICKS < 5 || !GUEST { return } }
        if !GUEST { let s = format!("seqtest: signal {sig} outside guest code, program seed {} index {}\n", NOW.0, NOW.1); libc::write(2, s.as_ptr() as _, s.len()); libc::_exit(3) }
        GUEST = false; (*(&raw mut CTX)).0.copy_from_slice(&m.gregs[..23]); std::ptr::copy_nonoverlapping(*((&raw const *m as *const u8).add(23 * 8) as *const *const u8), (&raw mut CTX.1) as *mut u8, 832);
        m.gregs[libc::REG_RIP as usize] = seq_out as *const () as i64; m.gregs[libc::REG_RSP as usize] = SQ_RSP as i64; m.gregs[libc::REG_RAX as usize] = sig as i64; m.gregs[libc::REG_EFL as usize] = 0x202;
    }
}
/// Run from `at` with the registers in `c` (lower halves only) until the code jumps to `seq_exit` or a signal stops it. Returns the signal.
fn enter(c: &mut Cpu, at: u64) -> i32 {
    unsafe {
        (&raw mut GUEST).write_volatile(true); let s = seq_enter(c, at); (&raw mut GUEST).write_volatile(false); if s == 0 { return 0 }
        let (g, x) = &*(&raw const CTX); let order = [libc::REG_RAX, libc::REG_RCX, libc::REG_RDX, libc::REG_RBX, libc::REG_RSP, libc::REG_RBP, libc::REG_RSI, libc::REG_RDI, libc::REG_R8, libc::REG_R9, libc::REG_R10, libc::REG_R11, libc::REG_R12, libc::REG_R13, libc::REG_R14, libc::REG_R15];
        for (n, r) in order.iter().enumerate() { c.gpr[n] = g[*r as usize] as u64 } c.rip = g[libc::REG_RIP as usize] as u64; c.rflags = g[libc::REG_EFL as usize] as u64; c.mxcsr = u32::from_le_bytes(x[24..28].try_into().unwrap());
        let bv = x[512]; for n in 0..16 { let mut lo = [0u8; 32]; if bv & 2 != 0 { lo[..16].copy_from_slice(&x[160 + n * 16..][..16]) } if bv & 4 != 0 { lo[16..].copy_from_slice(&x[576 + n * 16..][..16]) } c.z[n][..32].copy_from_slice(&lo) }
        s
    }
}
fn setup() {
    unsafe {
        let map = |a: u64, n: u64, p: i32| { let r = libc::mmap(a as _, n as usize, p, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_FIXED_NOREPLACE, -1, 0); assert_eq!(r as u64, a, "address range is taken") };
        map(ORIG, 0x10000, 7); map(JIT, JIT_SIZE, 7); map(STEP, 0x20000, 7); map(DATA, PAGE, 3); map(STACK, PAGE, 3); for a in AROUND { map(a, PAGE, 0) } map(AREA, area::SIZE as u64, 3); std::ptr::write_bytes(ORIG as *mut u8, 0xcc, 0x10000); *(GATE as *mut u8) = 0xcc;
        libc::syscall(libc::SYS_arch_prctl, 0x1001, AREA); // ARCH_SET_GS
        let alt = Box::leak(vec![0u8; 1 << 16].into_boxed_slice()); let st = libc::stack_t { ss_sp: alt.as_mut_ptr() as _, ss_flags: 0, ss_size: alt.len() }; libc::sigaltstack(&st, std::ptr::null_mut());
        let mut a: libc::sigaction = std::mem::zeroed(); a.sa_sigaction = on_signal as extern "C" fn(i32, *mut libc::siginfo_t, *mut libc::c_void) as *const () as usize; a.sa_flags = libc::SA_SIGINFO | libc::SA_NODEFER | libc::SA_ONSTACK | libc::SA_RESTART;
        for s in [libc::SIGILL, libc::SIGSEGV, libc::SIGBUS, libc::SIGFPE, libc::SIGTRAP, libc::SIGALRM] { libc::sigaction(s, &a, std::ptr::null_mut()); }
        let t = libc::timeval { tv_sec: 1, tv_usec: 0 }; let it = libc::itimerval { it_interval: t, it_value: t }; libc::setitimer(libc::ITIMER_REAL, &it, std::ptr::null_mut());
    }
}

// ---- memory of the program ----
/// The data page and the stack page, and once they have been made accessible, the pages around them.
type Ram = Vec<u8>;
static mut OPEN: bool = false;
fn is_open() -> bool { unsafe { (&raw const OPEN).read() } }
const AROUND: [u64; 3] = [DATA - PAGE, DATA + PAGE, STACK + PAGE];
/// What a handler for SIGSEGV might do: make the inaccessible pages accessible.
fn open(on: bool) { if is_open() == on { return } unsafe { OPEN = on; for a in AROUND { libc::mprotect(a as _, PAGE as usize, if on { 3 } else { 0 }); if on { std::ptr::write_bytes(a as *mut u8, 0, PAGE as usize) } } } }
fn ram() -> Ram { let pages = |a: &[u64]| -> Ram { let mut v = vec![0u8; a.len() * 4096]; for (k, p) in a.iter().enumerate() { unsafe { std::ptr::copy_nonoverlapping(*p as *const u8, v.as_mut_ptr().add(k * 4096), 4096) } } v }; if is_open() { pages(&[DATA, STACK, AROUND[0], AROUND[1], AROUND[2]]) } else { pages(&[DATA, STACK]) } }
fn set_ram(b: &Ram) { for (k, p) in [DATA, STACK, AROUND[0], AROUND[1], AROUND[2]].iter().enumerate().take(b.len() / 4096) { unsafe { std::ptr::copy_nonoverlapping(b.as_ptr().add(k * 4096), *p as *mut u8, 4096) } } }
fn inside(a: u64, n: usize) -> bool { if is_open() { return a >= DATA - PAGE && a <= STACK + 2 * PAGE && n as u64 <= STACK + 2 * PAGE - a } [DATA, STACK].iter().any(|p| a >= *p && a <= p + PAGE && n as u64 <= p + PAGE - a) }
struct Checked;
impl Mem for Checked {
    fn read(&mut self, a: u64, b: &mut [u8]) -> Result<(), Fault> { if inside(a, b.len()) { Local.read(a, b) } else { Err(Fault(a)) } }
    fn write(&mut self, a: u64, b: &[u8]) -> Result<(), Fault> { if inside(a, b.len()) { Local.write(a, b) } else { Err(Fault(a)) } }
}
fn peek(a: u64) -> Option<u64> { let mut b = [0; 8]; Checked.read(a, &mut b).ok().map(|_| u64::from_le_bytes(b)) }

// ---- random numbers ----
#[derive(Clone)]
struct Rng(u64);
impl Rng {
    fn new(a: u64, b: u64) -> Self { let mut r = Rng((a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_mul(0xD6E8_FEB8_6659_FD93)) | 1); for _ in 0..4 { r.next(); } r }
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0.wrapping_mul(0x2545F4914F6CDD1D) }
    fn below(&mut self, n: u64) -> u64 { (self.next() >> 11) % n }
    fn one_in(&mut self, n: u64) -> bool { self.below(n) == 0 }
    fn pick<T: Copy>(&mut self, v: &[T]) -> T { v[self.below(v.len() as u64) as usize] }
    fn vector(&mut self) -> [u8; 64] {
        let mut v = [0u8; 64];
        match self.below(7) {
            0 => for c in v.chunks_mut(4) { c.copy_from_slice(&((self.next() as i32 as f32) / 65536.0).to_le_bytes()) }, 1 => for c in v.chunks_mut(8) { c.copy_from_slice(&((self.next() as i64 as f64) / 4294967296.0).to_le_bytes()) },
            2 => for c in v.chunks_mut(4) { c.copy_from_slice(&((self.below(97) as i32) - 32).to_le_bytes()) }, 3 => for c in v.chunks_mut(8) { c.copy_from_slice(&((self.below(97) as i64) - 32).to_le_bytes()) },
            4 => for c in v.chunks_mut(4) { c.copy_from_slice(&self.pick(&[0u32, 1 << 31, 1, 0x3f80_0000, 0x7f80_0000, 0x7fc0_0001, 0x7f80_0001, 0x007f_ffff]).to_le_bytes()) }, _ => for c in v.chunks_mut(8) { c.copy_from_slice(&self.next().to_le_bytes()) },
        } v
    }
}

// ---- programs ----
/// A function as it lies in memory.
#[derive(Clone)]
struct Func { base: u64, code: Vec<u8>, ins: Vec<Ins>, /// translated, and with a jump to the translation at its first byte; otherwise reached through traps
    xlate: bool, patched: bool, /// instructions (first, count) that the translator is not told about
    hole: (usize, usize), entry: usize }
#[derive(Clone)]
struct Ins { i: Instruction, writes: bool, /// vector registers written, and whether by a legacy instruction
    vec: Vec<(u8, bool)>, step: u64 }
#[derive(Clone)]
struct Program { f: Vec<Func>, init: u64, start: u64, /// use side entries where the supervisor would after a few traps
    side: bool, /// instructions without a lowering: 0 trap, 1 are run by the model inside the program, 2 the same, looking at the state before and after
    soft: u8, /// a third of the masks select a run of elements from the first. (Recorded programs without this field expect the older start.)
    tails: bool, /// a fault does not end the program: its handler makes the memory accessible and the instruction is repeated, in the original code
    mend: bool, /// the program expects the `rcpps` and `rsqrtps` of this vendor (`approx::INTEL`, `AMD`); 0: whatever this CPU has
    from: u8, /// it starts with all upper halves of zmm0..15 empty and marked so, which the second version of a function is made for
    zero: bool, /// made with SEQ_HARD=1: most masks begin as a run of up to 32 elements
    hard: bool, /// translated code is executed step by step, and looked at wherever a signal handler could see the program's own state; 1: which is put back at some of these places, 2: at all
    step: u8, /// translated as code that was generated at run time: constants are read where they are, and every way in compares the code with a copy
    loose: bool, /// and as the supervisor does with such code, some functions are translated from an instruction in the middle, where the first trap was
    within: bool }

impl Program {
    fn at(&self, ip: u64) -> Option<(usize, usize)> { let n = (ip.wrapping_sub(ORIG) / SLOT) as usize; let f = self.f.get(n)?; f.ins.binary_search_by_key(&ip, |x| x.i.ip()).ok().map(|k| (n, k)) }
    /// Is this instruction part of what the translator was given?
    fn listed(&self, (n, k): (usize, usize)) -> bool { let f = &self.f[n]; f.xlate && !(f.hole.0..f.hole.0 + f.hole.1).contains(&k) }
    fn line(&self) -> String {
        let mut s = format!("init={:x} start={:x} side={} soft={} tails={} mend={} from={} zero={} hard={} step={} loose={} within={}", self.init, self.start, self.side as u8, self.soft, self.tails as u8, self.mend as u8, self.from, self.zero as u8, self.hard as u8, self.step, self.loose as u8, self.within as u8);
        for f in &self.f { let _ = write!(s, " f={}{},{},{},{}:", f.xlate as u8, f.patched as u8, f.hole.0, f.hole.1, f.entry); for b in &f.code { let _ = write!(s, "{b:02x}"); } } s
    }
    fn parse(s: &str) -> Self {
        let mut p = Program { f: vec![], init: 0, start: 0, side: false, soft: 0, tails: false, mend: false, from: 0, zero: false, hard: false, step: 0, loose: false, within: false };
        for w in s.split_whitespace() { let Some((k, v)) = w.split_once('=') else { continue }; match k { "init" => p.init = u64::from_str_radix(v, 16).unwrap(), "start" => p.start = u64::from_str_radix(v, 16).unwrap(), "side" => p.side = v == "1", "soft" => p.soft = v.parse().unwrap(), "tails" => p.tails = v == "1", "mend" => p.mend = v == "1", "from" => p.from = v.parse().unwrap(), "zero" => p.zero = v == "1", "hard" => p.hard = v == "1", "step" => p.step = v.parse().unwrap(), "loose" => p.loose = v == "1", "within" => p.within = v == "1",
            "f" => { let (h, c) = v.split_once(':').unwrap(); let h: Vec<&str> = h.split(',').collect(); let code: Vec<u8> = (0..c.len() / 2).map(|i| u8::from_str_radix(&c[i * 2..][..2], 16).unwrap()).collect(); let n = p.f.len(); p.f.push(func(n, code, h[0].starts_with('1'), h[0].ends_with('1'), (h[1].parse().unwrap(), h[2].parse().unwrap()), h[3].parse().unwrap()).unwrap()) } _ => {} } } p
    }
    fn show(&self) -> String { let mut o = String::new(); for (n, f) in self.f.iter().enumerate() { let _ = writeln!(o, "  function {n}: {}{}{}", if f.xlate { "translated" } else { "untranslated" }, if f.patched { ", patched" } else { "" }, if f.hole.1 > 0 { format!(", instructions {}..{} unknown to the translator", f.hole.0, f.hole.0 + f.hole.1) } else { String::new() }); for x in &f.ins { let _ = writeln!(o, "    {:x}{} {}", x.i.ip(), if x.i.ip() == self.start { " *" } else { "  " }, x.i); } } o }
}
fn func(n: usize, code: Vec<u8>, xlate: bool, patched: bool, hole: (usize, usize), entry: usize) -> Option<Func> {
    let base = ORIG + n as u64 * SLOT; if code.len() as u64 > SLOT - 32 { return None } let mut inf = InstructionInfoFactory::new(); let mut ins = vec![]; let mut d = Decoder::with_ip(64, &code, base, DecoderOptions::NONE);
    while d.can_decode() {
        let i = d.decode(); if i.is_invalid() { return None } let u = inf.info(&i); let w = |a: OpAccess| matches!(a, OpAccess::Write | OpAccess::ReadWrite | OpAccess::CondWrite | OpAccess::ReadCondWrite);
        let vec = if needs_avx512(i.code()) || matches!(i.mnemonic(), Mnemonic::Vzeroupper | Mnemonic::Vzeroall) { vec![] } else { u.used_registers().iter().filter(|r| r.register().is_vector_register() && w(r.access())).map(|r| (r.register().number() as u8, i.encoding() == EncodingKind::Legacy)).collect() };
        let writes = needs_avx512(i.code()) || u.used_memory().iter().any(|m| w(m.access())); ins.push(Ins { i, writes, vec, step: STEP + (n as u64 * 256 + ins.len() as u64) * 48 });
    }
    if ins.is_empty() || ins.len() > 250 || entry >= ins.len() { return None } Some(Func { base, code, ins, xlate, patched, hole, entry })
}

// ---- the reference ----
/// The state before an instruction. `known`: which quadwords of the stack hold something defined. `tr`: the translated run executes this
/// instruction in translated code. `exits`: control arrives here in original code, coming from translated code.
struct Step { c: Cpu, ram: usize, skip: bool, known: [u64; 8], tr: bool, exits: bool, /// it faults, and is repeated in the next step
    mended: bool }
enum Stop { End, Fault }
struct Trace { steps: Vec<Step>, rams: Vec<Ram>, stop: Stop, skipped: u32 }

fn initial(p: &Program) -> (Cpu, Ram, [u8; area::USED], [Option<[u8; 32]>; 16]) {
    let mut r = Rng::new(p.init, 7); let mut raised = 0; let mut c = Cpu::default(); let mut m = vec![0u8; 2 * PAGE as usize]; for v in m.chunks_mut(64) { v.copy_from_slice(&r.vector()) }
    for (n, v) in m[256..512].chunks_mut(8).enumerate() { if n < 16 { for w in v.chunks_mut(4) { w.copy_from_slice(&(r.below(65) as i32 - 32).to_le_bytes()) } } else { v.copy_from_slice(&(r.below(65) as i64 - 32).to_le_bytes()) } }
    for z in c.z.iter_mut() { *z = r.vector(); match r.below(10) { 0..=2 => z[32..].fill(0), 3 => z.fill(0), 4 => z[16..].fill(0), _ => {} } } for k in c.k.iter_mut() { *k = match r.below(6) { 0 => !0, 1 => 0, 2 => r.next() >> r.below(64), _ => r.next() } }
    if p.tails { let mut r = Rng::new(p.init, 8); raised = if r.one_in(2) { 0 } else { r.next() as u32 & 0x3f }; for k in c.k.iter_mut() { if p.hard { if r.below(8) != 0 { *k = (1u64 << r.below(33)) - 1 } } else if r.one_in(3) { *k = (1 << r.below(17)) - 1 } } } // exception flags only accumulate
    if p.zero { for z in &mut c.z[..16] { z[32..].fill(0) } }
    for g in c.gpr.iter_mut() { *g = if r.one_in(3) { r.below(100) } else { r.next() } } c.gpr[14] = 1 + r.below(3); c.gpr[15] = 1 + r.below(3); c.gpr[4] = STACK + 2048 - 8 * r.below(8); c.gpr[6] = DATA + 2048; c.gpr[7] = DATA; let top = 4096 + (c.gpr[4] - STACK) as usize; m[top..top + 8].copy_from_slice(&END.to_le_bytes());
    c.rflags = 0x202 | r.next() & 0x8d5; c.mxcsr = 0x1f80 | if r.one_in(8) { r.pick(&[0x2000, 0x4000, 0x6000, 0x40, 0x8000, 0x8040]) } else { 0 } | raised; c.rip = p.start;
    // The area: any legal way of saying the same. V = 0 with a stale slot; V = 1 with a lower half that no longer matches; or plain.
    let mut b = area::pack(&c.z, &c.k); let mut pend = [None; 16]; let (up, low, hi, v) = (area::UP as usize, area::LOW as usize, area::HI as usize, area::V as usize);
    for n in 0..32 { if c.z[n][32..] != [0; 32] { continue } let junk = r.vector(); let slot = if n < 16 { up + n * 32 } else { hi + (n - 16) * 64 + 32 };
        match r.below(4) { 0 => {} 1 => b[v + n] = 0, 2 => { b[v + n] = 0; b[slot..slot + 32].copy_from_slice(&junk[..32]); if n < 16 { b[low + n * 32..][..32].copy_from_slice(&r.vector()[..32]) } }
            _ if n < 16 => { let old: [u8; 32] = r.vector()[..32].try_into().unwrap(); if old != c.z[n][..32] { b[slot..slot + 32].copy_from_slice(&junk[..32]); b[low + n * 32..][..32].copy_from_slice(&old); pend[n] = Some(old) } } _ => {} } }
    if p.zero { for n in 0..16 { b[v + n] = 0; b[up + n * 32..][..32].copy_from_slice(&r.vector()[..32]); pend[n] = None } }
    for n in area::SPILL as usize..area::SPILL as usize + 640 { b[n] = r.next() as u8 } (c, m, b, pend)
}
/// Execute a branch, call or return on `c`. `None` if it is not one.
fn branch(c: &mut Cpu, i: &Instruction) -> Option<Result<(), Fault>> {
    use FlowControl::*; let f = c.rflags; let b = |n: u32| f >> n & 1 != 0; let (cf, pf, zf, sf, of) = (b(0), b(2), b(6), b(7), b(11));
    let target = |c: &Cpu| -> Result<u64, Fault> { if i.op0_kind() == OpKind::Register { Ok(c.gpr[i.op0_register().number()]) } else { let base = if i.memory_base() == Register::None || i.is_ip_rel_memory_operand() { 0 } else { c.gpr[i.memory_base().number()] }; let a = base.wrapping_add(i.memory_displacement64()); peek(a).ok_or(Fault(a)) } };
    let push = |c: &mut Cpu, v: u64| -> Result<(), Fault> { Checked.write(c.gpr[4].wrapping_sub(8), &v.to_le_bytes())?; c.gpr[4] -= 8; Ok(()) };
    Some((|| { match i.flow_control() {
        Next => unreachable!(), UnconditionalBranch => c.rip = i.near_branch_target(), IndirectBranch => c.rip = target(c)?, Call => { push(c, i.next_ip())?; c.rip = i.near_branch_target() } IndirectCall => { let t = target(c)?; push(c, i.next_ip())?; c.rip = t }
        Return => { c.rip = peek(c.gpr[4]).ok_or(Fault(c.gpr[4]))?; c.gpr[4] += 8 }
        _ => { use ConditionCode as C; let t = match i.condition_code() { C::o => of, C::no => !of, C::b => cf, C::ae => !cf, C::e => zf, C::ne => !zf, C::be => cf || zf, C::a => !cf && !zf, C::s => sf, C::ns => !sf, C::p => pf, C::np => !pf, C::l => sf != of, C::ge => sf == of, C::le => zf || sf != of, C::g => !zf && sf == of,
            C::None => match i.mnemonic() { Mnemonic::Jrcxz => c.gpr[1] == 0, Mnemonic::Jecxz => c.gpr[1] as u32 == 0, m => { c.gpr[1] = c.gpr[1].wrapping_sub(1); c.gpr[1] != 0 && match m { Mnemonic::Loop => true, Mnemonic::Loope => zf, _ => !zf } } } }; c.rip = if t { i.near_branch_target() } else { i.next_ip() } } } Ok(()) })()).filter(|_| i.flow_control() != Next)
}
fn is_branch(i: &Instruction) -> bool { i.flow_control() != FlowControl::Next }

/// Does the instruction touch memory that belongs to the test itself (code, translations), where the two runs differ?
fn strays(c: &Cpu, i: &Instruction) -> bool {
    if !i.op_kinds().any(|k| k == OpKind::Memory) || i.code() == Code::Lea_r64_m { return false }
    let own = |a: u64| (ORIG - 64..AREA + area::SIZE as u64 + PAGE).contains(&a) && !(DATA - PAGE..STACK + 2 * PAGE).contains(&a);
    if i.memory_index().is_vector_register() {
        let z = &c.z[i.memory_index().number()]; let b = if i.memory_base() == Register::None { 0 } else { c.gpr[i.memory_base().number()] }.wrapping_add(i.memory_displacement64()); let short = i.memory_base().is_gpr32();
        let at = |x: i64| { let a = b.wrapping_add((x as u64).wrapping_mul(i.memory_index_scale() as u64)); own(if short { a & 0xffff_ffff } else { a }) }; return z.chunks(4).any(|x| at(i32::from_le_bytes(x.try_into().unwrap()) as i64)) || z.chunks(8).any(|x| at(i64::from_le_bytes(x.try_into().unwrap())));
    }
    let g = |r: Register| if r == Register::None || r == Register::RIP { 0 } else { c.gpr[r.number()] }; let mut a = if i.is_ip_rel_memory_operand() { i.ip_rel_memory_address() } else { g(i.memory_base()).wrapping_add(g(i.memory_index()).wrapping_mul(i.memory_index_scale() as u64)).wrapping_add(i.memory_displacement64()) }; if i.memory_base().is_gpr32() { a &= 0xffff_ffff }
    own(a)
}

/// Why there is a jump in the original code.
#[derive(Clone, Copy, PartialEq)]
enum Why { Entry, Return, Side }
/// The jumps the supervisor would write into the original code: at function entries, where calls return to, and where control has come in from
/// outside several times. All branches in the program are known here, as if the supervisor had looked through the whole module.
fn room(p: &Program, ins: &[Instruction], r: xlate::Room) -> xlate::Room { if p.loose { r.loose(ins) } else { r } }
/// How many bytes at the end of an instruction are a constant that the translation of generated code reads where it is.
fn constant(i: &Instruction) -> u64 { match i.code() { Code::Mov_r64_imm64 => 8, Code::Mov_r32_imm32 => 4, Code::Mov_rm64_imm32 if i.op0_kind() == OpKind::Register => 4, _ => 0 } }
/// Does it use the red zone: `true` if it reads there, `false` if it writes.
fn below(i: &Instruction) -> Option<bool> { (i.memory_base() == Register::RSP && i.op_kinds().any(|k| k == OpKind::Memory) && (i.memory_displacement64() as i64) < 0).then(|| i.op0_kind() != OpKind::Memory) }
/// Where the translation of function `n` begins, and where the jump to it is written: at its first instruction, or in the middle of it. There the
/// red zone may be in use, which it never is where a call arrives or returns. So most are between a store there and the load that brings it back.
fn way_in(p: &Program, n: usize) -> u64 {
    let f = &p.f[n]; let mut r = Rng::new(p.init, 0x317 + n as u64); let v: Vec<u64> = f.ins.iter().enumerate().filter(|(k, x)| p.within && p.listed((n, *k)) && foreign(x.i.code())).map(|(_, x)| x.i.ip()).collect();
    if v.is_empty() || r.one_in(3) { return f.ins[f.entry].i.ip() }
    let red: Vec<u64> = v.iter().copied().filter(|a| { let k = f.ins.partition_point(|x| x.i.ip() < *a); f.ins[..k].iter().rev().find_map(|x| below(&x.i)) == Some(false) && f.ins[k..].iter().find_map(|x| below(&x.i)) == Some(true) }).collect();
    if red.is_empty() || r.one_in(4) { r.pick(&v) } else { r.pick(&red) }
}
fn jumps(p: &Program) -> BTreeMap<u64, Why> {
    let others = |n: usize| xlate::aims(p.f.iter().enumerate().filter(|f| f.0 != n).flat_map(|f| f.1.ins.iter().map(|x| &x.i))); let rest = |n: usize| -> Vec<Instruction> { p.f[n].ins.iter().enumerate().filter(|(k, _)| !p.listed((n, *k))).map(|(_, x)| x.i).collect() }; let mut v = BTreeMap::new();
    let units: Vec<(usize, Vec<Instruction>)> = p.f.iter().enumerate().filter(|f| f.1.xlate).map(|(n, f)| (n, f.ins.iter().enumerate().filter(|(k, _)| p.listed((n, *k))).map(|(_, x)| x.i).collect())).collect();
    for (n, ins) in &units { let f = &p.f[*n]; let room = room(p, ins, xlate::Room::with(ins, &rest(*n), &others(*n))); let e = way_in(p, *n); if (f.patched || e != f.ins[f.entry].i.ip()) && room.fits(e) { v.insert(e, Why::Entry); } for j in xlate::returns(ins, &self::room(p, ins, xlate::Room::new(ins))) { let r = ins[j].next_ip(); if room.fits(r) && !xlate::clash(&v, r) { v.entry(r).or_insert(Why::Return); } } }
    if p.side { for (n, ins) in &units { let room = room(p, ins, xlate::Room::with(ins, &rest(*n), &others(*n))); for i in ins.iter().filter(|i| foreign(i.code())) { let ip = i.ip(); if !Rng::new(p.init, ip).one_in(4) && room.fits(ip) && !xlate::clash(&v, ip) { v.entry(ip).or_insert(Why::Side); } } } }
    for a in xlate::covering(&v, p.start) { v.remove(&a); } v // no jump is written where a thread stands
}

/// Step the whole program. `None` if it is not a sensible one: endless, jumps into nowhere, or reads stack that holds nothing defined.
fn reference(p: &Program, mut c: Cpu, m: &Ram, mut pend: [Option<[u8; 32]>; 16]) -> Option<Trace> {
    set_ram(m); let mut t = Trace { steps: vec![], rams: vec![m.clone()], stop: Stop::End, skipped: 0 }; let mut known = vec![false; 4096]; let top = (c.gpr[4] - STACK) as usize; known[top..].fill(true);
    let mut unit: Option<usize> = None; let mut before = false; let mut callers: Vec<u64> = vec![]; let mut jumps = jumps(p); // whose translation is running
    loop {
        let mut q = [0u64; 8]; for a in 0..512 { if known[a * 8..a * 8 + 8].iter().all(|k| *k) { q[a / 64] |= 1 << (a % 64) } } t.steps.push(Step { c: c.clone(), ram: t.rams.len() - 1, skip: false, known: q, tr: false, exits: false, mended: false }); if c.rip == END { t.steps.last_mut().unwrap().exits = before; return if c.gpr[4] == STACK + top as u64 + 8 { Some(t) } else { None } } if t.steps.len() > 700 { return None }
        let (n, k) = p.at(c.rip)?; let x = &p.f[n].ins[k];
        // Which of the two runs it: calls are executed where they are; translated code is entered at a patched first instruction or at any AVX-512 instruction.
        let listed = p.listed((n, k)); let patched = jumps.contains_key(&c.rip); let depth = callers.len(); let call = matches!(x.i.flow_control(), FlowControl::Call | FlowControl::IndirectCall); if !listed || unit != Some(n) || call { unit = None } if unit.is_none() { let e = before && !patched; if patched || listed && foreign(x.i.code()) { unit = Some(n) } t.steps.last_mut().unwrap().exits = e } t.steps.last_mut().unwrap().tr = unit.is_some(); before = unit.is_some();
        match x.i.flow_control() { FlowControl::Call | FlowControl::IndirectCall => callers.push(x.i.next_ip()), FlowControl::Return => { let pushed = t.steps.len() > 1 && p.at(t.steps[t.steps.len() - 2].c.rip).is_some_and(|k| p.f[k.0].ins[k.1].i.code() == Code::Push_r64) && peek(c.gpr[4]).is_some_and(|a| p.at(a).is_some()); if !pushed { let to = callers.pop().unwrap_or(END); if peek(c.gpr[4]) != Some(to) { return None } } unit = None } FlowControl::IndirectBranch => unit = None, _ => {} } let i = &x.i; let sp = c.gpr[4]; if !(STACK + 600..STACK + PAGE - 8).contains(&sp) { return None }
        if i.memory_base() == Register::RSP && i.op0_kind() != OpKind::Memory { let a = (sp.wrapping_add(i.memory_displacement64())).wrapping_sub(STACK) as usize; let s = i.memory_size().size().max(1); if a + s > 4096 || known[a..a + s].iter().any(|k| !k) { return None } }
        if matches!(i.mnemonic(), Mnemonic::Pop | Mnemonic::Popfq) && !known[(sp - STACK) as usize] { return None }
        if strays(&c, i) { return None }
        if i.flow_control() == FlowControl::IndirectCall && i.op0_kind() == OpKind::Register && !p.f.iter().any(|f| f.base == c.gpr[i.op0_register().number()]) { return None } // calls go to functions
        if i.mnemonic() == Mnemonic::Popfq && peek(sp).is_none_or(|v| v & !0x8d5 != 0x202) { return None } // no single-stepping, no alignment checks
        // The program's handler opens the pages and returns to the instruction: from then on it runs in the original code.
        macro_rules! fault { () => {{ if !p.mend || is_open() { t.stop = Stop::Fault; return Some(t) } let s = t.steps.last_mut().unwrap(); s.mended = true; c = s.c.clone(); callers.truncate(depth); open(true); set_ram(t.rams.last().unwrap()); t.rams.push(ram()); unit = None; before = false; for a in xlate::covering(&jumps, c.rip) { jumps.remove(&a); } continue }} }
        if foreign(i.code()) {
            match interp::step(&mut c, i, &mut Checked) { Ok(true) => c.rip = i.next_ip(), Ok(false) => return None, Err(_) => fault!() }
            if i.op0_kind() == OpKind::Register && i.op0_register().is_vector_register() && i.op0_register().number() < 16 { pend[i.op0_register().number()] = None }
        } else if is_branch(i) { if branch(&mut c, i).unwrap().is_err() { fault!() } }
        else {
            let old = c.clone(); let quiet = !t.steps.last().unwrap().tr; let zero = |z: &[u8; 64]| z[32..] == [0; 32];
            if matches!(i.mnemonic(), Mnemonic::Vzeroupper | Mnemonic::Vzeroall) {
                if quiet && c.z[..16].iter().any(|z| !zero(z)) || quiet && i.mnemonic() == Mnemonic::Vzeroall && pend.iter().any(|q| *q == Some([0; 32])) { t.steps.last_mut().unwrap().skip = true; t.skipped += 1; c.rip = i.next_ip(); continue }
                for z in &mut c.z[..16] { z[if i.mnemonic() == Mnemonic::Vzeroall { 0 } else { 16 }..].fill(0) } if quiet { for n in 0..16 { if pend[n] == Some(c.z[n][..32].try_into().unwrap()) { c = old; t.steps.last_mut().unwrap().skip = true; t.skipped += 1; c.rip = i.next_ip(); break } } if c.rip != i.ip() { continue } } c.rip = i.next_ip(); continue
            }
            match enter(&mut c, x.step) { 0 => {} libc::SIGSEGV | libc::SIGBUS => fault!(), _ => return None }
            let mut hide = false; for (r, sse) in &x.vec { let r = *r as usize; let same = c.z[r][..32] == old.z[r][..32]; if quiet { if !zero(&old.z[r]) && *sse != same { hide = true } if zero(&old.z[r]) && pend[r].is_some_and(|q| q == c.z[r][..32]) { hide = true } } if !sse { if quiet && !zero(&old.z[r]) { pend[r] = Some(old.z[r][..32].try_into().unwrap()) } c.z[r][32..].fill(0) } }
            if hide { if x.writes { return None } c = old; t.steps.last_mut().unwrap().skip = true; t.skipped += 1; c.rip = i.next_ip(); continue } c.rip = i.next_ip();
        }
        if x.writes || is_branch(i) { let now = ram(); if i.op0_kind() == OpKind::Memory && i.memory_base() == Register::RSP { let a = sp.wrapping_add(i.memory_displacement64()).wrapping_sub(STACK) as usize; let s = i.memory_size().size(); if a + s > 4096 { return None } known[a..a + s].fill(true) } if now[..] != t.rams.last().unwrap()[..] { t.rams.push(now) } }
        match i.flow_control() { FlowControl::Call | FlowControl::IndirectCall => { let q = (sp - STACK) as usize; known[..q].fill(false) } FlowControl::Return => { let q = (sp - STACK) as usize; known[..q + 8].fill(false) } _ => if c.gpr[4] < sp { known[(c.gpr[4] - STACK) as usize..(sp - STACK) as usize].fill(true) } else if c.gpr[4] > sp { known[..(c.gpr[4] - STACK) as usize - 128].fill(false) } }
    }
}

/// The exception flags that a vcvtps2ph with a memory operand raises in state `c`.
fn half_flags(c: &Cpu, i: &Instruction) -> u32 {
    let mut j = *i; j.set_code(if i.code() == Code::VEX_Vcvtps2ph_xmmm64_xmm_imm8 { Code::EVEX_Vcvtps2ph_xmmm64_k1z_xmm_imm8 } else { Code::EVEX_Vcvtps2ph_xmmm128_k1z_ymm_imm8 }); j.set_op0_kind(OpKind::Register); j.set_op0_register(Register::XMM0);
    let mut d = c.clone(); d.mxcsr &= !0x3f; assert!(matches!(interp::step(&mut d, &j, &mut Checked), Ok(true))); d.mxcsr & 0x3f
}
/// What this CPU does with the flags of a VEX vcvtps2ph whose store faults, next to what the same conversion raises when the store succeeds.
fn half() {
    let p = Program::parse("init=1 start=20000000 side=0 soft=0 tails=0 mend=0 f=00,0,0,0:c4e3791d3a04c4e37d1d3a04c3"); let mut n = [[0u32; 4]; 2]; let mut wrong = 0;
    run(&p, &mut Cover::default()); open(false); let mut r = Rng::new(1, 1); // `run` also writes the single steps used here
    for t in 0..2000 { for (k, x) in p.f[0].ins[..2].iter().enumerate() {
        let mut c = Cpu { mxcsr: 0x1f80, ..Default::default() }; c.rip = x.i.ip(); c.gpr[4] = STACK + 2048; c.gpr[2] = DATA + 64; let e = [0x3f80_0000u32, 0x3f80_0001, 0x4780_0000, 0x0000_0001, 0x7f80_0001, 0x3300_0000][t % 6];
        for b in 0..8 { let v = if r.one_in(2) { e } else { r.next() as u32 }; c.z[7][b * 4..b * 4 + 4].copy_from_slice(&v.to_le_bytes()) }
        let want = half_flags(&c, &x.i); let mut ok = c.clone(); let a = enter(&mut ok, x.step); if a != 0 || ok.mxcsr & 0x3f != want { wrong += 1 }
        let mut bad = c.clone(); bad.gpr[2] = 0x10; let a = enter(&mut bad, x.step); if a != libc::SIGSEGV { wrong += 1 } let f = bad.mxcsr & 0x3f;
        n[k][if want == 0 { 0 } else if f == 0 { 1 } else if f == want { 2 } else { 3 }] += 1;
    } }
    for (k, w) in ["xmm", "ymm"].iter().enumerate() { println!("vcvtps2ph {w}, store faults: {} raise nothing anyway, {} left MXCSR alone, {} set all their flags, {} set others", n[k][0], n[k][1], n[k][2], n[k][3]) } println!("{wrong} unexpected");
}

// ---- the translated run ----
struct Unit { t: xlate::Translation }
#[derive(Clone, Debug, PartialEq)]
enum Verdict { Good, Skip, /// class of the failure, and what differed
    Bad(&'static str, String) }
#[derive(Default)]
struct Cover { n: BTreeMap<&'static str, u64>, forms: HashMap<Code, u64>, rewound: HashMap<Code, u64> }

struct Run<'a> { p: &'a Program, t: &'a Trace, u: Vec<Option<Unit>>, /// jumps in the original code, and where they lead
    jumps: BTreeMap<u64, (Why, u64)>, back: BTreeMap<u64, Back>, /// the translations as made; in memory the AVX-512 instructions left in them are replaced by ud2, so that they trap on every CPU
    image: Vec<u8>, end: u64, /// next step of the reference that has not been matched, and the first at which translated code may leave
    cur: usize, floor: usize, cov: &'a mut Cover, /// where translated code stands in front of an original instruction, the next step of the reference that has not been seen there, and dice
    places: Vec<u64>, past: usize, r: Rng, /// what generated code is compared with: original address, length, where the copy is
    copies: Vec<(u64, u64, u64)> }
/// Make the copies say what is there now, as `Tracer::rewrite` does when it changes something in the original.
fn keep_copies(c: &[(u64, u64, u64)]) { for (a, n, to) in c { unsafe { std::ptr::copy_nonoverlapping(*a as *const u8, *to as *mut u8, *n as usize) } } }
fn area_now() -> [u8; area::USED] { let mut b = [0u8; area::USED]; unsafe { std::ptr::copy_nonoverlapping(AREA as *const u8, b.as_mut_ptr(), b.len()) } b }
/// `Tracer::push`: every slot exact, general scratch slots kept.
fn push(c: &Cpu) { let old = area_now(); let mut b = area::pack(&c.z, &c.k); let g = area::GPR as usize; b[g..g + 128].copy_from_slice(&old[g..g + 128]); unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), AREA as *mut u8, b.len()) } }
/// `Tracer::load`, followed by `Tracer::sync` when control came from untranslated code.
fn load(c: &mut Cpu, sync: bool) { let (z, k) = area::unpack(&area_now()); for n in 0..32 { if n >= 16 { c.z[n] = z[n] } else { c.z[n][32..].copy_from_slice(&z[n][32..]); if sync && z[n][..32] != c.z[n][..32] { c.z[n][32..].fill(0) } } } c.k = k }

impl Run<'_> {
    /// The step at which translated code handed instruction `ip` to the model, in state `c`. That is the next one at `ip`, unless the lowering
    /// does so only for some operands: then it is the first in which the state agrees.
    fn asked(&self, c: &Cpu, ip: u64) -> Option<usize> {
        let mut v = (self.cur..self.t.steps.len()).filter(|s| self.t.steps[*s].c.rip == ip && self.t.steps[*s].tr); let first = v.next()?;
        if self.diff(c, first, true).is_none() { return Some(first) } Some(v.find(|s| self.diff(c, *s, true).is_none()).unwrap_or(first))
    }
    fn hit(&mut self, k: &'static str) { *self.cov.n.entry(k).or_default() += 1 }
    /// The first difference between the state `c` (complete) plus memory and the reference before step `s`.
    fn diff(&self, c: &Cpu, s: usize, ram_too: bool) -> Option<String> {
        let w = &self.t.steps[s].c; let h = |b: &[u8]| b.chunks(8).rev().map(|c| format!("{:016x}", u64::from_le_bytes(c.try_into().unwrap()))).collect::<Vec<_>>().join("_");
        for n in 0..32 { if c.z[n] != w.z[n] { let half = if c.z[n][..32] != w.z[n][..32] { 0 } else { 32 }; return Some(format!("zmm{n} {} half is {} instead of {}", if half == 0 { "lower" } else { "upper" }, h(&c.z[n][half..half + 32]), h(&w.z[n][half..half + 32]))) } }
        for n in 0..8 { if c.k[n] != w.k[n] { return Some(format!("k{n} is {:x} instead of {:x}", c.k[n], w.k[n])) } } for n in 0..16 { if c.gpr[n] != w.gpr[n] { return Some(format!("{:?} is {:x} instead of {:x}", Register::RAX + n as u32, c.gpr[n], w.gpr[n])) } }
        if (c.rflags ^ w.rflags) & 0xcd5 != 0 { return Some(format!("flags are {:x} instead of {:x}", c.rflags & 0xcd5, w.rflags & 0xcd5)) } if c.mxcsr != w.mxcsr { return Some(format!("mxcsr is {:x} instead of {:x}", c.mxcsr, w.mxcsr)) } if !ram_too { return None }
        let (m, r) = (ram(), &self.t.rams[self.t.steps[s].ram]); if m.len() != r.len() { return Some("the pages around the data are not in the same state".into()) } if let Some(a) = (0..4096).chain(8192..m.len()).find(|a| m[*a] != r[*a]) { return Some(format!("memory at data+{a:#x} is {:02x} instead of {:02x}", m[a], r[a])) }
        // Below the red zone, and where nothing was ever stored, anything goes. Return addresses are the original ones: unwinders look at them.
        let from = 4096 + (w.gpr[4] - 128 - STACK) as usize; let q = |b: &Ram, a: usize| u64::from_le_bytes(b[a..a + 8].try_into().unwrap());
        for a in (from..8192).step_by(8) { let (x, y) = (q(&m, a), q(r, a)); let w8 = (a - 4096) / 8; if x == y || self.t.steps[s].known[w8 / 64] >> (w8 % 64) & 1 == 0 { continue } return Some(format!("stack at rsp{:+} is {x:x} instead of {y:x}", a as i64 - 4096 + STACK as i64 - w.gpr[4] as i64)) } None
    }
    fn run(&mut self, mut c: Cpu) -> Verdict {
        let p = self.p; let mut lockstep = true; // the reference step is known exactly
        loop {
            let ip = c.rip;
            if !lockstep { // control has just left translated code: find the step where the reference does the same
                let s = (self.floor..self.t.steps.len()).find(|s| self.t.steps[*s].exits).filter(|s| self.t.steps[*s].c.rip == ip);
                let Some(s) = s else { return Verdict::Bad("control", format!("translated code went to {ip:x}, where the reference does not leave it")) }; self.cur = s; lockstep = true; let mut v = c.clone(); load(&mut v, true);
                self.hit(match p.at(self.t.steps[s - 1].c.rip).map(|k| p.f[k.0].ins[k.1].i.flow_control()) { Some(FlowControl::Return) => "exit by return", Some(FlowControl::Call | FlowControl::IndirectCall) => "exit by call", Some(FlowControl::IndirectBranch) => "exit by indirect jump", _ if p.at(ip).is_some_and(|q| matches!(p.f[q.0].ins[q.1].i.flow_control(), FlowControl::Call | FlowControl::IndirectCall)) => "exit by call", _ if p.at(ip).is_some_and(|q| q.1 == p.f[q.0].entry) => "exit by tail call", _ => "exit by jump or fall-through" }); if let Some(d) = self.diff(&v, s, true) { return Verdict::Bad("state on leaving", format!("arriving at {ip:x} (step {s}): {d}")) }
            }
            if self.t.steps[self.cur].c.rip != ip { return Verdict::Bad("test", format!("lost step at {ip:x}")) } if ip == END { return if matches!(self.t.stop, Stop::End) { Verdict::Good } else { Verdict::Bad("control", "ended without the expected fault".into()) } }
            let (n, k) = p.at(ip).unwrap(); let f = &p.f[n]; let x = &f.ins[k]; let last = self.cur + 1 == self.t.steps.len(); let mut to = None; let was = c.clone();
            if let Some(a) = self.jumps.keys().find(|a| **a < ip && ip < **a + 5) { // not with `covering`, which is itself under test
                return Verdict::Bad("covered", format!("the program arrives at {ip:x} (step {}), which the jump at {a:x} overwrites", self.cur)) }
            if let Some((why, a)) = self.jumps.get(&ip).copied() { to = Some(a);
                // Another legal way of saying the same: nothing in use up there.
                if p.zero && !matches!(why, Why::Side) && self.t.steps[self.cur].c.z[..16].iter().all(|z| z[32..] == [0; 32]) { unsafe { std::ptr::write_bytes((AREA + area::V as u64) as *mut u8, 0, 16); std::ptr::write_bytes((AREA + area::UP as u64) as *mut u8, 0x5b, 512) } self.hit("function or return entered with empty upper halves") } self.hit(match why { Why::Entry if k != f.entry => "enter generated code in the middle", Why::Entry => "enter function", Why::Return => "enter where a call returns", Why::Side => "enter through side entry" });
                if matches!(why, Why::Entry) && k != f.entry { // does one of the sixteen quadwords below rsp hold something the program has put there?
                    let s = &self.t.steps[self.cur]; let top = (s.c.gpr[4] - STACK) as usize / 8; let used = |w: usize| s.known[w / 64] >> (w % 64) & 1 != 0; let (any, first) = ((top - 16..top).any(used), used(top - 1));
                    if any { self.hit("enter generated code in the middle, red zone in use") } if first { self.hit("enter generated code in the middle, red zone in use right below rsp") }
                    let sp = self.t.steps[self.cur].c.gpr[4]; let next = self.t.steps[self.cur..].iter().take_while(|s| s.c.gpr[4] == sp).find_map(|s| p.at(s.c.rip).and_then(|q| below(&p.f[q.0].ins[q.1].i))); if next == Some(true) { self.hit("enter generated code in the middle, red zone read afterwards") } }
                if p.loose && !matches!(why, Why::Side) && self.r.one_in(3) { if let Some(v) = self.rewritten(&c, n, ip, a) { return v } } }
            else if foreign(x.i.code()) {
                let u = self.u[n].as_ref();
                {
                    load(&mut c, true); if let Some(d) = self.diff(&c, self.cur, true) { return Verdict::Bad("state on leaving", format!("supervisor at {ip:x}: {d}")) }
                    if let Some(a) = u.and_then(|u| u.t.map.get(&ip)) { push(&c); to = Some(*a); self.hit("enter through supervisor") }
                    else { match interp::step(&mut c, &x.i, &mut Checked) { Ok(true) => { c.rip = x.i.next_ip(); push(&c); self.cur += 1; self.hit("untranslated AVX-512"); continue } _ if self.t.steps[self.cur].mended => { push(&c); c = self.mend(c, self.cur); continue } _ => return if last { Verdict::Good } else { Verdict::Bad("test", format!("model fault at {ip:x}")) } } } }
            }
            if let Some(a) = to { self.floor = self.cur + 1; match self.translated(c, a) { Ok((d, known)) => { c = d; lockstep = known; continue } Err(v) => return v } }
            // untranslated code: lower halves only, exactly what this CPU would do
            if self.t.steps[self.cur].skip { c.rip = x.i.next_ip() }
            else if is_branch(&x.i) { if branch(&mut c, &x.i).unwrap().is_err() { if self.t.steps[self.cur].mended { c = self.mend(was, self.cur); continue } return if last { Verdict::Good } else { Verdict::Bad("test", "branch fault".into()) } } }
            else if enter(&mut c, x.step) != 0 { if self.t.steps[self.cur].mended { c = self.mend(was, self.cur); continue } return if last { Verdict::Good } else { Verdict::Bad("test", format!("fault at {ip:x}")) } } else { c.rip = x.i.next_ip() }
            self.cur += 1;
        }
    }
    /// The fault at step `s` has been delivered in state `c`; the program's handler opens the pages and returns to the instruction in the
    /// original code. `Tracer::uncover` has taken out a jump that overwrites it.
    fn mend(&mut self, mut c: Cpu, s: usize) -> Cpu {
        c.rip = self.t.steps[s].c.rip; open(true); set_ram(&self.t.rams[self.t.steps[s + 1].ram]); for a in xlate::covering(&self.jumps, c.rip) { self.jumps.remove(&a); unsafe { std::ptr::write_bytes(a as *mut u8, 0xcc, 5) } keep_copies(&self.copies); self.hit("jump taken out again") } self.cur = s + 1; self.hit("fault mended, instruction repeated"); c
    }
    /// The program is about to enter the translation of generated code. What if its generator had just changed an instruction that is going to be
    /// executed before the next comparison? The translation has to notice, say where it was entered, and leave everything as it was.
    fn rewritten(&mut self, c: &Cpu, n: usize, ip: u64, to: u64) -> Option<Verdict> {
        let mut can = vec![]; for s in &self.t.steps[self.cur..] { let Some(k) = self.p.at(s.c.rip).filter(|k| k.0 == n && self.p.listed(*k)) else { break }; if !s.tr { break } /* a call, for one: that is executed where it is, whatever it is by then */ can.push(self.p.f[n].ins[k.1].i); if s.mended { break } } if can.is_empty() { return None }
        let i = self.r.pick(&can); let a = (i.ip() + self.r.below(i.len() as u64 - constant(&i))) as *mut u8; let was = unsafe { *a }; let m = ram(); unsafe { *a = was ^ (1 + self.r.below(255)) as u8 } let mut d = c.clone(); let sig = enter(&mut d, to); unsafe { *a = was }
        let bad = |s: String| Some(Verdict::Bad("rewritten code", format!("entering at {ip:x} with another byte in {i} at {:x}: {s}", i.ip()))); let t = &self.u[n].as_ref().unwrap().t; if sig != libc::SIGILL || !t.stale.contains(&d.rip) { return bad(format!("not noticed, signal {sig} at {:x}", d.rip)) }
        let from = unsafe { *((AREA + area::BUF as u64) as *const u64) }; if t.sites.iter().find(|x| x.0 == from).map(|x| x.1) != Some(ip) { return bad(format!("it does not say where it was entered, but {from:x}")) }
        if d.gpr != c.gpr { return bad(format!("general registers {:x?} instead of {:x?}", d.gpr, c.gpr)) } if (0..16).any(|n| d.z[n][..32] != c.z[n][..32]) { return bad("vector registers changed".into()) } if (d.rflags ^ c.rflags) & 0xcd5 != 0 || d.mxcsr != c.mxcsr { return bad("flags changed".into()) }
        // The red zone too, whether or not this program has something there.
        let (now, from) = (ram(), 4096 + (c.gpr[4] - 128 - STACK) as usize); if let Some(a) = (from..8192).find(|a| m[*a] != now[*a]) { return bad(format!("stack at rsp{:+} changed", a as i64 - 4096 + STACK as i64 - c.gpr[4] as i64)) } self.hit("changed code noticed on entering"); None
    }
    /// Does anything look at one of these flags from step `s` on, before it is written? What the program did decides, not what it might have done.
    /// Control that leaves the translation, and a fault, show all of them.
    fn flags_wanted(&self, s: usize, mut flags: u64) -> Option<String> {
        let real = |b: u32| [(RflagsBits::CF, 0), (RflagsBits::PF, 2), (RflagsBits::AF, 4), (RflagsBits::ZF, 6), (RflagsBits::SF, 7), (RflagsBits::DF, 10), (RflagsBits::OF, 11)].iter().fold(0u64, |a, x| a | ((b & x.0 != 0) as u64) << x.1);
        for (k, t) in self.t.steps.iter().enumerate().skip(s) {
            let Some((n, j)) = self.p.at(t.c.rip) else { return Some(format!("the program ends with them (step {k})")) }; let i = &self.p.f[n].ins[j].i; let last = k + 1 == self.t.steps.len();
            if !t.tr { return Some(format!("{i} is executed outside (step {k})")) } if t.mended || last { return Some(format!("a fault shows them at {i} (step {k})")) } if real(i.rflags_read()) & flags != 0 { return Some(format!("{i} reads them (step {k})")) }
            // A shift by zero leaves them as they are.
            let none = i.op_count() > 1 && i.op_kinds().zip(0..).any(|x| x.0 == OpKind::Register && x.1 > 0 && i.op_register(x.1) == Register::CL) && t.c.gpr[1] & if i.op0_register().is_gpr64() || i.memory_size().size() == 8 { 63 } else { 31 } == 0;
            if !none { flags &= !real(i.rflags_modified()) } if flags == 0 { return None }
        } Some("nothing has written them".into())
    }
    /// Translated code stands in front of an original instruction. Is everything there that a signal handler can see? `Tracer::come_out`.
    /// Sometimes the thread is put there, and goes on: in what state and where. `Tracer::go_in`.
    fn arrived(&mut self, c: &Cpu) -> Result<Option<(Cpu, u64)>, Verdict> {
        let at = c.rip; let b = self.back[&at].clone(); let (n, k) = self.p.at(b.ip).unwrap(); let i = self.p.f[n].ins[k].i; self.hit("walk: in front of an instruction");
        let Some(s) = (self.cur.max(self.past)..self.t.steps.len()).find(|s| self.t.steps[*s].c.rip == b.ip && (self.t.steps[*s].tr || matches!(i.flow_control(), FlowControl::Call | FlowControl::IndirectCall))) /* the call itself is executed where it is */ else { return Err(Verdict::Bad("walk: control", format!("in front of {i}, which the reference does not reach again"))) }; self.past = s + 1; self.cur = s; self.floor = self.floor.max(s);
        let mut st = area_now(); let o = area::V as usize; let mut valid: [u8; 32] = st[o..o + 32].try_into().unwrap(); let Some(b) = b.begin(&mut valid) else { self.hit("walk: state not known there"); return Ok(None) }; st[o..o + 32].copy_from_slice(&valid);
        let mut v = c.clone(); let (z, k) = area::unpack(&st); for n in 0..32 { if n >= 16 { v.z[n] = z[n] } else { v.z[n][32..].copy_from_slice(&z[n][32..]) } } v.k = k; v.rip = b.ip; b.recover(&mut v, &st);
        let w = &self.t.steps[s].c; let what = format!("in front of {i} (step {s})"); let bad = |k, d: String| Err(Verdict::Bad(k, format!("{what}: {d}")));
        for n in 0..16 { if v.gpr[n] != w.gpr[n] { return bad("walk: general register", format!("{:?} is {:x} instead of {:x}", Register::RAX + n as u32, v.gpr[n], w.gpr[n])) } } for n in 0..16 { if v.z[n][..32] != w.z[n][..32] { return bad("walk: lower half", format!("ymm{n} is {:x?} instead of {:x?}", &v.z[n][..32], &w.z[n][..32])) } }
        for n in 0..8 { if v.k[n] != w.k[n] { return bad("walk: mask", format!("k{n} is {:x} instead of {:x}", v.k[n], w.k[n])) } } if v.mxcsr != w.mxcsr { return bad("walk: mxcsr", format!("{:x} instead of {:x}", v.mxcsr, w.mxcsr)) }
        // These may be wrong if nothing uses them any more. Whether that is so shows when the program goes on with them.
        let flags = (v.rflags ^ w.rflags) & 0xcd5; if flags != 0 { if let Some(why) = self.flags_wanted(s, flags) { return bad("walk: flags", format!("{:x} instead of {:x}, and {why}", v.rflags & 0xcd5, w.rflags & 0xcd5)) } self.hit("walk: flags differ, and are written before anything can see them") } if (0..16).any(|n| v.z[n][32..] != w.z[n][32..]) { self.hit("walk: upper halves differ") } if (16..32).any(|n| v.z[n] != w.z[n]) { self.hit("walk: zmm16-31 differ") }
        let all = self.p.step == 2; if all { self.hit("walk: in front of an instruction, in programs where all is put back") } else if !self.r.one_in(4) { return Ok(None) } push(&v); let to = if self.r.one_in(if all { 64 } else { 4 }) { self.hit("walk: put back into the first version"); self.u[n].as_ref().unwrap().t.map[&b.ip] } else { self.hit("walk: put back where it was"); at }; Ok(Some((v, to)))
    }
    /// Run translated code from `at` until it leaves for original code, handling traps and faults as the supervisor does.
    fn translated(&mut self, mut c: Cpu, mut at: u64) -> Result<(Cpu, bool), Verdict> {
        let p = self.p; let mut skip = 0; let mut raw = false;
        loop {
            // what `Tracer::store` does for a thread that continues in translated code
            if !std::mem::take(&mut raw) { if let Some((_, b)) = self.back.range(..=at).next_back().filter(|x| at < x.1.end) { b.dress(&mut c) } }
            let mut sig = if p.step > 0 { walk(&mut c, at, &self.places, std::mem::take(&mut skip)) } else { enter(&mut c, at) };
            if sig == ARRIVED { match self.arrived(&c)? { Some((d, to)) => { c = d; at = to } None => { at = c.rip; raw = true } } skip = at; continue } let bad = |k, s: String| Err(Verdict::Bad(k, s)); let slot = |o: i64| (AREA + o as u64) as *mut u64;
            if sig == libc::SIGTRAP && c.rip == GATE + 1 { // a call of the model
                let back = unsafe { *slot(area::S_RET) }; let Some(b) = self.back.range(..=back).next_back().map(|x| x.1.clone()) else { return bad("control", format!("the model is to return to {back:x}")) }; let mut v = c.clone(); v.gpr[0] = unsafe { *slot(area::S_RAX) }; load(&mut v, false); b.recover(&mut v, &area_now());
                let Some(s) = self.asked(&v, b.ip) else { return bad("control", format!("model called for {:x}, never reached by the reference", b.ip)) }; let i = p.at(b.ip).map(|(n, k)| p.f[n].ins[k].i).unwrap(); if let Some(d) = self.diff(&v, s, true) { return bad("state at software instruction", format!("before {i} (step {s}): {d}")) }
                let stop = soft::transplant_soft_entry as *const () as u64 + soft::Blob::stop(); unsafe { *slot(area::S_RET) = stop } self.cur = s; sig = enter(&mut c, soft::transplant_soft_entry as *const () as u64); unsafe { *slot(area::S_RET) = back }
                if sig == libc::SIGTRAP && c.rip == stop + 1 {
                    let mut v = c.clone(); load(&mut v, false); let mut e = b.clone(); if i.op0_kind() == OpKind::Register && i.op0_register().is_vector_register() && i.op0_register().number() < 16 && InstructionInfoFactory::new().info(&i).op0_access() != OpAccess::Read { e.exact |= 1 << i.op0_register().number() } e.settle(&mut v, &area_now());
                    if s + 1 >= self.t.steps.len() { return bad("control", format!("the model did not fault at {i}")) } if let Some(d) = self.diff(&v, s + 1, true) { return bad("state after the model", format!("after {i} (step {s}): {d}")) } self.hit("model inside the program, checked"); (self.cur, self.floor) = (s + 1, s + 1); at = back; continue
                }
            }
            if p.soft > 0 && matches!(sig, libc::SIGSEGV | libc::SIGBUS) && !(ORIG - PAGE..AREA + area::SIZE as u64).contains(&c.rip) { // `Tracer::fault` and `unmade`: the model itself touched the bad address
                let b = unsafe { std::slice::from_raw_parts(AREA as *const u8, area::STATE) }.to_vec(); load(&mut c, false); soft::saved(&b, &mut c); let (back, i) = unsafe { (*slot(area::S_RET), soft::Record::from(std::slice::from_raw_parts(*slot(area::S_REC) as *const u8, std::mem::size_of::<soft::Record>())).ins) }; if let Some(k) = self.back.range(..=back).next_back() { k.1.settle(&mut c, &b) }
                let store = i.op0_kind() == OpKind::Memory; let steps: Vec<usize> = (self.cur..self.t.steps.len()).filter(|s| self.t.steps[*s].c.rip == i.ip() && self.t.steps[*s].tr).collect(); let Some(s) = steps.iter().copied().find(|s| self.diff(&c, *s, !store).is_none()) else { return bad("state after a fault in the model", match steps.last() { Some(s) => format!("{i} (step {s}): {}", self.diff(&c, *s, !store).unwrap()), None => format!("{i} is never reached by the reference") }) };
                if let Ok(true) = interp::step(&mut c, &i, &mut Checked) { self.hit("model faulted, then done by the supervisor"); push(&c); at = back; (self.cur, self.floor) = (s + 1, s + 1); continue }
                if self.t.steps[s].mended { push(&c); return Ok((self.mend(c, s), true)) } if s + 1 != self.t.steps.len() || !matches!(self.t.stop, Stop::Fault) { return bad("control", format!("the model faulted at {i}, which does not fault")) } self.hit("real fault in the model"); return Err(Verdict::Good)
            } if sig == libc::SIGTRAP && (ORIG..ORIG + 0x10000).contains(&(c.rip - 1)) { c.rip -= 1; return Ok((c, false)) }
            if !(JIT..self.end).contains(&c.rip) || !matches!(sig, libc::SIGILL | libc::SIGSEGV | libc::SIGBUS) { return bad("control", format!("signal {sig} at {:x}", c.rip)) }
            let Some(b) = self.back.range(..=c.rip).next_back().map(|x| x.1.clone()).filter(|b| c.rip < b.end) else { return bad("control", format!("signal {sig} at {:x}, which belongs to no instruction", c.rip)) }; let Some((n, k)) = p.at(b.ip) else { return bad("test", "no such instruction".into()) }; let i = p.f[n].ins[k].i;
            if sig == libc::SIGILL { // `Tracer::illegal`, inside translated code
                load(&mut c, false); b.recover(&mut c, &area_now()); let Some(mut s) = self.asked(&c, b.ip) else { return bad("control", format!("software instruction at {:x}, never reached by the reference", b.ip)) };
                if let Some(d) = self.diff(&c, s, true) { return bad("state at software instruction", format!("before {} (step {s}): {d}", i)) } let mut done = 0;
                loop {
                    let o = (c.rip - JIT) as usize; let bytes = &self.image[o..(o + 15).min(self.image.len())]; let j = Decoder::with_ip(64, bytes, c.rip, DecoderOptions::NONE).decode(); if j.is_invalid() || !foreign(j.code()) { break }
                    match interp::step(&mut c, &j, &mut Checked) { Ok(true) => { c.rip = j.next_ip(); s += 1; done += 1 } Ok(false) => return bad("control", format!("instruction the model does not know in the translation of {i}")), Err(_) if self.t.steps[s].mended => { push(&c); return Ok((self.mend(c, s), true)) } Err(_) => return Err(if s + 1 == self.t.steps.len() && matches!(self.t.stop, Stop::Fault) { Verdict::Good } else { Verdict::Bad("control", format!("unexpected fault in software at {i}")) }) }
                }
                if done == 0 { return bad("control", format!("invalid code in the translation of {i}")) } self.hit("software instruction"); push(&c); (self.cur, self.floor) = (s, s); at = c.rip; continue
            }
            // `Tracer::fault`
            load(&mut c, false); b.recover(&mut c, &area_now());
            // Which execution of this instruction was it? The first one whose state matches; if none does, the rewind is wrong.
            let steps: Vec<usize> = (self.cur..self.t.steps.len()).filter(|s| self.t.steps[*s].c.rip == b.ip).collect(); let store = p.f[n].ins[k].writes;
            // Some CPUs set the flags of the VEX form of vcvtps2ph even if its store then faults (`seqtest half` shows which). Such flags are no
            // difference, provided the conversion raises them: compared with each step by itself, as an earlier pass may have fewer flags than a later one.
            let mxcsr = c.mxcsr; let mut settle = |c: &mut Cpu, s: usize| { let w = &self.t.steps[s].c; c.mxcsr = mxcsr; if i.mnemonic() == Mnemonic::Vcvtps2ph && !needs_avx512(i.code()) && mxcsr & !half_flags(w, &i) == w.mxcsr & !half_flags(w, &i) && w.mxcsr & !mxcsr == 0 { c.mxcsr = w.mxcsr } };
            if let Some(s) = steps.iter().copied().find(|s| { settle(&mut c, *s); self.diff(&c, *s, !store).is_none() }) { settle(&mut c, s) }
            let Some(s) = steps.iter().copied().find(|s| self.diff(&c, *s, !store).is_none()) else { let s = steps.last().copied(); let real = matches!(self.t.stop, Stop::Fault) && s == Some(self.t.steps.len() - 1); return bad(if real { "state at a real fault" } else { "state after a rewind" }, match s { Some(s) => format!("{} (step {s}): {}", i, self.diff(&c, s, !store).unwrap()), None => format!("{i} is never reached by the reference") }) };
            *self.cov.rewound.entry(i.code()).or_default() += 1;
            if self.p.from > 0 && approx::is(i.code()) { self.hit("approximation of a certain vendor rewound after a fault") }
            if foreign(i.code()) { if let Ok(true) = interp::step(&mut c, &i, &mut Checked) { push(&c); at = b.next; (self.cur, self.floor) = (s + 1, s + 1); self.hit("rewound, then done in software"); continue } }
            if self.t.steps[s].mended { push(&c); return Ok((self.mend(c, s), true)) } if s + 1 != self.t.steps.len() || !matches!(self.t.stop, Stop::Fault) { return bad("control", format!("fault at {i}, which does not fault")) } self.hit("real fault delivered"); if let Some(d) = self.diff(&c, s, !store || !foreign(i.code())) { return bad("state at a real fault", format!("{i}: {d}")) } return Err(Verdict::Good)
        }
    }
}

fn run(p: &Program, cov: &mut Cover) -> Verdict {
    unsafe { TICKS = 0 } approx::force(p.from); open(false); let (c, m, a, pend) = initial(p);
    unsafe { std::ptr::write_bytes(ORIG as *mut u8, 0xcc, p.f.len() * SLOT as usize) } let exit = seq_exit as *const () as u64;
    for x in p.f.iter().flat_map(|f| &f.ins) { if foreign(x.i.code()) || is_branch(&x.i) { continue } let mut e = Encoder::new(64); if e.encode(&x.i, x.step).is_err() { return Verdict::Skip } let mut b = e.take_buffer(); b.extend([0xff, 0x25, 0, 0, 0, 0]); b.extend(exit.to_le_bytes()); unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), x.step as *mut u8, b.len()) } }
    let t = reference(p, c.clone(), &m, pend); open(false); let Some(t) = t else { return Verdict::Skip }; let planned = jumps(p); let mut placed: BTreeMap<u64, (Why, u64)> = BTreeMap::new();
    let mut pool = Pool::new(JIT); let mut end = JIT + Pool::SIZE as u64; let mut back = BTreeMap::new(); let mut copies: Vec<(u64, u64, u64)> = vec![]; let mut u = vec![]; let mut image = vec![0u8; Pool::SIZE];
    for (n, f) in p.f.iter().enumerate() {
        if !f.xlate { u.push(None); continue } let ins: Vec<Instruction> = f.ins.iter().enumerate().filter(|(k, _)| p.listed((n, *k))).map(|(_, x)| x.i).collect();
        let t = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| xlate::translate_as(&ins, way_in(p, n), end, &mut pool, |_| p.soft > 0, p.loose, &room(p, &ins, xlate::Room::new(&ins))))) { Ok(Ok(t)) => t, Ok(Err(_)) => { *cov.n.entry("programs with a function the translator refuses").or_default() += 1; return Verdict::Skip } Err(_) => return Verdict::Bad("translator panic", "see above".into()) };
        let put = |at: u64, b: &[u8]| { assert!(at + b.len() as u64 <= JIT + JIT_SIZE); unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), at as *mut u8, b.len()) } }; put(end, &t.code); image.resize((end - JIT) as usize, 0); image.extend(&t.code); for from in [Some(0), t.second].into_iter().flatten() { let mut d = Decoder::with_ip(64, &t.code[from..], end + from as u64, DecoderOptions::NONE); while d.can_decode() { let i = d.decode(); if i.code() == Code::Ud2 { break } if needs_avx512(i.code()) { put(i.ip(), &[0x0f, 0x0b]) } } } if t.second.is_some_and(|q| Decoder::with_ip(64, &t.code[q..], 0, DecoderOptions::NONE).into_iter().take_while(|i| i.code() != Code::Ud2).any(|i| i.mnemonic() == Mnemonic::Vpmaddubsw)) { *cov.n.entry("functions whose second version has a short vpdpbusd").or_default() += 1 } if t.second.is_some() { *cov.n.entry("functions with a second version").or_default() += 1 } end += (t.code.len() as u64 + 63) & !63;
        let mine = |a: u64| p.at(a).is_some_and(|k| k.0 == n); for (a, why) in planned.iter().filter(|x| mine(*x.0)) {
            let to = match why { Why::Entry => t.entry, Why::Return => match t.returns.iter().find(|r| r.0 == *a) { Some(r) => r.1, None => return Verdict::Bad("translator error", format!("no way back in at {a:x}")) },
                Why::Side => { let away: Vec<usize> = t.free.iter().copied().chain(t.back.get(&t.map[a]).into_iter().flat_map(|b| b.held.iter().map(|r| *r as usize))).collect(); let Ok(s) = xlate::side_entry(&away, &t.homes, t.live[a], t.valid.get(a).copied().unwrap_or(0), t.map[a], end, &mut pool) else { return Verdict::Bad("translator error", "side entry".into()) }; put(end, &s); let at = end; end += (s.len() as u64 + 63) & !63; at } }; placed.insert(*a, (*why, to)); }
        for (a, b) in &t.back { back.insert(*a, b.clone()); } copies.extend(&t.copies); u.push(Some(Unit { t }));
    }
    if pool.bytes.len() > Pool::SIZE { return Verdict::Bad("translator error", "constant pool overflow".into()) }
    // Of the original only what a translation reads is there; whoever executes it runs into a breakpoint.
    if p.loose { for f in &p.f { for x in &f.ins { let (n, o) = (constant(&x.i), (x.i.next_ip() - f.base) as usize); unsafe { std::ptr::copy_nonoverlapping(f.code[o - n as usize..o].as_ptr(), (x.i.next_ip() - n) as *mut u8, n as usize) } } } }
    unsafe { std::ptr::copy_nonoverlapping(pool.bytes.as_ptr(), JIT as *mut u8, pool.bytes.len()); for (a, (_, to)) in &placed { let mut j = [0xe9u8; 5]; j[1..].copy_from_slice(&(to.wrapping_sub(a + 5) as u32).to_le_bytes()); std::ptr::copy_nonoverlapping(j.as_ptr(), *a as *mut u8, 5) } std::ptr::copy_nonoverlapping(a.as_ptr(), AREA as *mut u8, a.len());
        std::ptr::write_bytes((AREA + area::S_GPR as u64) as *mut u8, 0x5a, area::STATE - area::S_GPR as usize); for (o, v) in [(area::S_SELF, AREA), (area::S_TAB, approx::tables()), (area::S_FN, if p.soft == 2 { GATE } else { soft::transplant_soft_entry as *const () as u64 })] { *((AREA + o as u64) as *mut u64) = v } } set_ram(&m);
    let homed: Vec<usize> = u.iter().enumerate().filter(|(_, x)| x.as_ref().is_some_and(|x| !x.t.homes.is_empty())).map(|(n, _)| n).collect(); *cov.n.entry("translated functions with homes").or_default() += homed.len() as u64;
    if t.steps.iter().any(|s| s.tr && p.at(s.c.rip).is_some_and(|k| homed.contains(&k.0))) { *cov.n.entry("programs that run code with homes").or_default() += 1 }
    for s in &t.steps { if let Some(k) = p.at(s.c.rip) { if s.tr { let code = p.f[k.0].ins[k.1].i.code(); *cov.forms.entry(code).or_default() += 1; if p.from > 0 && approx::is(code) { *cov.n.entry("approximations of a certain vendor in translated code").or_default() += 1 } } } } *cov.n.entry("instructions hidden from the translator by design, skipped").or_default() += t.skipped as u64; *cov.n.entry("reference steps").or_default() += t.steps.len() as u64;
    keep_copies(&copies);
    // The first stretch of each instruction, as `Tracer::boundary` has it.
    let places: Vec<u64> = if p.step > 0 { back.iter().filter(|(a, b)| !b.clean && !back.range(..**a).next_back().is_some_and(|p| p.1.ip == b.ip && p.1.end == **a)).map(|x| *x.0).collect() } else { vec![] };
    Run { p, t: &t, u, jumps: placed, back, image, end, cur: 0, floor: 0, cov, copies, places, past: 0, r: Rng::new(p.init, 99) }.run(c)
}

// ---- generating programs ----
/// Instructions by kind: AVX-512 with a lowering, AVX-512 left to software, VEX, legacy SSE.
struct Menu { fast: Vec<Code>, slow: Vec<Code>, vex: Vec<Code>, sse: Vec<Code>, int: Vec<Code> }
#[derive(Clone, Copy, PartialEq)]
enum To { Op(u32), Func(usize), End }
/// An instruction before it has an address; branches name their target.
#[derive(Clone)]
struct Op { id: u32, i: Instruction, to: Option<To> }
#[derive(Clone)]
struct Draft { f: Vec<(Vec<Op>, bool, bool, (u32, u32), u32)>, init: u64, start: Option<u32>, side: bool, soft: u8, mend: bool, from: u8, hard: bool, step: u8, loose: bool, within: bool }

/// SEQ_HARD=1: programs with far more faults at the edges of pages, longer writemasks, more masked bytes and words, more that begin with empty upper
/// halves, and holes in every kind of function.
fn hard() -> bool { static H: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *H.get_or_init(|| std::env::var("SEQ_HARD").is_ok_and(|v| v == "1")) }
/// What one function may use.
struct Style { low: Vec<u32>, high: Vec<u32>, edge: u64, faulty: bool, mem: u64 }
const GP: [u32; 11] = [0, 1, 2, 3, 5, 8, 9, 10, 11, 12, 13];

/// A random instruction of this form, preceded by whatever its memory operand needs.
fn fill(code: Code, r: &mut Rng, st: &Style) -> Option<Vec<Instruction>> {
    let oc = code.op_code(); let mut i = Instruction::default(); i.set_code(code); let evex = code.encoding() == EncodingKind::EVEX; let mut has_mem = None; let mut vsib = None; let mut pre = vec![];
    let v = |r: &mut Rng| if evex && r.one_in(3) { r.pick(&st.high) } else { r.pick(&st.low) };
    for n in 0..oc.op_count() {
        use OpCodeOperandKind::*; let k = oc.op_kind(n); let m = r.below(100) < st.mem; let set = |i: &mut Instruction, x: Register| { i.set_op_kind(n, OpKind::Register); i.set_op_register(n, x) };
        let imm = |i: &mut Instruction, r: &mut Rng, k: OpKind| { i.set_op_kind(n, k); let x = if r.one_in(2) { r.below(16) } else { r.next() }; match k { OpKind::Immediate8 => i.set_immediate8(x as u8), OpKind::Immediate8to32 => i.set_immediate8to32(x as i8 as i32), OpKind::Immediate8to64 => i.set_immediate8to64(x as i8 as i64), OpKind::Immediate32 => i.set_immediate32(x as u32), _ => i.set_immediate32to64(x as i32 as i64) } };
        match k {
            xmm_or_mem | ymm_or_mem | zmm_or_mem | k_or_mem | r8_or_mem | r16_or_mem | r32_or_mem | r64_or_mem if m => has_mem = Some(n), mem => has_mem = Some(n),
            xmm_reg | xmm_rm | xmm_vvvv | xmm_or_mem | xmm_is4 => { let x = v(r); set(&mut i, Register::XMM0 + x) } ymm_reg | ymm_rm | ymm_vvvv | ymm_or_mem | ymm_is4 => { let x = v(r); set(&mut i, Register::YMM0 + x) } zmm_reg | zmm_rm | zmm_vvvv | zmm_or_mem => { let x = v(r); set(&mut i, Register::ZMM0 + x) }
            k_reg | k_rm | k_vvvv | k_or_mem => set(&mut i, Register::K0 + r.below(8) as u32), kp1_reg => set(&mut i, Register::K0 + 2 * r.below(4) as u32),
            r8_or_mem | r8_reg => set(&mut i, r.pick(&[Register::AL, Register::CL, Register::DL, Register::BL, Register::R8L, Register::R9L, Register::R12L])), r16_or_mem | r16_reg | r16_rm => set(&mut i, Register::AX + r.pick(&GP)),
            r32_reg | r32_rm | r32_vvvv | r32_or_mem => set(&mut i, Register::EAX + r.pick(&GP)), r64_reg | r64_rm | r64_vvvv | r64_or_mem => set(&mut i, Register::RAX + r.pick(&GP)), cl => set(&mut i, Register::CL),
            mem_vsib32x | mem_vsib64x | mem_vsib32y | mem_vsib64y | mem_vsib32z | mem_vsib64z => {
                let b = match k { mem_vsib32x | mem_vsib64x => Register::XMM0, mem_vsib32y | mem_vsib64y => Register::YMM0, _ => Register::ZMM0 }; let mut x = v(r); if n > 0 && i.op0_register().is_vector_register() && i.op0_register().number() as u32 == x { x = 16 + (x + 1) % 16 }
                let at = if matches!(k, mem_vsib32x | mem_vsib32y | mem_vsib32z) { DATA + 256 } else { DATA + 384 }; pre.push(Instruction::with2(Code::EVEX_Vmovdqu32_zmm_k1z_zmmm512, Register::ZMM0 + x, MemoryOperand::with_base_displ(Register::RSI, at as i64 - DATA as i64 - 2048)).ok()?); has_mem = Some(n); vsib = Some(b + x) }
            imm8 | imm8_const_1 => imm(&mut i, r, OpKind::Immediate8), imm8sex32 => imm(&mut i, r, OpKind::Immediate8to32), imm8sex64 => imm(&mut i, r, OpKind::Immediate8to64), imm32 => imm(&mut i, r, OpKind::Immediate32), imm32sex64 => imm(&mut i, r, OpKind::Immediate32to64), _ => return Option::None,
        }
    }
    let to_mem = has_mem == Some(0); if oc.can_use_op_mask_register() && (oc.require_op_mask_register() || r.below(3) != 0) { i.set_op_mask(Register::K1 + r.below(7) as u32); if oc.can_use_zeroing_masking() && !to_mem && r.one_in(2) { i.set_zeroing_masking(true) } }
    if let Some(n) = has_mem {
        i.set_op_kind(n, OpKind::Memory); i.set_memory_base(Register::RSI); i.set_memory_displ_size(8); if oc.can_broadcast() && r.one_in(3) { i.set_is_broadcast(true) } let size = i.memory_size().size().max(1) as u64;
        let align = match code.encoding() { EncodingKind::Legacy => 16, _ => { let s = format!("{code:?}").to_lowercase(); if ["movdqa", "movap", "movnt"].iter().any(|x| s.contains(x)) { size.max(16) } else { 1 } } };
        let addr = if vsib.is_some() { if r.one_in(2) { DATA + PAGE - 8 * (1 + r.below(24)) } else { DATA + 2048 } } else if r.below(100) < st.edge { let over = if st.faulty && (i.op_mask() != Register::None || r.one_in(if hard() { 12 } else { 3 })) { r.below(size + 1) & (!0 << r.below(4)) } else { 0 }; if r.one_in(3) { DATA - over } else { DATA + PAGE - size + over } } else { DATA + 1024 + r.below(2048 - 64) } & !(align - 1);
        // Stores stay away from the index table.
        let addr = if to_mem && addr < DATA + 512 && addr + size > DATA + 200 { DATA + 1024 } else { addr }; let used: Vec<Register> = (0..oc.op_count()).filter(|n| i.op_kind(*n) == OpKind::Register).map(|n| i.op_register(n).full_register()).collect();
        let base = if r.one_in(3) { let b = Register::RAX + r.pick(&[0u32, 1, 2, 3, 5, 8, 9, 12, 13]); let d = r.pick(&[0i64, 0, 8, -64, 127, 0x1230]); if to_mem && used.contains(&b) { Register::RSI } else { pre.push(Instruction::with2(Code::Lea_r64_m, b, MemoryOperand::with_base_displ(Register::RSI, addr as i64 - DATA as i64 - 2048 - d)).ok()?); i.set_memory_base(b); i.set_memory_displacement64(d as u64); b } } else { Register::RSI };
        if base == Register::RSI { match r.below(if vsib.is_some() { 1 } else { 10 }) { 0 | 1 => { i.set_memory_base(Register::RDI); i.set_memory_displacement64(addr.wrapping_sub(DATA)) } 2 => { i.set_memory_base(Register::RIP); i.set_memory_displacement64(addr) } 3 => { i.set_memory_base(Register::ESI); i.set_memory_displ_size(4); i.set_memory_displacement64(addr.wrapping_sub(DATA + 2048) & 0xffff_ffff) } _ => i.set_memory_displacement64(addr.wrapping_sub(DATA + 2048)) } }
        if let Some(x) = vsib { i.set_memory_index(x); i.set_memory_index_scale(1 << r.below(4)) }
        else if matches!(i.memory_base(), Register::RSI | Register::RDI) && r.one_in(3) { let x = Register::RAX + r.pick(&[0u32, 1, 2, 8, 9, 10]); if !used.contains(&x) { let (k, s) = (r.below(40), 1u32 << r.below(4)); pre.push(Instruction::with2(Code::Mov_r32_imm32, x.full_register32(), k as u32).ok()?); i.set_memory_index(x); i.set_memory_index_scale(s); i.set_memory_displacement64(i.memory_displacement64().wrapping_sub(k * s as u64)) } }
    } else if oc.can_use_rounding_control() && r.one_in(5) { i.set_rounding_control(r.pick(&[RoundingControl::RoundToNearest, RoundingControl::RoundDown, RoundingControl::RoundUp, RoundingControl::RoundTowardZero])) } else if oc.can_suppress_all_exceptions() && !oc.can_use_rounding_control() && r.one_in(5) { i.set_suppress_all_exceptions(true) }
    // Pointers stay pointers, counters stay counters.
    pre.push(i); Some(pre)
}

impl Menu {
    fn new() -> Self {
        use CpuidFeature as F; let mut m = Menu { fast: vec![], slow: vec![], vex: vec![], sse: vec![], int: vec![] }; let mut r = Rng::new(1, 1); let st = Style { low: (0..16).collect(), high: (16..32).collect(), edge: 0, faulty: false, mem: 30 }; let (c0, ram0, ..) = initial(&Program { f: vec![], init: 1, start: 0, side: false, soft: 0, tails: false, mend: false, from: 0, zero: false, hard: false, step: 0, loose: false, within: false }); set_ram(&ram0);
        for code in Code::values() {
            let oc = code.op_code(); if !oc.is_instruction() || !oc.mode64() { continue } let f = code.cpuid_features(); let name = format!("{code:?}");
            if needs_avx512(code) {
                if f.iter().any(|x| format!("{x:?}").contains("FP16")) { continue } let mut fast = false; let mut known = false;
                for _ in 0..12 { let Some(v) = fill(code, &mut r, &st) else { break }; let mut i = *v.last().unwrap(); let mut e = Encoder::new(64); if e.encode(&i, ORIG).is_err() { continue } let b = e.take_buffer(); i = Decoder::with_ip(64, &b, ORIG, DecoderOptions::NONE).decode();
                    let mut c = c0.clone(); for j in &v[..v.len() - 1] { let mut j = *j; j.set_ip(0); if j.mnemonic() == Mnemonic::Vmovdqu32 { let _ = interp::step(&mut c, &j, &mut Checked); } else if j.code() == Code::Mov_r32_imm32 { c.gpr[j.op0_register().number()] = j.immediate32() as u64 } else { c.gpr[j.op0_register().number()] = c.gpr[6].wrapping_add(j.memory_displacement64()) } } if matches!(interp::step(&mut c, &i, &mut Checked), Ok(true)) { known = true }
                    let mut ret = Instruction::with(Code::Retnq); ret.set_ip(i.next_ip()); ret.set_len(1); let mut pool = Pool::new(JIT); if let Ok(Ok(t)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| xlate::translate(&[i, ret], ORIG, JIT + 4096, &mut pool, |_| false))) { fast |= t.slow == 0 } }
                if known { if fast { m.fast.push(code) } else { m.slow.push(code) } } continue
            }
            let (vex, sse) = (code.encoding() == EncodingKind::VEX, code.encoding() == EncodingKind::Legacy); if !vex && !sse || oc.op_count() == 0 { continue }
            let ok = if vex { f.iter().all(|x| matches!(x, F::AVX | F::AVX2 | F::FMA | F::F16C | F::BMI1 | F::BMI2 | F::AES | F::PCLMULQDQ)) } else { f.iter().all(|x| matches!(x, F::SSE | F::SSE2 | F::SSE3 | F::SSSE3 | F::SSE4_1 | F::SSE4_2 | F::AES | F::PCLMULQDQ)) };
            if !ok || ["mxcsr", "maskmovdq", "Vzero", "gather", "fence", "prefetch", "clflush", "monitor", "mwait", "Movnti"].iter().any(|x| name.contains(x)) { continue }
            let vector = (0..oc.op_count()).any(|n| format!("{:?}", oc.op_kind(n)).contains("mm_")); let mut works = 0;
            for _ in 0..8 { let Some(v) = fill(code, &mut r, &Style { low: (0..16).collect(), high: (16..32).collect(), edge: 0, faulty: false, mem: 0 }) else { break }; let i = v[v.len() - 1]; let mut e = Encoder::new(64); let mut c = c0.clone(); for j in &v[..v.len() - 1] { if j.code() == Code::Mov_r32_imm32 { c.gpr[j.op0_register().number()] = j.immediate32() as u64 } else { c.gpr[j.op0_register().number()] = c.gpr[6].wrapping_add(j.memory_displacement64()) } }
                if e.encode(&i, STEP).is_err() { continue } let mut b = e.take_buffer(); b.extend([0xff, 0x25, 0, 0, 0, 0]); b.extend((seq_exit as *const () as u64).to_le_bytes()); unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), STEP as *mut u8, b.len()) } if enter(&mut c, STEP) == 0 { works += 1 } }
            if works > 0 { if !vector { if vex { m.int.push(code) } } else if vex { m.vex.push(code) } else { m.sse.push(code) } }
        }
        use Code::*; m.int.extend([Add_r64_rm64, Add_rm64_r64, Add_r32_rm32, Sub_r64_rm64, Sub_rm32_r32, And_r64_rm64, Or_r32_rm32, Xor_r64_rm64, Cmp_r64_rm64, Cmp_rm64_r64, Cmp_rm32_imm8, Test_rm64_r64, Adc_r64_rm64, Sbb_r64_rm64, Mov_r64_rm64, Mov_rm64_r64, Mov_r32_rm32, Mov_rm32_r32, Imul_r64_rm64, Imul_r32_rm32, Shl_rm64_imm8, Shr_rm32_imm8, Sar_rm64_imm8, Rol_rm64_imm8, Shl_rm64_CL, Neg_rm64, Not_rm64, Inc_rm64, Dec_rm32,
            Add_rm64_imm8, Sub_rm64_imm32, And_rm32_imm32, Sete_rm8, Setb_rm8, Setg_rm8, Seto_rm8, Setp_rm8, Cmove_r64_rm64, Cmovb_r32_rm32, Cmovg_r64_rm64, Movzx_r32_rm8, Movzx_r32_rm16, Movsxd_r64_rm32, Movsx_r64_rm8, Bswap_r64, Bt_rm64_imm8, Bsf_r64_rm64, Popcnt_r64_rm64, Tzcnt_r32_rm32, Lzcnt_r64_rm64, Mov_rm8_r8, Mov_r8_rm8, Mul_rm64, Xchg_rm64_r64, Cwd, Cdq, Cqo, Lahf, Sahf, Stc, Clc, Cmc]);
        m
    }
}

const APPROX: [Code; 12] = { use Code::*; [Rcpps_xmm_xmmm128, Rcpss_xmm_xmmm32, Rsqrtps_xmm_xmmm128, Rsqrtss_xmm_xmmm32, VEX_Vrcpps_xmm_xmmm128, VEX_Vrcpps_ymm_ymmm256, VEX_Vrcpss_xmm_xmm_xmmm32, VEX_Vrsqrtps_xmm_xmmm128, VEX_Vrsqrtps_ymm_ymmm256, VEX_Vrsqrtss_xmm_xmm_xmmm32, Rcpps_xmm_xmmm128, VEX_Vrsqrtps_ymm_ymmm256] };
struct Maker<'a> { /// more functions that use the red zone
    red: bool, from: u8, r: Rng, m: &'a Menu, next: u32, st: Style }
impl Maker<'_> {
    fn op(&mut self, i: Instruction, to: Option<To>) -> Op { self.next += 1; Op { id: self.next, i, to } }
    fn any(&mut self, list: u8) -> Vec<Op> {
        for _ in 0..20 { let m = self.m; let code = match list { 0 | 1 | 2 if self.from > 0 && self.r.one_in(6) => self.r.pick(&APPROX), 0 => { if self.r.one_in(12) { self.r.pick(&m.slow) } else { self.r.pick(&m.fast) } } 1 => self.r.pick(&m.vex), 2 => self.r.pick(&m.sse), _ => self.r.pick(&m.int) };
            if let Some(v) = fill(code, &mut self.r, &self.st) { return v.into_iter().map(|i| self.op(i, None)).collect() } } vec![]
    }
    /// Common instructions, so that values flow from one to the next more often than among a thousand forms.
    fn common(&mut self) -> Vec<Op> { use Code::*; if hard() && self.r.one_in(4) { let c = self.r.pick(&[EVEX_Vmovdqu8_zmm_k1z_zmmm512, EVEX_Vmovdqu16_ymm_k1z_ymmm256, EVEX_Vpaddb_zmm_k1z_zmm_zmmm512, EVEX_Vpblendmb_zmm_k1z_zmm_zmmm512, EVEX_Vpcmpb_kr_k1_zmm_zmmm512_imm8, EVEX_Vpandd_ymm_k1z_ymm_ymmm256b32, EVEX_Vpabsw_zmm_k1z_zmmm512]); return match fill(c, &mut self.r, &self.st) { Some(v) => v.into_iter().map(|i| self.op(i, None)).collect(), None => vec![] } } let c = self.r.pick(&[EVEX_Vmovdqu32_zmm_k1z_zmmm512, EVEX_Vmovdqu64_zmmm512_k1z_zmm, EVEX_Vmovdqu8_zmmm512_k1z_zmm, EVEX_Vpaddd_zmm_k1z_zmm_zmmm512b32, EVEX_Vpaddd_ymm_k1z_ymm_ymmm256b32, EVEX_Vpaddd_xmm_k1z_xmm_xmmm128b32, EVEX_Vpxord_zmm_k1z_zmm_zmmm512b32, EVEX_Vpsubb_zmm_k1z_zmm_zmmm512, EVEX_Vfmadd231pd_zmm_k1z_zmm_zmmm512b64_er, EVEX_Vcvtps2pd_zmm_k1z_ymmm256b32_sae, EVEX_Vcvtph2ps_zmm_k1z_ymmm256_sae, EVEX_Vaddps_zmm_k1z_zmm_zmmm512b32_er, EVEX_Vpcmpeqb_kr_k1_zmm_zmmm512, EVEX_Vpcmpud_kr_k1_zmm_zmmm512b32_imm8, EVEX_Vpternlogd_zmm_k1z_zmm_zmmm512b32_imm8, EVEX_Vpbroadcastd_zmm_k1z_r32, EVEX_Vextracti64x4_ymmm256_k1z_zmm_imm8, EVEX_Vinserti64x4_zmm_k1z_zmm_ymmm256_imm8, VEX_Kmovq_kr_r64, VEX_Kmovd_r32_kr, VEX_Kortestw_kr_kr, VEX_Kortestq_kr_kr]); match fill(c, &mut self.r, &self.st) { Some(v) => v.into_iter().map(|i| self.op(i, None)).collect(), None => vec![] } }
    fn mov(&mut self, reg: Register, v: u32) -> Op { let i = Instruction::with2(Code::Mov_r32_imm32, reg, v).unwrap(); self.op(i, None) }
    fn block(&mut self, mut budget: i64, depth: usize, calls: &[usize], w: [u64; 5]) -> Vec<Op> {
        let mut o: Vec<Op> = vec![];
        while budget > 0 {
            let mut x = self.r.below(w.iter().sum()); let mut kind = 0; while x >= w[kind] { x -= w[kind]; kind += 1 }
            let v = match kind { 0 => if self.r.one_in(3) { self.common() } else { self.any(0) }, 1 => self.any(1), 2 => self.any(2), 3 => self.any(3), _ => self.control(budget, depth, calls, w) }; budget -= v.len().max(1) as i64; o.extend(v)
        } o
    }
    fn nop(&mut self) -> Op { self.op(Instruction::with(Code::Nopd), None) }
    /// Sometimes a call and one short instruction, so that a jump at the place the call returns to would overwrite whatever comes next.
    fn tight(&mut self, calls: &[usize]) -> Vec<Op> { if calls.is_empty() || !self.r.one_in(3) { return vec![] } let t = self.r.pick(calls); let i = Instruction::with_branch(Code::Call_rel32_64, 0).unwrap(); let mut v = vec![self.op(i, Some(To::Func(t))), self.nop()];
        // ... and sometimes that is an instruction which may fault: then the program comes back to it although nothing else goes there.
        if self.r.one_in(2) { let st = Style { low: self.st.low.clone(), high: self.st.high.clone(), edge: 100, faulty: true, mem: 100 }; for _ in 0..8 { let c = if self.r.one_in(4) { self.r.pick(&self.m.sse) } else { self.r.pick(&self.m.fast) }; if let Some(f) = fill(c, &mut self.r, &st) { if f.len() == 1 && f[0].op_kinds().any(|k| k == OpKind::Memory) { let i = f[0]; v.push(self.op(i, None)); break } } } } v }
    /// `rax` = address of a place, as a label the translator can see or as a plain number.
    fn address(&mut self, id: u32, plain: bool) -> Op { let i = if plain { Instruction::with2(Code::Mov_r32_imm32, Register::EAX, 0u32) } else { Instruction::with2(Code::Lea_r64_m, Register::RAX, MemoryOperand::with_displ(0, 8)) }.unwrap(); self.op(i, Some(To::Op(id))) }
    /// This form on these registers.
    fn form(&mut self, code: Code, regs: &[u32]) -> Op {
        let oc = code.op_code(); let mut i = Instruction::default(); i.set_code(code); let mut v = regs.iter();
        for n in 0..oc.op_count() { let k = format!("{:?}", oc.op_kind(n)); if k.contains("mm_") { let b = if k.starts_with('z') { Register::ZMM0 } else if k.starts_with('y') { Register::YMM0 } else { Register::XMM0 }; i.set_op_kind(n, OpKind::Register); i.set_op_register(n, b + *v.next().unwrap()) } else { i.set_op_kind(n, OpKind::Immediate8); i.set_immediate8(self.r.next() as u8) } }
        if code.encoding() == EncodingKind::EVEX && self.r.below(5) < 2 { i.set_op_mask(Register::K1 + self.r.below(7) as u32); i.set_zeroing_masking(self.r.one_in(2)) } self.op(i, None)
    }
    /// Absolute values of bytes that are moved about and end up as the unsigned operand of `vpdpbusd`, for which the translator has a shorter way
    /// if it can prove that no byte is above 128. Some of what happens to them keeps that true, some looks as if it did.
    fn absolute(&mut self, calls: &[usize]) -> Vec<Op> {
        use Code::*; const ABS: [Code; 7] = [EVEX_Vpabsb_zmm_k1z_zmmm512, EVEX_Vpabsb_zmm_k1z_zmmm512, EVEX_Vpabsb_ymm_k1z_ymmm256, EVEX_Vpabsb_xmm_k1z_xmmm128, VEX_Vpabsb_ymm_ymmm256, VEX_Vpsignb_ymm_ymm_ymmm256, Pabsb_xmm_xmmm128];
        const ONE: [Code; 20] = [EVEX_Vmovdqa64_zmm_k1z_zmmm512, EVEX_Vmovdqu8_zmm_k1z_zmmm512, EVEX_Vmovdqu8_zmm_k1z_zmmm512, EVEX_Vmovdqa32_ymm_k1z_ymmm256, EVEX_Vmovaps_zmm_k1z_zmmm512, VEX_Vmovdqa_ymm_ymmm256, VEX_Vmovdqu_xmm_xmmm128, Movdqa_xmm_xmmm128, EVEX_Vpermq_zmm_k1z_zmmm512b64_imm8, EVEX_Vpermq_ymm_k1z_ymmm256b64_imm8, EVEX_Vpermpd_zmm_k1z_zmmm512b64_imm8, VEX_Vpermq_ymm_ymmm256_imm8, EVEX_Vpshufd_zmm_k1z_zmmm512b32_imm8, EVEX_Vpbroadcastd_zmm_k1z_xmmm32, EVEX_Vpbroadcastq_zmm_k1z_xmmm64, EVEX_Vextracti32x4_xmmm128_k1z_zmm_imm8, EVEX_Vextracti64x4_ymmm256_k1z_zmm_imm8, VEX_Vextracti128_xmmm128_ymm_imm8, EVEX_Vpabsb_zmm_k1z_zmmm512, EVEX_Vpsllw_zmm_k1z_zmmm512_imm8];
        const TWO: [Code; 26] = [EVEX_Vpermq_zmm_k1z_zmm_zmmm512b64, EVEX_Vpermq_ymm_k1z_ymm_ymmm256b64, EVEX_Vpermpd_zmm_k1z_zmm_zmmm512b64, EVEX_Vpshufb_zmm_k1z_zmm_zmmm512, EVEX_Vpandd_zmm_k1z_zmm_zmmm512b32, EVEX_Vpandnq_zmm_k1z_zmm_zmmm512b64, EVEX_Vpminub_zmm_k1z_zmm_zmmm512, EVEX_Vpunpcklbw_zmm_k1z_zmm_zmmm512, EVEX_Vpunpckhqdq_zmm_k1z_zmm_zmmm512b64, EVEX_Vpunpckldq_ymm_k1z_ymm_ymmm256b32, EVEX_Vinserti64x4_zmm_k1z_zmm_ymmm256_imm8, EVEX_Vinserti32x4_zmm_k1z_zmm_xmmm128_imm8, EVEX_Vshufi32x4_zmm_k1z_zmm_zmmm512b32_imm8, EVEX_Vshufi64x2_zmm_k1z_zmm_zmmm512b64_imm8, VEX_Vpunpcklqdq_ymm_ymm_ymmm256, VEX_Vinserti128_ymm_ymm_xmmm128_imm8, VEX_Vpand_ymm_ymm_ymmm256, VEX_Vpsignb_ymm_ymm_ymmm256, EVEX_Vpaddb_zmm_k1z_zmm_zmmm512, EVEX_Vpord_zmm_k1z_zmm_zmmm512b32, EVEX_Vpmaxub_zmm_k1z_zmm_zmmm512, EVEX_Vpminsb_zmm_k1z_zmm_zmmm512, EVEX_Vpxord_zmm_k1z_zmm_zmmm512b32, VEX_Vpor_ymm_ymm_ymmm256, Por_xmm_xmmm128, Pshufb_xmm_xmmm128];
        let high = self.r.one_in(3); let mut all: Vec<u32> = if high { (0..32).collect() } else { (0..16).collect() }; for n in (1..all.len()).rev() { let k = self.r.below(n as u64 + 1) as usize; all.swap(n, k) } let (t, u, acc) = (all[..3].to_vec(), all[3..5].to_vec(), all[5]);
        let ok = move |c: Code| !high || c.encoding() == EncodingKind::EVEX; let abs = |s: &mut Self, d: u32| { let c = loop { let c = s.r.pick(&ABS); if ok(c) { break c } }; let x = if s.r.one_in(2) { s.r.pick(&u) } else { d }; let regs = [d, x, x]; let mut o = s.form(c, if c == VEX_Vpsignb_ymm_ymm_ymmm256 { &regs } else { &regs[..2] }); if s.r.below(3) != 0 { o.i.set_op_mask(Register::None); o.i.set_zeroing_masking(false) } o };
        let step = |s: &mut Self| { let two = s.r.one_in(2); let c = loop { let c = if two { s.r.pick(&TWO) } else { s.r.pick(&ONE) }; if ok(c) { break c } }; let d = s.r.pick(&t); let any = |s: &mut Self| if s.r.one_in(4) { s.r.pick(&u) } else { s.r.pick(&t) }; let (a, b) = (any(s), any(s)); if two && c.encoding() != EncodingKind::Legacy { s.form(c, &[d, a, b]) } else { s.form(c, &[d, a]) } };
        let dot = |s: &mut Self| { let c = s.r.pick(&[EVEX_Vpdpbusd_zmm_k1z_zmm_zmmm512b32, EVEX_Vpdpbusd_zmm_k1z_zmm_zmmm512b32, EVEX_Vpdpbusd_ymm_k1z_ymm_ymmm256b32]); let (a, b) = (s.r.pick(&t), s.r.pick(&u)); s.form(c, &[acc, a, b]) };
        let br = |s: &mut Self, c: Code, id: u32| { let i = Instruction::with_branch(c, 0).unwrap(); s.op(i, Some(To::Op(id))) }; let mut o = vec![]; for d in t.clone() { if self.r.one_in(8) { continue } let x = abs(self, d); o.push(x) }
        // An old form leaves the upper part as it was, and that is not bounded.
        if !high && self.r.one_in(4) { let (d, x) = (self.r.pick(&t), self.r.pick(&u)); let mut a = self.form(EVEX_Vmovdqu8_zmm_k1z_zmmm512, &[d, x]); a.i.set_op_mask(Register::None); a.i.set_zeroing_masking(false); o.push(a); let c = self.r.pick(&[Pabsb_xmm_xmmm128, Movdqa_xmm_xmmm128]); let b = self.r.pick(&t); let a = self.form(c, &[d, b]); o.push(a) } for _ in 0..self.r.below(3) { let x = step(self); o.push(x) }
        let n = 1 + self.r.below(4) as u32; o.push(self.mov(Register::R15D, n)); let top = self.nop(); let id = top.id; o.push(top);
        for _ in 0..1 + self.r.below(3) {
            for _ in 0..self.r.below(3) { let x = step(self); if self.r.one_in(3) { let end = self.nop(); let c = self.r.pick(&[Je_rel32_64, Jb_rel32_64, Js_rel32_64, Jp_rel32_64]); o.push(br(self, c, end.id)); o.push(x); o.push(end) } else { o.push(x) } }
            if self.r.one_in(4) { let d = self.r.pick(&t); let x = abs(self, d); o.push(x) } if !calls.is_empty() && self.r.one_in(12) { let f = self.r.pick(calls); let i = Instruction::with_branch(Call_rel32_64, 0).unwrap(); o.push(self.op(i, Some(To::Func(f)))) } let x = dot(self); o.push(x); }
        if self.r.one_in(2) { let x = step(self); o.push(x) } let i = Instruction::with1(Dec_rm32, Register::R15D).unwrap(); o.push(self.op(i, None)); o.push(br(self, Jne_rel32_64, id)); o
    }
    /// Two ways to one place: on one an upper half has been set, on the other cleared, and it is written again before anything looks at its validity
    /// byte. So the byte is left out of date, and what it should say depends on the way: nobody may be stopped there.
    fn joined(&mut self) -> Vec<Op> {
        use Code::*; let low = self.st.low.clone(); let d = self.r.pick(&low); let e = loop { let e = self.r.below(16) as u32; if e != d { break e } }; let (a, b) = (16 + self.r.below(16) as u32, 16 + self.r.below(16) as u32);
        let br = |s: &mut Self, c: Code, id: u32| { let i = Instruction::with_branch(c, 0).unwrap(); s.op(i, Some(To::Op(id))) }; let wide = |s: &mut Self, x: [u32; 3]| { let mut o = s.form(EVEX_Vpaddd_zmm_k1z_zmm_zmmm512b32, &x); o.i.set_op_mask(Register::None); o.i.set_zeroing_masking(false); o };
        // cleared, and noted, because the load may fault
        let mut o = vec![]; if self.r.below(3) != 0 { o.push(self.form(VEX_Vpaddd_ymm_ymm_ymmm256, &[d, e, d])); let g = Register::RAX + self.r.pick(&GP); let i = Instruction::with2(Mov_r64_rm64, g, MemoryOperand::with_base(Register::RSI)).unwrap(); o.push(self.op(i, None)) }
        let (other, end) = (self.nop(), self.nop()); let c = self.r.pick(&[Je_rel32_64, Jne_rel32_64, Jb_rel32_64, Js_rel32_64, Jp_rel32_64]); o.push(br(self, c, other.id)); o.push(wide(self, [d, a, b])); o.push(br(self, Jmp_rel32_64, end.id)); o.push(other); o.push(self.form(VEX_Vpaddd_ymm_ymm_ymmm256, &[d, d, d])); o.push(end);
        o.push(wide(self, [e, d, a])); o.push(wide(self, [d, a, b])); o
    }
    /// A counted loop; sometimes the counter's flags must survive a lowering.
    fn counted(&mut self, budget: i64, depth: usize, calls: &[usize], w: [u64; 5]) -> Vec<Op> {
        use Code::*; let mut o = vec![]; let nop = |s: &mut Self| s.op(Instruction::with(Nopd), None); let br = |s: &mut Self, c: Code, t: To| { let i = Instruction::with_branch(c, 0).unwrap(); s.op(i, Some(t)) };
        let c = if depth == 0 { Register::R15D } else { Register::R14D }; let n = 1 + self.r.below(4) as u32; o.push(self.mov(c, n)); let body = self.block((budget / 2).max(2), depth + 1, calls, w); let top = nop(self); let id = top.id; o.push(top); o.extend(body); let i = Instruction::with1(Dec_rm32, c).unwrap(); o.push(self.op(i, None)); if self.r.one_in(2) { let v = if self.r.one_in(2) { self.common() } else { self.any(0) }; if v.iter().all(|x| x.i.mnemonic() != Mnemonic::Kortestw && x.i.mnemonic() != Mnemonic::Kortestq && !format!("{:?}", x.i.mnemonic()).contains("comi") && !format!("{:?}", x.i.mnemonic()).starts_with("Ktest")) { o.extend(v) } } o.push(br(self, Jne_rel32_64, To::Op(id))); o
    }
    fn control(&mut self, budget: i64, depth: usize, calls: &[usize], w: [u64; 5]) -> Vec<Op> {
        use Code::*; const J: [Code; 16] = [Jo_rel32_64, Jno_rel32_64, Jb_rel32_64, Jae_rel32_64, Je_rel32_64, Jne_rel32_64, Jbe_rel32_64, Ja_rel32_64, Js_rel32_64, Jns_rel32_64, Jp_rel32_64, Jnp_rel32_64, Jl_rel32_64, Jge_rel32_64, Jle_rel32_64, Jg_rel32_64]; let nop = |s: &mut Self| s.op(Instruction::with(Nopd), None); let br = |s: &mut Self, c: Code, t: To| { let i = Instruction::with_branch(c, 0).unwrap(); s.op(i, Some(t)) };
        let red = |s: &mut Self| { let d = 8 * s.r.below(16) as i64; if s.red && s.r.one_in(3) { -8 } else { -128 + d } }; let mut o = vec![];
        let what = if self.red && self.r.one_in(3) { 10 } else { self.r.below(12) };
        match what {
            0..=2 if depth < 2 && budget > 4 => return self.counted(budget, depth, calls, w),
            3 | 4 => { let body = self.block(1 + self.r.clone().below(5) as i64, depth.max(1), calls, w); let end = nop(self); let j = self.r.pick(&J); o.push(br(self, j, To::Op(end.id))); o.extend(body); let v = self.tight(calls); o.extend(v); if self.r.one_in(3) { let other = self.block(2, 2, &[], w); let e2 = nop(self); o.push(br(self, Jmp_rel32_64, To::Op(e2.id))); o.push(end); o.extend(other); o.push(e2) } else { o.push(end) } }
            5 => { let end = nop(self); let j = self.r.pick(&J); o.push(br(self, j, To::Op(end.id))); if self.r.one_in(3) { let t = if !calls.is_empty() && self.r.one_in(2) { To::Func(self.r.pick(calls)) } else { To::End }; o.push(br(self, Jmp_rel32_64, t)) } else { let i = Instruction::with(Retnq); o.push(self.op(i, None)) } o.push(end) }
            6 | 7 if !calls.is_empty() => { let t = self.r.pick(calls); if self.r.one_in(4) { let i = Instruction::with2(Lea_r64_m, Register::RAX, MemoryOperand::with_displ(0, 8)).unwrap(); o.push(self.op(i, Some(To::Func(t)))); let i = Instruction::with1(Call_rm64, Register::RAX).unwrap(); o.push(self.op(i, None)) } else { o.push(br(self, Call_rel32_64, To::Func(t))) } }
            8 => { let i = Instruction::with(if self.r.one_in(8) { VEX_Vzeroall } else { VEX_Vzeroupper }); o.push(self.op(i, None)) }
            9 => { let (a, b) = (Register::RAX + self.r.pick(&GP), Register::RAX + self.r.pick(&GP)); let fl = self.r.one_in(3); let i = if fl { Instruction::with(Pushfq) } else { Instruction::with1(Push_r64, a).unwrap() }; o.push(self.op(i, None)); o.extend(self.block(2, 2, calls, w)); let i = if fl { Instruction::with(Popfq) } else { Instruction::with1(Pop_r64, b).unwrap() }; o.push(self.op(i, None)) }
            10 => { // the red zone below rsp belongs to the function
                let at = red(self); let z = Register::ZMM0 + self.r.pick(&self.st.low.clone()); let g = Register::RAX + self.r.pick(&GP); let m = MemoryOperand::with_base_displ(Register::RSP, at); let i = if at == -128 { Instruction::with2(EVEX_Vmovdqu32_zmmm512_k1z_zmm, m, z) } else { Instruction::with2(Mov_rm64_r64, m, g) }.unwrap(); o.push(self.op(i, None)); let w2 = [w[0], w[1], w[2], w[3], 0]; o.extend(self.block(3, 2, &[], w2)); let i = if at == -128 { Instruction::with2(EVEX_Vmovdqu32_zmm_k1z_zmmm512, z, m) } else { Instruction::with2(Mov_r64_rm64, g, m) }.unwrap(); o.push(self.op(i, None)) }
            _ => { // a jump table: an indirect jump to a place in this function
                let mut mid = self.block(2, 2, &[], w); let v = self.tight(calls); mid.extend(v); let end = nop(self); let plain = self.r.one_in(2);
                // or, as code that switches stacks does, by returning to an address it has pushed
                if self.r.one_in(3) { o.push(self.address(end.id, false)); let i = Instruction::with1(Push_r64, Register::RAX).unwrap(); o.push(self.op(i, None)); let i = Instruction::with(Retnq); o.push(self.op(i, None)) } else { o.push(self.address(end.id, plain)); let i = Instruction::with1(Jmp_rm64, Register::RAX).unwrap(); o.push(self.op(i, None)) } o.extend(mid); o.push(end) }
        } o
    }
}
fn make(seed: u64, index: u64, m: &Menu) -> Draft {
    let hard = hard(); let mut r = Rng::new(seed, index); let nf = 2 + r.below(4) as usize; let mut kinds = vec![(false, false)]; for n in 1..nf { kinds.push(if n > 1 && r.one_in(3) { (false, false) } else { (true, r.below(3) != 0) }) }
    let mut d = Draft { f: vec![], init: r.next() >> 16, start: None, side: r.one_in(2), soft: r.pick(&[0, 0, 1, 2]), mend: r.one_in(2), from: 0, hard, step: match std::env::var("SEQ_STEP").as_deref() { Ok(v @ ("0" | "1" | "2")) => v.parse().unwrap(), _ => { let mut r = Rng::new(seed ^ 0x57e9, index); if r.one_in(6) { 1 + r.one_in(5) as u8 } else { 0 } } }, loose: Rng::new(seed ^ 0x1005e, index).one_in(6), within: Rng::new(seed ^ 0x3171, index).one_in(2) }; { let mut r = Rng::new(!seed, index); if r.one_in(4) { d.from = 1 + r.below(2) as u8; if !r.one_in(10) { d.soft = 1 + r.below(2) as u8 } } } let faulty = r.one_in(4) || hard; let mem = r.pick(if hard { &[30, 50, 80] } else { &[10, 30, 50] }); let shared: Vec<u32> = { let a = r.below(12) as u32; (a..a + 4).collect() }; let mut k = Maker { red: d.loose && d.within, from: d.from, r: r.clone(), m, next: 0, st: Style { low: vec![], high: (16..32).collect(), edge: if hard { 45 } else { 10 }, faulty, mem } };
    let mut cold: Vec<(Vec<Op>, bool, bool, (u32, u32), u32)> = vec![];
    // One program in six has the `absolute` pattern, most of these with the empty upper halves that lead to the second version of a function.
    let absolute = { let mut r = Rng::new(seed ^ 0xab5, index); if r.one_in(6) { if r.below(4) != 0 { d.init |= 1 << 17 } Some(1 + r.below(2) as usize) } else { None } };
    for n in 0..nf {
        // Some functions use all sixteen low registers and leave no scratch, others three or four; most share a few with their callers.
        let r = &mut k.r; k.st.low = match r.below(4) { 0 => (0..16).collect(), 1 => shared.clone(), 2 => { let a = r.below(13) as u32; (a..a + 3).collect() } _ => { let mut v = shared.clone(); let a = r.below(10) as u32; v.extend(a..a + 6); v } }; let calls: Vec<usize> = (n + 1..nf).collect(); let (x, p) = kinds[n];
        // Half of the translated functions are loops over a few registers: only then do upper halves and zmm16..31 get to live in registers.
        let hot = x && r.one_in(2); k.st.high = (16..32).collect(); k.st.edge = if hard { 45 } else { 10 }; if hot { let a = r.below(12) as u32; k.st.low = (a..a + 2 + r.below(3) as u32).collect(); let b = 16 + r.below(13) as u32; k.st.high = (b..b + 1 + r.below(3) as u32).collect(); k.st.edge = if hard { 60 } else { 25 } }
        let mut ops = if n == 0 { let mut o = vec![]; let w = r.pick(&[[0, 5, 1, 2, 0], [1, 6, 1, 3, 0], [0, 1, 1, 1, 0]]); for f in 1..nf { let b = k.r.below(4) as i64; o.extend(k.block(b, 2, &[], w)); if f == 1 || k.r.below(3) != 0 { let i = Instruction::with_branch(Code::Call_rel32_64, 0).unwrap(); o.push(k.op(i, Some(To::Func(f)))) } } o.extend(k.block(2, 2, &[], w)); o }
            else if !x { let b = 1 + k.r.below(5) as i64; let w = k.r.pick(&[[0, 4, 2, 2, 0], [1, 4, 1, 1, 0], [0, 1, 5, 0, 0]]); k.block(b, 2, &[], w) }
            else if hot { let w = k.r.pick(&[[12, 1, 1, 2, 2], [9, 3, 2, 2, 3], [14, 0, 0, 1, 0], [8, 1, 1, 1, 5]]); let mut o = k.block(k.r.clone().below(4) as i64, 2, &calls, w); let b = 8 + 2 * k.r.below(14) as i64; o.extend(k.counted(b, 0, &calls, w)); if k.r.one_in(3) { o.extend(k.counted(b / 2, 0, &calls, w)) } let b = k.r.below(4) as i64; o.extend(k.block(b, 2, &calls, w)); o }
            else { let b = 5 + k.r.below(if k.r.clone().one_in(3) { 50 } else { 16 }) as i64; let w = k.r.pick(&[[9, 3, 2, 4, 3], [12, 1, 0, 1, 2], [5, 5, 5, 3, 3], [6, 2, 2, 6, 5], [10, 3, 1, 0, 0]]); k.block(b, 0, &calls, w) };
        if x && absolute.is_some_and(|a| a >= n) { let v = k.absolute(&calls); ops.extend(v) }
        // (with dice of its own, so that all other programs stay what they were)
        if x { let mut own = Rng::new(seed ^ 0x701e, index * 8 + n as u64); if own.one_in(12) { std::mem::swap(&mut k.r, &mut own); let v = k.joined(); std::mem::swap(&mut k.r, &mut own); ops.extend(v) } }
        let i = Instruction::with(Code::Retnq); ops.push(k.op(i, None));
        // A cold part in a function of its own, which comes back to the middle of this one: directly, or, as exception handlers do, to a place that
        // only says so by its `endbr64` or by standing behind an instruction that does not fall through.
        if x && k.r.one_in(3) && ops.len() > 6 {
            let id = nf + cold.len(); let at = 1 + k.r.below(ops.len() as u64 - 3) as usize; let way = k.r.below(3); let callee = calls.first().copied(); let far = |k: &mut Maker, c: Code, to: To| { let i = Instruction::with_branch(c, 0).unwrap(); k.op(i, Some(to)) };
            let pad = if way == 1 { let i = Instruction::with(Code::Endbr64); k.op(i, None) } else { k.nop() }; let over = k.nop(); let (to, over_id) = (pad.id, over.id); let mut v = vec![];
            if way == 0 { v.push(far(&mut k, Code::Jmp_rel32_64, To::Op(over_id))) } if let Some(f) = callee { v.push(far(&mut k, Code::Call_rel32_64, To::Func(f))) } if way == 0 { let i = Instruction::with(Code::Retnq); v.push(k.op(i, None)) } else { v.push(k.nop()) } v.push(pad); v.push(k.mov(Register::EAX, 7)); v.push(over); // the `mov` keeps `over`, a visible target, out of reach
            let q = at + k.r.below((ops.len() - at) as u64) as usize; ops.splice(q..q, v); let c = k.r.pick(&[Code::Je_rel32_64, Code::Jne_rel32_64, Code::Jb_rel32_64, Code::Js_rel32_64]); let j = far(&mut k, c, To::Func(id)); ops.insert(at, j);
            let b = 1 + k.r.below(4) as i64; let mut o = k.block(b, 2, &[], [4, 2, 1, 2, 0]); if way == 2 { o.push(far(&mut k, Code::Jmp_rel32_64, To::Op(to))) } else { o.push(k.address(to, true)); let i = Instruction::with1(Code::Jmp_rm64, Register::RAX).unwrap(); o.push(k.op(i, None)) } let first = o[0].id; let t = k.r.one_in(2); cold.push((o, t, t && k.r.one_in(2), (0, 0), first))
        }
        let len = ops.len() as u64; let hole = if x && (hard && k.r.one_in(2) || !hard && !p && k.r.one_in(3)) && len > 6 { // often right behind a call or an instruction that may fault
                let v: Vec<u64> = (1..len - 2).filter(|a| { let i = &ops[*a as usize - 1].i; matches!(i.flow_control(), FlowControl::Call | FlowControl::IndirectCall) || needs_avx512(i.code()) && i.op_kinds().any(|k| k == OpKind::Memory) }).collect(); let a = if !v.is_empty() && k.r.below(3) != 0 { k.r.pick(&v) } else { 1 + k.r.below(len - 3) }; (ops[a as usize].id, ops[(a + 1 + k.r.below(4)).min(len - 1) as usize].id) } else { (0, 0) };
        let entry = if x && !p && k.r.one_in(3) { ops[k.r.below(len) as usize].id } else { ops[0].id }; d.f.push((ops, x, p, hole, entry));
    }
    if k.r.one_in(3) { let v: Vec<u32> = { let any = k.r.one_in(3); d.f[1].0.iter().filter(|o| any || needs_avx512(o.i.code())).map(|o| o.id).collect() }; if !v.is_empty() { d.start = Some(k.r.pick(&v)) } } d.f.extend(cold); d
}
impl Draft {
    /// Give every instruction its address. `None` if it cannot be encoded.
    fn build(&self) -> Option<Program> {
        let enc = |i: &Instruction, ip: u64| -> Option<Vec<u8>> { let mut e = Encoder::new(64); e.encode(i, ip).ok()?; Some(e.take_buffer()) }; let aim = |o: &Op, t: u64| { let mut i = o.i; if o.to.is_some() { if i.code() == Code::Mov_r32_imm32 { i.set_immediate32(t as u32) } else if i.code() == Code::Lea_r64_m { i.set_memory_base(Register::RIP); i.set_memory_displ_size(8); i.set_memory_displacement64(t) } else { i.set_near_branch64(t) } } i };
        let mut at: HashMap<u32, u64> = HashMap::new(); let mut entry = vec![]; let mut lens = vec![];
        for (n, f) in self.f.iter().enumerate() { let mut ip = ORIG + n as u64 * SLOT; let base = ip; if f.0.is_empty() { return None } let mut l = vec![]; for o in &f.0 { at.insert(o.id, ip); let k = enc(&aim(o, base), ip)?.len() as u64; l.push(k); ip += k } if ip - base > SLOT - 32 { return None } lens.push(l); entry.push(at.get(&f.4).copied().unwrap_or(base)) }
        // A target that was removed stands for the next instruction that is left.
        let find = |n: usize, id: u32| -> u64 { let f = &self.f[n].0; at.get(&id).copied().unwrap_or_else(|| at[&f.last().unwrap().id]) }; let mut p = Program { f: vec![], init: self.init, start: self.start.and_then(|s| at.get(&s).copied()).unwrap_or(ORIG), side: self.side, soft: self.soft, tails: true, mend: self.mend, from: self.from, zero: self.init >> 17 & if self.hard { 3 } else { 1 } != 0, hard: self.hard, step: self.step, loose: self.loose, within: self.loose && self.within };
        for (n, f) in self.f.iter().enumerate() {
            let mut code = vec![]; for (o, l) in f.0.iter().zip(&lens[n]) { let ip = ORIG + n as u64 * SLOT + code.len() as u64; let t = match o.to { Some(To::Op(id)) => find(n, id), Some(To::Func(k)) => *entry.get(k)?, Some(To::End) => END, None => 0 }; let b = enc(&aim(o, t), ip)?; if b.len() as u64 != *l { return None } code.extend(b) }
            let pos = |id: u32| f.0.iter().position(|o| o.id == id); let hole = match (pos(f.3 .0), pos(f.3 .1)) { (Some(a), Some(b)) if b > a && a > 0 => (a, b - a), _ => (0, 0) }; let e = pos(f.4).unwrap_or(0); let e = if (hole.0..hole.0 + hole.1).contains(&e) { 0 } else { e };
            let q = func(n, code, f.1, f.2, hole, e)?; if q.ins.len() != f.0.len() { return None } p.f.push(q);
        } Some(p)
    }
    /// Drop whatever can be dropped while the failure stays of the same class.
    fn shrink(mut self, class: &'static str) -> (Draft, Program, String) {
        let fails = |d: &Draft| -> Option<(Program, String)> { let p = d.build()?; let mut c = Cover::default(); match run(&p, &mut c) { Verdict::Bad(k, s) if k == class => Some((p, s)), _ => None } }; let mut best = fails(&self).expect("failure does not repeat"); let mut size = 32;
        loop {
            let mut any = false; for n in 0..self.f.len() { let mut a = self.f[n].0.len() as i64 - size as i64; loop { if a < 0 { a = 0 } let mut d = self.clone(); let e = (a as usize + size).min(d.f[n].0.len()); if e - a as usize >= d.f[n].0.len() { let keep = d.f[n].0.pop(); d.f[n].0.drain(a as usize..); d.f[n].0.extend(keep); } else { d.f[n].0.drain(a as usize..e); } if d.f[n].0.len() < self.f[n].0.len() { if let Some(b) = fails(&d) { self = d; best = b; any = true; } } if a == 0 { break } a -= size as i64; } }
            for n in 0..self.f.len() { for w in 0..5 { let mut d = self.clone(); match w { 4 if d.mend => d.mend = false, 3 if d.soft > 0 => d.soft -= 1, 0 if d.f[n].3 != (0, 0) => d.f[n].3 = (0, 0), 1 if d.side => d.side = false, 2 if d.start.is_some() => d.start = None, _ => continue } if let Some(b) = fails(&d) { self = d; best = b; any = true; } } } 
            if !any || size > 1 { if size == 1 { break } size /= 2 } }
        while self.f.len() > 1 { let mut d = self.clone(); d.f.pop(); match fails(&d) { Some(b) => { self = d; best = b } None => break } } let (p, s) = best; (self, p, s)
    }
}

/// A library as it would be mapped at `HERE`, without loading it.
struct Image { first: u64, bytes: Vec<u8> }
const HERE: u64 = 0x7100_0000_0000;
impl Mem for Image {
    fn read(&mut self, a: u64, b: &mut [u8]) -> Result<(), Fault> { let o = a.checked_sub(HERE).ok_or(Fault(a))? as usize; let x = o.checked_add(b.len()).and_then(|e| self.bytes.get(o..e)).ok_or(Fault(a))?; b.copy_from_slice(x); Ok(()) }
    fn write(&mut self, a: u64, _: &[u8]) -> Result<(), Fault> { Err(Fault(a)) }
}
impl Image {
    fn of(f: &[u8]) -> Option<Image> {
        let q = |o: usize| Some(u64::from_le_bytes(f.get(o..o + 8)?.try_into().ok()?)); if f.get(..5)? != b"\x7fELF\x02" { return None } let (ph, n) = (q(32)? as usize, u16::from_le_bytes([*f.get(56)?, *f.get(57)?]) as usize);
        let mut v = vec![]; for i in 0..n { let p = ph + 56 * i; if q(p)? as u32 == 1 { v.push((q(p + 8)? as usize, q(p + 16)?, q(p + 32)? as usize, q(p + 40)?)) } } let first = v.iter().map(|x| x.1).min()? & !4095; let end = v.iter().map(|x| x.1 + x.3).max()?; if end - first > 1 << 28 { return None }
        let mut bytes = vec![0u8; (end - first) as usize]; for (o, a, n, _) in v { let to = (a - first) as usize; bytes.get_mut(to..to + n)?.copy_from_slice(f.get(o..o + n)?) } Some(Image { first, bytes })
    }
}
/// `elf::Index` answers for one address what `elf::Functions` lists for all. Whatever it says has to be the same; it may say nothing. Tried on the libraries of this machine.
fn index(dirs: &[String]) {
    use transplant::elf::{Functions, Index}; let own = ["/usr/lib/x86_64-linux-gnu", "/usr/lib64", "/lib64"].map(String::from); let dirs = if dirs.is_empty() { &own[..] } else { dirs }; let mut files: Vec<_> = dirs.iter().filter_map(|d| std::fs::read_dir(d).ok()).flatten().flatten().filter(|e| e.file_name().to_string_lossy().contains(".so")).filter_map(|e| e.path().canonicalize().ok()).filter(|p| p.is_file()).collect(); files.sort(); files.dedup();
    let (mut libs, mut without, mut asked, mut told, mut only, mut bad) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64); let mut r = Rng::new(0x1dec, 1);
    for f in &files {
        let Some(mut m) = std::fs::read(f).ok().and_then(|b| Image::of(&b)) else { continue }; let name = f.to_string_lossy(); if m.first != 0 { without += 1; continue } let Some(ix) = Index::of(&mut m, HERE) else { without += 1; continue }; let all = Functions::of(&mut m, HERE, &name); libs += 1; let size = m.bytes.len() as u64; let list = all.around(HERE, HERE + size); let mut at: Vec<u64> = (0..4000).map(|_| HERE + r.below(size)).collect();
        // where one function ends and the next begins
        if !list.is_empty() { for _ in 0..4000 { let (a, b) = r.pick(&list); at.extend([a.wrapping_sub(1), a, a + r.below(b - a), b - 1, b]) } }
        for a in at { let (x, y) = (ix.containing(&mut m, a), all.containing(a)); asked += 1; match (x, y) { (Some(_), _) if x == y => told += 1, (None, None) => {} (None, _) => only += 1, _ => { bad += 1; if bad <= 10 { println!("{name}: at {:#x} the index says {x:x?}, the list {y:x?}", a - HERE) } } } }
    }
    println!("index: {libs} libraries, {without} without a table we read; {asked} addresses, {told} times the same function, {only} times only the list knows one, {bad} WRONG"); std::process::exit((bad > 0 || told == 0) as i32)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); setup(); let quiet = std::panic::take_hook(); std::panic::set_hook(Box::new(move |i| if std::env::var_os("SEQ_VERBOSE").is_some() { quiet(i) }));
    let one = |p: &Program| -> Verdict { let mut c = Cover::default(); let v = run(p, &mut c); if std::env::var_os("SEQ_VERBOSE").is_some() { eprintln!("{:?}", c.n) } v };
    match a.first().map(|s| s.as_str()) {
        Some("replay") => { let p = Program::parse(&a[1..].join(" ")); print!("{}", p.show()); println!("{:?}", one(&p)); return }
        Some("half") => return half(),
        Some("index") => return index(&a[1..]),
        Some("regress") => { let mut bad = 0; let mut n = 0; for l in include_str!("../../tests/seq.txt").lines() { let l = l.trim(); if l.is_empty() || l.starts_with('#') { continue } n += 1; let v = one(&Program::parse(l)); if v != Verdict::Good { bad += 1; println!("{v:?}\n{}", Program::parse(l).show()) } } println!("{n} recorded programs, {bad} fail"); std::process::exit((bad > 0) as i32) }
        _ => {}
    }
    let arg = |n: usize, d: u64| a.get(n).and_then(|x| x.parse().ok()).unwrap_or(d); let (seed, count, first) = (arg(0, 1), arg(1, 1000), arg(2, 0)); let stop: usize = std::env::var("SEQ_STOP").ok().and_then(|x| x.parse().ok()).unwrap_or(1);
    let menu = Menu::new(); eprintln!("forms: {} lowered, {} software, {} VEX, {} SSE, {} integer", menu.fast.len(), menu.slow.len(), menu.vex.len(), menu.sse.len(), menu.int.len()); let mut cov = Cover::default(); let (mut good, mut skip, mut funcs) = (0u64, 0u64, 0u64); let mut bad: BTreeMap<&str, u64> = BTreeMap::new(); let t0 = std::time::Instant::now();
    for n in first..first + count {
        unsafe { NOW = (seed, n) } let d = make(seed, n, &menu); let Some(p) = d.build() else { skip += 1; continue };
        if std::env::var_os("SEQ_SHOW").is_some() { println!("index {n}\n{}  {}", p.show(), p.line()) }
        match run(&p, &mut cov) { Verdict::Good => { good += 1; funcs += p.f.iter().filter(|f| f.xlate).count() as u64 } Verdict::Skip => skip += 1, Verdict::Bad(k, s) => { *bad.entry(k).or_default() += 1; if bad.values().sum::<u64>() as usize <= stop { println!("FAIL seed {seed} index {n}: {k}: {s}"); let (_, p, s) = d.shrink(k); println!("shrunk: {k}: {s}\n{}  {}", p.show(), p.line()); } if std::env::var_os("SEQ_FIRST").is_some() { println!("caught after {} programs: {k}: {s}", n - first + 1); break } } }
    }
    println!("seed {seed}: {good} programs with {funcs} translated functions agree, {skip} not runnable, failures {bad:?}, {:.0} s", t0.elapsed().as_secs_f64()); for (k, n) in &cov.n { println!("  {n:>10} {k}") }
    println!("  {:>10} AVX-512 and other forms executed inside translated functions, {} of {} lowered AVX-512 forms among them; {} forms were rewound after a fault", cov.forms.len(), menu.fast.iter().filter(|c| cov.forms.contains_key(c)).count(), menu.fast.len(), cov.rewound.len()); std::process::exit((!bad.is_empty()) as i32)
}
