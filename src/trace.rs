//! Take charge of a process and execute, on its behalf, the instructions this CPU does not have.
//!
//! Every AVX-512 instruction raises #UD on a CPU without AVX-512, so nothing has to be found in advance: the thread stops,
//! the instruction runs in software against the thread's shadow state, and the thread continues.
use crate::{approx, cache::{self, Kept, Unit}, elf, interp, foreign, redispatch, state::*, soft, xlate::{self, area, Pool}};
use iced_x86::{Decoder, DecoderOptions};
use std::collections::{BTreeMap, HashMap};
use std::io::{Error, Result};

const NT_X86_XSTATE: usize = 0x202;
const OPTS: usize = (libc::PTRACE_O_TRACECLONE | libc::PTRACE_O_TRACEFORK | libc::PTRACE_O_TRACEVFORK | libc::PTRACE_O_TRACEVFORKDONE | libc::PTRACE_O_TRACEEXEC | libc::PTRACE_O_EXITKILL | libc::PTRACE_O_TRACESYSGOOD) as usize; // without us the program could only crash

/// The two C libraries disagree on the type of a request number.
#[cfg(target_env = "musl")] type Req = libc::c_int;
#[cfg(not(target_env = "musl"))] type Req = libc::c_uint;
/// The thread whose `execve` is being handled.
static EXECING: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
/// How a stopped thread has stopped. `Err` if it is not stopped, or is no more.
fn why(t: i32) -> std::result::Result<i32, i32> { let mut i: libc::siginfo_t = unsafe { std::mem::zeroed() }; if unsafe { libc::ptrace(libc::PTRACE_GETSIGINFO, t, 0usize, &mut i as *mut _ as usize) } == 0 { Ok(i.si_code) } else { Err(Error::last_os_error().raw_os_error().unwrap_or(0)) } }
const NEW_PROGRAM: i32 = libc::SIGTRAP | libc::PTRACE_EVENT_EXEC << 8;
/// Another thread of this process has called `execve` and now has this number, at the beginning of its new program, and we have not got to that yet.
fn replaced(t: i32) -> bool { EXECING.load(std::sync::atomic::Ordering::Relaxed) != t && why(t) == Ok(NEW_PROGRAM) }
/// Is the memory we reach under this number no longer the one we mean? The thread we work for stands still. If it does not, it has been swept away by an `execve`.
fn left(t: i32) -> bool { EXECING.load(std::sync::atomic::Ordering::Relaxed) != t && matches!(why(t), Ok(NEW_PROGRAM) | Err(libc::ESRCH)) }
/// Threads that repeat a system call. They are to stop when it ends, see `Wait`.
static WATCHED: std::sync::Mutex<std::collections::BTreeSet<i32>> = std::sync::Mutex::new(std::collections::BTreeSet::new());
fn pt(req: Req, tid: i32, addr: usize, data: usize) -> Result<i64> { pt1(if req == libc::PTRACE_CONT && WATCHED.lock().unwrap().contains(&tid) { libc::PTRACE_SYSCALL } else { req }, tid, addr, data) }
/// What changes a thread or lets it run is for the thread we know, not for the new program under its number.
fn pt1(req: Req, tid: i32, addr: usize, data: usize) -> Result<i64> { if matches!(req, libc::PTRACE_CONT | libc::PTRACE_SYSCALL | libc::PTRACE_SINGLESTEP | libc::PTRACE_SETREGS | libc::PTRACE_SETSIGINFO | libc::PTRACE_SETREGSET | 0x420b) && replaced(tid) { return Err(Error::from_raw_os_error(libc::ESRCH)) } let r = unsafe { *libc::__errno_location() = 0; libc::ptrace(req, tid, addr, data) }; if r == -1 && unsafe { *libc::__errno_location() } != 0 { Err(Error::last_os_error()) } else { Ok(r) } }

/// Memory of another process.
pub struct Remote(pub i32);
impl Mem for Remote {
    fn read(&mut self, a: u64, b: &mut [u8]) -> std::result::Result<(), Fault> { let l = libc::iovec { iov_base: b.as_mut_ptr() as _, iov_len: b.len() }; let r = libc::iovec { iov_base: a as _, iov_len: b.len() }; reached(self.0, b.len(), |p| unsafe { libc::process_vm_readv(p, &l, 1, &r, 1, 0) }).map_err(|n| Fault(a + n)) }
    fn write(&mut self, a: u64, b: &[u8]) -> std::result::Result<(), Fault> { if left(via(self.0)) { return Err(Fault(a)) } let l = libc::iovec { iov_base: b.as_ptr() as _, iov_len: b.len() }; let r = libc::iovec { iov_base: a as _, iov_len: b.len() }; reached(self.0, b.len(), |p| unsafe { libc::process_vm_writev(p, &l, 1, &r, 1, 0) }).map_err(|n| Fault(a + n)) }
}
fn reached(pid: i32, len: usize, f: impl Fn(i32) -> isize) -> std::result::Result<(), u64> {
    let mut n = f(via(pid)); if n < 0 && Error::last_os_error().raw_os_error() == Some(libc::ESRCH) && another(pid) { n = f(via(pid)) } if n == len as isize { Ok(()) } else { Err(n.max(0) as u64) }
}
/// The first thread of a process may end before the others. The memory is then no longer reachable under its number, but under theirs.
static VIA: std::sync::Mutex<BTreeMap<i32, i32>> = std::sync::Mutex::new(BTreeMap::new());
fn via(pid: i32) -> i32 { VIA.lock().unwrap().get(&pid).copied().unwrap_or(pid) }
/// Processes that were made to share the memory of another one, by the number we know that memory under.
static KIN: std::sync::Mutex<BTreeMap<i32, Vec<i32>>> = std::sync::Mutex::new(BTreeMap::new());
/// Look for one that is alive. Is there any?
fn another(pid: i32) -> bool {
    let own = std::fs::read_dir(format!("/proc/{pid}/task")).into_iter().flatten().flatten().filter_map(|e| e.file_name().to_str()?.parse::<i32>().ok()); let kin = KIN.lock().unwrap().get(&pid).cloned().unwrap_or_default();
    let t = own.chain(kin).find(|t| std::fs::read_to_string(format!("/proc/{t}/maps")).is_ok_and(|m| !m.is_empty())); let mut v = VIA.lock().unwrap(); match t { Some(t) => { v.insert(pid, t); true } None => { v.remove(&pid); false } }
}
/// Nothing leads to this thread any more.
fn forget_via(t: i32) { VIA.lock().unwrap().retain(|k, v| *k != t && *v != t); KIN.lock().unwrap().values_mut().for_each(|v| v.retain(|x| *x != t)) }
/// The mappings of a process.
fn mapped(pid: i32) -> Result<Vec<elf::Map>> { match elf::maps(via(pid)) { Ok(v) if !v.is_empty() => Ok(v), r => if another(pid) { elf::maps(via(pid)) } else { r } } }

/// What the source CPU would hold and this one cannot: upper halves of zmm0-15, all of zmm16-31, the masks.
/// `z[0..16]` also remembers the lower halves at the time the upper halves were last known, see `sync`.
#[derive(Clone, Default)]
pub struct Shadow { pub z: Vec<[u8; 64]>, pub k: [u64; 8] }
impl Shadow { pub fn new() -> Self { Shadow { z: vec![[0; 64]; 32], k: [0; 8] } } }

struct Thread { pid: i32, sh: Shadow, started: bool, /// address of this thread's area once the process runs translated code
    area: Option<u64>, /// what to go back to when a signal handler returns, innermost last
    frames: Vec<Frame>, /// stepping into a handler that was just set up
    entering: bool, /// a fault has just put it back in front of the instruction
    back: bool, /// the system call that `again` has let it repeat: where, and its number
    repeats: Option<(u64, u64)>, /// asleep in `vfork` until its child, which borrows the memory, has ended or become another program; it will go on here
    waits: Option<u64>, /// what it knows about the system call that it repeats
    wait: Option<Wait> }
/// A system call that has been interrupted by us and not by the program's doing: since when it has been repeated, its time limit, and what it returns when that
/// has passed. Every repetition begins with the whole limit, so one that is interrupted again and again would never end.
#[derive(Clone)]
struct Wait { since: std::time::Instant, limit: Option<(std::time::Duration, i64)>, /// so many bytes have been transferred. The call is to go on with the rest, and the program to see the sum; where they are and how many there are, says the program
    done: u64, was: (u64, u64) }

/// State set aside while a signal handler runs. On the source CPU the kernel keeps all of it in the signal frame; here it can only keep the part this CPU has.
#[derive(Clone)]
struct Frame { rsp: u64, /// the instruction that was to come next
    ip: u64, /// signals of ours that the handler blocks and that we have left open, and those of them that have come
    open: u64, held: Vec<libc::siginfo_t>, area: Option<u64>, sh: Shadow, /// the thread stood in front of this instruction, in our code: the original address and ours. Ours is 0 if it has yet to be found
    at: Option<(u64, u64)> }

/// Code regions and translations of one address space.
#[derive(Clone, Default)]
struct Space { /// files have been replaced since the wake
    moved: bool, regions: Vec<Region>, /// per module, for single questions
    index: HashMap<u64, Option<elf::Index>>, funcs: HashMap<u64, std::sync::Arc<elf::Functions>>, map: HashMap<u64, u64>, back: BTreeMap<u64, xlate::Back>, areas: Vec<u64>, /// where the software model was mapped: start, end, entry point
    blob: Option<(u64, u64, u64)>, syscall: u64, /// places where signal handlers return, now breakpoints, with the byte that was there
    returns: HashMap<u64, u8>, side: HashMap<u64, (std::sync::Arc<(Vec<usize>, std::sync::Arc<Vec<crate::opt::Home>>)>, u32, u32, u32, bool)>, failed: std::collections::HashSet<u64>, /// what we have changed in the original code (breakpoints on instructions that would not trap by themselves, and jumps): the byte that was there, and ours
    stops: std::sync::Arc<BTreeMap<u64, (u8, u8)>>, /// the jumps: from, to, and how many bytes they change (fewer than five if the next instruction happens to be their end)
    jumps: BTreeMap<u64, (u64, u8)>, /// see `pun`
    islands: Vec<(u64, u64)>, /// breakpoints that lie under a jump, with the byte that was there before either
    covered: BTreeMap<u64, u8>, /// the breakpoint in the dynamic linker, with the first byte of that function, and the files mapped when it was last reached
    linker: Option<(u64, u8)>, files: Vec<elf::Map>, /// where code was when all of it was searched
    first: Vec<(u64, u64)>, /// where the code of files was at the wake
    woken: Vec<(u64, u64)>, /// every place that ever was a breakpoint
    ever: std::sync::Arc<std::collections::HashSet<u64>>, /// per module, see `Functions::crossings`
    cross: HashMap<u64, std::sync::Arc<Vec<u64>>>, /// instructions from which `come_out` has not found a way out
    stuck: std::collections::HashSet<u64>, /// where the program may go on although it is in the middle of nothing: no jump may cover these
    kept_open: std::collections::HashSet<u64>, /// functions of the C library, and the version for this CPU
    better: HashMap<u64, u64>, /// whether this memory is a copy that may be older than what we know
    copy: bool, /// it began as a copy that had translations already
    child: bool, /// what goes into the cache
    kept: Kept }
#[derive(Clone)]
struct Region { base: u64, used: u64, pool: std::sync::Arc<std::sync::Mutex<Pool>> }
const REGION: u64 = 4 << 20;
/// The signals that translated programs raise for us.
const OURS: u64 = 1 << (libc::SIGTRAP - 1) | 1 << (libc::SIGILL - 1);

#[derive(Default, Debug)]
pub struct Stats { pub traps: u64, pub executed: u64, pub cleared: u64, pub ambiguous: u64, pub rewound: u64, /// signal frames of the CPU before, completed by hand
    pub frames: u64, /// samples per address: original address for translated code, page for the rest
    pub profile: Option<HashMap<(u64, bool), u64>>, /// what instruction is there, and in which file
    pub text: HashMap<u64, String>, pub functions: u64, /// taken over from earlier wakes
    pub recalled: u64, /// threads that went on in translated code right away
    pub moved: u64, /// events by kind: how many, and microseconds spent handling them
    pub events: BTreeMap<String, (u64, f64)>, pub slow_forms: BTreeMap<String, u64>, pub by_form: BTreeMap<String, u64> }

pub struct Tracer { th: HashMap<i32, Thread>, early: HashMap<i32, (i32, std::time::Instant)>, pub stats: Stats, xsave: Vec<u8>, pub verbose: bool, main: i32, pub exit: Option<i32>, spaces: HashMap<i32, Space>, pending: Vec<(i32, i32)>, /// threads that were to stop with their whole process while we had them do something
    halted: std::collections::HashSet<i32>, /// signals that have to be sent once more
    owed: Vec<(i32, libc::siginfo_t)>, /// processes that have ended lately: a child may turn up that nobody can tell us about any more
    ended: Vec<(std::time::Instant, Space)>, blob: Option<std::sync::Arc<soft::Blob>>, /// this CPU has AVX-512: only other foreign instructions are our business
    native: bool, /// all threads of this process are stopped already
    still: Option<i32>, /// processes that have just been restored and have not run yet
    pub asleep: std::collections::HashSet<i32>, /// where translations are kept, what earlier wakes left there, processes that have ended, and when something new was last translated
    pub store: Option<std::path::PathBuf>, old: BTreeMap<i32, Kept>, gone: BTreeMap<i32, Kept>, fresh: Option<std::time::Instant>, told: std::collections::BTreeSet<String>, /// interpret everything, never translate
    pub only_soft: bool, /// processes that were stopped when they were frozen, and are to stay so
    pub halts: std::collections::BTreeSet<i32>, /// see `exchangeable`: file, and what of it was asked for
    shared: HashMap<(String, u64), Vec<u64>>, /// see `once_more`
    tries: HashMap<i32, u32> }

static STOP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The first process of the program, and signals that came before there was one.
static MAIN: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static EARLIER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Whoever sends us a signal knows only our number, and means the program. If that has ended and others of its processes have not, the signal ends the run.
/// What is typed on a terminal goes to all processes in the foreground; if the program is one of them, it has got it already.
extern "C" fn pass_on(s: i32, i: *mut libc::siginfo_t, _: *mut libc::c_void) { use std::sync::atomic::Ordering::Relaxed; unsafe {
    let e = *libc::__errno_location(); let p = MAIN.load(Relaxed); let typed = (*i).si_code > 0;
    if p == 0 { if !typed { EARLIER.fetch_or(1 << s, Relaxed); } } else if !(typed && libc::getpgid(p) == libc::getpgrp()) && libc::kill(p, s) != 0 { STOP.store(true, Relaxed) } *libc::__errno_location() = e } }
/// Marks the SIGCONT with which we let restored processes go on, and which is not for them.
const GO_ON: u64 = 0x7472_616e_7370_6c74;

impl Tracer {
    /// Signals that are sent to us go to the program. Those that we were started to ignore we ignore.
    pub fn pass_signals_on() { unsafe { let mut a: libc::sigaction = std::mem::zeroed(); a.sa_sigaction = pass_on as extern "C" fn(i32, *mut libc::siginfo_t, *mut libc::c_void) as *const () as usize; a.sa_flags = libc::SA_SIGINFO; for s in [libc::SIGHUP, libc::SIGINT, libc::SIGQUIT, libc::SIGTERM, libc::SIGUSR1, libc::SIGUSR2] { let mut old: libc::sigaction = std::mem::zeroed(); libc::sigaction(s, std::ptr::null(), &mut old); if old.sa_sigaction != libc::SIG_IGN { libc::sigaction(s, &a, std::ptr::null_mut()); } } } }
    pub fn pass_signals_to(p: i32) { use std::sync::atomic::Ordering::Relaxed; MAIN.store(p, Relaxed); let v = EARLIER.swap(0, Relaxed); for s in 1..32 { if v >> s & 1 != 0 { unsafe { libc::kill(p, s) }; } } }
    /// Let a restored process go on that was running when it was frozen.
    pub fn go_on(p: i32) { unsafe { let mut i: libc::siginfo_t = std::mem::zeroed(); i.si_signo = libc::SIGCONT; i.si_code = libc::SI_QUEUE; *((&mut i as *mut _ as *mut u8).add(24) as *mut u64) = GO_ON; if libc::syscall(libc::SYS_rt_sigqueueinfo, p, libc::SIGCONT, &i) != 0 { libc::kill(p, libc::SIGCONT); } } }
    pub fn new(main: i32) -> Self { unsafe { let mut a: libc::sigaction = std::mem::zeroed(); extern "C" fn nothing(_: i32) {} a.sa_sigaction = nothing as extern "C" fn(i32) as *const () as usize; libc::sigaction(libc::SIGALRM, &a, std::ptr::null_mut()); } let n = unsafe { std::arch::x86_64::__cpuid_count(13, 0) }.ecx as usize; Tracer { tries: HashMap::new(), halts: Default::default(), shared: HashMap::new(), still: None, asleep: Default::default(), th: HashMap::new(), early: HashMap::new(), stats: Stats { profile: std::env::var_os("TRANSPLANT_PROFILE").map(|_| HashMap::new()), ..Default::default() }, xsave: vec![0; n.max(4096)], verbose: false, main, exit: None, spaces: HashMap::new(), pending: vec![], halted: Default::default(), owed: vec![], ended: vec![], store: None, old: BTreeMap::new(), gone: BTreeMap::new(), fresh: None, told: Default::default(), native: { let n = std::arch::is_x86_feature_detected!("avx512f"); crate::NATIVE.store(n, std::sync::atomic::Ordering::Relaxed); n }, blob: { let b = if std::env::var_os("TRANSPLANT_TRAP").is_some() { None } else { let b = soft::Blob::new(); if b.is_none() { eprintln!("transplant: this build cannot run its model inside the program (it has to be a static position-independent executable), which makes some instructions very slow") } b }; cache::MODEL.store(b.is_some(), std::sync::atomic::Ordering::Relaxed); b.map(std::sync::Arc::new) }, only_soft: std::env::var_os("TRANSPLANT_SOFT").is_some() } }
    pub fn add(&mut self, tid: i32, pid: i32, sh: Shadow) { self.th.insert(tid, Thread { pid, sh, started: true, area: None, frames: vec![], entering: false, back: false, repeats: None, waits: None, wait: None }); }
    /// What is mapped in the first process, for reports.
    pub fn maps(&self) -> Vec<elf::Map> { mapped(self.main).unwrap_or_default() }
    pub fn seize(tid: i32) -> Result<()> { pt(libc::PTRACE_SEIZE, tid, 0, OPTS).map(|_| ()) }

    fn load(&mut self, tid: i32) -> Result<(libc::user_regs_struct, Cpu)> {
        let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?;
        let mut io = libc::iovec { iov_base: self.xsave.as_mut_ptr() as _, iov_len: self.xsave.len() }; pt(libc::PTRACE_GETREGSET, tid, NT_X86_XSTATE, &mut io as *mut _ as usize)?;
        self.pull(tid)?; let x = &self.xsave; let bv = u64::from_le_bytes(x[512..520].try_into().unwrap()); let mut c = Cpu::default(); let sh = &self.th[&tid].sh;
        for n in 0..32 { c.z[n] = sh.z[n] } c.k = sh.k;
        for n in 0..16 { let mut lo = [0u8; 32]; if bv & 2 != 0 { lo[..16].copy_from_slice(&x[160 + n * 16..][..16]) } if bv & 4 != 0 { lo[16..].copy_from_slice(&x[576 + n * 16..][..16]) } c.z[n][..32].copy_from_slice(&lo) }
        c.gpr = [r.rax, r.rcx, r.rdx, r.rbx, r.rsp, r.rbp, r.rsi, r.rdi, r.r8, r.r9, r.r10, r.r11, r.r12, r.r13, r.r14, r.r15];
        c.rip = r.rip; c.rflags = r.eflags; c.fs_base = r.fs_base; c.gs_base = r.gs_base; c.mxcsr = u32::from_le_bytes(x[24..28].try_into().unwrap());
        Ok((r, c))
    }
    fn store(&mut self, tid: i32, r: &mut libc::user_regs_struct, c: &Cpu) -> Result<()> {
        let g = &c.gpr; (r.rax, r.rcx, r.rdx, r.rbx, r.rsp, r.rbp, r.rsi, r.rdi) = (g[0], g[1], g[2], g[3], g[4], g[5], g[6], g[7]); (r.r8, r.r9, r.r10, r.r11, r.r12, r.r13, r.r14, r.r15) = (g[8], g[9], g[10], g[11], g[12], g[13], g[14], g[15]);
        r.rip = c.rip; r.eflags = c.rflags; r.orig_rax = !0; pt(libc::PTRACE_SETREGS, tid, 0, r as *mut _ as usize)?;
        // Continuing inside translated code, some registers hold what that code keeps there; their own values are in the area.
        let mut d = c.clone(); if let Some(b) = self.spaces.get(&self.th[&tid].pid).and_then(|s| s.back.range(..=c.rip).next_back()).map(|x| x.1).filter(|b| c.rip < b.end) { b.dress(&mut d) }
        let x = &mut self.xsave; let bv = u64::from_le_bytes(x[512..520].try_into().unwrap()) | 7; x[512..520].copy_from_slice(&bv.to_le_bytes()); x[24..28].copy_from_slice(&c.mxcsr.to_le_bytes());
        for n in 0..16 { x[160 + n * 16..][..16].copy_from_slice(&d.z[n][..16]); x[576 + n * 16..][..16].copy_from_slice(&d.z[n][16..32]) }
        let mut io = libc::iovec { iov_base: x.as_mut_ptr() as _, iov_len: x.len() }; pt(libc::PTRACE_SETREGSET, tid, NT_X86_XSTATE, &mut io as *mut _ as usize)?;
        let sh = &mut self.th.get_mut(&tid).unwrap().sh; for n in 0..32 { sh.z[n] = c.z[n] } sh.k = c.k; self.push(tid)
    }
    /// Note how long something took, for `TRANSPLANT_STATS`.
    fn timed(&mut self, what: &str, t: std::time::Instant) { if self.verbose { let e = self.stats.events.entry(what.to_string()).or_default(); e.0 += 1; e.1 += t.elapsed().as_secs_f64() * 1e6 } }
    fn in_code(&self, pid: i32, a: u64) -> bool { self.spaces.get(&pid).map(|s| s.regions.iter().any(|r| r.base <= a && a < r.base + REGION)).unwrap_or(false) }
    /// Copy the thread's area into the shadow.
    fn pull(&mut self, tid: i32) -> Result<()> {
        let t = self.th.get_mut(&tid).unwrap(); let Some(a) = t.area else { return Ok(()) }; let mut b = [0u8; area::USED]; Remote(t.pid).read(a, &mut b).map_err(|_| Error::from_raw_os_error(libc::ESRCH))?; (t.sh.z, t.sh.k) = area::unpack(&b); Ok(())
    }
    /// Copy the shadow into the thread's area, with every slot exact and the scratch slots holding the current lower halves.
    fn push(&mut self, tid: i32) -> Result<()> {
        let t = &self.th[&tid]; let Some(a) = t.area else { return Ok(()) }; let dead = |_| Error::from_raw_os_error(libc::ESRCH); let mut b = area::pack(&t.sh.z, &t.sh.k); let g = area::GPR as usize; Remote(t.pid).read(a + g as u64, &mut b[g..g + 128]).map_err(dead)?; Remote(t.pid).write(a, &b).map_err(dead)
    }
    /// Before a stopped thread does something for us: signals that arrive meanwhile are to wait in the kernel, which keeps what was sent with them. The
    /// ones the CPU raises must get through, or the kernel would reset their handlers. Returns the mask, for `unhold`.
    fn hold(tid: i32) -> Result<u64> { let mut old = 0u64; pt(0x420a, tid, 8, &mut old as *mut _ as usize)?; let own = [libc::SIGTRAP, libc::SIGSEGV, libc::SIGBUS, libc::SIGILL, libc::SIGFPE].iter().fold(0u64, |m, s| m | 1 << (s - 1)); let new = old | !own; pt(0x420b, tid, 8, &new as *const _ as usize)?; Ok(old) }
    fn unhold(tid: i32, old: u64) -> Result<()> { pt(0x420b, tid, 8, &old as *const _ as usize).map(|_| ()) }
    /// Make the stopped thread perform one system call.
    fn syscall(&mut self, tid: i32, nr: u64, a: [u64; 6]) -> Result<u64> {
        if status(tid, "Seccomp:") == Some(1) { return Err(Error::from_raw_os_error(libc::EPERM)) } /* it may only read, write and end; anything else kills it */
        let pid = self.th[&tid].pid; if self.spaces.entry(pid).or_default().syscall == 0 {
            let mut at = 0; for m in mapped(pid)?.iter().filter(|m| m.exec && !m.name.contains("vsyscall")) { let mut b = vec![0u8; (m.end - m.start).min(4 << 20) as usize]; if Remote(pid).read(m.start, &mut b).is_ok() { if let Some(o) = b.windows(2).position(|w| w == [0x0f, 0x05]) { at = m.start + o as u64; if m.name == "[vdso]" { break } } } }
            if at == 0 { return Err(Error::other("no syscall instruction found")) } self.spaces.get_mut(&pid).unwrap().syscall = at; }
        let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; let old = r;
        (r.rip, r.rax, r.orig_rax, r.rdi, r.rsi, r.rdx, r.r10, r.r8, r.r9) = (self.spaces[&pid].syscall, nr, !0, a[0], a[1], a[2], a[3], a[4], a[5]); let mask = Self::hold(tid)?; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?;
        let mut late = vec![]; loop { match self.go(tid, libc::PTRACE_SINGLESTEP)? { libc::SIGTRAP => break, x => late.push(x) } }
        pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; let v = r.rax; pt(libc::PTRACE_SETREGS, tid, 0, &old as *const _ as usize)?; Self::unhold(tid, mask)?; for s in late { unsafe { libc::syscall(libc::SYS_tgkill, tgid(tid).unwrap_or(pid), tid, s) }; } if v > !4096u64 { Err(Error::from_raw_os_error((!v + 1) as i32)) } else { Ok(v) }
    }
    fn new_area(&mut self, tid: i32) -> Result<u64> {
        let pid = self.th[&tid].pid; if self.spaces.entry(pid).or_default().areas.is_empty() { self.more_areas(tid)? } Ok(self.spaces.get_mut(&pid).unwrap().areas.pop().unwrap())
    }
    /// Mapping memory changes the signal mask for a moment, which a thread that waits in `epoll_pwait` with a mask of its own would notice. So take care of it
    /// while the thread executes ordinary code.
    fn stock(&mut self, tid: i32) -> Result<()> { if self.spaces.get(&self.th[&tid].pid).is_some_and(|s| s.areas.len() < 24) { self.more_areas(tid) } else { Ok(()) } }
    fn more_areas(&mut self, tid: i32) -> Result<()> {
        let pid = self.th[&tid].pid; let n = 64u64; let a = self.syscall(tid, 9, [0, n * area::SIZE as u64, 3, 0x22, !0, 0])?; let v: Vec<u64> = (0..n).map(|i| a + i * area::SIZE as u64).collect(); let bad = |_| Error::from_raw_os_error(libc::ESRCH);
            if let (Some(b), None) = (self.blob.clone(), self.spaces[&pid].blob) { let at = self.syscall(tid, 9, [0, b.len as u64, 7, 0x22, !0, 0])?; let (img, entry) = b.image(at); Remote(pid).write(at, &img).map_err(bad)?; self.spaces.get_mut(&pid).unwrap().blob = Some((at, at + b.len as u64, entry)); }
            let entry = self.spaces[&pid].blob.map_or(0, |b| b.2); for x in &v { Remote(pid).write(x + area::S_SELF as u64, &[x.to_le_bytes(), entry.wrapping_add(soft::Blob::door()).to_le_bytes(), entry.wrapping_add(soft::Blob::tables()).to_le_bytes()].concat()).map_err(bad)?; Remote(pid).write(x + area::S_FSOK as u64, &(soft::fs_known() as u64).to_le_bytes()).map_err(bad)? } self.spaces.get_mut(&pid).unwrap().areas.extend(v); Ok(())
    }
    /// Wait until `t` reports something. A main thread whose process is ending, or which is in `execve`, cannot do that before the ends of the other
    /// threads have been collected: so take whatever comes and keep it for `run`.
    /// If it is over, but others of its process are not, nothing will ever come. Most of these waits are for a single instruction. Going to sleep for that and
    /// being woken costs several times what it takes, so look again and again at first.
    fn await_one(&mut self, t: i32) -> Option<i32> {
        let first = self.th.get(&t).is_some_and(|x| x.pid == t) && self.th.values().filter(|x| x.pid == t).count() > 1; let mut n = 0u32; let t0 = std::time::Instant::now(); let mut eager = true;
        loop { let mut st = 0; eager = eager && t0.elapsed().as_micros() < 150; let r = unsafe { libc::waitpid(-1, &mut st, libc::__WALL | if first || eager { libc::WNOHANG } else { 0 }) }; if r == t { return Some(st) } if r > 0 { self.pending.push((r, st)); /* one that calls `execve` goes on under the number of the first thread, and all others are gone */ if over(t) || libc::WIFSTOPPED(st) && st >> 16 == libc::PTRACE_EVENT_EXEC && self.th.get(&t).is_some_and(|x| x.pid == r) && tgid(t).is_none_or(|g| g == r) /* and not another process that shares its memory */ { return None } continue }
            if r == 0 { n += 1; if n % 64 == 0 && over(t) { return None } if eager { std::thread::yield_now() } else { std::thread::sleep(std::time::Duration::from_micros(20)) } if STOP.load(std::sync::atomic::Ordering::Relaxed) { return None } continue }
            if Error::last_os_error().raw_os_error() != Some(libc::EINTR) || STOP.load(std::sync::atomic::Ordering::Relaxed) { return None } }
    }
    /// Let a stopped thread go on (by one instruction, or until something happens) and wait for the signal it stops with. Anything else is kept for `run`:
    /// if the thread ends or becomes another program, what we were doing with it has no meaning any more. A stop of the whole process is made up for later.
    fn go(&mut self, tid: i32, how: Req) -> Result<i32> {
        let from = ip(tid); loop { pt1(how, tid, 0, 0)?; let st = self.await_one(tid).ok_or(Error::from_raw_os_error(libc::ESRCH))?; if libc::WIFSTOPPED(st) { match st >> 16 { 0 => {
                // The program may be sent SIGTRAP as well. The kernel keeps only one of a kind, so one that waits takes the place of ours: look whether the thread has got anywhere.
                if libc::WSTOPSIG(st) == libc::SIGTRAP && sent(tid) { self.put_off(tid); let mut b = [0u8]; let now = ip(tid); if now == from || how == libc::PTRACE_CONT && !(Remote(self.th[&tid].pid).read(now - 1, &mut b).is_ok() && b[0] == 0xcc) { continue } } return Ok(libc::WSTOPSIG(st)) } libc::PTRACE_EVENT_STOP => { if libc::WSTOPSIG(st) != libc::SIGTRAP { self.halted.insert(tid); } continue } _ => {} } } self.pending.push((tid, st)); return Err(Error::from_raw_os_error(libc::ESRCH)) }
    }
    /// The signal this thread has stopped with is to come again later.
    fn put_off(&mut self, tid: i32) { let mut i: libc::siginfo_t = unsafe { std::mem::zeroed() }; if pt(libc::PTRACE_GETSIGINFO, tid, 0, &mut i as *mut _ as usize).is_ok() { self.owed.push((tid, i)) } }
    fn pay(&mut self) { for (t, i) in std::mem::take(&mut self.owed) { let p = tgid(t).unwrap_or(t); if unsafe { libc::syscall(libc::SYS_rt_tgsigqueueinfo, p, t, i.si_signo, &i) } != 0 { unsafe { libc::syscall(libc::SYS_tgkill, p, t, i.si_signo) }; } } }
    /// Is there a breakpoint of ours in front of where this thread stands?
    fn at_ours(&self, tid: i32) -> bool { let a = ip(tid) - 1; self.spaces.get(&self.th[&tid].pid).is_some_and(|s| s.returns.contains_key(&a) || s.linker.is_some_and(|l| l.0 == a) || s.covered.contains_key(&a) || s.stops.get(&a).is_some_and(|x| x.1 == 0xcc)) }
    /// A thread we had stopped is about to go on. If that has ended a wait, let it wait again. It may have been stopped once more before it could.
    fn repeat(&mut self, t: i32) {
        if self.repeating(t) { return } let Some(mut r) = regs(t) else { return }; let part = cut_short(t, &r); let Some(x) = self.th.get_mut(&t) else { return }; x.repeats = None; let known = x.wait.take(); let since = known.as_ref().map_or_else(std::time::Instant::now, |w| w.since);
        if part {
            let limit = known.map_or_else(|| limit(t, r.orig_rax, &r), |w| w.limit); if limit.is_some_and(|l| since.elapsed() >= l.0) { return self.unwatch(t) }
            let w = Wait { since, limit, done: r.rax, was: (r.rsi, r.rdx) }; (r.rsi, r.rdx) = (r.rsi + w.done, r.rdx - w.done); r.rax = r.orig_rax; r.orig_rax = !0; r.rip -= 2; if pt(libc::PTRACE_SETREGS, t, 0, &r as *const _ as usize).is_err() { return }
            x.repeats = Some((r.rip, r.rax)); x.wait = Some(w); WATCHED.lock().unwrap().insert(t); return
        }
        x.wait = known; let at = again(t); x.repeats = at; if at.is_none() { return } let Some(mut r) = regs(t) else { return };
        match &x.wait {
            Some(Wait { since, limit: Some((limit, over)), .. }) if since.elapsed() >= *limit => { r.rip += 2; r.rax = *over as u64; if pt(libc::PTRACE_SETREGS, t, 0, &r as *const _ as usize).is_ok() { x.repeats = None; self.unwatch(t) } }
            Some(_) => {}
            // Watch it also if it has no limit: the kernel may wake a thread for a signal that another one then takes, and of that we are not told.
            None => { x.wait = Some(Wait { since, limit: limit(t, r.rax, &r), done: 0, was: (r.rsi, r.rdx) }); WATCHED.lock().unwrap().insert(t); }
        }
    }
    /// What the thread waits for in a system call that ends with EINTR has been interrupted for the program as well: by a signal with a handler, or because the
    /// process has been stopped. Nothing is to repeat it.
    fn stays_interrupted(&mut self, tid: i32) -> Result<()> {
        let again = self.repeating(tid); let mut r = regs(tid).ok_or(Error::from_raw_os_error(libc::ESRCH))?;
        if again { r.rip += 2; r.rax = match &self.th[&tid].wait { Some(w) if w.done > 0 => { (r.rsi, r.rdx) = w.was; w.done } _ => -(libc::EINTR as i64) as u64 } } else if (r.orig_rax as i64) < 0 || RESTART.contains(&(r.rax as i64)) { return Ok(()) }
        r.orig_rax = !0; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; self.th.get_mut(&tid).unwrap().repeats = None; self.unwatch(tid); Ok(())
    }
    /// The wait is over, one way or another.
    fn unwatch(&mut self, t: i32) { WATCHED.lock().unwrap().remove(&t); if let Some(x) = self.th.get_mut(&t) { x.wait = None } }
    /// A watched thread has stopped at the beginning or the end of a system call.
    fn passed(&mut self, tid: i32) -> Result<()> {
        let mut b = [0u8; 88]; pt(0x420e, tid, b.len(), b.as_mut_ptr() as usize)?;
        match b[0] { 1 => if self.th.get_mut(&tid).unwrap().repeats.take().is_none() { self.unwatch(tid) } /* not the one we let it repeat: that has returned EINTR to the program */
            2 => { let mut r = regs(tid).ok_or(Error::from_raw_os_error(libc::ESRCH))?; let v = r.rax as i64; let mut more = v == -(libc::EINTR as i64);
                if let Some(w) = self.th[&tid].wait.as_ref().filter(|w| w.done > 0) { r.rax = w.done + v.max(0) as u64; (r.rsi, r.rdx) = w.was; more = r.rax < w.was.1 && (more || RESTART.contains(&v) || v > 0); pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; }
                else if r.orig_rax as i64 == libc::SYS_connect && v == -(libc::EALREADY as i64) { r.rax = -(libc::EINPROGRESS as i64) as u64; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; } // what a first call returns at its limit
                if more { self.repeat(tid) } else { self.unwatch(tid) } } _ => {} }
        pt(libc::PTRACE_CONT, tid, 0, 0).map(|_| ())
    }
    /// Does it still stand in front of the system call that it is to repeat?
    fn repeating(&self, t: i32) -> bool { self.th.get(&t).and_then(|x| x.repeats).is_some_and(|(at, nr)| { let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, t, 0, &mut r as *mut _ as usize).is_ok() && r.rip == at && r.rax == nr && (r.orig_rax as i64) < 0 }) }
    /// Do something while all other threads of the process stand still. They go on in any case.
    fn alone<T>(&mut self, tid: i32, f: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> { let held = self.stop_others(tid); let r = f(self); for t in held { self.repeat(t); let _ = pt(libc::PTRACE_CONT, t, 0, 0); } r }
    /// Stop the other threads of this process. Events they report meanwhile are kept for later.
    fn stop_others(&mut self, tid: i32) -> Vec<i32> {
        let pid = self.th[&tid].pid; if self.still == Some(pid) { return vec![] } let others: Vec<i32> = self.th.iter().filter(|(t, x)| **t != tid && x.pid == pid && x.started && x.waits.is_none() && !self.pending.iter().any(|p| p.0 == **t)).map(|(t, _)| *t).collect(); let mut o = vec![];
        for t in others { if self.pending.iter().any(|p| p.0 == t) || t == pid && over(t) || pt(libc::PTRACE_INTERRUPT, t, 0, 0).is_err() { continue } let Some(st) = self.await_one(t) else { continue }; if libc::WIFSTOPPED(st) && st >> 16 == libc::PTRACE_EVENT_STOP && libc::WSTOPSIG(st) == libc::SIGTRAP { o.push(t) } else { self.pending.push((t, st)) } } o
    }
    /// Translate the function around `at` if that is possible. Returns the address to continue at.
    fn enter(&mut self, tid: i32, at: u64) -> Result<Option<u64>> {
        let pid = self.th[&tid].pid; if self.only_soft || self.uses_gs(tid, pid) { return Ok(None) } if let Some(s) = self.spaces.get(&pid) { if let Some(a) = s.map.get(&at).copied() { if self.current(tid, pid, at) { if let Err(e) = self.side(tid, pid, at, a) { if e.raw_os_error() == Some(libc::ESRCH) { return Err(e) } } return Ok(Some(a)) } return self.enter(tid, at) } if s.failed.contains(&at) { return Ok(None) } }
        let r = match self.enter1(tid, pid, at) { Err(_) if over(tid) || dying(tid) => return Err(Error::from_raw_os_error(libc::ESRCH)), Err(e) if e.raw_os_error() != Some(libc::ESRCH) => { eprintln!("transplant: no translation at {at:#x}: {e}"); None } r => r? }; if r.is_none() { if self.verbose { eprintln!("transplant: {at:#x} stays in software") } self.spaces.entry(pid).or_default().failed.insert(at); } Ok(r)
    }
    /// Is the translation that covers `at` still that of the code which is there? Code generated at run time comes and goes; an outdated translation is
    /// forgotten.
    fn current(&mut self, tid: i32, pid: i32, at: u64) -> bool {
        let s = self.spaces.get_mut(&pid).unwrap(); let Some(k) = s.kept.units.iter().rposition(|u| u.from.iter().any(|r| r.0 <= at && at < r.1)) else { return true }; if original(&mut Remote(pid), &s.kept.units[k].from, &s.stops) == Some(s.kept.units[k].hash) { return true }
        let _ = self.forget(tid, k); false
    }
    /// The code of unit `k` has changed. Take our jumps out where they are still there, so that the program runs what it finds.
    fn forget(&mut self, tid: i32, k: usize) -> Result<()> {
        self.alone(tid, |t| t.forget1(tid, k))
    }
    fn forget1(&mut self, tid: i32, k: usize) -> Result<()> {
        let pid = self.th[&tid].pid; let s = self.spaces.get_mut(&pid).unwrap(); let u = s.kept.units.remove(k); for (a, _) in &u.map { s.map.remove(a); s.side.remove(a); s.failed.remove(a); }
        for (a, ..) in &u.jumps { if s.jumps.remove(a).is_none() { continue } let mut now = [0u8; 5]; let got = Remote(pid).read(*a, &mut now).is_ok(); for q in 0..5 { let o = std::sync::Arc::make_mut(&mut s.stops); let Some((was, ours)) = o.remove(&(a + q)) else { continue }; let stop = s.covered.remove(&(a + q)).is_some(); if got && now[q as usize] == ours { let _ = poke(pid, a + q, &[if stop { 0xcc } else { was }]); if stop { o.insert(a + q, (was, 0xcc)); } } } }
        if !u.loose { s.index.clear(); s.funcs.clear(); s.cross.clear() } Ok(())
    }
    /// Change code of the program, and what its translation compares it with.
    fn rewrite(&self, pid: i32, a: u64, b: &[u8]) -> Result<()> {
        poke(pid, a, b)?; for u in self.spaces.get(&pid).iter().flat_map(|s| &s.kept.units).filter(|u| u.loose) { for (at, n, copy) in &u.copies { for (k, x) in b.iter().enumerate() { let q = a + k as u64; if *at <= q && q < at + n { poke(pid, copy + q - at, &[*x])? } } } } Ok(())
    }
    /// An address inside a translated function that keeps being reached from untranslated code (a second entry point, a jump table): after a few
    /// traps, put a jump there. Every EVEX instruction is long enough to hold one.
    fn side(&mut self, tid: i32, pid: i32, at: u64, to: u64) -> Result<()> {
        let Some(e) = self.spaces.get_mut(&pid).unwrap().side.get_mut(&at) else { return Ok(()) }; e.2 += 1; if e.2 != 4 { return Ok(()) } let (unit, live, _, valid, room) = e.clone(); let mut m = Remote(pid);
        let s = &self.spaces[&pid]; let Some(ri) = s.regions.iter().position(|r| r.base <= to && to < r.base + REGION && r.used + 1024 < REGION) else { return Ok(()) }; let (dst, pool) = (s.regions[ri].base + s.regions[ri].used, s.regions[ri].pool.clone());
        let mut p = pool.lock().unwrap(); let away: Vec<usize> = unit.0.iter().copied().chain(self.spaces[&pid].back.get(&to).into_iter().flat_map(|b| b.held.iter().map(|r| *r as usize))).collect(); let Ok(c) = xlate::side_entry(&away, &unit.1, live, valid, to, dst, &mut p) else { return Ok(()) }; let bad = |_| Error::from_raw_os_error(libc::ESRCH); m.write(s.regions[ri].base, &p.bytes).map_err(bad)?; m.write(dst, &c).map_err(bad)?; drop(p); { let s = self.spaces.get_mut(&pid).unwrap(); s.regions[ri].used += (c.len() as u64 + 63) & !63; s.kept.extra.push((dst, c)) } self.note();
        let jump = if room { Some((at, dst, 5)) } else { self.pun(tid, pid, at, dst)? }; if let Some(j) = jump { self.patch(tid, pid, &[j])?; } Ok(())
    }
    /// There is no room for a jump at this short instruction, because something may arrive at the next one. But the next one may serve as the end of the
    /// jump, unchanged ("instruction punning"): that fixes the upper bytes of the distance, so the jump goes to somewhere in a certain 16 MB (or 64 KB),
    /// and there we put another one.
    fn pun(&mut self, tid: i32, pid: i32, at: u64, to: u64) -> Result<Option<(u64, u64, u8)>> {
        let bad = |_| Error::from_raw_os_error(libc::ESRCH); let mut m = Remote(pid); let mut b = [0u8; 15]; if m.read(at, &mut b).is_err() { return Ok(None) } let s = &self.spaces[&pid]; let mut c = b; unstop(&s.stops, at, &mut c); let n = Decoder::with_ip(64, &c, at, DecoderOptions::NONE).decode().len() as u64;
        if !(3..5).contains(&n) || s.stops.range(at + n..at + 5).next().is_some() || xlate::clash(&s.jumps, at) || s.kept.units.iter().any(|u| u.loose && u.from.iter().any(|r| r.0 <= at && at < r.1)) { return Ok(None) }
        let free = 8 * (n - 1); let base = (at + 5).wrapping_add_signed((i32::from_le_bytes([b[1], b[2], b[3], b[4]]) >> free << free) as i64); let end = base.wrapping_add(1 << free); if base < 1 << 20 || end > 0x7fff_ffff_0000 { return Ok(None) }
        let k = match s.islands.iter().position(|(p, used)| *p >= base && p + 4096 <= end && used + 16 <= 4096) { Some(k) => k, None => {
            let maps = with_heap(pid, mapped(pid)?); let mut p = (base + 4095) & !4095; for x in &maps { if x.end <= p { continue } if x.start >= p + 4096 { break } p = x.end + if x.name == "[heap]" { 256 << 20 } else { 0 } } if p + 4096 > end { return Ok(None) }
            if !matches!(self.syscall(tid, 9, [p, 4096, 7, 0x100022, !0, 0]), Ok(a) if a == p) { return Ok(None) } let s = self.spaces.get_mut(&pid).unwrap(); s.islands.push((p, 0)); s.islands.len() - 1 } };
        let s = self.spaces.get_mut(&pid).unwrap(); let t = s.islands[k].0 + s.islands[k].1; s.islands[k].1 += 16; let mut j = vec![0xff, 0x25, 0, 0, 0, 0]; j.extend_from_slice(&to.to_le_bytes()); m.write(t, &j).map_err(bad)?; s.kept.extra.push((t, j)); Ok(Some((at, t, n as u8)))
    }
    /// Write jumps into the original code, except where a thread is standing inside the five bytes. Returns how many there are now.
    fn patch(&mut self, tid: i32, pid: i32, jumps: &[(u64, u64, u8)]) -> Result<usize> {
        if jumps.is_empty() { Ok(0) } else { self.alone(tid, |s| s.patch1(tid, pid, jumps)) }
    }
    fn patch1(&mut self, tid: i32, pid: i32, jumps: &[(u64, u64, u8)]) -> Result<usize> {
        use std::os::unix::fs::FileExt; let mut at = vec![]; let mut sure = true;
        for t in self.th.iter().filter(|(t, x)| x.pid == pid && **t != tid && x.waits.is_none()).map(|(t, _)| *t) { let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; if pt(libc::PTRACE_GETREGS, t, 0, &mut r as *mut _ as usize).is_ok() { at.push(r.rip) } else if self.th[&t].started && !dying(t) { sure = false } }
        at.extend(self.th.values().filter(|x| x.pid == pid).filter_map(|x| x.waits));
        // A thread inside a signal handler will return to where it was interrupted: that is in the frame, at `uc_mcontext.gregs[REG_RIP]`.
        for f in self.th.values().filter(|x| x.pid == pid).flat_map(|x| &x.frames).filter(|f| f.rsp != 0) { let mut b = [0u8; 8]; if Remote(pid).read(f.rsp + 168, &mut b).is_ok() { at.push(u64::from_le_bytes(b)) } }
        let mut done = vec![]; if sure { let f = std::fs::OpenOptions::new().read(true).write(true).open(format!("/proc/{}/mem", via(pid)))?; for (a, to, len) in jumps {
            if at.iter().any(|r| (a + 1..a + 5).contains(r)) || (a + 1..a + 5).any(|q| self.spaces[&pid].kept_open.contains(&q)) || xlate::clash(&self.spaces[&pid].jumps, *a) { continue } let mut was = [0u8; 5]; f.read_exact_at(&mut was, *a)?; let mut j = [0xe9u8; 5]; j[1..].copy_from_slice(&(to.wrapping_sub(a + 5) as u32).to_le_bytes()); /* shared memory that is not writable cannot be changed */ if self.rewrite(pid, *a, &j).is_ok() { done.push((*a, *to, was, j, *len)) } } }
        let s = self.spaces.entry(pid).or_default(); { let o = std::sync::Arc::make_mut(&mut s.stops); for (a, _, was, j, _) in &done { for k in 0..5 { let old = o.get(&(a + k as u64)).copied(); let first = old.map_or(was[k], |x| x.0); if old.is_some_and(|x| x.1 == 0xcc) { s.covered.insert(a + k as u64, first); } o.insert(a + k as u64, (first, j[k])); } } }
        for (a, to, _, _, len) in &done { s.jumps.insert(*a, (*to, *len)); if let Some(u) = s.kept.units.iter_mut().rev().find(|u| u.from.iter().any(|r| r.0 <= *a && *a < r.1)) { if !u.jumps.contains(&(*a, *to, *len)) { u.jumps.push((*a, *to, *len)) } } } Ok(done.len())
    }
    /// The program is about to continue at `ip` in the original code. If one of our jumps covers that instruction without beginning there, take it out.
    fn uncover(&mut self, tid: i32, ip: u64) -> Result<()> {
        let pid = self.th[&tid].pid; let v = match self.spaces.get(&pid) { Some(s) => xlate::covering(&s.jumps, ip).into_iter().filter(|a| a + s.jumps[a].1 as u64 > ip).collect::<Vec<_>>(), None => return Ok(()) }; if v.is_empty() { return Ok(()) }
        // Five bytes do not change at once for another thread that is executing them, so everyone stands still.
        self.alone(tid, |t| t.uncover1(pid, v))
    }
    fn uncover1(&mut self, pid: i32, v: Vec<u64>) -> Result<()> {
        let s = self.spaces.get_mut(&pid).unwrap(); let o = std::sync::Arc::make_mut(&mut s.stops); let mut r = Ok(());
        let mut back = vec![]; for a in v { let mut now = [0u8; 5]; let ours = Remote(pid).read(a, &mut now).is_ok() && (0..5).all(|k| o.get(&(a + k)).is_some_and(|x| x.1 == now[k as usize])); let was: Vec<u8> = (0..5).map(|k| { let x = o.remove(&(a + k)).map_or(0x90, |x| x.0); if s.covered.remove(&(a + k)).is_some() { o.insert(a + k, (x, 0xcc)); 0xcc } else { x } }).collect(); if ours { back.push((a, was)) } s.jumps.remove(&a); for u in &mut s.kept.units { u.jumps.retain(|j| j.0 != a) } }
        for (a, was) in back { if let Err(e) = self.rewrite(pid, a, &was) { r = Err(e) } } r
    }
    /// Give every thread of the process an area, so that patched code can run in any of them.
    fn equip(&mut self, tid: i32, pid: i32) -> Result<()> {
        if !self.th.values().any(|x| x.pid == pid && x.area.is_none() && x.started && x.waits.is_none()) { return Ok(()) } self.alone(tid, |s| s.equip1(tid, pid))
    }
    fn equip1(&mut self, tid: i32, pid: i32) -> Result<()> {
        let all: Vec<i32> = self.th.iter().filter(|(_, x)| x.pid == pid && x.area.is_none() && x.started && x.waits.is_none()).map(|(t, _)| *t).collect();
        for t in all { let a = match self.new_area_for(tid)? { a => a }; let was = self.th[&t].sh.clone(); let k = self.th.get_mut(&t).unwrap(); k.area = Some(a); k.sh = was; self.push(t)?; let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; if pt(libc::PTRACE_GETREGS, t, 0, &mut r as *mut _ as usize).is_ok() { r.gs_base = a; pt(libc::PTRACE_SETREGS, t, 0, &r as *const _ as usize)?; } } let _ = self.stock(tid); Ok(())
    }
    /// A program that uses `gs` itself (Wine, some runtimes) keeps it; it is then interpreted only.
    fn uses_gs(&self, tid: i32, pid: i32) -> bool { if self.th[&tid].area.is_some() || self.spaces.get(&pid).is_some_and(|s| !s.regions.is_empty()) { return false } let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize).is_ok() && r.gs_base != 0 }
    fn new_area_for(&mut self, tid: i32) -> Result<u64> { self.new_area(tid) }
    /// Places in this code that code outside of it goes to.
    fn arrivals(&mut self, pid: i32, maps: &[elf::Map], m: &elf::Map, ins: &[iced_x86::Instruction]) -> Vec<u64> {
        let (lo, hi) = (ins[0].ip(), ins.last().unwrap().next_ip()); let Some((_, base)) = elf::module(maps, lo) else { return vec![] }; let Some(f) = self.spaces[&pid].funcs.get(&base).cloned() else { return vec![] };
        if !self.spaces[&pid].cross.contains_key(&m.start) { let t0 = std::time::Instant::now(); let v = f.crossings(m.start, m.end, |a, b| Remote(pid).read(a, b).is_ok()); self.spaces.get_mut(&pid).unwrap().cross.insert(m.start, std::sync::Arc::new(v)); self.timed("jumps between functions", t0) }
        let s = &self.spaces[&pid]; let c = &s.cross[&m.start]; let mut v: Vec<u64> = c[c.partition_point(|x| *x < lo)..c.partition_point(|x| *x < hi)].to_vec();
        // Short jumps only come from close by.
        let mut mem = Remote(pid); for (a, z) in f.around(lo.saturating_sub(130), hi + 130) { if z <= lo || a >= hi { if let Some(o) = whole(&mut mem, a, z, a, &s.stops) { v.extend(xlate::aims(o.iter()).into_iter().filter(|t| lo < *t && *t < hi)) } } } v
    }
    fn enter1(&mut self, tid: i32, pid: i32, at: u64) -> Result<Option<u64>> {
        let t0 = std::time::Instant::now(); let maps = mapped(pid)?; self.timed("maps", t0); let new = self.renew(pid, &maps); if approx::source() != 0 && !new.is_empty() { self.search(pid, &maps, |x| new.contains(x))? } let mut mem = Remote(pid); let stops = self.spaces.entry(pid).or_default().stops.clone(); let Some(m) = maps.iter().find(|m| m.start <= at && at < m.end) else { return Ok(None) }; let mut func = None;
        if let Some((_, base)) = elf::module(&maps, at) {
            if !self.spaces.entry(pid).or_default().funcs.contains_key(&base) { let t0 = std::time::Instant::now(); let f = elf::Functions::of(&mut mem, base, &m.name); self.timed("function table", t0); self.spaces.get_mut(&pid).unwrap().funcs.insert(base, std::sync::Arc::new(f)); }
            let f = self.spaces[&pid].funcs[&base].containing(at); func = f.filter(|(lo, hi)| hi - lo <= 1 << 20).and_then(|(lo, hi)| whole(&mut mem, lo, hi, at, &stops)); if self.verbose && func.is_none() { eprintln!("transplant: no clean function around {at:#x} in {} (module at {base:#x}, bounds {f:x?})", m.name) }
        }
        // No unwind table covers this address (code generated at run time, some hand-written assembly): follow the code from here instead.
        let mut part = false; let mut rest: Vec<iced_x86::Instruction> = vec![]; if let Some(all) = func.as_ref().filter(|f| f.len() > REACH) { let s = &self.spaces[&pid]; let piece = near(all, at, |a| s.map.contains_key(&a)); rest = func.replace(piece).unwrap(); part = true }
        let known = func.is_some() && !part; let ins = match func.or_else(|| reach(&mut mem, at, &stops)) { Some(i) => i, None => { if self.verbose { eprintln!("transplant: cannot follow the code at {at:#x}") } return Ok(None) } }; if approx::source() != 0 { for i in ins.iter().filter(|i| approx::inexact(i.code())) { self.tell(i) } } let entry = if known { ins[0].ip() } else { at }; let (lo, hi) = (entry, ins.last().unwrap().next_ip()); let base = m.start; let loose = elf::module(&maps, at).is_none(); let others = self.arrivals(pid, &maps, m, &ins); let room = xlate::Room::with(&ins, &rest, &others); let room = if loose { room.loose(&ins) } else { room };
        // The kernel ends a restartable sequence that is interrupted by looking at the address, which would be another one in a translation.
        if ins.iter().filter(|i| i.is_ip_rel_memory_operand()).any(|i| { let mut d = [0u8; 32]; let q = |b: &[u8], o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap()); i.ip_rel_memory_address() % 32 == 0 && mem.read(i.ip_rel_memory_address(), &mut d).is_ok() && q(&d, 0) == 0 && q(&d, 16) < 1 << 12 && ins.iter().any(|x| x.ip() == q(&d, 8)) }) { if self.verbose { eprintln!("transplant: restartable sequence in the function at {lo:#x}") } return Ok(None) }
        // Code goes within reach of the module's jumps and data (2 GB, and some to spare). The same file may be mapped a second time far away.
        let same: Vec<(u64, u64)> = maps.iter().filter(|x| !m.name.is_empty() && x.name == m.name && x.start.abs_diff(base) < 1 << 30).map(|x| (x.start, x.end)).chain([(m.start, m.end)]).collect(); let (first, end) = (same.iter().map(|x| x.0).min().unwrap(), same.iter().map(|x| x.1).max().unwrap());
        let near = |r: &Region| in_reach(r.base, first, end) && r.used + (ins.len() as u64 * 400 + 8192) < REGION;
        let ri = match self.spaces[&pid].regions.iter().position(near) { Some(i) => i, None => {
            // Another thread may map something there first.
            let mut now = with_heap(pid, maps.clone()); let mut tries = 0; let a = loop { let got = gap(&now, first, end); if got.is_none() && self.verbose { eprintln!("transplant: no free address space near {at:#x}") }
            let Some(a) = got else { return Ok(None) }; match self.syscall(tid, 9, [a, REGION, 7, 0x100022, !0, 0]) { Err(e) if e.raw_os_error() == Some(libc::EEXIST) && tries < 8 => { tries += 1; now = with_heap(pid, mapped(pid)?) } a => break a? } }; let s = self.spaces.get_mut(&pid).unwrap(); s.regions.push(Region { base: a, used: Pool::SIZE as u64, pool: std::sync::Arc::new(std::sync::Mutex::new(Pool::new(a))) }); s.regions.len() - 1 } };
        let (dst, pool) = { let r = &self.spaces[&pid].regions[ri]; (r.base + r.used, r.pool.clone()) }; if self.blob.is_some() && self.spaces[&pid].blob.is_none() { let a = self.new_area(tid)?; self.spaces.get_mut(&pid).unwrap().areas.push(a) } // brings the model with it
        let has = self.spaces[&pid].blob.is_some(); let t0 = std::time::Instant::now(); let mut p = pool.lock().unwrap(); let t = match xlate::translate_as(&ins, lo, dst, &mut p, |_| has, loose, &room) { Ok(t) => t, Err(e) => { eprintln!("transplant: cannot translate {lo:#x}..{hi:#x} to {dst:#x} (pool {:#x}, {} bytes): {e}", p.base, p.bytes.len()); return Ok(None) } }; self.timed("translate", t0);
        let bad = |_| Error::from_raw_os_error(libc::ESRCH); mem.write(self.spaces[&pid].regions[ri].base, &p.bytes).map_err(bad)?; mem.write(dst, &t.code).map_err(bad)?; for (a, n, copy) in &t.copies { let mut v = vec![0u8; *n as usize]; mem.read(*a, &mut v).map_err(bad)?; mem.write(*copy, &v).map_err(bad)?; } drop(p); self.stats.functions += 1; for (k, n) in &t.slow_forms { *self.stats.slow_forms.entry(k.clone()).or_default() += *n as u64 }
        { let mut from: Vec<(u64, u64)> = vec![]; for i in &ins { match from.last_mut() { Some(r) if r.1 == i.ip() => r.1 = i.next_ip(), _ => from.push((i.ip(), i.next_ip())) } } let hash = original(&mut mem, &from, &stops);
            let u = Unit { from, hash: hash.unwrap_or(0), at: dst, code: { let mut c = t.code.clone(); for (a, n, copy) in &t.copies { let mut v = vec![0u8; *n as usize]; let _ = mem.read(*a, &mut v); unstop(&stops, *a, &mut v); let o = (copy - dst) as usize; c[o..o + v.len()].copy_from_slice(&v) } c }, map: t.map.iter().map(|(a, b)| (*a, *b)).collect(), back: t.back.iter().map(|(a, b)| (*a, b.clone())).collect(), side: t.live.iter().map(|(a, l)| (*a, (*l, t.valid.get(a).copied().unwrap_or(0), room.fits(*a)))).collect(), free: t.free.clone(), homes: t.homes.clone(), jumps: vec![], loose, copies: t.copies.clone(), sites: t.sites.clone(), stale: t.stale.clone() };
            let s = self.spaces.get_mut(&pid).unwrap(); if hash.is_some() { s.kept.units.push(u) } s.regions[ri].used += (t.code.len() as u64 + 63) & !63; if let Some(d) = std::env::var_os("TRANSPLANT_DUMP") { use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(d) { for (a, b) in &t.back { let _ = writeln!(f, "{a:x} {:x} {:x}", b.end, b.ip); } } } s.map.extend(t.map.iter()); s.back.extend(t.back.into_iter()); let f = std::sync::Arc::new((t.free.clone(), t.homes.clone())); s.side.extend(t.live.iter().map(|(a, l)| (*a, (f.clone(), *l, 0, t.valid.get(a).copied().unwrap_or(0), room.fits(*a))))); }
        self.note();
        // The new code goes back to the original here and there. An older jump may cover such a place.
        let inside: std::collections::HashSet<u64> = ins.iter().map(|i| i.ip()).collect(); for a in ins.iter().flat_map(|i| [i.ip(), i.next_ip(), i.near_branch_target()]).filter(|a| *a != 0) { if !inside.contains(&a) || self.spaces[&pid].jumps.range(a.saturating_sub(4)..a).next().is_some() { self.uncover(tid, a)? } }
        // Future calls go straight to the translation.
        let t0 = std::time::Instant::now(); let clear = room.fits(lo); self.equip(tid, pid)?; let mut jumps: Vec<(u64, u64, u8)> = t.returns.iter().map(|(a, b)| (*a, *b, 5)).collect(); if clear { jumps.push((lo, self.spaces[&pid].better.get(&lo).copied().unwrap_or(t.entry), 5)) } let ok = self.patch(tid, pid, &jumps)? == jumps.len(); if clear { if self.verbose { eprintln!("transplant: {lo:#x}+{:#x} in {} -> {:#x} ({} fast, {} slow) entry patched: {ok}", hi - lo, m.name, t.entry, t.fast, t.slow) } }
        if !clear && self.verbose { eprintln!("transplant: {lo:#x}+{:#x}: entry not patchable", hi - lo) } self.timed("patch", t0); Ok(t.map.get(&at).copied())
    }

    fn in_blob(&self, pid: i32, a: u64) -> bool { self.spaces.get(&pid).and_then(|s| s.blob).is_some_and(|b| b.0 <= a && a < b.1) }
    /// The model runs on a small stack of its own, no place for a signal handler: let it finish its instruction first. It is caught by a
    /// breakpoint it returns to; stepping would take 100,000 steps, since every round of a `rep movs` is one.
    fn step_out(&mut self, tid: i32) -> Result<()> {
        let pid = self.th[&tid].pid; let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; if !self.in_blob(pid, r.rip) { return Ok(()) }
        let dead = |_| Error::from_raw_os_error(libc::ESRCH); let (a, stop) = (self.th[&tid].area.unwrap(), self.spaces[&pid].blob.unwrap().2 + soft::Blob::stop()); let mut m = Remote(pid); let mut back = [0u8; 8]; m.read(a + area::S_RET as u64, &mut back).map_err(dead)?; m.write(a + area::S_RET as u64, &stop.to_le_bytes()).map_err(dead)?;
        let mask = Self::hold(tid)?; let mut late = vec![]; loop {
            let sig = self.go(tid, libc::PTRACE_CONT)?;
            pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; if sig == libc::SIGTRAP && r.rip == stop + 1 { r.rip = u64::from_le_bytes(back); r.orig_rax = !0; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; break }
            // A bad address: go back to before the instruction. It will fault again, by itself, once the signal has been dealt with.
            if matches!(sig, libc::SIGSEGV | libc::SIGBUS) && self.in_blob(pid, r.rip) { m.write(a + area::S_RET as u64, &back).map_err(dead)?; if self.native { self.retreat(tid)?; break } let (i, c, _) = self.unmade(tid)?; let mut c = c; self.uncover(tid, i.ip())?; c.rip = i.ip(); self.store(tid, &mut r, &c)?; break } late.push(sig);
        }
        Self::unhold(tid, mask)?;
        for s in late { unsafe { libc::syscall(libc::SYS_tgkill, tgid(tid).unwrap_or(pid), tid, s) }; } Ok(())
    }
    /// On a CPU with AVX-512: return the registers a stretch of translated code has borrowed.
    fn give_back(&mut self, tid: i32, b: &xlate::Back) -> Result<()> {
        if b.clean || b.vec.is_empty() && b.gpr.is_empty() && !b.flags { return Ok(()) } let dead = |_| Error::from_raw_os_error(libc::ESRCH); let a = self.th[&tid].area.unwrap(); let mut m = Remote(self.th[&tid].pid); let mut st = vec![0u8; area::S_FULL as usize + 1024]; m.read(a, &mut st).map_err(dead)?; let (mut r, mut c) = self.load(tid)?;
        for (n, g) in b.gpr.iter().enumerate() { c.gpr[*g as usize] = u64::from_le_bytes(st[area::GPR as usize + 8 + 8 * n..][..8].try_into().unwrap()) } let g = &c.gpr; (r.rax, r.rcx, r.rdx, r.rbx, r.rbp, r.rsi, r.rdi) = (g[0], g[1], g[2], g[3], g[5], g[6], g[7]); (r.r8, r.r9, r.r10, r.r11, r.r12, r.r13, r.r14, r.r15) = (g[8], g[9], g[10], g[11], g[12], g[13], g[14], g[15]);
        let high = unsafe { std::arch::x86_64::__cpuid_count(13, 6) }.ebx as usize; let x = &mut self.xsave; let bv = u64::from_le_bytes(x[512..520].try_into().unwrap()) | 0x46; x[512..520].copy_from_slice(&bv.to_le_bytes());
        for n in b.vec.iter().map(|v| *v as usize) { let z = &st[area::S_FULL as usize + 64 * n..][..64]; x[160 + n * 16..][..16].copy_from_slice(&z[..16]); x[576 + n * 16..][..16].copy_from_slice(&z[16..32]); x[high + n * 32..][..32].copy_from_slice(&z[32..]) }
        let mut io = libc::iovec { iov_base: x.as_mut_ptr() as _, iov_len: x.len() }; pt(libc::PTRACE_SETREGSET, tid, NT_X86_XSTATE, &mut io as *mut _ as usize)?; r.orig_rax = !0; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; Ok(())
    }
    /// On a CPU with AVX-512: put a thread that is inside the model back in front of the instruction, with all its registers.
    fn retreat(&mut self, tid: i32) -> Result<()> {
        let dead = |_| Error::from_raw_os_error(libc::ESRCH); let mut m = Remote(self.th[&tid].pid); let mut b = vec![0u8; soft::NATIVE_STATE]; m.read(self.th[&tid].area.unwrap(), &mut b).map_err(dead)?; let (mut r, mut c) = self.load(tid)?; soft::saved_native(&b, &mut c); let q = |o: i64| u64::from_le_bytes(b[o as usize..][..8].try_into().unwrap());
        let mut rec = vec![0u8; std::mem::size_of::<soft::Record>()]; m.read(q(area::S_REC), &mut rec).map_err(dead)?; let g = &c.gpr; (r.rax, r.rcx, r.rdx, r.rbx, r.rsp, r.rbp, r.rsi, r.rdi) = (g[0], g[1], g[2], g[3], g[4], g[5], g[6], g[7]); (r.r8, r.r9, r.r10, r.r11, r.r12, r.r13, r.r14, r.r15) = (g[8], g[9], g[10], g[11], g[12], g[13], g[14], g[15]);
        r.eflags = c.rflags; r.rip = soft::Record::from(&rec).ins.ip(); self.uncover(tid, r.rip)?; r.orig_rax = !0; let high = unsafe { std::arch::x86_64::__cpuid_count(13, 6) }.ebx as usize; let x = &mut self.xsave; let bv = u64::from_le_bytes(x[512..520].try_into().unwrap()) | 0x46; x[512..520].copy_from_slice(&bv.to_le_bytes());
        for n in 0..16 { x[160 + n * 16..][..16].copy_from_slice(&c.z[n][..16]); x[576 + n * 16..][..16].copy_from_slice(&c.z[n][16..32]); x[high + n * 32..][..32].copy_from_slice(&c.z[n][32..]) }
        let mut io = libc::iovec { iov_base: x.as_mut_ptr() as _, iov_len: x.len() }; pt(libc::PTRACE_SETREGSET, tid, NT_X86_XSTATE, &mut io as *mut _ as usize)?; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; Ok(())
    }
    /// The instruction the model is working on in this thread, the state before it, and where it was to return to.
    fn unmade(&mut self, tid: i32) -> Result<(iced_x86::Instruction, Cpu, u64)> {
        let dead = |_| Error::from_raw_os_error(libc::ESRCH); let mut m = Remote(self.th[&tid].pid); let mut b = vec![0u8; area::STATE]; m.read(self.th[&tid].area.unwrap(), &mut b).map_err(dead)?; let (_, mut c) = self.load(tid)?; soft::saved(&b, &mut c); let q = |o: i64| u64::from_le_bytes(b[o as usize..][..8].try_into().unwrap());
        let mut rec = vec![0u8; std::mem::size_of::<soft::Record>()]; m.read(q(area::S_REC), &mut rec).map_err(dead)?; let back = q(area::S_RET); let i = soft::Record::from(&rec).ins; if let Some(k) = self.spaces[&self.th[&tid].pid].back.range(..=back).next_back() { k.1.settle(&mut c, &b) } Ok((i, c, back))
    }
    /// If translated code at `a` is where an original instruction begins: how to get the program's state from there. No jump may lie over the
    /// original, because the program may go on in it.
    fn boundary(&self, pid: i32, a: u64) -> Option<&xlate::Back> {
        let s = &self.spaces[&pid]; let b = s.back.get(&a).filter(|b| !b.clean && !b.vague)?; if s.back.range(..a).next_back().is_some_and(|p| p.1.ip == b.ip && p.1.end == a) || xlate::covering(&s.jumps, b.ip).into_iter().any(|j| j + s.jumps[&j].1 as u64 > b.ip) { None } else { Some(b) }
    }
    /// A handler looks at the registers of the code it has interrupted: profilers and garbage collectors do, and crash reports. It must not see ours.
    /// Let the thread go on to the next place where the program's own state is at hand, and put it there. Returns the original address and ours.
    fn come_out(&mut self, tid: i32, sig: i32) -> Result<Option<(u64, u64)>> {
        let pid = self.th[&tid].pid; let mut mask = None; let mut late = vec![]; let mut at = None; let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; let dead = |_| Error::from_raw_os_error(libc::ESRCH);
        let mut seen = vec![]; for _ in 0..20000 {
            pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; if self.in_blob(pid, r.rip) { self.step_out(tid)?; continue } if !self.in_code(pid, r.rip) { break }
            if let Some(b) = self.spaces[&pid].back.range(..=r.rip).next_back() { if self.spaces[&pid].stuck.contains(&b.1.ip) { break } if seen.last() != Some(&b.1.ip) { seen.push(b.1.ip) } } if seen.len() > 100 { self.spaces.get_mut(&pid).unwrap().stuck.extend(seen); break }
            if let Some(b) = self.boundary(pid, r.rip).cloned() {
                at = Some((b.ip, r.rip)); if self.native { r.rip = b.ip; r.orig_rax = !0; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; break }
                let (a, mut m) = (self.th[&tid].area.unwrap(), Remote(pid)); let mut v = [0u8; 32]; m.read(a + area::V as u64, &mut v).map_err(dead)?; let b = b.begin(&mut v).unwrap(); m.write(a + area::V as u64, &v).map_err(dead)?;
                let (mut r, mut c) = self.load(tid)?; let mut st = [0u8; area::USED]; m.read(a, &mut st).map_err(dead)?; b.recover(&mut c, &st); c.rip = b.ip; self.store(tid, &mut r, &c)?; break
            } // Behind a breakpoint of the program itself there is no going on: it is here or nowhere.
            if sig == libc::SIGTRAP { break }
            if mask.is_none() { mask = Some(Self::hold(tid)?) } let mut op = [0u8; 2]; Remote(pid).read(r.rip, &mut op).map_err(dead)?;
            match self.go(tid, libc::PTRACE_SINGLESTEP)? {
                libc::SIGTRAP => if op[0] == 0x9c || op == [0x66, 0x9c] { // `pushf` has saved the trap flag that is only there because of the stepping
                    pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; let mut f = [0u8; 2]; Remote(pid).read(r.rsp, &mut f).map_err(dead)?; f[1] &= !1; Remote(pid).write(r.rsp, &f).map_err(dead)? }
                // It has raised a signal of its own. If that stands, the thread is in front of that instruction now, and will raise it again afterwards.
                s @ (libc::SIGSEGV | libc::SIGBUS | libc::SIGILL | libc::SIGFPE) if !sent(tid) => if self.raised(tid, s)? != 0 { break }
                s => late.push(s) }
        }
        if let Some(m) = mask { Self::unhold(tid, m)? } for s in late { unsafe { libc::syscall(libc::SYS_tgkill, tgid(tid).unwrap_or(pid), tid, s) }; } Ok(at)
    }
    /// A handler has returned to where `come_out` had put the thread: go on in our code.
    fn go_in(&mut self, tid: i32, (ip, to): (u64, u64)) -> Result<()> {
        let pid = self.th[&tid].pid; let (mut r, mut c) = self.load(tid)?; if r.rip != ip || r.orig_rax as i64 >= 0 { return self.uncover(tid, r.rip) } let Some(area) = self.th[&tid].area else { return Ok(()) };
        if !self.spaces.get(&pid).is_some_and(|s| s.map.contains_key(&ip)) || !self.current(tid, pid, ip) || self.spaces[&pid].back.get(&to).is_none_or(|b| b.ip != ip) { return self.uncover(tid, ip) } r.gs_base = area; r.orig_rax = !0;
        if self.native { r.rip = to; return pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize).map(|_| ()) }
        // The second version of a function relies on what it knows about its registers. The handler may have changed them.
        let same = (0..16).all(|n| c.z[n][..32] == self.th[&tid].sh.z[n][..32]); c.rip = if same { to } else { self.spaces[&pid].map[&ip] }; self.store(tid, &mut r, &c)
    }
    /// Does the process have a handler for this signal?
    fn handled(&self, tid: i32, sig: i32) -> bool { status(tid, "SigCgt:").is_some_and(|m| m >> (sig - 1) & 1 != 0) }
    /// A handler is about to run: give it its own area, a copy of the current one, so that whatever it does cannot disturb the interrupted code.
    fn set_aside(&mut self, tid: i32, sig: i32) -> Result<()> {
        let pid = self.th[&tid].pid; self.step_out(tid)?; let at = self.come_out(tid, sig)?; let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; let ip = r.rip; let back = std::mem::take(&mut self.th.get_mut(&tid).unwrap().back); let at = at.or(back.then_some((ip, 0))); let old = self.th[&tid].area; if !self.in_code(pid, ip) { let (_, mut c) = self.load(tid)?; self.sync(tid, &mut c); if old.is_none() { self.th.get_mut(&tid).unwrap().sh = self_shadow(&c) } }
        if let Some(a) = old { let mut b = vec![0u8; area::S_SELF as usize]; let mut m = Remote(pid); let bad = |_| Error::from_raw_os_error(libc::ESRCH); m.read(a, &mut b).map_err(bad)?; let n = self.new_area(tid)?; m.write(n, &b).map_err(bad)?; r.gs_base = n; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; self.th.get_mut(&tid).unwrap().area = Some(n); }
        let t = self.th.get_mut(&tid).unwrap(); let sh = t.sh.clone(); t.frames.push(Frame { rsp: 0, ip, open: 0, held: vec![], area: old, sh, at }); Ok(())
    }
    /// The handler's frame is on the stack; its return address leads to the code that calls `rt_sigreturn`. Make that a breakpoint.
    fn entered(&mut self, tid: i32) -> Result<()> {
        let pid = self.th[&tid].pid; let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; let mut m = Remote(pid); let mut b = [0u8; 8]; if m.read(r.rsp, &mut b).is_err() { return Ok(()) } let back = u64::from_le_bytes(b);
        // We got here by a single step. If the interrupted instruction is `popf`, the kernel takes the trap flag it has set for that for the program's own
        // and keeps it in the frame: the program would trap once it is back.
        { let mut f = [0u8; 8]; if m.read(r.rsp + 8 + 176, &mut f).is_ok() && f[1] & 1 != 0 { f[1] &= !1; let _ = m.write(r.rsp + 8 + 176, &f); } }
        let new = r.rsp + 8; let t = self.th.get_mut(&tid).unwrap(); let mut last = t.frames.pop().unwrap(); last.rsp = new; let (keep, lost): (Vec<_>, Vec<_>) = std::mem::take(&mut t.frames).into_iter().partition(|f| f.rsp.abs_diff(new) >= 440); t.frames = keep; t.frames.push(last); let s = self.spaces.entry(pid).or_default(); s.areas.extend(lost.into_iter().filter_map(|f| f.area)); if !s.returns.contains_key(&back) { let mut o = [0u8]; if m.read(back, &mut o).is_ok() { s.returns.insert(back, o[0]); poke(pid, back, &[0xcc])?; } } Ok(())
    }
    /// If the CPU raises a signal that is blocked, the kernel resets its handler and the program ends with the next one. Our breakpoints raise SIGTRAP and
    /// AVX-512 instructions SIGILL, also while a handler runs that blocks them. So those two are not blocked meanwhile. If somebody sends one, it has to wait.
    fn open(&mut self, tid: i32) -> Result<()> {
        let mut m = 0u64; pt(0x420a, tid, 8, &mut m as *mut _ as usize)?; let cut = m & OURS; if cut != 0 { pt(0x420b, tid, 8, &(m & !OURS) as *const _ as usize)?; } if let Some(f) = self.th.get_mut(&tid).unwrap().frames.last_mut() { f.open = cut } Ok(())
    }
    /// Is this a signal the running handler has blocked, as far as the program knows? One that was sent is kept until the handler returns. One that the program has
    /// caused itself ends it: block it again and let it happen again, and the kernel will see to that.
    fn closed(&mut self, tid: i32, sig: i32) -> Result<bool> {
        let bit = 1u64 << (sig - 1); let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; /* handlers left by longjmp are over */ let Some(k) = self.th[&tid].frames.iter().rposition(|f| r.rsp < f.rsp && f.rsp - r.rsp < 8 << 20).filter(|k| OURS & bit != 0 && self.th[&tid].frames[*k].open & bit != 0) else { return Ok(false) };
        if sent(tid) { let mut i: libc::siginfo_t = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETSIGINFO, tid, 0, &mut i as *mut _ as usize)?; let f = &mut self.th.get_mut(&tid).unwrap().frames[k]; if !f.held.iter().any(|x| x.si_signo == sig) { f.held.push(i) } return Ok(true) }
        let mut m = 0u64; pt(0x420a, tid, 8, &mut m as *mut _ as usize)?; pt(0x420b, tid, 8, &(m | bit) as *const _ as usize)?; self.th.get_mut(&tid).unwrap().frames[k].open &= !bit; let mut b = [0u8]; if sig == libc::SIGTRAP && Remote(self.th[&tid].pid).read(r.rip - 1, &mut b).is_ok() && b[0] == 0xcc { r.rip -= 1; r.orig_rax = !0; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; } Ok(true)
    }
    /// Threads may have been frozen inside a signal handler. The state it interrupted is in a frame that the kernel of the old CPU wrote; this kernel
    /// will ignore what it does not know there, so we have to be present when the handler returns.
    pub fn watch_returns(&mut self, pid: i32, at: &[u64]) -> Result<()> {
        for a in at { let mut b = [0u8; 8]; if Remote(pid).read(*a, &mut b).is_err() || !(b[..7] == [0x48, 0xc7, 0xc0, 15, 0, 0, 0] || b[..5] == [0xb8, 15, 0, 0, 0]) { continue } self.spaces.entry(pid).or_default().returns.insert(*a, b[0]); poke(pid, *a, &[0xcc])? } Ok(())
    }
    /// The vector state in a signal frame that the kernel of another CPU has written, if there is one at `rsp`. This one cannot read it: it takes a frame
    /// that is too large for one without AVX, and faults on parts it does not have. Even two Intel models differ in that.
    fn old_frame(&self, pid: i32, rsp: u64) -> Option<Cpu> {
        let mut m = Remote(pid); let mut p = [0u8; 8]; m.read(rsp + 224, &mut p).ok()?; let fp = u64::from_le_bytes(p); let mut h = [0u8; 576]; m.read(fp, &mut h).ok()?; let w = |o: usize| u32::from_le_bytes(h[o..o + 4].try_into().unwrap()); let size = w(480) as usize;
        if w(464) != 0x4650_5853 || w(472) & 0xe0 == 0 || !(2432..65536).contains(&size) { return None } let mut x = vec![0u8; size]; m.read(fp, &mut x).ok()?; let bv = u64::from_le_bytes(x[512..520].try_into().unwrap());
        // Intel leaves a gap for a feature that is gone; AMD does not. The size tells which.
        let (k, high, more) = if size >= 2688 { (1088, 1152, 1664) } else { (832, 896, 1408) }; if self.native && own_frame() == (size as u32, u64::from_le_bytes(h[472..480].try_into().unwrap())) { return None } let mut c = Cpu { mxcsr: w(24), ..Default::default() };
        for n in 0..16 { if bv & 2 != 0 { c.z[n][..16].copy_from_slice(&x[160 + 16 * n..][..16]) } if bv & 4 != 0 { c.z[n][16..32].copy_from_slice(&x[576 + 16 * n..][..16]) } if bv & 0x40 != 0 { c.z[n][32..].copy_from_slice(&x[high + 32 * n..][..32]) } if bv & 0x80 != 0 { c.z[16 + n].copy_from_slice(&x[more + 64 * n..][..64]) } }
        if bv & 0x20 != 0 { for n in 0..8 { c.k[n] = u64::from_le_bytes(x[k + 8 * n..][..8].try_into().unwrap()) } } Some(c)
    }
    /// A signal may have come between the restore and our taking charge. Then the thread is not at `ip`, where it was frozen, but at the beginning of a
    /// handler, with a frame on its stack that this kernel has written: the state we know belongs to what it interrupted, not to the handler.
    pub fn interrupted(&mut self, tid: i32, ip: u64) -> Result<()> {
        if self.native { return Ok(()) } let pid = self.th[&tid].pid; let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; let (mut at, mut sp) = (r.rip, r.rsp); let mut m = Remote(pid); let mut v: Vec<(u64, u64)> = vec![]; let mut word = |a: u64| { let mut b = [0u8; 8]; m.read(a, &mut b).ok().map(|_| u64::from_le_bytes(b)) };
        while at != ip { let known = |a: &u64| self.spaces.get(&pid).is_some_and(|s| s.returns.contains_key(a)); let (Some(_), Some(from), Some(old)) = (word(sp).filter(known), word(sp + 8 + 168), word(sp + 8 + 160)) else { return Ok(()) }; v.push((sp + 8, from)); if v.len() > 64 { return Ok(()) } (at, sp) = (from, old) }
        // A handler begins with all vector registers and masks zero.
        for (rsp, from) in v.into_iter().rev() { let t = self.th.get_mut(&tid).unwrap(); let sh = std::mem::replace(&mut t.sh, Shadow::new()); t.frames.push(Frame { rsp, ip: from, open: 0, held: vec![], area: None, sh, at: Some((from, 0)) }) } Ok(())
    }
    /// This thread is about to go on in original code, with upper halves that may hold something. If there is AVX-512 code around, go on in its translation.
    fn arrive(&mut self, tid: i32) -> Result<()> {
        let pid = self.th[&tid].pid; let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; if self.only_soft || self.uses_gs(tid, pid) { let (mut r, c) = self.load(tid)?; return self.store(tid, &mut r, &c) }
        if let Some(jumps) = self.foreign_around(pid, r.rip, &mapped(pid)?, &mut HashMap::new()) { self.pull(tid)?; if !(jumps && self.high(tid)) { if let Some(a) = self.enter(tid, r.rip)? { if self.th[&tid].area.is_none() { let n = self.new_area(tid)?; self.th.get_mut(&tid).unwrap().area = Some(n); self.push(tid)? } let (mut r, mut c) = self.load(tid)?; r.gs_base = self.th[&tid].area.unwrap(); c.rip = a; return self.store(tid, &mut r, &c) } } } self.uncover(tid, r.rip)
    }
    /// Does it hold anything in the upper halves of the registers that AVX code uses too? With an unknown way in, what the translator says about them may not hold.
    fn high(&self, tid: i32) -> bool { self.th[&tid].sh.z[..16].iter().any(|z| z[32..] != [0; 32]) }
    /// Is this the breakpoint where a handler returns? Then bring the interrupted state back.
    fn returning(&mut self, tid: i32) -> Result<bool> {
        let pid = self.th[&tid].pid; let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; let at = r.rip - 1; let Some(&byte) = self.spaces.get(&pid).and_then(|s| s.returns.get(&at)) else { return Ok(false) };
        // The handler may have changed where the program goes on, to a place that only it knows.
        let (inner, from) = self.th[&tid].frames.iter().rfind(|f| f.rsp == r.rsp).map_or((None, 0), |f| (f.at, f.ip)); { let mut b = [0u8; 8]; if Remote(pid).read(r.rsp + 168, &mut b).is_ok() { let to = u64::from_le_bytes(b); if inner.is_none_or(|x| x.0 != to) { self.uncover(tid, to)? }
            // The handler sends the program somewhere else. It may have kept the old place, as the Go scheduler does, and go back there one day.
            if from != 0 && to != from { self.uncover(tid, from)?; self.spaces.entry(pid).or_default().kept_open.insert(from); } } }
        // Handlers left by longjmp never come back here. But neither does it mean that a handler is over if another one returns first: programs with threads of
        // their own switch between them in handlers. A frame is dropped when something is written over it.
        let old = if self.th[&tid].frames.iter().any(|f| f.rsp == r.rsp) { None } else { self.old_frame(pid, r.rsp) };
        let t = self.th.get_mut(&tid).unwrap(); if let Some(i) = t.frames.iter().rposition(|f| f.rsp == r.rsp) { let f = t.frames.remove(i); self.owed.extend(f.held.iter().map(|i| (tid, *i))); let mut gone: Vec<u64> = vec![];
            // If the process got its first translations during the handler, the interrupted code had no area yet. It needs one now: the handler's.
            match (f.area, t.area) { (Some(a), h) => { gone.extend(h); t.area = Some(a); r.gs_base = a } (None, h) => { t.sh = f.sh; t.area = h } } let fresh = f.area.is_none() && t.area.is_some(); if let Some(s) = self.spaces.get_mut(&pid) { s.areas.extend(gone) } if fresh { self.push(tid)?; r.gs_base = self.th[&tid].area.unwrap() } }
        // Perform the instruction the breakpoint replaced: glibc and musl use `mov rax, 15` (7 bytes) or `mov eax, 15` (5 bytes), then `syscall`.
        let mut b = [0u8; 8]; let _ = Remote(pid).read(at, &mut b); b[0] = byte; let n = if b[..7] == [0x48, 0xc7, 0xc0, 15, 0, 0, 0] { 7 } else if b[..5] == [0xb8, 15, 0, 0, 0] { 5 } else { eprintln!("transplant: unusual signal return at {at:#x}"); 0 };
        if n > 0 { r.rax = 15; r.rip = at + n } else { poke(pid, at, &[byte])?; self.spaces.get_mut(&pid).unwrap().returns.remove(&at); r.rip = at } r.orig_rax = !0; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?;
        // Let the kernel do its part now, so that no other signal comes in between, when the registers are still those of the handler. The mask to go on
        // with comes from the frame.
        if n > 0 {
            // Leave the kernel the part that is the same everywhere (832 bytes: x87, SSE, AVX); the rest is written afterwards.
            if old.is_some() { let mut m = Remote(pid); let mut q = [0u8; 8]; let dead = |_| Error::from_raw_os_error(libc::ESRCH); m.read(r.rsp + 224, &mut q).map_err(dead)?; let fp = u64::from_le_bytes(q); m.read(fp + 512, &mut q).map_err(dead)?; let bv = u64::from_le_bytes(q) & 7; m.read(fp + 472, &mut q).map_err(dead)?; let have = u64::from_le_bytes(q) & 7;
                for (at, b) in [(512, &bv.to_le_bytes()[..]), (468, &836u32.to_le_bytes()[..]), (472, &have.to_le_bytes()[..]), (480, &832u32.to_le_bytes()[..]), (832, &0x4650_5845u32.to_le_bytes()[..])] { m.write(fp + at, b).map_err(dead)? } }
            Self::hold(tid)?; let mut late = vec![]; loop { match self.go(tid, libc::PTRACE_SINGLESTEP)? { libc::SIGTRAP => break, x => late.push(x) } }
            if let Some(o) = old { // then add what it has left out
                let (mut r, mut c) = self.load(tid)?; self.uncover(tid, c.rip)?; c.z = o.z; c.k = o.k; c.mxcsr = o.mxcsr; if self.native { self.store_all(tid, &c)? } else { self.store(tid, &mut r, &c)?; self.arrive(tid)? } self.stats.frames += 1 } else if let Some(x) = inner { if x.1 == 0 { self.arrive(tid)? } else { self.go_in(tid, x)? } }
            for s in late { unsafe { libc::syscall(libc::SYS_tgkill, tgid(tid).unwrap_or(pid), tid, s) }; }
        } self.pay(); /* what the handler had blocked comes now, before anything else */ Ok(true)
    }

    /// A signal that comes from an instruction, and may be our business. Returns what is left of it.
    fn raised(&mut self, tid: i32, sig: i32) -> Result<i32> { if sent(tid) { return Ok(sig) } match sig { libc::SIGILL if self.own_ud(tid)? => self.trap(tid, sig), libc::SIGFPE => self.trap(tid, sig), libc::SIGILL => if self.native { self.emulate(tid) } else { self.illegal(tid) }, libc::SIGSEGV | libc::SIGBUS => self.fault(tid, sig), s => Ok(s) } }
    /// A memory access in translated code faulted. Go back to the state before the original instruction and perform it in software, which
    /// knows about masks; if it really faults, report the fault at the original address.
    fn fault(&mut self, tid: i32, sig: i32) -> Result<i32> {
        let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; let pid = self.th[&tid].pid;
        if self.native { // nothing to restore in translated code, it is the original with other jumps
            if self.in_blob(pid, r.rip) { self.retreat(tid)?; } else if self.in_code(pid, r.rip) { if let Some(b) = self.spaces[&pid].back.range(..=r.rip).next_back().map(|x| x.1.clone()) { self.uncover(tid, b.ip)?; self.give_back(tid, &b)?; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; r.rip = b.ip; r.orig_rax = !0; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; } } return Ok(sig);
        }
        if self.in_blob(pid, r.rip) { // the model itself touched the bad address: everything it started from is still in the area
            let (i, mut c, back) = self.unmade(tid)?; self.stats.rewound += 1; let ok = matches!(interp::step(&mut c, &i, &mut Remote(pid)), Ok(true)); c.rip = if ok { back } else { self.uncover(tid, i.ip())?; i.ip() }; self.store(tid, &mut r, &c)?; return Ok(if ok { 0 } else { sig });
        }
        if !self.in_code(pid, r.rip) { return Ok(sig) }
        let Some(b) = self.spaces[&pid].back.range(..=r.rip).next_back().map(|x| x.1.clone()).filter(|b| r.rip < b.end) else { return Ok(sig) }; let a = self.th[&tid].area.unwrap(); let (mut r, mut c) = self.load(tid)?; let mut m = Remote(pid); let dead = |_| Error::from_raw_os_error(libc::ESRCH);
        let mut st = [0u8; area::USED]; if b.ones | b.zeros != 0 { let mut v = [0u8; 32]; m.read(a + area::V as u64, &mut v).map_err(dead)?; if b.begin(&mut v).is_some() { m.write(a + area::V as u64, &v).map_err(dead)?; c = self.load(tid)?.1 } } m.read(a, &mut st).map_err(dead)?; b.recover(&mut c, &st);
        let mut code = [0u8; 15]; let mut n = 15; while n > 0 && m.read(b.ip, &mut code[..n]).is_err() { n -= 1 } unstop(&self.spaces[&pid].stops, b.ip, &mut code[..n]); let i = Decoder::with_ip(64, &code[..n], b.ip, DecoderOptions::NONE).decode(); self.stats.rewound += 1;
        // An arithmetic exception that the program has switched on: the model does not raise any, but it notes them. Is one of those real, and not from an element that
        // the mask excludes?
        let real = sig == libc::SIGFPE && { let mut d = c.clone(); d.mxcsr &= !0x3f; !matches!(interp::step(&mut d, &i, &mut m), Ok(true)) || d.mxcsr & 0x3f & !(d.mxcsr >> 7) != 0 };
        if foreign(i.code()) && !real { if let Ok(true) = interp::step(&mut c, &i, &mut m) { c.rip = b.next; self.store(tid, &mut r, &c)?; return Ok(0) } }
        self.uncover(tid, b.ip)?; c.rip = b.ip; self.store(tid, &mut r, &c)?; self.th.get_mut(&tid).unwrap().back = true; Ok(sig)
    }

    /// Is this `ud2` the program's own, and not one of the marks in our code?
    fn own_ud(&mut self, tid: i32) -> Result<bool> {
        let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; let pid = self.th[&tid].pid; let mut b = [0u8; 2]; if self.native || Remote(pid).read(r.rip, &mut b).is_err() || b != [0x0f, 0x0b] { return Ok(false) }
        Ok(!self.in_code(pid, r.rip) && !self.in_blob(pid, r.rip) || self.spaces[&pid].back.range(..=r.rip).next_back().is_some_and(|x| r.rip < x.1.end && { let mut o = [0u8; 2]; Remote(pid).read(x.1.ip, &mut o).is_ok() && o == b }))
    }
    /// A signal that an instruction of the program raises on purpose or by its operands (division, `ud2`): its handler has to see the original
    /// address and the program's registers, and may go on from there.
    fn trap(&mut self, tid: i32, sig: i32) -> Result<i32> {
        let mut si: libc::siginfo_t = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETSIGINFO, tid, 0, &mut si as *mut _ as usize)?;
        let s = self.fault(tid, sig)?; if s == 0 || si.si_code == 0x80 { return Ok(s) } let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?;
        unsafe { *((&mut si as *mut _ as *mut u8).add(16) as *mut u64) = r.rip } pt(libc::PTRACE_SETSIGINFO, tid, 0, &si as *const _ as usize)?; Ok(s)
    }

    /// Lower halves live in real registers and change behind our back. If one no longer matches what we saw last, a VEX instruction
    /// wrote it, and on the source CPU that write cleared the upper half as well.
    fn sync(&mut self, tid: i32, c: &mut Cpu) {
        let sh = &self.th[&tid].sh;
        for n in 0..16 { if c.z[n][32..] != [0; 32] { if c.z[n][..32] != sh.z[n][..32] { c.z[n][32..].fill(0); self.stats.cleared += 1 } else { self.stats.ambiguous += 1 } } }
    }

    /// The program comes from a CPU whose `rcpps` and `rsqrtps` give other results. They do not trap, so find them all, in every function of
    /// every file that is mapped, and put a breakpoint on each. The first one that is reached has its function translated like any other.
    pub fn faithful(&mut self, pid: i32) -> Result<()> {
        let maps = mapped(pid)?; let now = layout(&maps); if let Some(k) = self.old.get(&pid).filter(|k| k.searched == now) { let mut m = Remote(pid); let mut b = [0u8]; if k.stops.iter().all(|(a, x)| m.read(*a, &mut b).is_ok() && b[0] == *x) { for (a, _) in &k.stops { poke(pid, *a, &[0xcc])? } let v = std::sync::Arc::new(k.stops.iter().map(|(a, x)| (*a, (*x, 0xcc))).collect()); let s = self.spaces.entry(pid).or_default(); s.ever = std::sync::Arc::new(k.stops.iter().map(|x| x.0).collect()); s.stops = v; s.first = maps.iter().filter(|x| x.exec).map(|x| (x.start, x.end)).collect(); s.kept.searched = now; self.renew(pid, &maps); return Ok(()) } }
        self.renew(pid, &maps); self.search(pid, &maps, |_| true)?; let s = self.spaces.entry(pid).or_default(); s.first = maps.iter().filter(|x| x.exec).map(|x| (x.start, x.end)).collect(); s.kept.searched = now; self.note(); Ok(())
    }
    /// Put breakpoints on these instructions in the mappings chosen by `which`.
    fn search(&mut self, pid: i32, maps: &[elf::Map], which: impl Fn(&elf::Map) -> bool) -> Result<()> {
        let t0 = std::time::Instant::now(); let mut stops: BTreeMap<u64, (u8, u8)> = BTreeMap::new(); let mut m = Remote(pid); let (mut unsure, mut made, mut large) = (0u64, 0, 0); let mut files: Vec<(&elf::Map, u64, bool)> = vec![];
        for x in maps.iter().filter(|x| x.exec && which(x)) {
            let Some((_, base)) = elf::module(maps, x.start) else { if !x.name.starts_with("[v") { let mut b = vec![0u8; (x.end - x.start) as usize]; if m.read(x.start, &mut b).is_ok() { made += approx::find(&b, !approx::large(b.len())).into_iter().filter(|p| b[*p] != 0xd9).count() } } continue };
            let big = approx::large((x.end - x.start) as usize); large += big as u32; files.push((x, base, big));
        }
        // PyTorch's largest library has 300 MB of code and 350,000 functions. Read it in blocks that fit into the cache, on several CPUs, and list the functions of
        // each file at the same time.
        use std::sync::atomic::{AtomicUsize, Ordering::Relaxed}; const BLOCK: u64 = 1 << 20; let n = std::thread::available_parallelism().map_or(2, |n| n.get()).min(8); let known = &self.spaces.entry(pid).or_default().funcs;
        let mut lists: Vec<(u64, &str, u64)> = vec![]; for (x, base, _) in &files { if known.contains_key(base) { continue } match lists.iter_mut().find(|l| l.0 == *base) { Some(l) => l.2 += x.end - x.start, None => lists.push((*base, &x.name, x.end - x.start)) } } lists.sort_by_key(|l| std::cmp::Reverse(l.2));
        let blocks: Vec<(usize, u64)> = files.iter().enumerate().flat_map(|(k, f)| (f.0.start..f.0.end).step_by(BLOCK as usize).map(move |a| (k, a))).collect(); let next = AtomicUsize::new(0); let work = || { let (mut hits, mut funcs, mut b) = (vec![], vec![], vec![0u8; BLOCK as usize + 8]); loop {
            let k = next.fetch_add(1, Relaxed); if let Some(l) = lists.get(k) { funcs.push((l.0, elf::Functions::of(&mut Remote(pid), l.0, l.1))); continue } let Some((f, at)) = blocks.get(k - lists.len()) else { return (hits, funcs) };
            let (x, _, big) = files[*f]; let from = at.saturating_sub(4).max(x.start); let to = (at + BLOCK + 4).min(x.end); let b = &mut b[..(to - from) as usize]; if Remote(pid).read(from, b).is_err() { continue } hits.extend(approx::find(b, !big).into_iter().map(|p| from + p as u64).filter(|a| (*at..at + BLOCK).contains(a)).map(|a| (*f, a))) } };
        let (mut hits, mut funcs) = (vec![], vec![]); for (h, f) in std::thread::scope(|s| (0..n).map(|_| s.spawn(work)).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect::<Vec<_>>()) { hits.extend(h); funcs.extend(f) }
        self.spaces.get_mut(&pid).unwrap().funcs.extend(funcs.into_iter().map(|(b, f)| (b, std::sync::Arc::new(f)))); hits.sort(); self.timed("search: read and list functions", t0); let t = std::time::Instant::now();
        let mut todo: Vec<(u64, u64)> = vec![]; let mut last = usize::MAX; for (f, at) in hits { let (x, base, _) = files[f]; if last == f && todo.last().is_some_and(|t| at < t.1) { continue } match self.spaces[&pid].funcs[&base].containing(at).filter(|(lo, hi)| *lo >= x.start && *hi <= x.end) { Some(f) => todo.push(f), None => unsure += 1 } last = f }
        // Then decode the functions with a possible hit from their beginning.
        next.store(0, Relaxed); let work = || { let (mut v, mut bad, mut b) = (vec![], 0u64, vec![]); loop { let k = next.fetch_add(8, Relaxed); if k >= todo.len() { return (v, bad) } for (lo, hi) in &todo[k..(k + 8).min(todo.len())] {
            b.resize((hi - lo) as usize, 0); match Remote(pid).read(*lo, &mut b).ok().and_then(|_| decoded(&b, *lo, |i| approx::is(i.code()) || approx::inexact(i.code()))) { Some(ins) => v.extend(ins.iter().map(|i| (i.ip(), (b[(i.ip() - lo) as usize], 0xcc)))), None => bad += 1 } } } };
        for (v, bad) in std::thread::scope(|s| (0..n).map(|_| s.spawn(work)).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect::<Vec<_>>()) { unsure += bad; stops.extend(v) } self.timed("search: decode", t);
        for a in stops.keys() { poke(pid, *a, &[0xcc])? } if self.verbose || stops.len() + unsure as usize + made + large as usize > 0 { eprintln!("transplant: keeping the approximations of the CPU before: {} instructions in process {pid}, {:.0} ms{}", stops.len(), t0.elapsed().as_secs_f64() * 1e3, [(unsure as usize, "possible places outside known functions left alone"), (made, "possible places in generated code left alone"), (large as usize, "large files not searched for x87 functions")].iter().filter(|x| x.0 > 0).map(|(n, w)| format!("; {n} {w}")).collect::<String>()); }
        let s = self.spaces.entry(pid).or_default(); std::sync::Arc::make_mut(&mut s.ever).extend(stops.keys().copied()); std::sync::Arc::make_mut(&mut s.stops).extend(stops); Ok(())
    }
    /// Be told when libraries come and go: the dynamic linker calls an empty function then, so that debuggers can put a breakpoint there.
    pub fn hook(&mut self, pid: i32) -> Result<()> {
        if self.only_soft { return Ok(()) } let mut m = Remote(pid); let Some(at) = elf::linker_hook(pid, &mut m) else { return Ok(()) }; let mut b = [0u8; 4]; if m.read(at, &mut b).is_err() || !(b == [0xf3, 0x0f, 0x1e, 0xfa] || b[0] == 0xc3 || b[..2] == [0xf3, 0xc3]) { return Ok(()) }
        let maps = mapped(pid)?; self.renew(pid, &maps); self.spaces.entry(pid).or_default().linker = Some((at, b[0])); poke(pid, at, &[0xcc])
    }
    /// Has this thread reached it? Then look at what has changed, and do what the function does.
    fn linked(&mut self, tid: i32) -> Result<bool> {
        let pid = self.th[&tid].pid; let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; let Some((at, first)) = self.spaces.get(&pid).and_then(|s| s.linker).filter(|l| l.0 == r.rip - 1) else { return Ok(false) };
        let maps = mapped(pid)?; let new = self.renew(pid, &maps); if approx::source() != 0 && !new.is_empty() { self.search(pid, &maps, |x| new.contains(x))? }
        let mut m = Remote(pid); let mut b = [0u8; 2]; let dead = |_| Error::from_raw_os_error(libc::ESRCH); m.read(at + 1, &mut b).map_err(dead)?; if first == 0xf3 && b[0] == 0x0f { r.rip = at + 4 } else { let mut q = [0u8; 8]; m.read(r.rsp, &mut q).map_err(dead)?; r.rip = u64::from_le_bytes(q); r.rsp += 8 } r.orig_rax = !0; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; Ok(true)
    }
    /// Whatever we know about places where another file is mapped by now, or none, is about something that is gone. Returns the mappings with code that
    /// were not there before. A mapping that `mprotect` has split is still the same.
    fn renew(&mut self, pid: i32, maps: &[elf::Map]) -> Vec<elf::Map> {
        let s = self.spaces.entry(pid).or_default(); let now: Vec<elf::Map> = maps.iter().filter(|x| x.exec && !x.name.is_empty() && !x.name.starts_with('[')).cloned().collect(); if now == s.files { return vec![] } let part = |a: u64, x: &elf::Map, v: &[elf::Map]| v.iter().any(|y| y.start <= a && a < y.end && y.name == x.name && y.ino == x.ino && y.off.wrapping_sub(y.start) == x.off.wrapping_sub(x.start));
        let new: Vec<elf::Map> = now.iter().filter(|x| !part(x.start, x, &s.files)).cloned().collect(); let old = std::mem::replace(&mut s.files, now); let lost = |a: u64| old.iter().find(|x| x.start <= a && a < x.end).is_some_and(|x| !part(a, x, maps));
        if old.iter().any(|x| lost(x.start) || lost(x.end - 1)) {
            let dead: Vec<(u64, u64)> = s.kept.units.iter().filter(|u| !u.loose && u.from.iter().any(|r| lost(r.0))).map(|u| (u.at, u.at + u.code.len() as u64)).collect(); for (a, b) in dead { let v: Vec<u64> = s.back.range(a..b).map(|x| *x.0).collect(); for a in v { s.back.remove(&a); } }
            s.kept.units.retain(|u| u.loose || !u.from.iter().any(|r| lost(r.0))); s.map.retain(|a, _| !lost(*a)); s.side.retain(|a, _| !lost(*a)); s.failed.retain(|a| !lost(*a)); s.better.retain(|a, _| !lost(*a)); s.jumps.retain(|a, _| !lost(*a)); s.covered.retain(|a, _| !lost(*a)); s.returns.retain(|a, _| !lost(*a)); s.kept.plain.retain(|r| !lost(r.0)); s.kept.known.clear();
            s.moved = true; // what is learnt about places from now on is not true for the snapshot
            std::sync::Arc::make_mut(&mut s.stops).retain(|a, _| !lost(*a)); std::sync::Arc::make_mut(&mut s.ever).retain(|a| !lost(*a)); s.index.clear(); s.funcs.clear(); s.cross.clear(); if lost(s.syscall) { s.syscall = 0 } }
        new
    }
    /// Is this one of those breakpoints? Then step back onto the instruction.
    fn stopped(&mut self, tid: i32) -> Result<bool> {
        let pid = self.th[&tid].pid; let Some(s) = self.spaces.get(&pid).map(|s| s.stops.clone()).filter(|s| !s.is_empty()) else { return Ok(false) }; let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?;
        // A jump may have been written over it since this thread was stopped by it.
        if s.get(&(r.rip - 1)).is_none_or(|x| x.1 != 0xcc) && !self.spaces[&pid].covered.contains_key(&(r.rip - 1)) { return Ok(false) } r.rip -= 1; r.orig_rax = !0; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; Ok(true)
    }
    /// Was it one when this thread ran into it, and another thread has had it removed in the meantime? Then the instruction is there now.
    fn late(&mut self, tid: i32) -> Result<bool> {
        let pid = self.th[&tid].pid; let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; let at = r.rip - 1; if !self.spaces.get(&pid).is_some_and(|s| s.ever.contains(&at)) { return Ok(false) } let mut b = [0u8]; if Remote(pid).read(at, &mut b).is_err() || b[0] == 0xcc { return Ok(false) }
        self.uncover(tid, at)?; r.rip = at; r.orig_rax = !0; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; Ok(true)
    }
    /// Is it an x87 function? Those cannot be reproduced: say so the first time each is used, and let this CPU do it.
    fn harmless(&mut self, tid: i32) -> Result<bool> {
        let pid = self.th[&tid].pid; let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; let mut b = [0u8; 2]; if Remote(pid).read(r.rip, &mut b).is_err() { return Ok(false) } let s = self.spaces.get_mut(&pid).unwrap(); unstop(&s.stops, r.rip, &mut b);
        let i = Decoder::with_ip(64, &b, r.rip, DecoderOptions::NONE).decode(); if !approx::inexact(i.code()) { return Ok(false) } if s.covered.contains_key(&r.rip) { self.uncover(tid, r.rip)? } let s = self.spaces.get_mut(&pid).unwrap(); let byte = s.stops[&r.rip].0; std::sync::Arc::make_mut(&mut s.stops).remove(&r.rip); poke(pid, r.rip, &[byte])?;
        self.tell(&i); Ok(true)
    }
    fn tell(&mut self, i: &iced_x86::Instruction) { let name = format!("{:?}", i.mnemonic()).to_lowercase(); if self.told.insert(name.clone()) { eprintln!("transplant: the program uses {name}, whose last bit differs between Intel and AMD; from here on its numbers may differ from the CPU before") } }
    /// Execute the one instruction this thread stands on, on a CPU that has everything else. Registers beyond AVX are left as they are.
    fn approximate(&mut self, tid: i32) -> Result<i32> {
        let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?;
        if let Some(a) = self.enter(tid, r.rip)? { if self.th[&tid].area.is_none() { let n = self.new_area(tid)?; self.th.get_mut(&tid).unwrap().area = Some(n) } self.stats.traps += 1; r.gs_base = self.th[&tid].area.unwrap(); r.rip = a; r.orig_rax = !0; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; return Ok(0) }
        let (mut r, mut c) = self.load(tid)?; let pid = self.th[&tid].pid; let mut m = Remote(pid); let mut b = [0u8; 15]; let mut len = 15; while len > 0 && m.read(c.rip, &mut b[..len]).is_err() { len -= 1 } unstop(&self.spaces[&pid].stops, c.rip, &mut b[..len]);
        let i = Decoder::with_ip(64, &b[..len], c.rip, DecoderOptions::NONE).decode(); if !approx::is(i.code()) { return Ok(libc::SIGTRAP) } if approx::step(&mut c, &i, &mut m, approx::source()).is_err() { return Ok(libc::SIGSEGV) } self.stats.traps += 1; self.stats.executed += 1;
        let d = i.op0_register().number(); let x = &mut self.xsave; let mut bv = u64::from_le_bytes(x[512..520].try_into().unwrap()) | 2; x[160 + d * 16..][..16].copy_from_slice(&c.z[d][..16]);
        if i.encoding() == iced_x86::EncodingKind::VEX { bv |= 4; x[576 + d * 16..][..16].copy_from_slice(&c.z[d][16..32]); if bv & 0x40 != 0 { let o = unsafe { std::arch::x86_64::__cpuid_count(13, 6) }.ebx as usize; x[o + d * 32..][..32].fill(0) } }
        x[512..520].copy_from_slice(&bv.to_le_bytes()); let mut io = libc::iovec { iov_base: x.as_mut_ptr() as _, iov_len: x.len() }; pt(libc::PTRACE_SETREGSET, tid, NT_X86_XSTATE, &mut io as *mut _ as usize)?; r.rip = i.next_ip(); r.orig_rax = !0; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; Ok(0)
    }

    /// Write all vector registers and masks of a CPU with AVX-512. `load` has been called for this thread.
    fn store_all(&mut self, tid: i32, c: &Cpu) -> Result<()> {
        let at = |n| unsafe { std::arch::x86_64::__cpuid_count(13, n) }.ebx as usize; let (ks, hi, more) = (at(5), at(6), at(7)); let bv = u64::from_le_bytes(self.xsave[512..520].try_into().unwrap());
        let x = &mut self.xsave; x[512..520].copy_from_slice(&(bv | 0xe7).to_le_bytes()); x[24..28].copy_from_slice(&c.mxcsr.to_le_bytes()); for n in 0..8 { x[ks + 8 * n..][..8].copy_from_slice(&c.k[n].to_le_bytes()) }
        for n in 0..16 { x[160 + n * 16..][..16].copy_from_slice(&c.z[n][..16]); x[576 + n * 16..][..16].copy_from_slice(&c.z[n][16..32]); x[hi + 32 * n..][..32].copy_from_slice(&c.z[n][32..]); x[more + 64 * n..][..64].copy_from_slice(&c.z[16 + n]) }
        let mut io = libc::iovec { iov_base: x.as_mut_ptr() as _, iov_len: x.len() }; pt(libc::PTRACE_SETREGSET, tid, NT_X86_XSTATE, &mut io as *mut _ as usize).map(|_| ())
    }
    /// This CPU has AVX-512, but not the part of it that this instruction belongs to. Execute it on the real registers. Returns the signal to deliver.
    fn emulate(&mut self, tid: i32) -> Result<i32> {
        let (mut r, mut c) = self.load(tid)?; let pid = self.th[&tid].pid; let mut m = Remote(pid); let mut b = [0u8; 15]; let mut len = 15; while len > 0 && m.read(c.rip, &mut b[..len]).is_err() { len -= 1 } if let Some(s) = self.spaces.get(&pid) { unstop(&s.stops, c.rip, &mut b[..len]) }
        let i = Decoder::with_ip(64, &b[..len], c.rip, DecoderOptions::NONE).decode(); if i.mnemonic() == iced_x86::Mnemonic::Serialize { r.rip = i.next_ip(); r.orig_rax = !0; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; return Ok(0) } if i.is_invalid() || !crate::needs_avx512(i.code()) { return Ok(libc::SIGILL) }
        let at = |n| unsafe { std::arch::x86_64::__cpuid_count(13, n) }.ebx as usize; let (ks, hi, more) = (at(5), at(6), at(7)); let x = &self.xsave; let bv = u64::from_le_bytes(x[512..520].try_into().unwrap());
        for n in 0..8 { c.k[n] = if bv & 0x20 != 0 { u64::from_le_bytes(x[ks + 8 * n..][..8].try_into().unwrap()) } else { 0 } } for n in 0..16 { if bv & 0x40 != 0 { c.z[n][32..].copy_from_slice(&x[hi + 32 * n..][..32]) } else { c.z[n][32..].fill(0) } if bv & 0x80 != 0 { c.z[16 + n].copy_from_slice(&x[more + 64 * n..][..64]) } else { c.z[16 + n].fill(0) } }
        match interp::step(&mut c, &i, &mut m) {
            Ok(true) => {} Ok(false) => { eprintln!("transplant: not modelled at {:#x}: {i}  [{:?}]", c.rip, i.code()); return Ok(libc::SIGILL) }
            Err(Fault(a)) => { let mut si: libc::siginfo_t = unsafe { std::mem::zeroed() }; si.si_signo = libc::SIGSEGV; si.si_code = 1; unsafe { *((&mut si as *mut _ as *mut u8).add(16) as *mut u64) = a } pt(libc::PTRACE_SETSIGINFO, tid, 0, &si as *const _ as usize)?; return Ok(libc::SIGSEGV) } }
        self.stats.traps += 1; self.stats.executed += 1; if self.told.insert(format!("{:?}", i.mnemonic())) { eprintln!("transplant: this CPU has AVX-512 but not {}; it is executed in software, which is slow", format!("{:?}", i.mnemonic()).to_lowercase()) }
        self.store_all(tid, &c)?;
        let g = &c.gpr; (r.rax, r.rcx, r.rdx, r.rbx, r.rsp, r.rbp, r.rsi, r.rdi) = (g[0], g[1], g[2], g[3], g[4], g[5], g[6], g[7]); (r.r8, r.r9, r.r10, r.r11, r.r12, r.r13, r.r14, r.r15) = (g[8], g[9], g[10], g[11], g[12], g[13], g[14], g[15]); r.eflags = c.rflags; r.rip = i.next_ip(); r.orig_rax = !0; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; Ok(0)
    }

    /// The thread hit an instruction this CPU lacks. Returns the signal to deliver, if any.
    fn illegal(&mut self, tid: i32) -> Result<i32> {
        { let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; let pid = self.th[&tid].pid; let mut b = [0u8; 3];
            // `serialize` came with later Intel CPUs, and programs that found it there (the Java VM) go on using it. The way through the kernel has just done its work.
            if Remote(pid).read(r.rip, &mut b).is_ok() && b == [0x0f, 0x01, 0xe8] { self.stats.traps += 1; r.rip += 3; r.orig_rax = !0; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; return Ok(0) }
            // Generated code that is no longer what was translated: forget the translation and go on in the original.
            if let Some(k) = self.spaces.get(&pid).and_then(|s| s.kept.units.iter().position(|u| u.stale.contains(&r.rip))) { let mut q = [0u8; 8]; Remote(pid).read(r.gs_base + area::BUF as u64, &mut q).map_err(|_| Error::from_raw_os_error(libc::ESRCH))?; let q = u64::from_le_bytes(q); let to = self.spaces[&pid].kept.units[k].sites.iter().find(|x| x.0 == q).map(|x| x.1);
                if let Some(to) = to { self.forget(tid, k)?; self.stats.traps += 1; r.rip = to; r.orig_rax = !0; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; return Ok(0) } } }
        let (mut r, mut c) = self.load(tid)?; let pid = self.th[&tid].pid; let inside = self.in_code(pid, c.rip); if !inside { self.sync(tid, &mut c); }
        else if let Some(b) = self.spaces[&pid].back.range(..=c.rip).next_back().map(|x| x.1.clone()).filter(|b| c.rip < b.end) { let mut st = [0u8; area::USED]; Remote(pid).read(self.th[&tid].area.unwrap(), &mut st).map_err(|_| Error::from_raw_os_error(libc::ESRCH))?; b.recover(&mut c, &st) }
        if !inside { if let Some(a) = self.enter(tid, c.rip)? { self.stats.traps += 1; if self.verbose { *self.stats.by_form.entry(format!("enter at {:#x}", c.rip)).or_default() += 1 } if self.th[&tid].area.is_none() { let n = self.new_area(tid)?; self.th.get_mut(&tid).unwrap().area = Some(n) } r.gs_base = self.th[&tid].area.unwrap(); c.rip = a; self.store(tid, &mut r, &c)?; return Ok(0) } } let mut mem = Remote(pid); let mut n = 0; self.stats.traps += 1; let mut sig = libc::SIGILL;
        while n < 4096 {
            let mut b = [0u8; 15]; let mut len = 15; while len > 0 && mem.read(c.rip, &mut b[..len]).is_err() { len -= 1 } unstop(&self.spaces.entry(pid).or_default().stops, c.rip, &mut b[..len]);
            let i = Decoder::with_ip(64, &b[..len], c.rip, DecoderOptions::NONE).decode();
            if i.is_invalid() || !foreign(i.code()) { break }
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
        unsafe { libc::prctl(libc::PR_SET_TIMERSLACK, 1) }; // short sleeps are to be short
        loop {
            if STOP.load(std::sync::atomic::Ordering::Relaxed) { return Ok(()) } let mut st = 0; let tid = if !self.pending.is_empty() { let (t, s) = self.pending.remove(0); st = s; t } else if self.stats.profile.is_some() {
                let r = unsafe { libc::waitpid(-1, &mut st, libc::__WALL | libc::WNOHANG) }; if r == 0 { std::thread::sleep(std::time::Duration::from_micros(700)); self.sample(); continue } r
            } else { unsafe { libc::waitpid(-1, &mut st, libc::__WALL) } };
            if tid < 0 { let e = Error::last_os_error(); if e.raw_os_error() == Some(libc::EINTR) { if STOP.load(std::sync::atomic::Ordering::Relaxed) { return Ok(()) } self.settle_down(); continue } return Ok(()) }
            // A stop of a thread that is no more, because another one has called `execve` since. That will be reported under the same number.
            if libc::WIFSTOPPED(st) { let new = st >> 16 == libc::PTRACE_EVENT_EXEC; EXECING.store(if new { tid } else { 0 }, std::sync::atomic::Ordering::Relaxed); if !new && replaced(tid) { continue } if let Some(t) = self.th.get(&tid) { VIA.lock().unwrap().insert(t.pid, tid); /* it stands still, and has the right memory in any case */ } }
            // (A child that has the number of one in an earlier wake has to have begun: before its first stop is dealt with it has no area for its registers.)
            if let Some(p) = self.th.get(&tid).filter(|t| t.started && t.waits.is_none()).map(|t| t.pid).filter(|p| libc::WIFSTOPPED(st) && !(1..=6).contains(&(st >> 16)) /* in the middle of `fork`, `clone` or `execve` it cannot do anything for us, and has the wrong program */ && !(st >> 16 == libc::PTRACE_EVENT_STOP && libc::WSTOPSIG(st) != libc::SIGTRAP && self.halts.contains(p)) && (self.old.contains_key(p) || self.asleep.contains(p))) { let mut si: libc::siginfo_t = unsafe { std::mem::zeroed() }; let told = st >> 16 == 0 && pt(libc::PTRACE_GETSIGINFO, tid, 0, &mut si as *mut _ as usize).is_ok(); let new = self.asleep.remove(&p); if let Some(k) = self.old.remove(&p) { if let Err(e) = self.install(tid, p, k) { if e.raw_os_error() != Some(libc::ESRCH) && !dying(tid) { return Err(e) } } } if new && !self.native { if let Err(e) = self.ahead(tid, p) { if e.raw_os_error() != Some(libc::ESRCH) && !dying(tid) { return Err(e) } } } if told { let _ = pt(libc::PTRACE_SETSIGINFO, tid, 0, &si as *const _ as usize); /* it has been made to do things since, and stopped with other signals */ } if st >> 16 == libc::PTRACE_EVENT_STOP { let _ = pt(libc::PTRACE_CONT, tid, 0, 0); continue } }
            if libc::WIFEXITED(st) || libc::WIFSIGNALED(st) { forget_via(tid); self.unwatch(tid); if let Some(t) = self.th.remove(&tid) { if let Some(s) = self.spaces.get_mut(&t.pid) { s.areas.extend(t.area.into_iter().chain(t.frames.iter().filter_map(|f| f.area))) } if tid == t.pid {
                if self.inherit(tid) {}
                else { if self.store.is_some() && self.gone.len() < 256 /* a program may start others without end */ { if let Some(k) = self.keep(tid) { self.gone.insert(tid, k); } } self.ended.retain(|e| e.0.elapsed().as_secs() < 5); if let Some(s) = self.spaces.remove(&tid) { if self.ended.len() < 16 { self.ended.push((std::time::Instant::now(), s)) } } } } } if tid == self.main { self.exit = Some(if libc::WIFEXITED(st) { libc::WEXITSTATUS(st) } else { 128 + libc::WTERMSIG(st) }) } if self.th.is_empty() { return Ok(()) } continue }
            if !libc::WIFSTOPPED(st) { continue }
            let (sig, ev) = (libc::WSTOPSIG(st), st >> 16);
            if !self.th.contains_key(&tid) { self.early.insert(tid, (st, std::time::Instant::now())); Self::soon(); continue }    // a new thread reported before its parent's event
            let t0 = std::time::Instant::now(); let before = (regs(tid), self.th[&tid].entering); let r = self.event(tid, sig, ev); EXECING.store(0, std::sync::atomic::Ordering::Relaxed); self.pay(); if self.halted.remove(&tid) { let _ = pt(libc::PTRACE_INTERRUPT, tid, 0, 0); } /* it will say that its process is stopped */ if self.verbose { let e = self.stats.events.entry(format!("signal {sig} event {ev}")).or_default(); e.0 += 1; e.1 += t0.elapsed().as_secs_f64() * 1e6 } if r.is_ok() { if !self.tries.is_empty() { self.tries.remove(&tid); } } else if r.as_ref().is_err_and(|e| e.raw_os_error() == Some(libc::ESRCH)) && self.th.contains_key(&tid) && !dying(tid) { self.once_more(tid, st, before) }
            if let Err(e) = r { if e.raw_os_error() != Some(libc::ESRCH) && !dying(tid) { return Err(if e.raw_os_error() == Some(libc::EACCES) { Error::other("a program that hides its memory (PR_SET_DUMPABLE) can only be helped by root") } else { e }) } }
        }
    }
    /// Something was gone while this event was handled, but not the thread: it may live in the memory of a process that has just ended, and we have not been told yet.
    /// See what else has happened, then try again. Without this the thread would stand still for ever.
    fn once_more(&mut self, tid: i32, st: i32, (before, entering): (Option<libc::user_regs_struct>, bool)) {
        if st >> 16 != libc::PTRACE_EVENT_EXEC && replaced(tid) { return }
        let (Some(a), Some(b)) = (before, regs(tid)) else { return }; let n = self.tries.entry(tid).or_default(); *n += 1; let n = *n; let mut news = false; loop { let mut s = 0; let r = unsafe { libc::waitpid(-1, &mut s, libc::__WALL | libc::WNOHANG) }; if r <= 0 { break } self.pending.push((r, s)); news = true } if !news { std::thread::sleep(std::time::Duration::from_micros(500)) }
        let same = a.rip == b.rip && a.rax == b.rax && a.rsp == b.rsp && a.orig_rax == b.orig_rax && a.gs_base == b.gs_base; let sig = libc::WSTOPSIG(st); if same && !entering && n < 2000 { self.pending.push((tid, st)); return }
        // It has been moved already. An instruction that traps will do so again; another signal is for the program.
        if n >= 2000 { self.tries.remove(&tid); eprintln!("transplant: thread {tid} goes on although something about it could not be done") } let own = matches!(sig, libc::SIGILL | libc::SIGTRAP | libc::SIGSEGV | libc::SIGBUS | libc::SIGFPE); let _ = pt(libc::PTRACE_CONT, tid, 0, if st >> 16 != 0 || own || sig > 64 { 0 } else { sig as usize });
    }
    /// The process whose number we use for a memory has ended or become another program. Other processes may share that memory and live on. Are there any?
    fn inherit(&mut self, pid: i32) -> bool {
        let Some(heir) = self.th.iter().find(|x| x.1.pid == pid && *x.0 != pid).map(|x| tgid(*x.0).unwrap_or(*x.0)) else { return false }; for (t, x) in self.th.iter_mut() { if x.pid == pid && *t != pid { x.pid = heir } } if let Some(s) = self.spaces.remove(&pid) { self.spaces.insert(heir, s); } VIA.lock().unwrap().remove(&pid); let k = KIN.lock().unwrap().remove(&pid); if let Some(k) = k { KIN.lock().unwrap().insert(heir, k); } true
    }
    /// New processes that stand at their beginning, and that no parent has reported: it was killed before it could. (If its report is only late, nothing is
    /// lost.) They are copies of a process we know, or knew until lately, with everything we had put there. Which one shows in their memory.
    fn adopt(&mut self) {
        let old: Vec<(i32, i32)> = self.early.iter().filter(|(_, x)| x.1.elapsed().as_millis() > 30).map(|(t, x)| (*t, x.0)).collect(); for (t, st) in old {
            self.early.remove(&t); let Some(pid) = tgid(t).filter(|p| *p == t) else { continue }; let maps = mapped(pid).unwrap_or_default(); let has = |a: u64| maps.iter().any(|x| x.start <= a && a < x.end); let mut m = Remote(pid);
            let mut alike = |s: &Space| { let mut n = s.regions.iter().filter(|r| has(r.base)).count() as i64; let mut b = [0u8; 5]; for a in s.jumps.keys().chain(s.stops.iter().filter(|x| x.1 .1 == 0xcc).map(|x| x.0).take(64)) { let ours = s.stops.get(a).map_or(0, |x| x.1); n += if m.read(*a, &mut b[..1]).is_ok() && b[0] == ours { 2 } else { -1 } } n };
            let s = self.ended.iter().map(|e| &e.1).chain(self.spaces.values()).map(|s| (alike(s), s)).filter(|x| x.0 > 0).max_by_key(|x| x.0).map(|x| x.1.clone());
            let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; let _ = pt(libc::PTRACE_GETREGS, t, 0, &mut r as *mut _ as usize); let area = s.as_ref().filter(|_| r.gs_base != 0 && has(r.gs_base)).map(|_| r.gs_base); if let Some(s) = s { self.spaces.insert(pid, Space { copy: true, child: !s.regions.is_empty(), ..s }); }
            self.th.insert(t, Thread { pid, sh: Shadow::new(), started: false, area, frames: vec![], entering: false, back: false, repeats: None, waits: None, wait: None }); if let Err(e) = self.event(t, libc::WSTOPSIG(st), st >> 16) { if self.verbose { eprintln!("transplant: a child whose parent is gone: {e}") } } }
    }
    /// Be woken from waiting before long.
    fn soon() { Self::ring(40) }
    /// Interrupt our waiting every so many milliseconds; 0: no more. Again and again, because one signal may come while we are not waiting, and would be lost.
    fn ring(ms: i64) { let t = libc::timeval { tv_sec: ms / 1000, tv_usec: ms % 1000 * 1000 }; let v = libc::itimerval { it_interval: t, it_value: t }; unsafe { libc::syscall(libc::SYS_setitimer, libc::ITIMER_REAL, &v, 0) }; }
    /// Something new was translated. Save it once no more has come for a while.
    fn note(&mut self) { if self.store.is_some() { self.fresh = Some(std::time::Instant::now()); if self.early.is_empty() { Self::ring(1000) } } }
    fn settle_down(&mut self) { if !self.early.is_empty() { self.adopt() } if !self.early.is_empty() { Self::soon() } else if self.fresh.is_some_and(|t| t.elapsed().as_millis() <= 900) { Self::ring(1000) } else { Self::ring(0); if self.fresh.is_some() { self.save() } } }
    /// What is true for the next wake as well: that may load other files than this one, at the same places.
    fn lasting<T: Copy>(&self, s: &Space, v: &[T], at: impl Fn(&T) -> u64) -> Vec<T> { if s.moved { vec![] } else { v.iter().filter(|x| s.woken.iter().any(|r| r.0 <= at(x) && at(x) < r.1)).copied().collect() } }
    fn keep(&self, pid: i32) -> Option<Kept> { let s = self.spaces.get(&pid).filter(|s| !s.child /* in the next wake it will get everything from its parent again */)?; Some(Kept { islands: s.islands.clone(), regions: s.regions.iter().map(|r| (r.base, r.used, r.pool.lock().unwrap().bytes.clone())).collect(), stops: s.stops.iter().filter(|(a, b)| b.1 == 0xcc && !s.covered.contains_key(a)).map(|(a, b)| (*a, b.0)).chain(s.covered.iter().map(|(a, b)| (*a, *b))).filter(|x| s.first.iter().any(|r| r.0 <= x.0 && x.0 < r.1)).collect(), plain: self.lasting(s, &s.kept.plain, |r| r.0), known: self.lasting(s, &s.kept.known, |r| r.0), ..s.kept.clone() }) }
    /// Write down all translations for the next wake of this snapshot.
    pub fn save(&mut self) {
        if self.fresh.take().is_none() { return } let Some(p) = self.store.clone() else { return }; let mut all = self.gone.clone(); for pid in self.spaces.keys() { if let Some(k) = self.keep(*pid) { all.insert(*pid, k); } } let v: Vec<(u32, &Kept)> = all.iter().filter(|(_, k)| !k.units.is_empty() || k.searched != 0 || k.exchanged.0 != 0).map(|(p, k)| (*p as u32, k)).collect();
        let t0 = std::time::Instant::now(); let r = cache::save(&p, &v); if self.verbose { eprintln!("transplant: kept {} translations for the next wake in {:.1} ms{}", v.iter().map(|k| k.1.units.len()).sum::<usize>(), t0.elapsed().as_secs_f64() * 1e3, r.err().map(|e| format!(": {e}")).unwrap_or_default()) }
    }
    /// Look for translations that earlier wakes of this snapshot have left.
    pub fn recall(&mut self, path: std::path::PathBuf) { self.old = cache::load(&path); self.store = Some(path) }
    /// Put them in place, before the process runs. `tid` is stopped.
    fn install(&mut self, tid: i32, pid: i32, k: Kept) -> Result<()> {
        if !self.only_soft && self.spaces.get(&pid).is_none_or(|s| s.regions.is_empty()) { let s = self.spaces.entry(pid).or_default(); s.kept.exchanged = k.exchanged.clone(); /* a process with this number was another program in the earlier wake? */ if k.place != 0 && mapped(pid).is_ok_and(|m| place(&m) == k.place) { let s = self.spaces.get_mut(&pid).unwrap(); (s.kept.plain, s.kept.known, s.kept.place) = (k.plain.clone(), k.known.clone(), k.place) } }
        let t0 = std::time::Instant::now(); if k.regions.is_empty() || self.only_soft || self.uses_gs(tid, pid) || self.spaces.get(&pid).is_some_and(|s| !s.regions.is_empty()) { return Ok(()) /* a child that has inherited everything already */ } let held = self.stop_others(tid); self.still = Some(pid); let r = self.install1(tid, pid, k); self.still = None; self.release(pid, held);
        let (good, later) = r?; self.stats.recalled += good; self.patch(tid, pid, &later)?; if self.verbose { eprintln!("transplant: {good} translations from earlier wakes in place after {:.1} ms", t0.elapsed().as_secs_f64() * 1e3) } Ok(())
    }
    /// Returns how many, and the jumps that lead there.
    fn install1(&mut self, tid: i32, pid: i32, k: Kept) -> Result<(u64, Vec<(u64, u64, u8)>)> {
        let dead = |_| Error::from_raw_os_error(libc::ESRCH); let mut m = Remote(pid); let mut at: Vec<u64> = vec![]; let mut sure = true;
        for t in self.th.iter().filter(|(_, x)| x.pid == pid).map(|(t, _)| *t) { let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; if pt(libc::PTRACE_GETREGS, t, 0, &mut r as *mut _ as usize).is_ok() { at.push(r.rip) } else { sure = false } }
        let mut good = 0; let mut later: Vec<(u64, u64, u8)> = vec![]; if sure {
            let mut placed = vec![]; for (base, used, pool) in &k.regions { if !matches!(self.syscall(tid, 9, [*base, REGION, 7, 0x100022, !0, 0]), Ok(a) if a == *base) { continue } m.write(*base, pool).map_err(dead)?; let mut p = Pool::new(*base); p.fill(pool); self.spaces.entry(pid).or_default().regions.push(Region { base: *base, used: *used, pool: std::sync::Arc::new(std::sync::Mutex::new(p)) }); placed.push(*base..*base + REGION) }
            for (p, used) in &k.islands { if matches!(self.syscall(tid, 9, [*p, 4096, 7, 0x100022, !0, 0]), Ok(a) if a == *p) { self.spaces.entry(pid).or_default().islands.push((*p, *used)); placed.push(*p..*p + 4096) } }
            let has = |a: u64| placed.iter().any(|r| r.contains(&a)); if self.blob.is_some() && self.spaces.entry(pid).or_default().blob.is_none() { let a = self.new_area(tid)?; self.spaces.get_mut(&pid).unwrap().areas.push(a) }
            let stops = self.spaces[&pid].stops.clone(); let mut records: Vec<(u64, xlate::Back)> = vec![]; let mut extra = vec![]; for (a, c) in k.extra { if has(a) { m.write(a, &c).map_err(dead)?; extra.push((a, c)) } } let mut jumps = vec![];
            for mut u in k.units { if !has(u.at) || original(&mut m, &u.from, &stops) != Some(u.hash) { continue } m.write(u.at, &u.code).map_err(dead)?; let s = self.spaces.get_mut(&pid).unwrap(); s.map.extend(u.map.iter().copied()); records.extend(u.back.iter().map(|(a, b)| (*a, b.clone()))); let f = std::sync::Arc::new((u.free.clone(), u.homes.clone()));
                for (a, (l, v, room)) in &u.side { s.side.insert(*a, (f.clone(), *l, if u.jumps.iter().any(|j| j.0 == *a) { 4 } else { 0 }, *v, *room)); } u.jumps.retain(|j| has(j.1) && !at.iter().any(|r| (j.0 + 1..j.0 + 5).contains(r))); jumps.extend(u.jumps.iter().copied()); s.kept.units.push(u); good += 1 }
            self.spaces.get_mut(&pid).unwrap().back.append(&mut records.into_iter().collect()); { let s = self.spaces.get_mut(&pid).unwrap(); s.kept.extra = extra; } if good > 0 { self.equip(tid, pid)?; let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; r.gs_base = self.th[&tid].area.unwrap(); pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; later = jumps; }
        }
        Ok((good, later))
    }
    /// Let threads go on that were stopped right after the restore.
    fn release(&mut self, pid: i32, held: Vec<i32>) {
        for t in held { self.repeat(t); let _ = pt(libc::PTRACE_CONT, t, 0, 0); }
        // The others were still reporting the stop they were restored in. It is over (SIGCONT has been sent), but the notice of that went to our interrupt.
        let th = &self.th; let (go, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.pending).into_iter().partition(|(t, st)| th.get(t).is_some_and(|x| x.pid == pid) && st >> 16 == libc::PTRACE_EVENT_STOP); self.pending = rest; for (t, _) in go { let _ = pt(libc::PTRACE_CONT, t, 0, 0); }
    }
    /// Before a restored process runs: translate the functions its threads stand in, or are going to return to, and let the threads go on in the
    /// translation. Otherwise they would run original code up to the first AVX-512 instruction, and what that does to upper halves can only be
    /// seen where it changes a lower half as well.
    fn ahead(&mut self, tid: i32, pid: i32) -> Result<()> {
        // What an earlier wake has noted about places in files is true for those files only.
        let maps = mapped(pid)?; let here = place(&maps); { let s = self.spaces.entry(pid).or_default(); s.woken = maps.iter().filter(|x| x.exec && x.name.starts_with('/')).map(|x| (x.start, x.end)).collect(); let k = &mut s.kept; if k.place != here { k.plain.clear(); k.known.clear(); k.place = here } }
        if self.only_soft || self.uses_gs(tid, pid) { return Ok(()) } let t0 = std::time::Instant::now(); let held = self.stop_others(tid); self.still = Some(pid); let r = self.redispatch(tid, pid, &maps, here).and_then(|_| self.ahead1(tid, pid)); self.still = None; self.release(pid, held); self.timed("where threads stand", t0); r
    }
    /// Find out which functions of the C library a program started on this CPU would use, and send calls there. See `redispatch`.
    fn redispatch(&mut self, tid: i32, pid: i32, maps: &[elf::Map], here: u64) -> Result<()> {
        if std::env::var("TRANSPLANT_REDISPATCH").is_ok_and(|v| v == "off") { return Ok(()) } let mut m = Remote(pid); let bad = |_| Error::from_raw_os_error(libc::ESRCH);
        // An earlier wake may have asked: the answers hold for the same files at the same places, on a CPU with the same features.
        let now = cache::hash(here, &redispatch::cpu().to_le_bytes()); let kept = self.spaces.entry(pid).or_default().kept.exchanged.clone(); let list = if kept.0 == now { kept.1 } else {
            let Some(c) = redispatch::choosers(via(pid), maps, &mut m) else { return Ok(()) }; let at = self.syscall(tid, 9, [0, 0x5000, 7, 0x22, !0, 0])?; m.write(at, &redispatch::LOOP).map_err(bad)?; let r = self.answers(tid, pid, at, &c); self.syscall(tid, 11, [at, 0x5000, 0, 0, 0, 0])?;
            let mut files: BTreeMap<u64, Vec<(u64, u64, String)>> = BTreeMap::new(); for a in r? { if let Some((_, base)) = elf::module(maps, a.0).filter(|_| maps.iter().any(|x| x.exec && x.start <= a.1 && a.1 < x.end)) { files.entry(base).or_default().push(a) } } let mut list = vec![];
            for (base, v) in files { let good = self.exchangeable(pid, maps, base, &v)?; for (old, new, name) in v { if good.contains(&(old - base)) { if self.verbose { eprintln!("transplant:   {name} {:#x} -> {:#x} in {}", old - base, new - base, maps.iter().find(|x| x.start <= old && old < x.end).map_or("", |x| &x.name)) } list.push((old, new)) } } }
            self.spaces.get_mut(&pid).unwrap().kept.exchanged = (now, list.clone()); self.note(); list };
        self.spaces.get_mut(&pid).unwrap().better.extend(list.iter().copied()); let jumps: Vec<_> = list.iter().map(|(a, b)| (*a, *b, 5)).collect();
        let n = self.patch(tid, pid, &jumps)?; if self.verbose { eprintln!("transplant: {n} functions of the C library replaced by those it has for this CPU") } Ok(())
    }
    /// Which of these functions have room for a jump at their beginning, as offsets. The answer is the same for every process with this file, and takes a while to find.
    fn exchangeable(&mut self, pid: i32, maps: &[elf::Map], base: u64, v: &[(u64, u64, String)]) -> Result<Vec<u64>> {
        let mut m = Remote(pid); let mut head = vec![0u8; 4096]; m.read(base, &mut head).map_err(|_| Error::from_raw_os_error(libc::ESRCH))?; let Some(name) = maps.iter().find(|x| x.start == base).map(|x| x.name.clone()) else { return Ok(vec![]) };
        let id = (name.clone(), v.iter().fold(cache::hash(cache::START, &head), |h, a| cache::hash(h, &(a.0 - base).to_le_bytes()))); if let Some(g) = self.shared.get(&id) { return Ok(g.clone()) } let stops = self.spaces.entry(pid).or_default().stops.clone(); let mut good = vec![];
        if !self.spaces[&pid].funcs.contains_key(&base) { let t0 = std::time::Instant::now(); let f = elf::Functions::of(&mut m, base, &name); self.timed("function table", t0); self.spaces.get_mut(&pid).unwrap().funcs.insert(base, std::sync::Arc::new(f)); }
        for (old, ..) in v { let Some(x) = maps.iter().find(|x| x.exec && x.start <= *old && *old < x.end) else { continue }; let Some((lo, hi)) = self.spaces[&pid].funcs[&base].containing(*old).filter(|f| f.0 == *old) else { continue }; /* some only jump into a version with AVX-512 */ let Some(ins) = whole(&mut m, lo, hi, lo, &stops) else { continue };
            let others = self.arrivals(pid, maps, x, &ins); if xlate::Room::with(&ins, &[], &others).fits(lo) { good.push(lo - base) } }
        self.shared.insert(id, good.clone()); Ok(good)
    }
    /// Pairs of functions: what the library uses now, and what it would use here.
    fn answers(&mut self, tid: i32, pid: i32, at: u64, c: &redispatch::Choosers) -> Result<Vec<(u64, u64, String)>> {
        let mut m = Remote(pid); let Some(t) = self.call_all(tid, at, &[c.table])?.map(|v| v[0]).filter(|t| *t != 0) else { return Ok(vec![]) }; let Some(n) = self.call_all(tid, at, &[c.leaf; redispatch::GROUPS + 1])?.and_then(|v| redispatch::groups(t, &v)) else { return Ok(vec![]) }; let mut old = vec![0u8; redispatch::size(n)]; if m.read(t, &mut old).is_err() { return Ok(vec![]) } let Some(new) = redispatch::reduced(&old) else { return Ok(vec![]) };
        let all: Vec<u64> = c.all.iter().map(|x| x.0).collect(); let Some(a) = self.call_all(tid, at, &all)? else { return Ok(vec![]) }; poke(pid, t, &new)?; let b = self.call_all(tid, at, &all); poke(pid, t, &old)?; let mut v: Vec<(u64, u64, String)> = a.into_iter().zip(b?.unwrap_or_default()).zip(&c.all).filter(|x| x.0 .0 != x.0 .1 && x.0 .0 != 0 && x.0 .1 != 0).map(|(x, n)| (x.0, x.1, n.1.clone())).collect(); v.sort(); v.dedup_by_key(|x| x.0); Ok(v)
    }
    /// Have a stopped thread call these functions, which take nothing and return an address. `None` if that goes wrong.
    fn call_all(&mut self, tid: i32, at: u64, f: &[u64]) -> Result<Option<Vec<u64>>> {
        let pid = self.th[&tid].pid; let mut m = Remote(pid); let bad = |_| Error::from_raw_os_error(libc::ESRCH); let list: Vec<u8> = f.iter().chain(&[0]).flat_map(|x| x.to_le_bytes()).collect(); m.write(at + 0x1000, &list).map_err(bad)?;
        let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; let old = r; let mut x = vec![0u8; self.xsave.len()]; let mut io = libc::iovec { iov_base: x.as_mut_ptr() as _, iov_len: x.len() }; pt(libc::PTRACE_GETREGSET, tid, NT_X86_XSTATE, &mut io as *mut _ as usize)?;
        (r.rip, r.rbx, r.r12, r.r13, r.rsp, r.orig_rax) = (at, at + 0x1000, at + 0x2000, 0, at + 0x5000, !0); r.eflags &= !0x500; let mask = Self::hold(tid)?; pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize)?; let mut late = vec![];
        let ok = loop { match self.go(tid, libc::PTRACE_CONT)? { libc::SIGTRAP => break ip(tid) == at + redispatch::LOOP.len() as u64, s @ (libc::SIGSEGV | libc::SIGBUS | libc::SIGILL | libc::SIGFPE) if !sent(tid) => { let _ = s; break false } s => late.push(s) } };
        pt(libc::PTRACE_SETREGS, tid, 0, &old as *const _ as usize)?; pt(libc::PTRACE_SETREGSET, tid, NT_X86_XSTATE, &mut io as *mut _ as usize)?; Self::unhold(tid, mask)?; for s in late { unsafe { libc::syscall(libc::SYS_tgkill, tgid(tid).unwrap_or(pid), tid, s) }; } if !ok { return Ok(None) }
        let mut b = vec![0u8; 8 * f.len()]; m.read(at + 0x2000, &mut b).map_err(bad)?; Ok(Some(b.chunks_exact(8).map(|x| u64::from_le_bytes(x.try_into().unwrap())).collect()))
    }
    fn ahead1(&mut self, tid: i32, pid: i32) -> Result<()> {
        let maps = mapped(pid)?; let mut m = Remote(pid); let mut seen: HashMap<u64, Option<bool>> = HashMap::new(); let mut threads: Vec<i32> = self.th.iter().filter(|(_, x)| x.pid == pid).map(|(t, _)| *t).collect(); threads.sort(); let mut back: Vec<u64> = vec![];
        for t in threads {
            let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; if pt(libc::PTRACE_GETREGS, t, 0, &mut r as *mut _ as usize).is_err() { continue }
            // One that has stopped by itself already will be dealt with where it is. In a system call that may be restarted, the kernel still has plans with these registers.
            let busy = self.pending.iter().any(|p| p.0 == t && p.1 >> 16 == 0);
            if let Some(jumps) = self.foreign_around(pid, r.rip, &maps, &mut seen).filter(|_| (r.orig_rax as i64) < 0 && !busy) {
                if !(jumps && self.high(t)) { if let Some(a) = self.enter(tid, r.rip)? { self.equip(tid, pid)?; let (mut r, mut c) = self.load(t)?; r.gs_base = self.th[&t].area.unwrap(); c.rip = a; self.store(t, &mut r, &c)?; self.stats.moved += 1 } }
            }
            let end = maps.iter().find(|x| x.start <= r.rsp && r.rsp < x.end).map_or(r.rsp, |x| x.end.min(r.rsp + (512 << 10))); let mut b = vec![0u8; (end - r.rsp) as usize & !7]; if m.read(r.rsp, &mut b).is_err() { continue }
            back.extend(b.chunks_exact(8).map(|x| u64::from_le_bytes(x.try_into().unwrap())).filter(|v| maps.iter().any(|x| x.exec && x.start + 8 <= *v && *v < x.end)));
        }
        back.sort(); back.dedup(); let mut n = 0;
        for v in back { let mut b = [0u8; 7]; if m.read(v - 7, &mut b).is_err() || !(b[2] == 0xe8 || (0..6).any(|k| b[k] == 0xff && b[k + 1] >> 3 & 7 == 2)) { continue } if n < 64 && !self.spaces.get(&pid).is_some_and(|s| s.map.contains_key(&v)) && self.foreign_around(pid, v, &maps, &mut seen).is_some() { n += 1; /* not a place where an instruction begins: a number that only looked like an address. The next wake need not ask again */ if self.enter(tid, v)?.is_none() { self.spaces.get_mut(&pid).unwrap().kept.plain.push((v, v + 1)) } } }
        Ok(())
    }
    /// Is there an AVX-512 instruction in the function around `at`? If so, does the function contain jumps whose targets are unknown?
    fn foreign_around(&mut self, pid: i32, at: u64, maps: &[elf::Map], seen: &mut HashMap<u64, Option<bool>>) -> Option<bool> {
        let x = maps.iter().find(|x| x.exec && x.start <= at && at < x.end)?; let (_, base) = elf::module(maps, at)?; let mut m = Remote(pid); if self.spaces.get(&pid).is_some_and(|s| s.kept.plain.iter().any(|r| r.0 <= at && at < r.1)) { return None }
        let s = self.spaces.entry(pid).or_default(); let quick = if s.funcs.contains_key(&base) { None } else if let Some(f) = s.kept.known.iter().find(|f| f.0 <= at && at < f.1) { Some(*f) } else { s.index.entry(base).or_insert_with(|| elf::Index::of(&mut m, base)).and_then(|i| i.containing(&mut m, at)) };
        if quick.is_none() && !s.funcs.contains_key(&base) { let t0 = std::time::Instant::now(); let f = elf::Functions::of(&mut m, base, &x.name); self.timed("function table", t0); self.spaces.get_mut(&pid).unwrap().funcs.insert(base, std::sync::Arc::new(f)); }
        let s = self.spaces.get_mut(&pid).unwrap(); let slow = if quick.is_none() { s.funcs[&base].containing(at) } else { None }; if let Some(f) = slow { if !s.kept.known.contains(&f) { s.kept.known.push(f) } } let Some((lo, hi)) = quick.or(slow) else { s.kept.plain.push((at, at + 1)); return None }; if hi - lo > 1 << 20 { return None } if let Some(k) = seen.get(&lo) { return k.filter(|_| whole(&mut m, lo, hi, at, &s.stops).is_some()) }
        // A number that only looks like an address may lead into the middle of an instruction. That says nothing about the function.
        let v = whole(&mut m, lo, hi, lo, &s.stops); if v.as_ref().is_some_and(|v| v.binary_search_by_key(&at, |i| i.ip()).is_err()) { s.kept.plain.push((at, at + 1)); return None } let v = v.filter(|v| v.iter().any(|i| foreign(i.code()))).map(|v| v.iter().any(|i| i.flow_control() == iced_x86::FlowControl::IndirectBranch)); if v.is_none() { s.kept.plain.push((lo, hi)); self.note() } seen.insert(lo, v); v
    }
    /// Look at where one running thread is.
    fn sample(&mut self) {
        let n = self.stats.functions as usize + self.stats.profile.as_ref().map_or(0, |p| p.values().sum::<u64>() as usize); let how = std::env::var("TRANSPLANT_PROFILE").unwrap_or_default(); let (only, raw) = (how == "main", how.starts_with("raw")); let v: Vec<i32> = self.th.iter().filter(|(k, t)| t.started && (!only || **k == self.main)).map(|(t, _)| *t).collect(); let v: Vec<i32> = if how.ends_with("busy") { v.into_iter().filter(|t| std::fs::read_to_string(format!("/proc/{t}/stat")).is_ok_and(|s| s.rsplit(") ").next().is_some_and(|x| x.starts_with('R')))).collect() } else { v }; if v.is_empty() { return } let t = v[n % v.len()]; if pt(libc::PTRACE_INTERRUPT, t, 0, 0).is_err() { return } let mut st = 0; if unsafe { libc::waitpid(t, &mut st, libc::__WALL) } != t { return }
        if !(libc::WIFSTOPPED(st) && st >> 16 == libc::PTRACE_EVENT_STOP && libc::WSTOPSIG(st) == libc::SIGTRAP) { self.pending.push((t, st)); return }
        let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; if pt(libc::PTRACE_GETREGS, t, 0, &mut r as *mut _ as usize).is_ok() { let pid = self.th[&t].pid; let k = if raw { (r.rip, self.in_code(pid, r.rip)) } else if self.in_code(pid, r.rip) { { let s = &self.spaces[&pid]; match s.back.range(..=r.rip).next_back() { Some(b) if r.rip < b.1.end => (b.1.ip, true), /* entry code: name the function that follows */ _ => (s.kept.units.iter().filter(|u| u.at <= r.rip).max_by_key(|u| u.at).map_or(r.rip, |u| u.from[0].0) | 1 << 63, true) } } } else { (r.rip, false) }; if !self.stats.text.contains_key(&k.0) { let q = k.0 & !(1 << 63); let mut b = [0u8; 15]; let mut n = 15; while n > 0 && Remote(pid).read(q, &mut b[..n]).is_err() { n -= 1 } if let Some(s) = self.spaces.get(&pid) { unstop(&s.stops, q, &mut b[..n]) } let i = Decoder::with_ip(64, &b[..n], q, DecoderOptions::NONE).decode();
            let f = mapped(pid).unwrap_or_default().iter().find(|m| m.start <= q && q < m.end).map_or(String::new(), |m| format!("{} {:#x}", if m.name.is_empty() { "[ours]" } else { &m.name }, q - m.start + m.off)); self.stats.text.insert(k.0, format!("{:?} {f}", i.code())); } *self.stats.profile.as_mut().unwrap().entry(k).or_default() += 1; if std::env::var_os("TRANSPLANT_WHERE").is_some() { let stat = std::fs::read_to_string(format!("/proc/{t}/stat")).unwrap_or_default(); let f: Vec<&str> = stat.split(") ").last().unwrap_or("").split(' ').collect(); eprintln!("at {} {t} {:#x} {} u{} s{} mf{} Mf{}", unsafe { let mut q: libc::timespec = std::mem::zeroed(); libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut q); q.tv_sec * 1000000 + q.tv_nsec / 1000 }, r.rip, v.len(), f.get(11).unwrap_or(&""), f.get(12).unwrap_or(&""), f.get(7).unwrap_or(&""), f.get(9).unwrap_or(&"")) } } let _ = pt(libc::PTRACE_CONT, t, 0, 0);
    }
    /// This process began as a copy of another one, and we have learnt that only now. In the meantime other threads of that one may have had functions
    /// translated and jumps written, which are not in the copy. Keep only what is there.
    fn compare(&mut self, pid: i32) -> Result<()> {
        let s = self.spaces.get_mut(&pid).unwrap(); s.copy = false; let maps = mapped(pid)?; let has = |a: u64| maps.iter().any(|x| x.start <= a && a < x.end); let mut m = Remote(pid); let mut pages: HashMap<u64, Option<Vec<u8>>> = HashMap::new();
        let mut byte = |a: u64| pages.entry(a >> 12).or_insert_with(|| { let mut v = vec![0u8; 4096]; m.read(a >> 12 << 12, &mut v).ok().map(|_| v) }).as_ref().map(|v| v[(a & 4095) as usize]); let mut same = |a: u64, c: &[u8]| c.iter().enumerate().all(|(k, x)| byte(a + k as u64) == Some(*x));
        s.regions.retain(|r| has(r.base)); s.islands.retain(|i| has(i.0)); s.areas.retain(|a| has(*a)); s.blob = s.blob.filter(|b| has(b.0)); s.kept.extra.retain(|x| same(x.0, &x.1)); s.kept.units.retain(|u| { let mut v: Vec<(u64, u64)> = u.copies.iter().map(|c| (c.2, c.2 + c.1)).collect(); v.sort(); let mut a = u.at; let end = u.at + u.code.len() as u64; v.push((end, end)); v.iter().all(|(from, to)| { let ok = *from <= a || same(a, &u.code[(a - u.at) as usize..(*from - u.at) as usize]); a = a.max(*to); ok }) }); s.map.clear(); s.back.clear();
        for u in &s.kept.units { s.map.extend(u.map.iter().copied()); s.back.extend(u.back.iter().map(|(a, b)| (*a, b.clone()))) } let map = &s.map; s.side.retain(|a, _| map.contains_key(a)); s.failed.clear(); s.returns.retain(|a, _| same(*a, &[0xcc])); s.linker = s.linker.filter(|l| same(l.0, &[0xcc]));
        let gone: Vec<u64> = s.jumps.iter().filter(|(a, j)| { let mut b = [0xe9u8; 5]; b[1..].copy_from_slice(&(j.0.wrapping_sub(**a + 5) as u32).to_le_bytes()); !same(**a, &b) }).map(|x| *x.0).collect(); let o = std::sync::Arc::make_mut(&mut s.stops);
        for a in gone { s.jumps.remove(&a); for u in &mut s.kept.units { u.jumps.retain(|j| j.0 != a) } for q in a..a + 5 { if let Some((was, _)) = o.remove(&q) { if s.covered.remove(&q).is_some() { o.insert(q, (was, 0xcc)); } } } } let bad: Vec<u64> = o.iter().filter(|x| x.1 .1 == 0xcc && !same(*x.0, &[0xcc])).map(|x| *x.0).collect(); for a in bad { o.remove(&a); } Ok(())
    }
    /// A thread begins to run, or runs again after `vfork`: if the process has translations by now, it needs what they need.
    fn join_in(&mut self, tid: i32) -> Result<()> {
        let pid = self.th[&tid].pid; if self.spaces.get(&pid).is_some_and(|s| s.copy) { self.compare(pid)?; let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; if self.th[&tid].area.is_some_and(|a| a != r.gs_base) { self.th.get_mut(&tid).unwrap().area = None } }
        let t = &self.th[&tid]; if t.area.is_none() { if !self.th.iter().any(|(k, x)| *k != tid && x.pid == pid && x.area.is_some()) && self.spaces.get(&pid).is_none_or(|s| s.regions.is_empty()) { return Ok(()) } let _ = self.stock(tid); let a = self.new_area(tid)?; self.th.get_mut(&tid).unwrap().area = Some(a); self.push(tid)? }
        let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; r.gs_base = self.th[&tid].area.unwrap(); pt(libc::PTRACE_SETREGS, tid, 0, &r as *const _ as usize).map(|_| ())
    }
    /// The program is about to die of this signal: say where.
    fn last_words(&mut self, tid: i32, sig: i32) -> Result<()> {
        let pid = self.th[&tid].pid; let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; let mut si: libc::siginfo_t = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETSIGINFO, tid, 0, &mut si as *mut _ as usize)?; let maps = mapped(pid)?; let name = |a: u64| maps.iter().find(|x| x.start <= a && a < x.end).map_or("?".to_string(), |x| format!("{}+{:#x}", x.name, a - x.start + x.off)); let mut st = vec![0u8; 256]; let _ = Remote(pid).read(r.rsp, &mut st); let mut code = [0u8; 16]; let _ = Remote(pid).read(r.rip, &mut code);
        eprintln!("transplant: thread {tid} dies of signal {sig} at {:#x} ({}{}), bytes {code:02x?}, address {:#x}", r.rip, name(r.rip), if self.in_code(pid, r.rip) { ", ours" } else { "" }, unsafe { *((&si as *const _ as *const u8).add(16) as *const u64) }); eprintln!("transplant: rax {:#x} rbx {:#x} rcx {:#x} rdx {:#x} rsi {:#x} rdi {:#x} rbp {:#x} rsp {:#x} r8 {:#x} r9 {:#x} r10 {:#x} r11 {:#x} r12 {:#x} r13 {:#x} r14 {:#x} r15 {:#x}", r.rax, r.rbx, r.rcx, r.rdx, r.rsi, r.rdi, r.rbp, r.rsp, r.r8, r.r9, r.r10, r.r11, r.r12, r.r13, r.r14, r.r15);
        for v in st.chunks_exact(8).map(|x| u64::from_le_bytes(x.try_into().unwrap())).filter(|v| maps.iter().any(|x| x.exec && x.start <= *v && *v < x.end)) { eprintln!("transplant:   on the stack {v:#x} {}", name(v)) } Ok(())
    }
    fn event(&mut self, tid: i32, sig: i32, ev: i32) -> Result<()> {
        // Has a signal stopped it before it could repeat a system call? Then the call has ended after all, and its handler has run in between.
        if ev == 0 && sig == libc::SIGTRAP | 0x80 { return self.passed(tid) }
        if ev == 0 && sig == libc::SIGCONT { let mut i: libc::siginfo_t = unsafe { std::mem::zeroed() }; if pt(libc::PTRACE_GETSIGINFO, tid, 0, &mut i as *mut _ as usize).is_ok() && i.si_code == libc::SI_QUEUE && unsafe { *((&i as *const _ as *const u8).add(24) as *const u64) } == GO_ON { self.repeat(tid); return pt(libc::PTRACE_CONT, tid, 0, 0).map(|_| ()) } }
        if self.th[&tid].repeats.is_some() { if !self.repeating(tid) { self.th.get_mut(&tid).unwrap().repeats = None } else if ev == 0 && self.handled(tid, sig) { self.stays_interrupted(tid)? } }
        let foreign = ev == 0 && matches!(sig, libc::SIGTRAP | libc::SIGILL) && sent(tid); if foreign && sig == libc::SIGTRAP && self.at_ours(tid) { self.put_off(tid) } else if foreign { return self.deliver(tid, sig) }
        match ev {
            libc::PTRACE_EVENT_CLONE | libc::PTRACE_EVENT_FORK | libc::PTRACE_EVENT_VFORK => {
                let mut new = 0u64; pt(libc::PTRACE_GETEVENTMSG, tid, 0, &mut new as *mut _ as usize)?; let new = new as i32; if self.th.contains_key(&new) { return pt(libc::PTRACE_CONT, tid, 0, 0).map(|_| ()) } /* adopted by now */ let (r, mut c) = self.load(tid)?; if !self.in_code(self.th[&tid].pid, c.rip) { self.sync(tid, &mut c); }
                let old = self.th[&tid].pid; /* a new thread of this process, says the system call; else look */ let flags = match r.orig_rax { 56 => r.rdi, 435 => { let mut b = [0u8; 8]; Remote(old).read(r.rdi, &mut b).map_or(0, |_| u64::from_le_bytes(b)) } _ => 0 }; let pid = if flags & libc::CLONE_THREAD as u64 != 0 && tid == old { old } else { tgid(new).unwrap_or(new) }; let had = self.th[&tid].area; let borrows = pid != old && same_memory(tid, new).unwrap_or(ev == libc::PTRACE_EVENT_VFORK); if ev == libc::PTRACE_EVENT_VFORK { self.th.get_mut(&tid).unwrap().waits = Some(c.rip) }
                // A copy of the memory has a copy of everything in it. Whoever shares the memory shares the translations, and gets an area of its own at
                // its first stop: this thread is in the middle of a system call and cannot make another one.
                if pid != old && !borrows { if let Some(s) = self.spaces.get(&old).cloned() { self.spaces.insert(pid, Space { copy: true, child: !s.regions.is_empty(), ..s }); } } let shares = pid == old || borrows; if borrows { KIN.lock().unwrap().entry(old).or_default().push(new) }
                self.th.insert(new, Thread { pid: if shares { old } else { pid }, sh: self_shadow(&c), started: false, area: if shares { None } else { had }, frames: if shares { vec![] } else { self.th[&tid].frames.clone() }, entering: false, back: false, repeats: None, waits: None, wait: None }); if let Some((s, _)) = self.early.remove(&new) { if let Err(e) = self.event(new, libc::WSTOPSIG(s), s >> 16) { if !dying(new) { if e.raw_os_error() != Some(libc::ESRCH) { return Err(e) } self.pending.push((new, s)) } } }
                pt(libc::PTRACE_CONT, tid, 0, 0)?;
            }
            libc::PTRACE_EVENT_VFORK_DONE => { self.th.get_mut(&tid).unwrap().waits = None; self.join_in(tid)?; pt(libc::PTRACE_CONT, tid, 0, 0)?; }
            libc::PTRACE_EVENT_EXEC => { forget_via(tid); self.unwatch(tid); let t = self.th.get_mut(&tid).unwrap(); t.sh = Shadow::new(); t.frames.clear(); (t.entering, t.back, t.waits, t.repeats) = (false, false, None, None); let (was, lent) = (std::mem::replace(&mut t.pid, tid), t.area.take()); if was != tid { if let Some(s) = self.spaces.get_mut(&was) { s.areas.extend(lent) } } self.th.retain(|t, x| *t == tid || x.pid != tid || tgid(*t).is_some_and(|g| g != tid) /* another process with the memory of the old program; the kernel still knows the number the caller had */); if !self.inherit(tid) { self.spaces.remove(&tid); } if approx::source() != 0 { self.faithful(tid)? } self.hook(tid)?; if let Some(v) = std::env::var("TRANSPLANT_TEST_RETURN").ok().and_then(|v| u64::from_str_radix(&v, 16).ok()) { self.watch_returns(tid, &[v])? } pt(libc::PTRACE_CONT, tid, 0, 0)?; }
            libc::PTRACE_EVENT_STOP => {
                let first = !std::mem::replace(&mut self.th.get_mut(&tid).unwrap().started, true); if first { if let Err(e) = self.join_in(tid) { if let Some(t) = self.th.get_mut(&tid) { t.started = false } return Err(e) } }
                if !first && matches!(sig, libc::SIGSTOP | libc::SIGTSTP | libc::SIGTTIN | libc::SIGTTOU) { self.stays_interrupted(tid)?; pt(libc::PTRACE_LISTEN, tid, 0, 0)?; } else { pt(libc::PTRACE_CONT, tid, 0, 0)?; }
            }
            _ if sig == libc::SIGTRAP && self.th[&tid].entering => { self.th.get_mut(&tid).unwrap().entering = false; self.entered(tid)?; self.open(tid)?; pt(libc::PTRACE_CONT, tid, 0, 0)?; }
            _ if sig == libc::SIGTRAP && self.stopped(tid)? => { let s = if self.harmless(tid)? { 0 } else if self.native { self.approximate(tid)? } else { self.illegal(tid)? }; pt(libc::PTRACE_CONT, tid, 0, s as usize)?; }
            _ if ev == 0 && sig == libc::SIGTRAP && self.late(tid)? => { pt(libc::PTRACE_CONT, tid, 0, 0)?; }
            _ if self.native && ev == 0 && sig == libc::SIGILL => { let s = self.emulate(tid)?; pt(libc::PTRACE_CONT, tid, 0, s as usize)?; }
            _ if ev == 0 && sig == libc::SIGTRAP && self.linked(tid)? => { pt(libc::PTRACE_CONT, tid, 0, 0)?; }
            _ if self.native && ev == 0 && sig == libc::SIGTRAP && self.returning(tid)? => { pt(libc::PTRACE_CONT, tid, 0, 0)?; }
            _ if self.native && ev == 0 && self.th[&tid].area.is_none() => { pt(libc::PTRACE_CONT, tid, 0, sig as usize)?; }
            _ if sig == libc::SIGTRAP && self.returning(tid)? => { pt(libc::PTRACE_CONT, tid, 0, 0)?; }
            _ => self.deliver(tid, sig)?,
        }
        Ok(())
    }
    /// A signal for the program, unless it is one of ours after all. Let the thread go on with it.
    fn deliver(&mut self, tid: i32, sig: i32) -> Result<()> {
        if sig == libc::SIGTRAP && self.verbose { let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, tid, 0, &mut r as *mut _ as usize)?; let mut si: libc::siginfo_t = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETSIGINFO, tid, 0, &mut si as *mut _ as usize)?; eprintln!("transplant: a SIGTRAP of the program itself at {:#x}, code {}", r.rip, si.si_code) }
        let mut s = self.raised(tid, sig)?; if s != 0 && self.closed(tid, s)? { s = 0; self.repeat(tid) /* a signal that is blocked does not end a wait */ } if s != 0 && self.handled(tid, s) { self.unwatch(tid); let mut si: libc::siginfo_t = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETSIGINFO, tid, 0, &mut si as *mut _ as usize)?; self.set_aside(tid, s)?; /* which may have let the thread run and stop again: the signal is still this one */ pt(libc::PTRACE_SETSIGINFO, tid, 0, &si as *const _ as usize)?; self.th.get_mut(&tid).unwrap().entering = true; pt(libc::PTRACE_SINGLESTEP, tid, 0, s as usize)?; if let Some(st) = self.await_one(tid) { self.pending.push((tid, st)) } } else { if self.verbose && matches!(s, libc::SIGSEGV | libc::SIGBUS | libc::SIGILL | libc::SIGFPE | libc::SIGABRT) { self.last_words(tid, s)? } if matches!(s, libc::SIGCHLD | libc::SIGURG | libc::SIGWINCH | libc::SIGCONT) || s != 0 && status(tid, "SigIgn:").is_some_and(|m| m >> (s - 1) & 1 != 0) { self.repeat(tid) } pt(libc::PTRACE_CONT, tid, 0, s as usize)?; }
        Ok(())
    }
}
/// Has it ended, or been killed? A killed process is gone even if we had it stopped, and whatever we were doing to it fails in many ways.
fn dying(tid: i32) -> bool {
    let Ok(s) = std::fs::read_to_string(format!("/proc/{tid}/status")) else { return true }; s.lines().any(|l| match l.split_once(':') { Some(("State", v)) => v.trim_start().starts_with(['Z', 'X']), Some(("Pid", v)) => v.trim() != tid.to_string(), Some(("SigPnd" | "ShdPnd", v)) => u64::from_str_radix(v.trim(), 16).is_ok_and(|v| v >> 8 & 1 != 0), _ => false }) || std::fs::read_to_string(format!("/proc/{tid}/maps")).map_or_else(|e| e.kind() != std::io::ErrorKind::PermissionDenied, |m| m.is_empty())
}
/// The same for files only, without what we have put there ourselves.
fn place(maps: &[elf::Map]) -> u64 { layout(&maps.iter().filter(|x| x.name.starts_with('/')).cloned().collect::<Vec<_>>()) }
/// What code is mapped, and from which files: whether a search of all of it is still valid.
fn layout(maps: &[elf::Map]) -> u64 {
    use std::os::unix::fs::MetadataExt; maps.iter().filter(|x| x.exec).fold(cache::START, |h, x| { let f = std::fs::metadata(&x.name).map_or([0; 3], |m| [m.len(), m.mtime() as u64, m.mtime_nsec() as u64]); let h = [x.start, x.end, x.off, f[0], f[1], f[2]].iter().fold(h, |h, v| cache::hash(h, &v.to_le_bytes())); cache::hash(h, x.name.as_bytes()) }).max(1)
}
/// What the kernel returns to itself where it is going to repeat a system call.
const RESTART: std::ops::RangeInclusive<i64> = -516..=-512;
/// Some waits end with EINTR although no handler has run: because we have stopped the thread (signal(7), "Interruption of system calls by stop signals"), or
/// because of a signal that is ignored, which a program without a tracer would not even notice, or that another thread has taken. Repeat them. `close` has done
/// its part. If a signal is on its way that the program handles, `event` will take this back.
fn again(t: i32) -> Option<(u64, u64)> {
    let mut r = regs(t)?; if r.rax as i64 != -(libc::EINTR as i64) || (r.orig_rax as i64) < 0 || matches!(r.orig_rax as i64, libc::SYS_close | libc::SYS_close_range | libc::SYS_dup2 | libc::SYS_dup3) { return None }
    r.rax = r.orig_rax; r.orig_rax = !0; r.rip -= 2; pt(libc::PTRACE_SETREGS, t, 0, &r as *const _ as usize).ok().map(|_| (r.rip, r.rax))
}
/// A descriptor of another thread, for us to ask about.
fn descriptor(t: i32, fd: i32) -> Option<std::os::fd::OwnedFd> { use std::os::fd::FromRawFd; unsafe {
    let mut p = libc::syscall(libc::SYS_pidfd_open, t, libc::O_EXCL /* PIDFD_THREAD, Linux 6.9 */) as i32; if p < 0 { p = libc::syscall(libc::SYS_pidfd_open, tgid(t)?, 0) as i32 } if p < 0 { return None }
    let f = libc::syscall(libc::SYS_pidfd_getfd, p, fd, 0) as i32; libc::close(p); (f >= 0).then(|| std::os::fd::OwnedFd::from_raw_fd(f)) } }
fn option<T>(f: &std::os::fd::OwnedFd, which: i32) -> Option<T> { use std::os::fd::AsRawFd; let mut v: T = unsafe { std::mem::zeroed() }; let mut n = std::mem::size_of::<T>() as libc::socklen_t; (unsafe { libc::getsockopt(f.as_raw_fd(), libc::SOL_SOCKET, which, &mut v as *mut _ as _, &mut n) } == 0).then_some(v) }
/// Has a transfer ended before it was complete, which a blocking `write` to a pipe, a stream or a terminal does only if it is interrupted, and `recv` with
/// MSG_WAITALL as well? (Or at the end of a stream; then the rest will be nothing.)
fn cut_short(t: i32, r: &libc::user_regs_struct) -> bool {
    use std::os::fd::AsRawFd; let flags = r.r10 as i32; let sends = match r.orig_rax as i64 { libc::SYS_write => true, libc::SYS_sendto => flags & libc::MSG_DONTWAIT == 0, libc::SYS_recvfrom if flags & (libc::MSG_WAITALL | libc::MSG_DONTWAIT | libc::MSG_PEEK) == libc::MSG_WAITALL => false, _ => return false };
    if r.rax as i64 <= 0 || r.rax >= r.rdx { return false } let Some(f) = descriptor(t, r.rdi as i32) else { return false }; let n = f.as_raw_fd(); if unsafe { libc::fcntl(n, libc::F_GETFL) } & libc::O_NONBLOCK != 0 { return false }
    if let Some(k) = option::<i32>(&f, libc::SO_TYPE) { return k == libc::SOCK_STREAM } let mut st: libc::stat = unsafe { std::mem::zeroed() }; sends && unsafe { libc::fstat(n, &mut st) == 0 && (st.st_mode & libc::S_IFMT == libc::S_IFIFO || libc::isatty(n) == 1) }
}
/// The time limit of the system call this thread stands in front of, and what the call returns when it has passed. Only those that end with EINTR when a thread
/// is stopped: the kernel repeats the others by itself, with the time that is left. A socket may have a limit of its own.
fn limit(t: i32, nr: u64, r: &libc::user_regs_struct) -> Option<(std::time::Duration, i64)> {
    use std::time::Duration; const AGAIN: i64 = -(libc::EAGAIN as i64); let time = |a: u64| { let mut b = [0u8; 16]; (a != 0 && Remote(t).read(a, &mut b).is_ok()).then(|| Duration::new(u64::from_le_bytes(b[..8].try_into().unwrap()), u32::from_le_bytes(b[8..12].try_into().unwrap()).min(999_999_999))) };
    let socket = |which: i32| { let v: libc::timeval = option(&descriptor(t, r.rdi as i32)?, which)?; let d = Duration::new(v.tv_sec as u64, v.tv_usec as u32 * 1000); (!d.is_zero()).then_some((d, AGAIN)) };
    match nr as i64 {
        libc::SYS_connect => { let mut b = [0u8; 2]; let unix = Remote(t).read(r.rsi, &mut b).is_ok() && u16::from_le_bytes(b) as i32 == libc::AF_UNIX; socket(libc::SO_SNDTIMEO).map(|l| (l.0, if unix { AGAIN } else { -(libc::EINPROGRESS as i64) })) }
        libc::SYS_epoll_wait | libc::SYS_epoll_pwait => (r.r10 as i32 >= 0).then(|| (Duration::from_millis(r.r10 as u32 as u64), 0)), libc::SYS_epoll_pwait2 => time(r.r10).map(|t| (t, 0)), libc::SYS_io_getevents | libc::SYS_io_pgetevents => time(r.r8).map(|t| (t, 0)),
        libc::SYS_semtimedop => time(r.r10).map(|t| (t, AGAIN)), libc::SYS_rt_sigtimedwait => time(r.rdx).map(|t| (t, AGAIN)),
        libc::SYS_read | libc::SYS_readv | libc::SYS_recvfrom | libc::SYS_recvmsg | libc::SYS_recvmmsg | libc::SYS_accept | libc::SYS_accept4 => socket(libc::SO_RCVTIMEO), libc::SYS_write | libc::SYS_writev | libc::SYS_sendto | libc::SYS_sendmsg => socket(libc::SO_SNDTIMEO), _ => None }
}
/// A line of `/proc/T/status` that holds a hexadecimal number.
fn status(t: i32, key: &str) -> Option<u64> { std::fs::read_to_string(format!("/proc/{t}/status")).ok()?.lines().find_map(|l| u64::from_str_radix(l.strip_prefix(key)?.trim(), 16).ok()) }
/// Has this thread ended? Its number stays until the whole process has. After `execve` the kernel may answer under the thread's old number for a while, but
/// speaks of the new one.
fn over(t: i32) -> bool { std::fs::read_to_string(format!("/proc/{t}/stat")).map_or(true, |s| s.split(' ').next() != Some(&t.to_string()) || s.rsplit(") ").next().is_none_or(|x| x.starts_with(['Z', 'X']))) }
fn regs(t: i32) -> Option<libc::user_regs_struct> { let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETREGS, t, 0, &mut r as *mut _ as usize).ok().map(|_| r) }
fn ip(t: i32) -> u64 { let mut r: libc::user_regs_struct = unsafe { std::mem::zeroed() }; let _ = pt(libc::PTRACE_GETREGS, t, 0, &mut r as *mut _ as usize); r.rip }
/// Was the signal this thread has stopped with sent by somebody, and not raised by an instruction? Then it can come anywhere, and nothing has to be undone.
fn sent(t: i32) -> bool { let mut i: libc::siginfo_t = unsafe { std::mem::zeroed() }; pt(libc::PTRACE_GETSIGINFO, t, 0, &mut i as *mut _ as usize).is_ok() && i.si_code <= 0 }
/// Size and parts of the register state in a signal frame, as this kernel writes them for a program that has not asked for anything special. What the
/// CPU supports does not tell; so look at one.
fn own_frame() -> (u32, u64) {
    static F: std::sync::OnceLock<(u32, u64)> = std::sync::OnceLock::new(); static SEEN: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2]; use std::sync::atomic::Ordering::Relaxed;
    // `uc_mcontext.fpregs`, and in there the bytes the kernel uses for itself
    extern "C" fn look(_: i32, _: *mut libc::siginfo_t, u: *mut libc::c_void) { unsafe { let f = *((u as *const u8).add(224) as *const *const u8); if f.is_null() || (f.add(464) as *const u32).read_unaligned() != 0x4650_5853 { return } SEEN[0].store((f.add(480) as *const u32).read_unaligned() as u64, Relaxed); SEEN[1].store((f.add(472) as *const u64).read_unaligned(), Relaxed) } }
    *F.get_or_init(|| unsafe { let (mut a, mut old): (libc::sigaction, libc::sigaction) = (std::mem::zeroed(), std::mem::zeroed()); a.sa_sigaction = look as extern "C" fn(i32, *mut libc::siginfo_t, *mut libc::c_void) as *const () as usize; a.sa_flags = libc::SA_SIGINFO; libc::sigaction(libc::SIGURG, &a, &mut old); libc::raise(libc::SIGURG); libc::sigaction(libc::SIGURG, &old, std::ptr::null_mut()); (SEEN[0].load(Relaxed) as u32, SEEN[1].load(Relaxed)) })
}
/// Do these two run in the same memory?
fn same_memory(a: i32, b: i32) -> Option<bool> { match unsafe { libc::syscall(libc::SYS_kcmp, a, b, 1, 0, 0) } { 0 => Some(true), n if n > 0 => Some(false), _ => None } }
pub fn tgid(tid: i32) -> Option<i32> { std::fs::read_to_string(format!("/proc/{tid}/status")).ok()?.lines().find_map(|l| l.strip_prefix("Tgid:")?.trim().parse().ok()) }
fn self_shadow(c: &Cpu) -> Shadow { Shadow { z: c.z.to_vec(), k: c.k } }
/// Write to a process regardless of page protection.
/// Hash of original code. `None` if it cannot be read.
fn original(m: &mut Remote, from: &[(u64, u64)], stops: &BTreeMap<u64, (u8, u8)>) -> Option<u64> { let mut h = cache::START; for (a, b) in from { let mut v = vec![0u8; (b - a) as usize]; m.read(*a, &mut v).ok()?; unstop(stops, *a, &mut v); h = cache::hash(h, &v) } Some(h) }
/// Can code in a region at `r` reach everything in a module, and be reached from it, with 32-bit distances?
fn in_reach(r: u64, first: u64, end: u64) -> bool { const FAR: u64 = 3 << 29; r.abs_diff(first) < FAR && (r + REGION).abs_diff(first) < FAR && r.abs_diff(end) < FAR && (r + REGION).abs_diff(end) < FAR }
/// A program that has not used its heap yet has none, but the kernel knows where it will begin, and it can only grow if nothing is in its way.
fn with_heap(pid: i32, mut maps: Vec<elf::Map>) -> Vec<elf::Map> {
    if maps.iter().any(|x| x.name == "[heap]") { return maps } let at = std::fs::read_to_string(format!("/proc/{}/stat", via(pid))).ok().and_then(|s| s.rsplit(") ").next()?.split(' ').nth(44)?.parse::<u64>().ok()).unwrap_or(0); if at != 0 { maps.push(elf::Map { start: at, end: at, exec: false, off: 0, name: "[heap]".into(), ino: 0 }); maps.sort_by_key(|x| (x.start, x.end)) } maps
}
/// Free address space for a region in reach of a module, as close as possible. Not right behind the heap, which grows.
fn gap(maps: &[elf::Map], first: u64, end: u64) -> Option<u64> {
    let mut best: Option<u64> = None; let mut from = 1u64 << 16; let mut heap = false; let edge = elf::Map { start: 0x7fff_ffff_0000, end: 0x7fff_ffff_0000, exec: false, off: 0, name: String::new(), ino: 0 };
    for x in maps.iter().filter(|x| x.start < edge.start).chain([&edge]) {
        let lo = if !heap { from } else if in_reach(from + (1 << 30), first, end) { from + (1 << 30) } else { from + (256 << 20) }; if x.start >= lo + REGION { for p in [lo, x.start - REGION, (first.max(lo)).min(x.start - REGION)] { if in_reach(p, first, end) && best.is_none_or(|b| p.abs_diff(first) < b.abs_diff(first)) { best = Some(p) } } }
        from = from.max(x.end); heap = x.name == "[heap]" }
    best.map(|p| p & !4095)
}
/// Undo our changes in a copy of code read from `at`.
fn unstop(stops: &BTreeMap<u64, (u8, u8)>, at: u64, b: &mut [u8]) { for (a, (was, ours)) in stops.range(at..at + b.len() as u64) { let x = &mut b[(a - at) as usize]; if x == ours { *x = *was } } }
fn poke(pid: i32, a: u64, b: &[u8]) -> Result<()> { if left(via(pid)) { return Err(Error::from_raw_os_error(libc::ESRCH)) } use std::os::unix::fs::FileExt; let put = || std::fs::OpenOptions::new().write(true).open(format!("/proc/{}/mem", via(pid)))?.write_all_at(b, a); match put() { Err(e) if matches!(e.kind(), std::io::ErrorKind::WriteZero | std::io::ErrorKind::NotFound) && another(pid) => put(), r => r } }

/// Every instruction of a function whose bounds are known. `None` if it does not decode cleanly.
fn whole(m: &mut Remote, lo: u64, hi: u64, at: u64, stops: &BTreeMap<u64, (u8, u8)>) -> Option<Vec<iced_x86::Instruction>> {
    let mut b = vec![0u8; (hi - lo) as usize]; m.read(lo, &mut b).ok()?; unstop(stops, lo, &mut b); clean(&b, lo, at)
}
/// The instructions of a function, if it decodes to its end and no jump in it goes between them.
fn clean(b: &[u8], lo: u64, at: u64) -> Option<Vec<iced_x86::Instruction>> { let v = decoded(b, lo, |_| true)?; v.binary_search_by_key(&at, |i| i.ip()).is_ok().then_some(v) }
/// Those instructions of a function that are wanted, if all of it can be decoded and no jump inside it leads into the middle of an instruction.
fn decoded(b: &[u8], lo: u64, want: impl Fn(&iced_x86::Instruction) -> bool) -> Option<Vec<iced_x86::Instruction>> {
    let mut v = vec![]; let mut starts = vec![0u64; b.len() / 64 + 1]; let mut to: Vec<u64> = vec![]; let mut d = Decoder::with_ip(64, b, lo, DecoderOptions::NONE); let mut i = iced_x86::Instruction::default();
    while d.can_decode() { d.decode_out(&mut i); if i.is_invalid() { return None } let o = i.ip() - lo; starts[o as usize / 64] |= 1 << (o % 64); let t = i.near_branch_target(); if t != 0 && t.wrapping_sub(lo) < b.len() as u64 { to.push(t - lo) } if want(&i) { v.push(i) } }
    to.iter().all(|o| starts[*o as usize / 64] >> (o % 64) & 1 != 0).then_some(v)
}
/// Of a huge function (numerical kernels have tens of thousands of instructions) only the part around `at` is translated: what is reached first
/// from there, without what has been translated before. The rest follows when the program gets there.
const REACH: usize = 3000;
fn near(all: &[iced_x86::Instruction], at: u64, done: impl Fn(u64) -> bool) -> Vec<iced_x86::Instruction> {
    use iced_x86::FlowControl::*; let find = |a: u64| all.binary_search_by_key(&a, |i| i.ip()).ok(); let mut seen = std::collections::BTreeSet::new(); let mut todo = std::collections::VecDeque::from([at]);
    while let Some(mut a) = todo.pop_front() { while seen.len() < REACH { let Some(k) = find(a).filter(|k| !seen.contains(k) && (all[*k].ip() == at || !done(all[*k].ip()))) else { break }; seen.insert(k); let i = &all[k]; match i.flow_control() { ConditionalBranch => { todo.push_back(i.near_branch_target()); a = i.next_ip() } UnconditionalBranch => a = i.near_branch_target(), Return | IndirectBranch | Exception => break, _ => a = i.next_ip() } } }
    seen.into_iter().map(|k| all[k]).collect()
}
/// Every instruction reachable from `at` through direct jumps, up to a limit.
fn reach(m: &mut Remote, at: u64, stops: &BTreeMap<u64, (u8, u8)>) -> Option<Vec<iced_x86::Instruction>> {
    use iced_x86::FlowControl::*; let mut seen: BTreeMap<u64, iced_x86::Instruction> = BTreeMap::new(); let mut todo = vec![at]; let mut page: HashMap<u64, Option<Vec<u8>>> = HashMap::new();
    while let Some(mut a) = todo.pop() {
        while !seen.contains_key(&a) && seen.len() < 20000 {
            let mut b = [0u8; 15]; let mut n = 0; for (k, x) in b.iter_mut().enumerate() { let q = a + k as u64; let p = page.entry(q >> 12).or_insert_with(|| { let mut v = vec![0u8; 4096]; m.read(q >> 12 << 12, &mut v).ok().map(|_| v) }); match p { Some(v) => { *x = v[(q & 4095) as usize]; n += 1 } None => break } }
            unstop(stops, a, &mut b[..n]); let i = Decoder::with_ip(64, &b[..n], a, DecoderOptions::NONE).decode(); if i.is_invalid() { if a == at { return None } break } seen.insert(a, i);
            match i.flow_control() { Next | Call | IndirectCall | Interrupt | XbeginXabortXend => a = i.next_ip(), ConditionalBranch => { todo.push(i.near_branch_target()); a = i.next_ip() } UnconditionalBranch => a = i.near_branch_target(), _ => break }
        }
    }
    // Overlapping instructions mean the paths disagree about where instructions start: not code we can translate.
    let v: Vec<_> = seen.into_values().collect(); if v.windows(2).any(|w| w[0].next_ip() > w[1].ip()) { return None } Some(v)
}
