//! Find the function that contains an address, in a running process, from the unwind tables every shared library carries.
use crate::state::Mem;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Map { pub start: u64, pub end: u64, pub exec: bool, pub off: u64, pub name: String, pub ino: u64 }

pub fn maps(pid: i32) -> std::io::Result<Vec<Map>> {
    Ok(std::fs::read_to_string(format!("/proc/{pid}/maps"))?.lines().filter_map(|l| {
        // range, permissions, offset, device, inode; the rest is the name, which may contain spaces
        let mut rest = l; let mut next = || { let t = rest.trim_start(); let n = t.find(' ').unwrap_or(t.len()); let (a, b) = t.split_at(n); rest = b; a }; let (r, p, o, _, ino) = (next(), next(), next(), next(), next()); let off = u64::from_str_radix(o, 16).ok()?; let (a, b) = r.split_once('-')?; let name = rest.trim_start().trim_end_matches(" (deleted)").replace("\\012", "\n");
        Some(Map { start: u64::from_str_radix(a, 16).ok()?, end: u64::from_str_radix(b, 16).ok()?, exec: p.contains('x'), off, name, ino: ino.parse().unwrap_or(0) })
    }).collect())
}

/// The mapping that holds `addr`, and the lowest mapping of the same file (where its ELF header is).
pub fn module(maps: &[Map], addr: u64) -> Option<(&Map, u64)> {
    let m = maps.iter().find(|m| m.start <= addr && addr < m.end)?; if m.name.is_empty() || m.name.starts_with('[') { return None }
    // Several copies of one file may be mapped: take the closest header at or below.
    let base = maps.iter().filter(|x| x.name == m.name && x.off == 0 && x.start <= m.start).map(|x| x.start).max()?; Some((m, base))
}

/// The sorted table that a module carries for exceptions (`.eh_frame_hdr`): for each function its beginning, and where more is said about it. To find one function
/// there takes some twenty small reads; `Functions` lists all of them, which for PyTorch means 350,000.
#[derive(Clone, Copy)]
pub struct Index { at: u64, n: usize }
impl Index {
    pub fn of(m: &mut dyn Mem, base: u64) -> Option<Index> {
        let mut h = [0u8; 64]; m.read(base, &mut h).ok()?; if &h[..4] != b"\x7fELF" { return None }
        let (phoff, phsz, phn) = (u64::from_le_bytes(h[32..40].try_into().ok()?), u16::from_le_bytes([h[54], h[55]]) as u64, u16::from_le_bytes([h[56], h[57]]) as u64); let (mut bias, mut hdr) = (None, None);
        for i in 0..phn {
            let mut p = [0u8; 56]; m.read(base + phoff + i * phsz, &mut p).ok()?; let q = |o: usize| u64::from_le_bytes(p[o..o + 8].try_into().unwrap());
            match u32::from_le_bytes(p[..4].try_into().ok()?) { 1 if bias.is_none() => bias = Some(base.wrapping_sub(q(16) - q(16) % 4096)), 0x6474_e550 => hdr = Some((q(16), q(40))), _ => {} }
        }
        // version, eh_frame_ptr encoding, count encoding (udata4), table encoding (sdata4 relative to this header)
        let (va, size) = hdr?; let at = bias?.wrapping_add(va); let mut b = [0u8; 12]; m.read(at, &mut b).ok()?; if b[0] != 1 || b[2] != 3 || b[3] != 0x3b { return None }
        Some(Index { at: at + 12, n: (u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize).min(size.checked_sub(12)? as usize / 8) })
    }
    /// The function around `a`, if this table has it. If not, the symbols of the file may still know one.
    pub fn containing(&self, m: &mut dyn Mem, a: u64) -> Option<(u64, u64)> {
        let mut entry = |i: usize| -> Option<(u64, u64)> { let mut b = [0u8; 8]; m.read(self.at + 8 * i as u64, &mut b).ok()?; let r = |o: usize| (self.at - 12).wrapping_add_signed(i32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as i64); Some((r(0), r(4))) };
        let (mut lo, mut hi) = (0, self.n); while lo < hi { let k = (lo + hi) / 2; if entry(k)?.0 <= a { lo = k + 1 } else { hi = k } } let (start, fde) = entry(lo.checked_sub(1)?)?;
        // a 4-byte pc-relative start and length, which is what GCC, Clang and binutils emit
        let mut f = [0u8; 16]; m.read(fde, &mut f).ok()?; let pc = (fde + 8).wrapping_add_signed(i32::from_le_bytes(f[8..12].try_into().unwrap()) as i64); let end = start + u32::from_le_bytes(f[12..].try_into().unwrap()) as u64; (pc == start && a < end).then_some((start, end))
    }
}

/// Where the dynamic linker is loaded.
pub fn linker_base(pid: i32, m: &mut dyn Mem) -> Option<u64> {
    let aux = std::fs::read(format!("/proc/{pid}/auxv")).ok()?; let get = |k: u64| aux.chunks_exact(16).map(|x| (u64::from_le_bytes(x[..8].try_into().unwrap()), u64::from_le_bytes(x[8..].try_into().unwrap()))).find(|x| x.0 == k).map(|x| x.1).filter(|b| *b != 0);
    // Started as `ld-linux-x86-64.so.2 PROGRAM`, the linker itself is what the kernel has loaded; its program headers follow the file header.
    get(7).or_else(|| { let b = get(3)? - 64; let mut h = [0u8; 4]; m.read(b, &mut h).ok()?; (h == *b"\x7fELF").then_some(b) })
}
/// A symbol that a loaded module defines for others: its kind is 2 for a function, 10 for one that chooses a function.
pub struct Exported { pub name: String, pub at: u64, pub kind: u8 }
pub fn exported(m: &mut dyn Mem, base: u64) -> Option<Vec<Exported>> {
    let mut q = |a: u64| -> Option<u64> { let mut b = [0u8; 8]; m.read(a, &mut b).ok()?; Some(u64::from_le_bytes(b)) }; if q(base)? as u32 != u32::from_le_bytes(*b"\x7fELF") { return None } let (ph, n) = (base + q(base + 32)?, q(base + 56)? & 0xffff); let mut d = None; for i in 0..n { let p = ph + 56 * i; if q(p)? as u32 == 2 { d = Some((base + q(p + 16)?, q(p + 40)?)) } }
    // Some versions of glibc turn the addresses in this table into absolute ones, others leave them alone.
    let (at, size) = d?; let (mut sym, mut names, mut len) = (0, 0, 0); for i in 0..size / 16 { let (k, v) = (q(at + 16 * i)?, q(at + 16 * i + 8)?); let v2 = if v < base { v + base } else { v }; match k { 6 => sym = v2, 5 => names = v2, 10 => len = v, _ => {} } }
    if sym == 0 || names <= sym || len > 1 << 20 { return None } let mut s = vec![0u8; (names - sym).min(24 * 8192) as usize]; m.read(sym, &mut s).ok()?; let mut t = vec![0u8; len as usize]; m.read(names, &mut t).ok()?;
    Some(s.chunks_exact(24).filter(|e| e[6..8] != [0, 0]).filter_map(|e| { let r = t.get(u32::from_le_bytes(e[..4].try_into().unwrap()) as usize..)?; Some(Exported { name: String::from_utf8_lossy(&r[..r.iter().position(|x| *x == 0)?]).into_owned(), at: base + u64::from_le_bytes(e[8..16].try_into().unwrap()), kind: e[4] & 15 }) }).collect())
}
/// The function that the dynamic linker calls whenever it has changed what is loaded, made for debuggers. `None` for a program without one.
pub fn linker_hook(pid: i32, m: &mut dyn Mem) -> Option<u64> { let b = linker_base(pid, m)?; exported(m, b)?.into_iter().find(|s| s.name == "_dl_debug_state").map(|s| s.at) }

/// Function bounds of one loaded module, from `.eh_frame_hdr`.
#[derive(Default)]
pub struct Functions { sorted: BTreeMap<u64, u64> }
impl Functions {
    pub fn containing(&self, a: u64) -> Option<(u64, u64)> { let (s, e) = self.sorted.range(..=a).next_back()?; (a < *e).then_some((*s, *e)) }
    /// Functions with at least one byte in `a..b`.
    pub fn around(&self, a: u64, b: u64) -> Vec<(u64, u64)> { self.sorted.range(a.saturating_sub(1 << 16)..b).filter(|x| *x.1 > a).map(|x| (*x.0, *x.1)).collect() }
    pub fn len(&self) -> usize { self.sorted.len() }
    pub fn is_empty(&self) -> bool { self.sorted.is_empty() }

    /// Places inside functions that direct jumps in other functions lead to: the way back from a cold part that the compiler has put elsewhere, or
    /// hand-written code with several beginnings. Found by looking at every byte, so some of them may not be real. `read` is used by several threads.
    pub fn crossings(&self, start: u64, end: u64, read: impl Fn(u64, &mut [u8]) -> bool + Sync) -> Vec<u64> {
        use std::arch::x86_64::*; const STEP: u64 = 1 << 20; let f: Vec<(u64, u64)> = self.sorted.iter().map(|(a, b)| (*a, *b)).collect(); let next = std::sync::atomic::AtomicU64::new(start); if f.is_empty() { return vec![] }
        let work = || { let mut v = vec![]; let mut b = vec![0u8; STEP as usize + 32]; loop {
            let at = next.fetch_add(STEP, std::sync::atomic::Ordering::Relaxed); if at >= end { return v } let n = (end - at).min(STEP + 5) as usize; b[n..].fill(0); if !read(at, &mut b[..n]) { continue } let mut own = f.partition_point(|x| x.1 <= at);
            // Both kinds of jump begin with a byte that is easy to look for: e9, or 0f and then 80 to 8f.
            for base in (0..n.min(STEP as usize)).step_by(16) {
                let mut hits = unsafe { let x = _mm_loadu_si128(b.as_ptr().add(base) as _); let y = _mm_loadu_si128(b.as_ptr().add(base + 1) as _); let two = _mm_and_si128(_mm_cmpeq_epi8(x, _mm_set1_epi8(0x0f)), _mm_cmpeq_epi8(_mm_and_si128(y, _mm_set1_epi8(0xf0u8 as i8)), _mm_set1_epi8(0x80u8 as i8))); _mm_movemask_epi8(_mm_or_si128(two, _mm_cmpeq_epi8(x, _mm_set1_epi8(0xe9u8 as i8)))) as u32 };
                while hits != 0 { let i = base + hits.trailing_zeros() as usize; hits &= hits - 1; let len = if b[i] == 0xe9 { 5 } else { 6 }; if i + len > n { continue } let from = at + i as u64;
                    let to = (from + len as u64).wrapping_add_signed(i32::from_le_bytes(b[i + len - 4..i + len].try_into().unwrap()) as i64); if to < start || to >= end { continue } while own < f.len() && f[own].1 <= from { own += 1 } let mine = own < f.len() && f[own].0 <= from; if mine && f[own].0 <= to && to < f[own].1 { continue }
                    let k = f.partition_point(|x| x.0 <= to); if k > 0 && to != f[k - 1].0 && to < f[k - 1].1 { v.push(to) } } } } };
        let n = std::thread::available_parallelism().map_or(2, |n| n.get()).min(8).min(1 + ((end - start) / STEP) as usize); let mut v: Vec<u64> = std::thread::scope(|s| (0..n).map(|_| s.spawn(work)).collect::<Vec<_>>().into_iter().flat_map(|t| t.join().unwrap()).collect()); v.sort(); v.dedup(); v
    }

    /// Bounds from the unwind table in memory, and from the symbol tables of the file: hand-written code often has only those.
    pub fn of(m: &mut dyn Mem, base: u64, file: &str) -> Functions {
        let mut f = Functions::load(m, base).unwrap_or_default(); let Some(v) = Functions::symbols(m, base, file) else { return f }; let table: Vec<(u64, u64)> = f.sorted.iter().map(|(a, b)| (*a, *b)).collect(); let mut more: Vec<(u64, u64)> = vec![];
        for (a, b) in v { let k = table.partition_point(|x| x.0 < b); if (k == 0 || table[k - 1].1 <= a) && more.last().is_none_or(|x| x.1 <= a) { more.push((a, b)) } } if !more.is_empty() { f.sorted = table.into_iter().chain(more).collect() } f
    }
    fn symbols(m: &mut dyn Mem, base: u64, file: &str) -> Option<Vec<(u64, u64)>> {
        use std::os::unix::fs::FileExt; let f = std::fs::File::open(file).ok()?; let mut h = [0u8; 64]; f.read_exact_at(&mut h, 0).ok()?; let mut now = [0u8; 64]; m.read(base, &mut now).ok()?; if h != now || &h[..4] != b"\x7fELF" { return None } // another version may be there by now
        let q = |b: &[u8], o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap()); let w = |b: &[u8], o: usize| u16::from_le_bytes([b[o], b[o + 1]]) as usize; let (ph, pn, sh, ss, sn) = (q(&h, 32), w(&h, 56), q(&h, 40), w(&h, 58), w(&h, 60)); if ss != 64 { return None }
        let mut p = vec![0u8; pn * 56]; f.read_exact_at(&mut p, ph).ok()?; let bias = p.chunks(56).find(|p| p[0] == 1).map(|p| base.wrapping_sub(q(p, 16) - q(p, 16) % 4096))?; let mut s = vec![0u8; sn * 64]; f.read_exact_at(&mut s, sh).ok()?; let mut v = vec![];
        for s in s.chunks(64).filter(|s| matches!(s[4], 2 | 11) && s[5..8] == [0; 3]) { let mut t = vec![0u8; q(s, 32) as usize]; if f.read_exact_at(&mut t, q(s, 24)).is_err() { continue } for e in t.chunks_exact(24) { let (a, n) = (q(e, 8), q(e, 16)); if e[4] & 15 == 2 && a != 0 && n != 0 && w(e, 6) != 0 { let a = bias.wrapping_add(a); v.push((a, a + n)) } } }
        v.sort(); Some(v)
    }
    pub fn load(m: &mut dyn Mem, base: u64) -> Option<Functions> {
        let Index { at, n } = Index::of(m, base)?; let mut b = vec![0u8; 8 * n]; m.read(at, &mut b).ok()?; let mut v: Vec<(u64, u64)> = Vec::with_capacity(n); let i4 = |b: &[u8], o: usize| i32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as i64;
        let ent: Vec<(u64, u64)> = (0..n).map(|i| ((at - 12).wrapping_add_signed(i4(&b, i * 8)), (at - 12).wrapping_add_signed(i4(&b, 4 + i * 8)))).collect();
        let (lo, hi) = (ent.iter().map(|e| e.1).min()?, ent.iter().map(|e| e.1).max()? + 64); let mut fr = vec![0u8; (hi - lo) as usize]; let mut got = fr.len(); while got > 0 && m.read(lo, &mut fr[..got]).is_err() { got = got.saturating_sub(4096.min(got)) }
        for (start, fde) in ent { let o = (fde - lo) as usize; if o + 16 > got { continue }
            // FDE with a 4-byte pc-relative start and length, which is what GCC, Clang and binutils emit.
            let pc = (fde + 8).wrapping_add_signed(i4(&fr, o + 8)); let len = i4(&fr, o + 12) as u32 as u64; if pc == start && len > 0 { v.push((start, start + len)) } }
        Some(Functions { sorted: v.into_iter().collect(), ..Default::default() })
    }
}
