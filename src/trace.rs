//! Take charge of a process and execute, on its behalf, the instructions this CPU does not have.
//!
//! Every AVX-512 instruction raises #UD on a CPU without AVX-512, so nothing has to be found in advance: the thread stops,
//! the instruction runs in software against the thread's shadow state, and the thread continues.
use crate::{interp, needs_avx512, state::*};
use iced_x86::{Decoder, DecoderOptions, Instruction, InstructionInfoFactory, Register};
use std::collections::{BTreeMap, HashMap};
use std::io::{Error, Result};

const NT_X86_XSTATE: usize = 0x202;
const OPTS: usize = (libc::PTRACE_O_TRACECLONE | libc::PTRACE_O_TRACEFORK | libc::PTRACE_O_TRACEVFORK | libc::PTRACE_O_TRACEEXEC) as usize;

fn pt(req: libc::c_uint, tid: i32, addr: usize, data: usize) -> Result<i64> { let r = unsafe { *libc::__errno_location() = 0; libc::ptrace(req, tid, addr, data) }; if r == -1 && unsafe { *libc::__errno_location() } != 0 { Err(Error::last_os_error()) } else { Ok(r) } }

/// Memory of another process.
pub struct Remote(pub i32);
impl Mem for Remote {
    fn read(&mut self, a: u64, b: &mut [u8]) -> std::result::Result<(), Fault> { let l = libc::iovec { iov_base: b.as_mut_ptr() as _, iov_len: b.len() }; let r = libc::iovec { iov_base: a as _, iov_len: b.len() }; let n = unsafe { libc::process_vm_readv(self.0, &l, 1, &r, 1, 0) }; if n == b.len() as isize { Ok(()) } else { Err(Fault(a + n.max(0) as u64)) } }
    fn write(&mut self, a: u64, b: &[u8]) -> std::result::Result<(), Fault> { let l = libc::iovec { iov_base: b.as_ptr() as _, iov_len: b.len() }; let r = libc::iovec { iov_base: a as _, iov_len: b.len() }; let n = unsafe { libc::process_vm_writev(self.0, &l, 1, &r, 1, 0) }; if n == b.len() as isize { Ok(()) } else { Err(Fault(a + n.max(0) as u64)) } }
}

/// What the source CPU would hold and this one cannot: upper halves of zmm0-15, all of zmm16-31, the masks.
/// `z[0..16]` also remembers the lower halves at the time the upper halves were last known, see `sync`.
#[derive(Clone, Default)]
pub struct Shadow { pub z: Vec<[u8; 64]>, pub k: [u64; 8] }
impl Shadow { pub fn new() -> Self { Shadow { z: vec![[0; 64]; 32], k: [0; 8] } } }

struct Thread { pid: i32, sh: Shadow, started: bool }

#[derive(Default, Debug)]
pub struct Stats { pub traps: u64, pub executed: u64, pub cleared: u64, pub ambiguous: u64, pub by_form: BTreeMap<String, u64> }

pub struct Tracer { th: HashMap<i32, Thread>, early: HashMap<i32, i32>, pub stats: Stats, xsave: Vec<u8>, pub verbose: bool, info: InstructionInfoFactory, main: i32, pub exit: Option<i32> }

/// Does this non-AVX-512 instruction write vector register `n` in a way that clears bits 256..511 on an AVX-512 CPU? True for VEX, false for legacy SSE.
pub fn vex_clears(i: &Instruction) -> bool { i.encoding() == iced_x86::EncodingKind::VEX }

impl Tracer {
    pub fn new(main: i32) -> Self { let n = unsafe { std::arch::x86_64::__cpuid_count(13, 0) }.ecx as usize; Tracer { th: HashMap::new(), early: HashMap::new(), stats: Stats::default(), xsave: vec![0; n.max(4096)], verbose: false, info: InstructionInfoFactory::new(), main, exit: None } }
    pub fn add(&mut self, tid: i32, pid: i32, sh: Shadow) { self.th.insert(tid, Thread { pid, sh, started: true }); }
    pub fn seize(tid: i32) -> Result<()> { pt(libc::PTRACE_SEIZE, tid, 0, OPTS).map(|_| ()) }

    fn load(&mut self, tid: i32) -> Result<(libc::user_regs_struct, Cpu)> {
        let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?;
        let mut io = libc::iovec { iov_base: self.xsave.as_mut_ptr() as _, iov_len: self.xsave.len() }; pt(libc::PTRACE_GETREGSET, tid, NT_X86_XSTATE, &mut io as *mut _ as usize)?;
        let x = &self.xsave; let bv = u64::from_le_bytes(x[512..520].try_into().unwrap()); let mut c = Cpu::default(); let sh = &self.th[&tid].sh;
        for n in 0..32 { c.z[n] = sh.z[n] } c.k = sh.k;
        for n in 0..16 { let mut lo = [0u8; 32]; if bv & 2 != 0 { lo[..16].copy_from_slice(&x[160 + n * 16..][..16]) } if bv & 4 != 0 { lo[16..].copy_from_slice(&x[576 + n * 16..][..16]) } c.z[n][..32].copy_from_slice(&lo) }
        c.gpr = [r.rax, r.rcx, r.rdx, r.rbx, r.rsp, r.rbp, r.rsi, r.rdi, r.r8, r.r9, r.r10, r.r11, r.r12, r.r13, r.r14, r.r15];
        c.rip = r.rip; c.rflags = r.eflags; c.fs_base = r.fs_base; c.gs_base = r.gs_base; c.mxcsr = u32::from_le_bytes(x[24..28].try_into().unwrap());
        Ok((r, c))
    }
    fn store(&mut self, tid: i32, r: &mut libc::user_regs_struct, c: &Cpu) -> Result<()> {
        let g = &c.gpr; (r.rax, r.rcx, r.rdx, r.rbx, r.rsp, r.rbp, r.rsi, r.rdi) = (g[0], g[1], g[2], g[3], g[4], g[5], g[6], g[7]); (r.r8, r.r9, r.r10, r.r11, r.r12, r.r13, r.r14, r.r15) = (g[8], g[9], g[10], g[11], g[12], g[13], g[14], g[15]);
        r.rip = c.rip; r.eflags = c.rflags; r.orig_rax = !0; pt(libc::PTRACE_SETREGS, tid, 0, r as *mut _ as usize)?;
        let x = &mut self.xsave; let bv = u64::from_le_bytes(x[512..520].try_into().unwrap()) | 7; x[512..520].copy_from_slice(&bv.to_le_bytes());
        for n in 0..16 { x[160 + n * 16..][..16].copy_from_slice(&c.z[n][..16]); x[576 + n * 16..][..16].copy_from_slice(&c.z[n][16..32]) }
        let mut io = libc::iovec { iov_base: x.as_mut_ptr() as _, iov_len: x.len() }; pt(libc::PTRACE_SETREGSET, tid, NT_X86_XSTATE, &mut io as *mut _ as usize)?;
        let sh = &mut self.th.get_mut(&tid).unwrap().sh; for n in 0..32 { sh.z[n] = c.z[n] } sh.k = c.k; Ok(())
    }
    /// Lower halves live in real registers and change behind our back. If one no longer matches what we saw last, a VEX instruction
    /// wrote it, and on the source CPU that write cleared the upper half as well.
    fn sync(&mut self, tid: i32, c: &mut Cpu) {
        let sh = &self.th[&tid].sh;
        for n in 0..16 { if c.z[n][32..] != [0; 32] { if c.z[n][..32] != sh.z[n][..32] { c.z[n][32..].fill(0); self.stats.cleared += 1 } else { self.stats.ambiguous += 1 } } }
    }

    /// The thread hit an instruction this CPU lacks. Returns the signal to deliver, if any.
    fn illegal(&mut self, tid: i32) -> Result<i32> {
        let (mut r, mut c) = self.load(tid)?; self.sync(tid, &mut c); let pid = self.th[&tid].pid; let mut mem = Remote(pid); let mut n = 0; self.stats.traps += 1; let mut sig = libc::SIGILL;
        while n < 4096 {
            let mut b = [0u8; 15]; let mut len = 15; while len > 0 && mem.read(c.rip, &mut b[..len]).is_err() { len -= 1 }
            let i = Decoder::with_ip(64, &b[..len], c.rip, DecoderOptions::NONE).decode(); if i.is_invalid() || !needs_avx512(i.code()) { break }
            match interp::step(&mut c, &i, &mut mem) {
                Ok(true) => { c.rip = i.next_ip(); n += 1; self.stats.executed += 1; if self.verbose { *self.stats.by_form.entry(format!("{:?}", i.code())).or_default() += 1 } }
                Ok(false) => { eprintln!("transplant: not modelled at {:#x}: {i}  [{:?}]", c.rip, i.code()); break }
                Err(Fault(a)) => { let mut si: libc::siginfo_t = unsafe { std::mem::zeroed() }; si.si_signo = libc::SIGSEGV; si.si_code = 1; unsafe { *((&mut si as *mut _ as *mut u8).add(16) as *mut u64) = a } self.store(tid, &mut r, &c)?; pt(libc::PTRACE_SETSIGINFO, tid, 0, &si as *const _ as usize)?; return Ok(libc::SIGSEGV) }
            }
        }
        if n > 0 { sig = 0; self.store(tid, &mut r, &c)? }
        Ok(sig)
    }

    /// Run until every traced process has exited.
    pub fn run(&mut self) -> Result<()> {
        loop {
            let mut st = 0; let tid = unsafe { libc::waitpid(-1, &mut st, libc::__WALL) };
            if tid < 0 { let e = Error::last_os_error(); if e.raw_os_error() == Some(libc::EINTR) { continue } return Ok(()) }
            if libc::WIFEXITED(st) || libc::WIFSIGNALED(st) { self.th.remove(&tid); if tid == self.main { self.exit = Some(if libc::WIFEXITED(st) { libc::WEXITSTATUS(st) } else { 128 + libc::WTERMSIG(st) }) } if self.th.is_empty() { return Ok(()) } continue }
            if !libc::WIFSTOPPED(st) { continue }
            let (sig, ev) = (libc::WSTOPSIG(st), st >> 16);
            if !self.th.contains_key(&tid) { self.early.insert(tid, st); continue }    // a new thread reported before its parent's event
            let r = self.event(tid, sig, ev); if let Err(e) = r { if e.raw_os_error() != Some(libc::ESRCH) { return Err(e) } }
        }
    }
    fn event(&mut self, tid: i32, sig: i32, ev: i32) -> Result<()> {
        match ev {
            libc::PTRACE_EVENT_CLONE | libc::PTRACE_EVENT_FORK | libc::PTRACE_EVENT_VFORK => {
                let mut new = 0u64; pt(libc::PTRACE_GETEVENTMSG, tid, 0, &mut new as *mut _ as usize)?; let new = new as i32; let (mut _r, mut c) = self.load(tid)?; self.sync(tid, &mut c);
                let mut sh = Shadow::new(); for n in 0..32 { sh.z[n] = c.z[n] } sh.k = c.k; let pid = tgid(new).unwrap_or(new);
                self.th.insert(new, Thread { pid, sh, started: false }); if let Some(s) = self.early.remove(&new) { self.event(new, libc::WSTOPSIG(s), s >> 16)? }
                pt(libc::PTRACE_CONT, tid, 0, 0)?;
            }
            libc::PTRACE_EVENT_EXEC => { let t = self.th.get_mut(&tid).unwrap(); t.sh = Shadow::new(); t.pid = tid; pt(libc::PTRACE_CONT, tid, 0, 0)?; }
            libc::PTRACE_EVENT_STOP => {
                let t = self.th.get_mut(&tid).unwrap(); let first = !std::mem::replace(&mut t.started, true);
                if !first && matches!(sig, libc::SIGSTOP | libc::SIGTSTP | libc::SIGTTIN | libc::SIGTTOU) { pt(libc::PTRACE_LISTEN, tid, 0, 0)?; } else { pt(libc::PTRACE_CONT, tid, 0, 0)?; }
            }
            _ => { let s = if sig == libc::SIGILL { self.illegal(tid)? } else { sig }; pt(libc::PTRACE_CONT, tid, 0, s as usize)?; }
        }
        Ok(())
    }
}
pub fn tgid(tid: i32) -> Option<i32> { std::fs::read_to_string(format!("/proc/{tid}/status")).ok()?.lines().find_map(|l| l.strip_prefix("Tgid:")?.trim().parse().ok()) }
#[allow(dead_code)] fn _unused(f: &mut InstructionInfoFactory, i: &Instruction) -> Vec<Register> { f.info(i).used_registers().iter().map(|r| r.register()).collect() }
