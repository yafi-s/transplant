//! Temporary: record the vrcp14/vrsqrt14 step functions of this CPU.
use std::{arch::asm, io::Write};
macro_rules! op { ($o:literal, $t:ty, $n:literal, $v:expr) => {{ let v: [$t; $n] = $v; let mut r = [0 as $t; $n];
    unsafe { asm!("vmovups zmm0, [{a}]", concat!($o, " zmm0, zmm0"), "vmovups [{b}], zmm0", a = in(reg) &v, b = in(reg) &mut r, clobber_abi("C")) } r }} }
fn fnv(h: &mut u64, x: u64) { *h = (*h ^ x).wrapping_mul(0x100000001b3) }
macro_rules! sweep { ($name:literal, $o32:literal, $o64:literal, $binades:expr) => {{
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
fn main() {
    sweep!("rcp", "vrcp14ps", "vrcp14pd", 1); sweep!("rsqrt", "vrsqrt14ps", "vrsqrt14pd", 2);
    let x: [u32; 16] = [1, 0x80000001, 0x00200000, 0x00200001, 0x003fffff, 0x00400000, 0x7e7fffff, 0x7e800000, 0x7e800001, 0x7effffff, 0x7f000000, 0x7f000001, 0x7f7fffff, 0x7fa00000, 0xbf800000, 0x80000000];
    for mx in [0x1f80u32, 0x9fc0, 0x5f80] { unsafe { asm!("ldmxcsr [{}]", in(reg) &mx) } println!("mxcsr {mx:x} rcp {:08x?}\n rsqrt {:08x?}", op!("vrcp14ps", u32, 16, x), op!("vrsqrt14ps", u32, 16, x)); }
}
