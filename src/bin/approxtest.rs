//! Compare the tables in `src/approx` with this CPU: all 2^32 inputs of `rcpps` and `rsqrtps`.
use std::arch::x86_64::*;
use transplant::approx::{here, rcp, rsqrt};
fn main() {
    if std::env::args().nth(1).as_deref() == Some("expect") { // what tests/c/approx.c prints on that vendor's CPUs
        let v = if std::env::args().nth(2).as_deref() == Some("intel") { 1 } else { 2 }; let h = |f: fn(u32, u8) -> u32| (0..65536u32).fold(0xcbf29ce484222325u64, |h, a| (h ^ f(a.wrapping_mul(65539), v) as u64).wrapping_mul(0x100000001b3)); println!("rcp {:016x} rsqrt {:016x} ", h(rcp), h(rsqrt)); return }
    let v = here(); if v == 0 { println!("unknown vendor"); return } let model = std::fs::read_to_string("/proc/cpuinfo").unwrap().lines().find_map(|l| l.strip_prefix("model name").map(|x| x.trim_start_matches([' ', '\t', ':']).to_string())).unwrap_or_default();
    let n: u64 = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(4); let parts: Vec<_> = (0..n).map(|t| std::thread::spawn(move || {
        let (mut bad, mut first) = ([0u64; 2], [None; 2]); let (from, to) = ((1u64 << 32) / n * t, if t + 1 == n { 1 << 32 } else { (1u64 << 32) / n * (t + 1) }); let mut a = from & !7; while a < to {
            let x: [u32; 8] = std::array::from_fn(|k| (a + k as u64) as u32); let (mut p, mut q) = ([0u32; 8], [0u32; 8]); unsafe { let y = _mm256_loadu_ps(x.as_ptr() as _); _mm256_storeu_ps(p.as_mut_ptr() as _, _mm256_rcp_ps(y)); _mm256_storeu_ps(q.as_mut_ptr() as _, _mm256_rsqrt_ps(y)) }
            for k in 0..8 { let (r, s) = (rcp(x[k], v), rsqrt(x[k], v)); if r != p[k] { bad[0] += 1; first[0].get_or_insert((x[k], p[k], r)); } if s != q[k] { bad[1] += 1; first[1].get_or_insert((x[k], q[k], s)); } } a += 8 }
        (bad, first) })).collect();
    let mut bad = [0u64; 2]; let mut first = [None; 2]; for p in parts { let (b, f) = p.join().unwrap(); for k in 0..2 { bad[k] += b[k]; first[k] = first[k].or(f[k]) } }
    for (k, name) in ["rcpps", "rsqrtps"].iter().enumerate() { println!("{model}: {name}: {} of 4294967296 inputs differ{}", bad[k], first[k].map(|(x, h, s)| format!(", first {x:08x}: hardware {h:08x}, table {s:08x}")).unwrap_or_default()) }
    std::process::exit((bad != [0; 2]) as i32)
}
