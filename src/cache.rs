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
    pub at: u64, pub code: Vec<u8>, pub map: Vec<(u64, u64)>, pub back: BTreeMap<u64, Back>, /// original address, upper halves needed there, validity bytes needed there, room for a jump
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
    pub plain: Vec<(u64, u64)> }

trait Io: Sized { fn put(&self, o: &mut Vec<u8>); fn get(b: &mut &[u8]) -> Option<Self>; }
macro_rules! num { ($($t:ty),*) => { $(impl Io for $t { fn put(&self, o: &mut Vec<u8>) { o.extend_from_slice(&self.to_le_bytes()) } fn get(b: &mut &[u8]) -> Option<Self> { let (x, r) = b.split_at_checked(std::mem::size_of::<$t>())?; *b = r; Some(<$t>::from_le_bytes(x.try_into().ok()?)) } })* } }
num!(u8, u32, u64, i64, usize);
impl Io for bool { fn put(&self, o: &mut Vec<u8>) { o.push(*self as u8) } fn get(b: &mut &[u8]) -> Option<Self> { Some(u8::get(b)? != 0) } }
impl<T: Io> Io for Vec<T> { fn put(&self, o: &mut Vec<u8>) { self.len().put(o); for x in self { x.put(o) } } fn get(b: &mut &[u8]) -> Option<Self> { let n = usize::get(b)?; if n > b.len() { return None } (0..n).map(|_| T::get(b)).collect() } }
impl<A: Io, B: Io> Io for (A, B) { fn put(&self, o: &mut Vec<u8>) { self.0.put(o); self.1.put(o) } fn get(b: &mut &[u8]) -> Option<Self> { Some((A::get(b)?, B::get(b)?)) } }
impl<A: Io, B: Io, C: Io> Io for (A, B, C) { fn put(&self, o: &mut Vec<u8>) { self.0.put(o); self.1.put(o); self.2.put(o) } fn get(b: &mut &[u8]) -> Option<Self> { Some((A::get(b)?, B::get(b)?, C::get(b)?)) } }
macro_rules! rec { ($t:ident { $($f:ident),* } $($rest:tt)*) => { impl Io for $t { fn put(&self, o: &mut Vec<u8>) { $(self.$f.put(o);)* } fn get(b: &mut &[u8]) -> Option<Self> { $(let $f = Io::get(b)?;)* Some($t { $($f,)* $($rest)* }) } } } }
rec!(Home { reg, slot, written });
rec!(Back { end, ip, vec, gpr, free, clean, next, exact, flags, mx, ones, zeros, vague, held } homes: Default::default());
rec!(Kept { regions, units, extra, islands, stops, searched, plain });
impl Io for Unit {
    // Both versions of a function (`xlate::Quick`) have homes of their own, and none where everything is outside: each list once, and which belongs where.
    fn put(&self, o: &mut Vec<u8>) { let mut lists: Vec<Vec<Home>> = vec![]; let which: Vec<u8> = self.back.values().map(|b| match lists.iter().position(|l| *l == *b.homes) { Some(k) => k as u8, None => { lists.push(b.homes.to_vec()); lists.len() as u8 - 1 } }).collect(); lists.put(o); which.put(o);
        self.from.put(o); self.hash.put(o); self.at.put(o); self.code.put(o); self.map.put(o); self.back.iter().map(|(a, b)| (*a, b.clone())).collect::<Vec<_>>().put(o); self.side.put(o); self.free.put(o); self.homes.to_vec().put(o); self.jumps.put(o); self.loose.put(o); self.copies.put(o); self.sites.put(o); self.stale.put(o) }
    fn get(b: &mut &[u8]) -> Option<Self> {
        let lists: Vec<Vec<Home>> = Io::get(b)?; let lists: Vec<Arc<Vec<Home>>> = lists.into_iter().map(Arc::new).collect(); let which: Vec<u8> = Io::get(b)?;
        let mut u = Unit { from: Io::get(b)?, hash: Io::get(b)?, at: Io::get(b)?, code: Io::get(b)?, map: Io::get(b)?, ..Default::default() }; let back: Vec<(u64, Back)> = Io::get(b)?; u.side = Io::get(b)?; u.free = Io::get(b)?; u.homes = Arc::new(Io::get(b)?); u.jumps = Io::get(b)?; u.loose = Io::get(b)?; u.copies = Io::get(b)?; u.sites = Io::get(b)?; u.stale = Io::get(b)?;
        if back.len() != which.len() { return None } for ((a, mut x), k) in back.into_iter().zip(which) { x.homes = lists.get(k as usize)?.clone(); u.back.insert(a, x); } Some(u)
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
fn key() -> u64 { static K: std::sync::OnceLock<u64> = std::sync::OnceLock::new(); *K.get_or_init(|| hash(hash(START, &std::fs::read("/proc/self/exe").unwrap_or_default()), &[crate::approx::source(), crate::native() as u8, MODEL.load(std::sync::atomic::Ordering::Relaxed) as u8])) }

pub fn save(path: &std::path::Path, k: &[(u32, &Kept)]) -> std::io::Result<()> {
    let mut o = b"transplant cache\n".to_vec(); key().put(&mut o); k.len().put(&mut o); for (p, x) in k { p.put(&mut o); x.put(&mut o) } let h = hash(START, &o); h.put(&mut o);
    let t = path.with_extension(format!("tmp{}", std::process::id())); { use std::io::Write; use std::os::unix::fs::OpenOptionsExt; let _ = std::fs::remove_file(&t); std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(&t)?.write_all(&o)? } std::fs::rename(&t, path)?;
    // Other builds and other CPUs leave files as well. Eight are enough.
    let Some(d) = path.parent() else { return Ok(()) }; let mut v: Vec<_> = std::fs::read_dir(d)?.flatten().filter(|e| { let n = e.file_name(); let n = n.to_string_lossy(); n.starts_with("transplant-") && n.ends_with(".cache") && n.len() == 33 }).filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect(); v.sort(); for (_, p) in v.iter().take(v.len().saturating_sub(8)) { let _ = std::fs::remove_file(p); } Ok(())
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
        for (a, homes, clean) in [(1, home(3), false), (2, Arc::default(), true), (3, home(5), false), (4, home(3), false)] { u.back.insert(a, Back { homes, clean, ..Default::default() }); }
        let mut o = vec![]; u.put(&mut o); let v = Unit::get(&mut &o[..]).unwrap(); assert_eq!(v.homes, u.homes); for (a, b) in &u.back { assert_eq!(v.back[a].homes, b.homes, "{a}") }
    }
}
