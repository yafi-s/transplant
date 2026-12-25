//! Find the function that contains an address, in a running process, from the unwind tables every shared library carries.
use crate::state::Mem;
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Map { pub start: u64, pub end: u64, pub exec: bool, pub off: u64, pub name: String }

pub fn maps(pid: i32) -> std::io::Result<Vec<Map>> {
    Ok(std::fs::read_to_string(format!("/proc/{pid}/maps"))?.lines().filter_map(|l| {
        let mut f = l.split_ascii_whitespace(); let r = f.next()?; let p = f.next()?; let off = u64::from_str_radix(f.next()?, 16).ok()?; let (a, b) = r.split_once('-')?;
        Some(Map { start: u64::from_str_radix(a, 16).ok()?, end: u64::from_str_radix(b, 16).ok()?, exec: p.contains('x'), off, name: f.nth(2).unwrap_or("").to_string() })
    }).collect())
}

/// The mapping that holds `addr`, and the lowest mapping of the same file (where its ELF header is).
pub fn module(maps: &[Map], addr: u64) -> Option<(&Map, u64)> {
    let m = maps.iter().find(|m| m.start <= addr && addr < m.end)?; if m.name.is_empty() || m.name.starts_with('[') { return None }
    // Several copies of one file may be mapped: take the closest header at or below.
    let base = maps.iter().filter(|x| x.name == m.name && x.off == 0 && x.start <= m.start).map(|x| x.start).max()?; Some((m, base))
}

/// Function bounds of one loaded module, from `.eh_frame_hdr`.
#[derive(Default)]
pub struct Functions { sorted: BTreeMap<u64, u64> }
impl Functions {
    pub fn containing(&self, a: u64) -> Option<(u64, u64)> { let (s, e) = self.sorted.range(..=a).next_back()?; (a < *e).then_some((*s, *e)) }
    pub fn len(&self) -> usize { self.sorted.len() }
    pub fn is_empty(&self) -> bool { self.sorted.is_empty() }

    /// Places inside functions that direct jumps in other functions lead to: the way back from a cold part that the compiler has put elsewhere, or
    /// hand-written code with several beginnings. `b` is the code at `at`. Found by looking at every byte, so some of them may not be real.
    pub fn crossings(&self, b: &[u8], at: u64) -> Vec<u64> {
        let f: Vec<(u64, u64)> = self.sorted.iter().map(|(a, b)| (*a, *b)).collect(); if f.is_empty() || b.len() < 8 { return vec![] } let end = at + b.len() as u64; let n = std::thread::available_parallelism().map_or(2, |n| n.get()).min(8).min(1 + b.len() / (1 << 20)); let step = b.len() / n + 1; let f = &f;
        let look = |lo: usize, hi: usize| { let mut v = vec![]; for i in lo..hi.min(b.len() - 6) {
            let n = match b[i] { 0xe9 => 5, 0x0f if b[i + 1] & 0xf0 == 0x80 => 6, _ => continue }; let from = at + i as u64; let to = (from + n as u64).wrapping_add_signed(i32::from_le_bytes(b[i + n - 4..i + n].try_into().unwrap()) as i64); if to < at || to >= end { continue }
            let k = f.partition_point(|x| x.0 <= to); if k == 0 { continue } let (a, z) = f[k - 1]; if to != a && to < z && !(a <= from && from < z) { v.push(to) } } v };
        let mut v: Vec<u64> = std::thread::scope(|s| (0..n).map(|k| s.spawn(move || look(k * step, (k + 1) * step))).collect::<Vec<_>>().into_iter().flat_map(|t| t.join().unwrap()).collect()); v.sort(); v.dedup(); v
    }

    /// Bounds from the unwind table in memory, and from the symbol tables of the file: hand-written code often has only those.
    pub fn of(m: &mut dyn Mem, base: u64, file: &str) -> Functions {
        let mut f = Functions::load(m, base).unwrap_or_default(); if let Some(v) = Functions::symbols(m, base, file) { for (a, b) in v { let free = f.sorted.range(..b).next_back().is_none_or(|x| *x.1 <= a); if free { f.sorted.insert(a, b); } } } f
    }
    fn symbols(m: &mut dyn Mem, base: u64, file: &str) -> Option<Vec<(u64, u64)>> {
        use std::os::unix::fs::FileExt; let f = std::fs::File::open(file).ok()?; let mut h = [0u8; 64]; f.read_exact_at(&mut h, 0).ok()?; let mut now = [0u8; 64]; m.read(base, &mut now).ok()?; if h != now || &h[..4] != b"\x7fELF" { return None } // another version may be there by now
        let q = |b: &[u8], o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap()); let w = |b: &[u8], o: usize| u16::from_le_bytes([b[o], b[o + 1]]) as usize; let (ph, pn, sh, ss, sn) = (q(&h, 32), w(&h, 56), q(&h, 40), w(&h, 58), w(&h, 60)); if ss != 64 { return None }
        let mut p = vec![0u8; pn * 56]; f.read_exact_at(&mut p, ph).ok()?; let bias = p.chunks(56).find(|p| p[0] == 1).map(|p| base.wrapping_sub(q(p, 16) - q(p, 16) % 4096))?; let mut s = vec![0u8; sn * 64]; f.read_exact_at(&mut s, sh).ok()?; let mut v = vec![];
        for s in s.chunks(64).filter(|s| matches!(s[4], 2 | 11) && s[5..8] == [0; 3]) { let mut t = vec![0u8; q(s, 32) as usize]; if f.read_exact_at(&mut t, q(s, 24)).is_err() { continue } for e in t.chunks_exact(24) { let (a, n) = (q(e, 8), q(e, 16)); if e[4] & 15 == 2 && a != 0 && n != 0 && w(e, 6) != 0 { let a = bias.wrapping_add(a); v.push((a, a + n)) } } }
        v.sort(); Some(v)
    }
    pub fn load(m: &mut dyn Mem, base: u64) -> Option<Functions> {
        let mut h = [0u8; 64]; m.read(base, &mut h).ok()?; if &h[..4] != b"\x7fELF" { return None }
        let (phoff, phsz, phn) = (u64::from_le_bytes(h[32..40].try_into().ok()?), u16::from_le_bytes([h[54], h[55]]) as u64, u16::from_le_bytes([h[56], h[57]]) as u64); let (mut bias, mut hdr) = (None, None);
        for i in 0..phn {
            let mut p = [0u8; 56]; m.read(base + phoff + i * phsz, &mut p).ok()?; let q = |o: usize| u64::from_le_bytes(p[o..o + 8].try_into().unwrap());
            match u32::from_le_bytes(p[..4].try_into().ok()?) { 1 if bias.is_none() => bias = Some(base.wrapping_sub(q(16) - q(16) % 4096)), 0x6474_e550 => hdr = Some((q(16), q(40))), _ => {} }
        }
        let (bias, (va, size)) = (bias?, hdr?); let at = bias.wrapping_add(va); let mut b = vec![0u8; size as usize]; m.read(at, &mut b).ok()?;
        // version, eh_frame_ptr encoding, count encoding (udata4), table encoding (sdata4 relative to this header)
        if b.len() < 12 || b[0] != 1 || b[2] != 3 || b[3] != 0x3b { return None }
        let n = u32::from_le_bytes(b[8..12].try_into().ok()?) as usize; let mut f = Functions::default(); let i4 = |b: &[u8], o: usize| i32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as i64;
        let ent: Vec<(u64, u64)> = (0..n).filter(|i| 12 + i * 8 + 8 <= b.len()).map(|i| (at.wrapping_add_signed(i4(&b, 12 + i * 8)), at.wrapping_add_signed(i4(&b, 16 + i * 8)))).collect();
        let (lo, hi) = (ent.iter().map(|e| e.1).min()?, ent.iter().map(|e| e.1).max()? + 64); let mut fr = vec![0u8; (hi - lo) as usize]; let mut got = fr.len(); while got > 0 && m.read(lo, &mut fr[..got]).is_err() { got = got.saturating_sub(4096.min(got)) }
        for (start, fde) in ent { let o = (fde - lo) as usize; if o + 16 > got { continue }
            // FDE with a 4-byte pc-relative start and length, which is what GCC, Clang and binutils emit.
            let pc = (fde + 8).wrapping_add_signed(i4(&fr, o + 8)); let len = i4(&fr, o + 12) as u32 as u64; if pc == start && len > 0 { f.sorted.insert(start, start + len); } }
        Some(f)
    }
}
