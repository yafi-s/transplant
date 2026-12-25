//! scan FILE...    one JSON line per ELF file: the instructions it holds whose results differ between AMD and Intel, that is rcpps, rsqrtps and
//! their relatives, and the x87 functions (fsin, fcos, fsincos, fptan, fpatan, f2xm1, fyl2x, fyl2xp1).
//!
//! `sure`: inside a function known from the unwind tables that decodes without error from start to end, as `transplant` itself decides.
//! `likely`: elsewhere (hand-written assembly often has no unwind tables), but decoding from nearly every one of the 48 bytes before meets it.
//! `bytes`: the byte pattern is there, and neither of the two holds.
use iced_x86::{Decoder, DecoderOptions};
use std::collections::BTreeMap;
use transplant::{approx, elf::Functions, state::*};

use iced_x86::{Code, Mnemonic::*};
fn is(c: Code) -> bool { approx::is(c) || matches!(c.mnemonic(), Fsin | Fcos | Fsincos | Fptan | Fpatan | F2xm1 | Fyl2x | Fyl2xp1) }
fn find(b: &[u8]) -> Vec<usize> { let mut v = approx::find(b); v.extend(b.windows(2).enumerate().filter(|(_, w)| w[0] == 0xd9 && matches!(w[1], 0xf0..=0xf3 | 0xf9 | 0xfb | 0xfe | 0xff)).map(|(i, _)| i)); v.sort(); v }
struct Image(Vec<u8>);
impl Mem for Image {
    fn read(&mut self, a: u64, b: &mut [u8]) -> Result<(), Fault> { let s = self.0.get(a as usize..(a as usize).checked_add(b.len()).ok_or(Fault(a))?).ok_or(Fault(a))?; b.copy_from_slice(s); Ok(()) }
    fn write(&mut self, a: u64, _: &[u8]) -> Result<(), Fault> { Err(Fault(a)) }
}
fn name(b: &[u8], ip: u64) -> Option<String> { let i = Decoder::with_ip(64, b, ip, DecoderOptions::NONE).decode(); (!i.is_invalid() && is(i.code())).then(|| format!("{:?}", i.mnemonic()).to_lowercase()) }
fn scan(path: &str) -> Option<String> {
    let f = std::fs::read(path).ok()?; if f.len() < 64 || &f[..5] != b"\x7fELF\x02" || f[18] != 62 { return None } let q = |o: usize| u64::from_le_bytes(f[o..o + 8].try_into().unwrap()) as usize; let (off, n) = (q(32), u16::from_le_bytes([f[56], f[57]]) as usize);
    let seg: Vec<_> = (0..n).map(|i| off + i * 56).filter(|p| f[*p] == 1).map(|p| (f[p + 4] & 1 != 0, q(p + 8), q(p + 16), q(p + 32))).collect(); let base = seg.iter().map(|s| s.2).min()? & !4095; let size = seg.iter().map(|s| s.2 + s.3).max()? - base; if size > 3 << 30 { return None }
    let mut m = Image(vec![0; size]); for (_, o, v, l) in &seg { m.0[v - base..][..*l].copy_from_slice(f.get(*o..o + l)?) } let funcs = Functions::load(&mut m, 0).unwrap_or_default();
    let (mut sure, mut likely, mut bytes, mut nf) = (BTreeMap::<String, u32>::new(), BTreeMap::<String, u32>::new(), 0, 0);
    for (_, _, v, l) in seg.iter().filter(|s| s.0) {
        let (v, code) = (v - base, &m.0[v - base..][..*l]); let mut done = 0;
        for h in find(code) {
            let at = v + h; if at < done { continue }
            if let Some((lo, hi)) = funcs.containing(at as u64) {
                let mut d = Decoder::with_ip(64, &m.0[lo as usize..hi as usize], lo, DecoderOptions::NONE); let mut c = vec![]; let mut ok = true; while d.can_decode() { let i = d.decode(); if i.is_invalid() { ok = false; break } if is(i.code()) { c.push(format!("{:?}", i.mnemonic()).to_lowercase()) } }
                if ok { if !c.is_empty() { nf += 1 } for x in c { *sure.entry(x).or_default() += 1 } done = hi as usize; continue }
            }
            let Some(x) = name(&m.0[at..(at + 15).min(m.0.len())], at as u64).or_else(|| name(&m.0[at - (at > 0) as usize..(at + 14).min(m.0.len())], at as u64)) else { continue }; let from = at.saturating_sub(48).max(v); let mut hit = 0;
            for s in from..at { let mut d = Decoder::with_ip(64, &m.0[s..(at + 15).min(m.0.len())], s as u64, DecoderOptions::NONE); while d.can_decode() && d.ip() < at as u64 { if d.decode().is_invalid() { break } } if d.ip() == at as u64 || d.ip() + 1 == at as u64 && at > 0 && matches!(m.0[at - 1], 0xf3 | 0x40..=0x4f) { hit += 1 } }
            if at - from >= 24 && hit * 10 >= (at - from) * 8 { *likely.entry(x).or_default() += 1 } else { bytes += 1 }
        }
    }
    Some(format!("{{\"file\":{path:?},\"mb\":{},\"functions\":{},\"sure\":{sure:?},\"in_functions\":{nf},\"likely\":{likely:?},\"bytes\":{bytes}}}", f.len() >> 20, funcs.len()))
}
fn main() { for p in std::env::args().skip(1) { if let Some(l) = std::panic::catch_unwind(|| scan(&p)).unwrap_or_else(|_| Some(format!("{{\"file\":{p:?},\"error\":\"unreadable\"}}"))) { println!("{l}") } } }
