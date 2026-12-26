//! Translations kept next to a snapshot. A snapshot is woken many times, and every time its code lies at the same addresses, so what one wake
//! has translated the next one can use at once. Each function is only used if its original code is still byte for byte what was translated.
use crate::opt::Home;
use crate::xlate::Back;
use std::collections::BTreeMap;
use std::sync::Arc;

/// One translated function.
#[derive(Clone, Default)]
pub struct Unit { /// the original code: stretches of it, and a hash over all
    pub from: Vec<(u64, u64)>, pub hash: u64, /// where the translation is, and its bytes
    pub at: u64, pub code: Vec<u8>, pub map: Vec<(u64, u64)>, pub back: Vec<(u64, Back)>, /// original address, upper halves needed there, validity bytes needed there, room for a jump
    pub side: Vec<(u64, (u32, u32, bool))>, pub free: Vec<usize>, pub homes: Arc<Vec<Home>>, /// jumps written into the original code: from, to, bytes that were changed
    pub jumps: Vec<(u64, u64, u8)>, /// generated at run time: may be replaced by other code
    pub loose: bool, /// see `xlate::Translation`
    pub copies: Vec<(u64, u64, u64)>, pub sites: Vec<(u64, u64)>, pub stale: Vec<u64> }
/// Everything known about one process.
#[derive(Clone, Default)]
pub struct Kept { /// code regions: address, bytes in use, constants at the start
    pub regions: Vec<(u64, u64, Vec<u8>)>, pub units: Vec<Unit>, /// code that belongs to jumps into the middle of functions: address, bytes
    pub extra: Vec<(u64, Vec<u8>)>, /// pages for `Tracer::pun`, with the bytes in use
    pub islands: Vec<(u64, u64)>, pub stops: Vec<(u64, u8)>, /// what was mapped when all code was searched for breakpoints (`trace::layout`); 0: it was not
    pub searched: u64, /// functions on some thread's stack that have no AVX-512 in them
    pub plain: Vec<(u64, u64)>, /// functions of the C library and the versions that take their place, with the files and the CPU this holds for (`Tracer::redispatch`)
    pub exchanged: (u64, Vec<(u64, u64)>), /// bounds of functions that only a list of the whole file could tell
    pub known: Vec<(u64, u64)>, /// what was mapped when the last two were noted (`trace::layout`)
    pub place: u64 }

trait Io: Sized { fn put(&self, o: &mut Vec<u8>); fn get(b: &mut &[u8]) -> Option<Self>; fn put_all(v: &[Self], o: &mut Vec<u8>) { for x in v { x.put(o) } } fn get_all(n: usize, b: &mut &[u8]) -> Option<Vec<Self>> { let mut v = Vec::with_capacity(n); for _ in 0..n { v.push(Self::get(b)?) } Some(v) } }
impl Io for u8 { fn put(&self, o: &mut Vec<u8>) { o.push(*self) } fn get(b: &mut &[u8]) -> Option<Self> { let (x, r) = b.split_first()?; *b = r; Some(*x) } fn put_all(v: &[Self], o: &mut Vec<u8>) { o.extend_from_slice(v) } fn get_all(n: usize, b: &mut &[u8]) -> Option<Vec<Self>> { let (x, r) = b.split_at_checked(n)?; *b = r; Some(x.to_vec()) } }
macro_rules! num { ($($t:ty),*) => { $(impl Io for $t { fn put(&self, o: &mut Vec<u8>) { o.extend_from_slice(&self.to_le_bytes()) } fn get(b: &mut &[u8]) -> Option<Self> { let (x, r) = b.split_at_checked(std::mem::size_of::<$t>())?; *b = r; Some(<$t>::from_le_bytes(x.try_into().ok()?)) } })* } }
num!(u32, u64, i64, usize);
impl Io for bool { fn put(&self, o: &mut Vec<u8>) { o.push(*self as u8) } fn get(b: &mut &[u8]) -> Option<Self> { Some(u8::get(b)? != 0) } }
impl<T: Io> Io for Vec<T> { fn put(&self, o: &mut Vec<u8>) { self.len().put(o); T::put_all(self, o) } fn get(b: &mut &[u8]) -> Option<Self> { let n = usize::get(b)?; if n > b.len() { return None } T::get_all(n, b) } }
impl<A: Io, B: Io> Io for (A, B) { fn put(&self, o: &mut Vec<u8>) { self.0.put(o); self.1.put(o) } fn get(b: &mut &[u8]) -> Option<Self> { Some((A::get(b)?, B::get(b)?)) } }
impl<A: Io, B: Io, C: Io> Io for (A, B, C) { fn put(&self, o: &mut Vec<u8>) { self.0.put(o); self.1.put(o); self.2.put(o) } fn get(b: &mut &[u8]) -> Option<Self> { Some((A::get(b)?, B::get(b)?, C::get(b)?)) } }
macro_rules! rec { ($t:ident { $($f:ident),* } $($rest:tt)*) => { impl Io for $t { fn put(&self, o: &mut Vec<u8>) { $(self.$f.put(o);)* } fn get(b: &mut &[u8]) -> Option<Self> { $(let $f = Io::get(b)?;)* Some($t { $($f,)* $($rest)* }) } } } }
impl Io for crate::xlate::Few { fn put(&self, o: &mut Vec<u8>) { o.push(self.len() as u8); o.extend_from_slice(self) } fn get(b: &mut &[u8]) -> Option<Self> { let n = u8::get(b)? as usize; if n > 16 { return None } let (x, r) = b.split_at_checked(n)?; *b = r; Some(x.into()) } }
rec!(Home { reg, slot, written });
rec!(Back { end, ip, vec, gpr, free, clean, next, exact, flags, mx, ones, zeros, vague, held } homes: Default::default());
impl Io for Kept {
    // PyTorch leaves ten megabytes, nearly all of them in the units. With their lengths known several CPUs can read them at once.
    fn put(&self, o: &mut Vec<u8>) { self.regions.put(o); self.units.len().put(o); for u in &self.units { let at = o.len(); 0usize.put(o); u.put(o); let n = o.len() - at - 8; o[at..at + 8].copy_from_slice(&n.to_le_bytes()) } self.extra.put(o); self.islands.put(o); self.stops.put(o); self.searched.put(o); self.plain.put(o); self.exchanged.put(o); self.known.put(o); self.place.put(o) }
    fn get(b: &mut &[u8]) -> Option<Self> {
        let regions = Io::get(b)?; let n = usize::get(b)?; if n > b.len() { return None } let mut parts = vec![]; for _ in 0..n { let l = usize::get(b)?; let (x, r) = b.split_at_checked(l)?; *b = r; parts.push(x) }
        let one = |x: &[u8]| { let mut x = x; Unit::get(&mut x).filter(|_| x.is_empty()) }; let cpus = if parts.iter().map(|p| p.len()).sum::<usize>() < 1 << 18 { 1 } else { std::thread::available_parallelism().map_or(2, |n| n.get()).min(8) };
        let units: Option<Vec<Unit>> = if cpus == 1 { parts.into_iter().map(one).collect() } else {
            let next = std::sync::atomic::AtomicUsize::new(0); let mut got: Vec<(usize, Option<Unit>)> = std::thread::scope(|s| (0..cpus).map(|_| s.spawn(|| { let mut v = vec![]; loop { let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); let Some(p) = parts.get(k) else { return v }; v.push((k, one(p))) } })).collect::<Vec<_>>().into_iter().flat_map(|t| t.join().unwrap()).collect()); got.sort_by_key(|x| x.0); got.into_iter().map(|x| x.1).collect() };
        Some(Kept { regions, units: units?, extra: Io::get(b)?, islands: Io::get(b)?, stops: Io::get(b)?, searched: Io::get(b)?, plain: Io::get(b)?, exchanged: Io::get(b)?, known: Io::get(b)?, place: Io::get(b)? })
    }
}
impl Io for Unit {
    // Both versions of a function (`xlate::Quick`) have homes of their own, and none where everything is outside: each list once, and which belongs where.
    fn put(&self, o: &mut Vec<u8>) { let mut lists: Vec<Vec<Home>> = vec![]; let which: Vec<u8> = self.back.iter().map(|(_, b)| match lists.iter().position(|l| *l == *b.homes) { Some(k) => k as u8, None => { lists.push(b.homes.to_vec()); lists.len() as u8 - 1 } }).collect(); lists.put(o); which.put(o);
        self.from.put(o); self.hash.put(o); self.at.put(o); self.code.put(o); self.map.put(o); self.back.put(o); self.side.put(o); self.free.put(o); self.homes.to_vec().put(o); self.jumps.put(o); self.loose.put(o); self.copies.put(o); self.sites.put(o); self.stale.put(o) }
    fn get(b: &mut &[u8]) -> Option<Self> {
        let lists: Vec<Vec<Home>> = Io::get(b)?; let lists: Vec<Arc<Vec<Home>>> = lists.into_iter().map(Arc::new).collect(); let which: Vec<u8> = Io::get(b)?;
        let mut u = Unit { from: Io::get(b)?, hash: Io::get(b)?, at: Io::get(b)?, code: Io::get(b)?, map: Io::get(b)?, ..Default::default() }; u.back = Io::get(b)?; u.side = Io::get(b)?; u.free = Io::get(b)?; u.homes = Arc::new(Io::get(b)?); u.jumps = Io::get(b)?; u.loose = Io::get(b)?; u.copies = Io::get(b)?; u.sites = Io::get(b)?; u.stale = Io::get(b)?;
        if u.back.len() != which.len() { return None } for ((_, x), k) in u.back.iter_mut().zip(which) { x.homes = lists.get(k as usize)?.clone() } Some(u)
    }
}

/// Eight bytes at a time, with a full 64 by 64 bit multiplication each. It has to notice code that has changed, not to withstand an attacker: whoever
/// can write to the snapshot can change the program itself.
pub fn hash(h: u64, b: &[u8]) -> u64 {
    let mix = |h: u64, w: u64| { let p = (h ^ w ^ 0x9e37_79b9_7f4a_7c15) as u128 * 0xd6e8_feb8_6659_fd93u128; (p as u64 ^ (p >> 64) as u64).wrapping_add(h.rotate_left(23)) }; let (w, rest) = b.split_at(b.len() & !7); let mut h = h; for x in w.chunks_exact(8) { h = mix(h, u64::from_le_bytes(x.try_into().unwrap())) }
    let mut l = [0u8; 8]; l[..rest.len()].copy_from_slice(rest); mix(mix(h, u64::from_le_bytes(l)), b.len() as u64)
}
pub const START: u64 = 0xcbf29ce484222325;
/// Can the model run inside the program? Translations made for it are useless otherwise, and worse.
pub static MODEL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Only the same build, reproducing the same CPU on the same kind of CPU, may use a file. So each has its own.
pub fn file(dir: &std::path::Path) -> std::path::PathBuf { dir.join(format!("transplant-{:016x}.cache", key())) }
/// This executable as far as it is loaded into memory. Behind that is only what debuggers want, and five times as much.
pub fn myself() -> &'static [u8] {
    static ME: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new(); ME.get_or_init(|| { use std::os::unix::fs::FileExt; let read = || -> Option<Vec<u8>> {
        let f = std::fs::File::open("/proc/self/exe").ok()?; let mut h = [0u8; 64]; f.read_exact_at(&mut h, 0).ok()?; let (o, s, n) = (u64::from_le_bytes(h[32..40].try_into().ok()?), u16::from_le_bytes([h[54], h[55]]) as u64, u16::from_le_bytes([h[56], h[57]]) as u64); let mut end = o + s * n;
        for i in 0..n { let mut p = [0u8; 56]; f.read_exact_at(&mut p, o + i * s).ok()?; if p[..4] == [1, 0, 0, 0] { end = end.max(u64::from_le_bytes(p[8..16].try_into().ok()?) + u64::from_le_bytes(p[32..40].try_into().ok()?)) } } let mut v = vec![0u8; end as usize]; f.read_exact_at(&mut v, 0).ok()?; Some(v) };
        read().or_else(|| std::fs::read("/proc/self/exe").ok()).unwrap_or_default() })
}
fn key() -> u64 { static K: std::sync::OnceLock<u64> = std::sync::OnceLock::new(); *K.get_or_init(|| hash(hash(START, myself()), &[crate::approx::source(), crate::native() as u8, MODEL.load(std::sync::atomic::Ordering::Relaxed) as u8])) }

pub fn save(path: &std::path::Path, k: &[(u32, &Kept)]) -> std::io::Result<()> {
    let mut o = b"transplant cache\n".to_vec(); key().put(&mut o); k.len().put(&mut o); for (p, x) in k { p.put(&mut o); x.put(&mut o) } let h = hash(START, &o); h.put(&mut o);
    let t = path.with_extension(format!("tmp{}", std::process::id())); let _ = std::fs::remove_file(&t); let put = || { use std::io::Write; use std::os::unix::fs::OpenOptionsExt; std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(&t)?.write_all(&o)?; std::fs::rename(&t, path) };
    if let Err(e) = put() { let _ = std::fs::remove_file(&t); return Err(e) } // the disk may be full
    // Other builds and other CPUs leave files as well. Eight are enough. And a wake that was killed while it wrote has left half of one.
    let Some(d) = path.parent() else { return Ok(()) }; for e in std::fs::read_dir(d)?.flatten() { let n = e.file_name(); let n = n.to_string_lossy(); if n.starts_with("transplant-") && n.contains(".tmp") && e.metadata().and_then(|m| m.modified()).is_ok_and(|m| m.elapsed().is_ok_and(|x| x.as_secs() > 600)) { let _ = std::fs::remove_file(e.path()); } }
    let mut v: Vec<_> = std::fs::read_dir(d)?.flatten().filter(|e| { let n = e.file_name(); let n = n.to_string_lossy(); n.starts_with("transplant-") && n.ends_with(".cache") && n.len() == 33 }).filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect(); v.sort(); for (_, p) in v.iter().take(v.len().saturating_sub(8)) { let _ = std::fs::remove_file(p); } Ok(())
}
/// The bytes of a file that only root or the user could have written: they are going to be executed.
fn trusted(path: &std::path::Path) -> Option<Vec<u8>> {
    use std::io::Read; use std::os::unix::fs::{MetadataExt, OpenOptionsExt}; let mut f = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path).ok()?; let m = f.metadata().ok()?;
    if !m.is_file() || m.uid() != 0 && m.uid() != unsafe { libc::geteuid() } || m.mode() & 0o022 != 0 { eprintln!("transplant: {} is not used: others could have written it", path.display()); return None } let mut v = vec![]; f.read_to_end(&mut v).ok()?; Some(v)
}
/// By process number. Nothing if there is no file, or it is damaged or from another build.
pub fn load(path: &std::path::Path) -> BTreeMap<i32, Kept> {
    (|| { let f = trusted(path)?; let (body, sum) = f.split_at_checked(f.len().checked_sub(8)?)?; if hash(START, body) != u64::from_le_bytes(sum.try_into().ok()?) { return None } let mut b = body.strip_prefix(b"transplant cache\n")?; if u64::get(&mut b)? != key() { return None }
        let n = usize::get(&mut b)?; (0..n).map(|_| Some((u32::get(&mut b)? as i32, Kept::get(&mut b)?))).collect::<Option<BTreeMap<_, _>>>() })().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_version_keeps_its_own_homes() {
        let home = |reg: u8| Arc::new(vec![Home { reg, slot: 32 * reg as i64, written: reg == 3 }]); let mut u = Unit { homes: home(3), ..Default::default() };
        for (a, homes, clean) in [(1, home(3), false), (2, Arc::default(), true), (3, home(5), false), (4, home(3), false)] { u.back.push((a, Back { homes, clean, ..Default::default() })); }
        let mut o = vec![]; u.put(&mut o); let v = Unit::get(&mut &o[..]).unwrap(); assert_eq!(v.homes, u.homes); for ((a, b), (_, c)) in u.back.iter().zip(&v.back) { assert_eq!(c.homes, b.homes, "{a}") } assert_eq!(u.back.len(), v.back.len());
    }
    #[test]
    fn all_that_is_kept_comes_back() {
        let unit = |n: usize| Unit { at: n as u64, code: vec![n as u8; 40_000 + n], map: vec![(1, 2); n], ..Default::default() }; let k = Kept { units: (0..40).map(unit).collect(), plain: vec![(3, 4)], exchanged: (5, vec![(6, 7)]), known: vec![(8, 9)], place: 10, searched: 11, ..Default::default() };
        let mut o = vec![]; k.put(&mut o); let mut b = &o[..]; let v = Kept::get(&mut b).unwrap(); assert!(b.is_empty()); assert_eq!((v.plain, v.exchanged, v.known, v.place, v.searched), (k.plain, k.exchanged, k.known, 10, 11));
        for (n, u) in v.units.iter().enumerate() { assert_eq!((u.at, &u.code, u.map.len()), (n as u64, &vec![n as u8; 40_000 + n], n)) } assert_eq!(v.units.len(), 40); assert!(Kept::get(&mut &o[..o.len() - 1]).is_none());
    }
}
