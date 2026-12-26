//! transplant run -- PROG ARGS...        start a program and execute the AVX-512 instructions it contains in software
//! transplant wake DIR [-- CRIU ARGS]    restore a CRIU snapshot and keep it running on this CPU
//! transplant inspect DIR                show the AVX-512 state a snapshot holds
use std::path::PathBuf;
use std::process::{exit, Command};
use transplant::{approx, criu, trace::*};

/// The signals that this process was started to ignore, and to block. A program started by it is to inherit that. This runs before Rust's own start-up, which changes it.
static INHERITED: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];
#[used] #[unsafe(link_section = ".init_array")] static LOOK: extern "C" fn() = { extern "C" fn look() { use std::sync::atomic::Ordering::Relaxed; unsafe {
    for s in 1..32 { let mut a: libc::sigaction = std::mem::zeroed(); if libc::sigaction(s, std::ptr::null(), &mut a) == 0 && a.sa_sigaction == libc::SIG_IGN { INHERITED[0].fetch_or(1 << s, Relaxed); } }
    let mut m = 0u64; libc::syscall(libc::SYS_rt_sigprocmask, libc::SIG_BLOCK, 0usize, &mut m, 8usize); INHERITED[1].store(m, Relaxed) } } look };
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let verbose = std::env::var_os("TRANSPLANT_STATS").is_some();
    std::thread::spawn(transplant::xlate::warm); Tracer::pass_signals_on(); let r = match a.first().map(|s| s.as_str()) { Some("run") => run(&a[1..], verbose), Some("wake") => wake(&a[1..], verbose), Some("inspect") => inspect(&a[1..]), _ => { eprintln!("usage: transplant run -- PROG ARGS... | wake DIR [-- CRIU ARGS...] | inspect DIR"); exit(2) } };
    match r { Ok(c) => exit(c), Err(e) => { eprintln!("transplant: {e}"); exit(1) } }
}
fn report(t: &Tracer, v: bool) { if let Some(p) = &t.stats.profile { let n: u64 = p.values().sum(); let j: u64 = p.iter().filter(|x| x.0 .1).map(|x| x.1).sum(); eprintln!("transplant: {n} samples, {j} in translated code"); let mut f: Vec<_> = p.iter().collect(); f.sort_by_key(|x| std::cmp::Reverse(x.1)); let lines = std::env::var("TRANSPLANT_LINES").ok().and_then(|x| x.parse().ok()).unwrap_or(40); let text = &t.stats.text; for ((a, t), n) in f.iter().take(lines) { let q = a & !(1 << 63); eprintln!("  {n:>7} {} {q:#x} {}", if *a >> 63 != 0 { "translated entry" } else if *t { "translated from" } else { "native" }, text.get(a).map_or("", |s| s.as_str())) } } if v { let s = &t.stats; eprintln!("transplant: {} traps, {} instructions executed, {} upper halves cleared, {} ambiguous, {} rewound", s.traps, s.executed, s.cleared, s.ambiguous, s.rewound); if s.moved > 0 { eprintln!("transplant: {} threads went on in translated code right after the restore", s.moved) } eprintln!("transplant: events {:?}", s.events.iter().map(|(k, (n, t))| format!("{k}: {n} x {:.0} us", t / *n as f64)).collect::<Vec<_>>()); let mut f: Vec<_> = s.by_form.iter().collect(); f.sort_by_key(|x| std::cmp::Reverse(x.1)); eprintln!("transplant: {} functions translated; instructions left to software in them: {:?}", s.functions, s.slow_forms); for (k, n) in f.iter().take(60) { eprintln!("  {n:>10} {k}") } } }

/// TRANSPLANT_SOURCE: whose approximate instructions to reproduce, if not those of the CPU named in the images.
fn wanted() -> Option<u8> { std::env::var("TRANSPLANT_SOURCE").ok().map(|s| match s.as_str() { "intel" => approx::INTEL, "amd" => approx::AMD, _ => 0 }) }
fn run(a: &[String], verbose: bool) -> std::io::Result<i32> {
    use std::os::unix::process::CommandExt;
    let a = if a.first().map(|s| s == "--").unwrap_or(false) { &a[1..] } else { a }; let mut c = Command::new(&a[0]); c.args(&a[1..]);
    // The child stops itself before exec so that it can be seized with the right options.
    unsafe { c.pre_exec(|| { use std::sync::atomic::Ordering::Relaxed; let (i, m) = (INHERITED[0].load(Relaxed), INHERITED[1].load(Relaxed)); for s in 1..32 { if i >> s & 1 != 0 { libc::signal(s, libc::SIG_IGN); } } libc::syscall(libc::SYS_rt_sigprocmask, libc::SIG_SETMASK, &m, 0usize, 8usize); libc::raise(libc::SIGSTOP); Ok(()) }) };
    let pid = { let p = unsafe { libc::fork() }; if p == 0 { let e = c.exec(); eprintln!("transplant: {}: {e}", a[0]); exit(if e.kind() == std::io::ErrorKind::PermissionDenied { 126 } else { 127 }) } p };
    let mut st = 0; unsafe { libc::waitpid(pid, &mut st, libc::WUNTRACED) }; Tracer::seize(pid)?; if let Some(v) = wanted() { approx::expect(v) } let mut t = Tracer::new(pid); t.verbose = verbose; t.add(pid, pid, Shadow::new()); unsafe { libc::kill(pid, libc::SIGCONT) }; Tracer::pass_signals_to(pid);
    t.run()?; report(&t, verbose); Ok(t.exit.unwrap_or(1))
}
fn wake(a: &[String], verbose: bool) -> std::io::Result<i32> {
    let dir = PathBuf::from(&a[0]); let extra = a.iter().skip_while(|s| *s != "--").skip(1); let tree = criu::pstree(&dir)?;
    let (t0, mut steps) = (std::time::Instant::now(), vec![]); let mut step = |what: &str| steps.push(format!("{what} {:.0}", t0.elapsed().as_secs_f64() * 1e3));
    // The snapshot may lie where nothing can be written.
    let log = if unsafe { libc::access(std::ffi::CString::new(dir.as_os_str().as_encoded_bytes())?.as_ptr(), libc::W_OK) } == 0 { PathBuf::from("wake.log") } else { std::env::temp_dir().join(format!("transplant-wake-{}.log", std::process::id())) };
    let s = Command::new("criu").args(["restore", "--cpu-cap=none", "--leave-stopped", "-d", "-o"]).arg(&log).arg("-D").arg(&dir).args(extra).status()?; if !s.success() { return Err(std::io::Error::other(format!("criu restore failed, see {}", log.display()))) } step("restored by CRIU");
    // CRIU brings zombies back as zombies. They cannot be traced, and there is nothing to do for them.
    let dead = |p: i32| std::fs::read_to_string(format!("/proc/{p}/stat")).ok().and_then(|s| s.rsplit(") ").next().map(|x| x.starts_with(['Z', 'X']))).unwrap_or(true); let tree: Vec<_> = tree.into_iter().filter(|p| !dead(p.pid)).collect(); if tree.is_empty() { return Err(std::io::Error::other("nothing alive was restored")) }
    let mut t = Tracer::new(tree[0].pid); t.verbose = verbose; let mut n = 0;
    for p in &tree { for &tid in &p.threads { let mut sh = Shadow::new(); if let Some((c, bv)) = criu::vector_state(&dir, tid)? { for i in 0..32 { sh.z[i] = c.z[i] } sh.k = c.k; n += (bv & 0xe0 != 0) as u32; } Tracer::seize(tid)?; t.add(tid, p.pid, sh); } } step("attached");
    eprintln!("transplant: woke {} process(es), {} thread(s) with AVX-512 state in use", tree.len(), n);
    let v = wanted().unwrap_or_else(|| criu::vendor(&dir)); if v != 0 { approx::expect(v) } else if std::env::var_os("TRANSPLANT_SOURCE").is_none() {
        eprintln!("transplant: WARNING: the snapshot does not say which CPU it comes from. If that was made by another vendor than this one, rcpps and rsqrtps will give the program other numbers than before.\ntransplant: freeze with `criu dump --cpu-cap=cpu`, or set TRANSPLANT_SOURCE=intel, amd or none") } if std::env::var("TRANSPLANT_CACHE").as_deref() != Ok("off") { t.recall(transplant::cache::file(&dir)); step("cache read") } if approx::source() != 0 { for p in &tree { t.faithful(p.pid)? } step("approximations") }
    for p in &tree { t.hook(p.pid)? }
    for p in &tree { t.watch_returns(p.pid, &criu::restorers(&dir, p.pid))?; for &tid in &p.threads { if let Some(ip) = criu::position(&dir, tid) { t.interrupted(tid, ip)? } } }
    t.asleep = tree.iter().map(|p| p.pid).collect(); t.halts = tree.iter().map(|p| p.pid).filter(|p| criu::stopped(&dir, *p)).collect(); for p in tree.iter().filter(|p| !t.halts.contains(&p.pid)) { Tracer::go_on(p.pid) } Tracer::pass_signals_to(tree[0].pid);
    step("running"); if verbose { eprintln!("transplant: ms after the start: {}", steps.join(", ")) }
    let r = t.run(); t.save(); r?; report(&t, verbose); Ok(t.exit.unwrap_or(1))
}
fn inspect(a: &[String]) -> std::io::Result<i32> {
    let dir = PathBuf::from(&a[0]); let nz = |v: &[u8]| v.iter().any(|x| *x != 0);
    for p in criu::pstree(&dir)? { for tid in p.threads { match criu::vector_state(&dir, tid)? {
        Some((c, bv)) => println!("pid {} tid {tid}: xstate_bv={bv:#x} masks {} | zmm0-15 upper halves non-zero: {} | zmm16-31 non-zero: {}", p.pid, c.k.iter().map(|k| format!("{k:x}")).collect::<Vec<_>>().join(","), (0..16).filter(|n| nz(&c.z[*n][32..])).count(), (16..32).filter(|n| nz(&c.z[*n])).count()),
        None => println!("pid {} tid {tid}: no vector state", p.pid) } } }
    Ok(0)
}
