//! features FILE...    one JSON line per ELF file: how many instructions need a CPU feature beyond x86-64-v3 (roughly: Haswell) other than AVX-512.
//!
//! `sure`: in functions known from the unwind tables that decode without error from start to end. `elsewhere`: in the code between them, decoded in a straight
//! line, where data in the code can look like instructions. Instructions that do nothing on CPUs without the feature are counted too (cldemote, prefetches).
use iced_x86::{CpuidFeature as C, Decoder, DecoderOptions, EncodingKind, Instruction, Register};
use std::collections::BTreeMap;
use transplant::{elf::Functions, state::*};

struct Image(Vec<u8>);
impl Mem for Image {
    fn read(&mut self, a: u64, b: &mut [u8]) -> Result<(), Fault> { let s = self.0.get(a as usize..(a as usize).checked_add(b.len()).ok_or(Fault(a))?).ok_or(Fault(a))?; b.copy_from_slice(s); Ok(()) }
    fn write(&mut self, a: u64, _: &[u8]) -> Result<(), Fault> { Err(Fault(a)) }
}
/// Name of the feature, if it is one we look for. The 128-bit VEX forms of AES and PCLMULQDQ belong to AVX; the 256-bit ones are features of their own.
fn feature(i: &Instruction) -> Option<String> {
    use C::*;
    if i.encoding() == EncodingKind::EVEX { return None }
    let f = i.cpuid_features(); if f.iter().any(|x| format!("{x:?}").starts_with("AVX512")) { return None }
    let old = |x: &C| matches!(x, INTEL8086 | INTEL8086_ONLY | INTEL186 | INTEL286 | INTEL286_ONLY | INTEL386 | INTEL386_ONLY | INTEL386_A0_ONLY | INTEL486 | INTEL486_A_ONLY | X64 | CPUID | TSC | MSR | CMOV | CX8 | CMPXCHG16B | FPU | FPU287 | FPU287XL_ONLY | FPU387 | FPU387SL_ONLY | FXSR | MMX | SSE | SSE2 | SSE3 | SSSE3
        | SSE4_1 | SSE4_2 | POPCNT | AES | PCLMULQDQ | AVX | AVX2 | BMI1 | BMI2 | FMA | F16C | LZCNT | MOVBE | XSAVE | XSAVEOPT | SYSCALL | SEP | PAUSE | MULTIBYTENOP | CLFSH | MONITOR | RDTSCP | PREFETCHW | HLE | HLE_or_RTM | CET_IBT | CET_SS | SMM | VMX | SVM | RDPMC);
    f.iter().find(|x| !old(x)).map(|x| { let v = if i.encoding() == EncodingKind::VEX && matches!(x, GFNI | VAES | VPCLMULQDQ) { if (0..i.op_count()).any(|n| i.op_register(n).is_ymm() && i.op_register(n) != Register::None) { " (VEX, ymm)" } else { " (VEX, xmm)" } } else { "" }; format!("{x:?}{v}") })
}
fn scan(path: &str) -> Option<String> {
    let f = std::fs::read(path).ok()?; if f.len() < 64 || &f[..5] != b"\x7fELF\x02" || f[18] != 62 { return None } let q = |o: usize| u64::from_le_bytes(f[o..o + 8].try_into().unwrap()) as usize; let (off, n) = (q(32), u16::from_le_bytes([f[56], f[57]]) as usize);
    let seg: Vec<_> = (0..n).map(|i| off + i * 56).filter(|p| f[*p] == 1).map(|p| (f[p + 4] & 1 != 0, q(p + 8), q(p + 16), q(p + 32))).collect(); let base = seg.iter().map(|s| s.2).min()? & !4095; let size = seg.iter().map(|s| s.2 + s.3).max()? - base; if size > 3 << 30 { return None }
    let mut m = Image(vec![0; size]); for (_, o, v, l) in &seg { m.0[v - base..][..*l].copy_from_slice(f.get(*o..o + l)?) } let funcs = Functions::load(&mut m, 0).unwrap_or_default();
    let (mut sure, mut other) = (BTreeMap::<String, u32>::new(), BTreeMap::<String, u32>::new());
    for (_, _, v, l) in seg.iter().filter(|s| s.0) {
        let (mut at, end) = (v - base, v - base + l);
        while at < end {
            if let Some((_, hi)) = funcs.containing(at as u64).filter(|x| x.0 == at as u64) {
                let hi = (hi as usize).min(end); let mut c = vec![]; let mut d = Decoder::with_ip(64, &m.0[at..hi], at as u64, DecoderOptions::NONE); let mut ok = true; while d.can_decode() { let i = d.decode(); if i.is_invalid() { ok = false; break } if let Some(x) = feature(&i) { c.push(x) } }
                for x in c { *if ok { &mut sure } else { &mut other }.entry(x).or_default() += 1 } at = hi; continue
            }
            let mut d = Decoder::with_ip(64, &m.0[at..end], at as u64, DecoderOptions::NONE);
            loop { if !d.can_decode() { at = end; break } let i = d.decode(); at = d.ip() as usize; if !i.is_invalid() { if let Some(x) = feature(&i) { *other.entry(x).or_default() += 1 } } if funcs.containing(at as u64).is_some_and(|x| x.0 == at as u64) { break }
                // a function that begins inside the last instruction: go to its start
                if let Some((lo, _)) = funcs.containing(at as u64) { if (lo as usize) < at && lo as usize > i.ip() as usize { at = lo as usize; break } } }
        }
    }
    Some(format!("{{\"file\":{path:?},\"functions\":{},\"sure\":{sure:?},\"elsewhere\":{other:?}}}", funcs.len()))
}
fn main() { for p in std::env::args().skip(1) { if let Some(l) = std::panic::catch_unwind(|| scan(&p)).unwrap_or_else(|_| Some(format!("{{\"file\":{p:?},\"error\":\"unreadable\"}}"))) { println!("{l}") } } }
