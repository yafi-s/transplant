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
