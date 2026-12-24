//! Temporary: record the vrcp14/vrsqrt14 step functions of this CPU.
#![allow(unused)]
use std::{arch::asm, io::Write};
#[allow(unused_macros)] macro_rules! op { ($o:literal, $t:ty, $n:literal, $v:expr) => {{ let v: [$t; $n] = $v; let mut r = [0 as $t; $n];
    unsafe { asm!("vmovups zmm0, [{a}]", concat!($o, " zmm0, zmm0"), "vmovups [{b}], zmm0", a = in(reg) &v, b = in(reg) &mut r, clobber_abi("C")) } r }} }
fn fnv(h: &mut u64, x: u64) { *h = (*h ^ x).wrapping_mul(0x100000001b3) }
#[allow(unused_macros)] macro_rules! sweep { ($name:literal, $o32:literal, $o64:literal, $binades:expr) => {{
    let n = $binades << 23; let (mut f, mut g) = (Vec::new(), Vec::new()); let (mut h32, mut h64) = (!0u64, !0u64); let (mut p, mut q) = (0u32, 0u64); let (mut low, mut wide) = (0u64, 0u64); let mut align = 0u64;
    for b in (0..n as u64).step_by(16) {
        let r = op!($o32, u32, 16, std::array::from_fn(|i| 0x3f800000 + b as u32 + i as u32));
        for (i, r) in r.iter().enumerate() { fnv(&mut h32, *r as u64); if *r != p { p = *r; align |= b + i as u64; f.write_all(&(b as u32 + i as u32).to_le_bytes()).unwrap(); f.write_all(&r.to_le_bytes()).unwrap() } }
        for s in [0, 8] {
            let x: [u64; 8] = std::array::from_fn(|i| (0x3ff << 52) + ((b + s + i as u64) << 29));
            let d = op!($o64, u64, 8, x); let e = op!($o64, u64, 8, x.map(|x| x | 0x1fffffff));
            for i in 0..8 { fnv(&mut h64, d[i]); if d[i] != e[i] { low += 1 } if (f32::from_bits(r[s as usize + i]) as f64).to_bits() != d[i] { wide += 1 }
                if d[i] != q { q = d[i]; g.write_all(&(b as u32 + s as u32 + i as u32).to_le_bytes()).unwrap(); g.write_all(&d[i].to_le_bytes()).unwrap() } }
        }
    }
    println!("{} steps32={} hash32={h32:016x} steps64={} hash64={h64:016x} step-alignment={} low-bits-matter={low} pd-differs-from-ps={wide}", $name, f.len() / 8, g.len() / 12, align.trailing_zeros());
    std::fs::write(concat!("res/", $name, "32.bin"), f).unwrap(); std::fs::write(concat!("res/", $name, "64.bin"), g).unwrap();
}}}
fn dp() {
    let mut s = 0x9E3779B97F4A7C15u64; let mut next = move || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s.wrapping_mul(0x2545F4914F6CDD1D) >> 16 }; let mx = 0x9fc0u32; let mut bad = [[0u64; 3]; 10]; let mut shown = 0;
    for t in 0..400000 {
        let kind = t % 4; let mut g = |hi: bool| -> u32 { let r = next(); let e = match kind { 0 => 120 + r % 16, 1 => if hi { 60 + r % 12 } else { 120 + r % 16 }, 2 => (r % 2) * 180 + r / 2 % 76, _ => [0, 255, 127, 128, 1, 254, 64, 190][r as usize % 8] } as u32; let m = (r >> 20) as u32 & 0x7fffff; (r >> 50 & 1) as u32 * 0x8000_0000 | e << 23 | if r >> 47 & 3 == 0 { 0 } else { m } };
        let a: [u32; 16] = std::array::from_fn(|_| g(false) & 0xffff0000 | g(false) >> 16); let b: [u32; 16] = std::array::from_fn(|_| g(false) & 0xffff0000 | g(false) >> 16); let d: [u32; 16] = std::array::from_fn(|_| g(true));
        let mut r = d; unsafe { asm!("vmovups zmm0, [{r}]", "vmovups zmm1, [{a}]", "vmovups zmm2, [{b}]", "vdpbf16ps zmm0, zmm1, zmm2", "vmovups [{r}], zmm0", r = in(reg) &mut r, a = in(reg) &a, b = in(reg) &b, clobber_abi("C")) }
        let mut c = [[0u32; 16]; 10]; let mut old = 0u32;
        // zmm1,2 = odd factors, 3,4 = even factors, 5 = odd product, 6 = even product
        unsafe { asm!("stmxcsr [{o}]", "ldmxcsr [{m}]", "vmovups zmm0, [{d}]", "vpslld zmm3, zmm3, 0", "vmovups zmm3, [{a}]", "vmovups zmm4, [{b}]", "vpsrld zmm1, zmm3, 16", "vpslld zmm1, zmm1, 16", "vpsrld zmm2, zmm4, 16", "vpslld zmm2, zmm2, 16", "vpslld zmm3, zmm3, 16", "vpslld zmm4, zmm4, 16",
            "vmulps zmm5, zmm1, zmm2", "vmulps zmm6, zmm3, zmm4",
            "vaddps zmm7, zmm5, zmm0", "vaddps zmm7, zmm6, zmm7", "vmovups [{c}], zmm7", // 0 even + (odd + acc)
            "vaddps zmm7, zmm6, zmm5", "vaddps zmm7, zmm7, zmm0", "vmovups [{c}+64], zmm7", // 1 (even + odd) + acc
            "vmovaps zmm7, zmm0", "vfmadd231ps zmm7, zmm1, zmm2", "vfmadd231ps zmm7, zmm3, zmm4", "vmovups [{c}+128], zmm7", // 2 fma odd then even
            "vmovaps zmm7, zmm0", "vfmadd231ps zmm7, zmm3, zmm4", "vfmadd231ps zmm7, zmm1, zmm2", "vmovups [{c}+192], zmm7", // 3 fma even then odd
            "vmovaps zmm7, zmm5", "vfmadd231ps zmm7, zmm3, zmm4", "vaddps zmm7, zmm7, zmm0", "vmovups [{c}+256], zmm7", // 4 fma(even, odd product) + acc
            "vmovaps zmm7, zmm6", "vfmadd231ps zmm7, zmm1, zmm2", "vaddps zmm7, zmm7, zmm0", "vmovups [{c}+320], zmm7", // 5 fma(odd, even product) + acc
            "vaddps zmm7, zmm6, zmm0", "vaddps zmm7, zmm5, zmm7", "vmovups [{c}+384], zmm7", // 6 odd + (even + acc)
            "ldmxcsr [{o}]", o = in(reg) &mut old, m = in(reg) &mx, d = in(reg) &d, a = in(reg) &a, b = in(reg) &b, c = in(reg) &mut c, clobber_abi("C")) }
        for j in 0..16 { let nan = |x: u32| x & 0x7fffffff > 0x7f800000; for k in 0..7 { if c[k][j] != r[j] { bad[k][if nan(r[j]) && nan(c[k][j]) { 2 } else if nan(r[j]) || nan(c[k][j]) { 1 } else { 0 }] += 1 } }
            if shown < 24 && (0..7).all(|k| c[k][j] != r[j]) && t > shown * 700 { shown += 1; println!("none: acc={:08x} a={:08x} b={:08x} hw={:08x} cand={:08x?}", d[j], a[j], b[j], r[j], c.iter().take(7).map(|c| c[j]).collect::<Vec<_>>()) } }
    }
    for k in 0..7 { println!("cand {k}: finite-mismatch, one-nan, nan-payload {:?}", bad[k]) }
}
fn main() { if std::is_x86_feature_detected!("avx512bf16") { dp() } }
