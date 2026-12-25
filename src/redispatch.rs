//! Ask the C library once more.
//!
//! glibc has several versions of `memcpy`, `strlen` and sixty others, and when a program starts, a small function for each looks at a table of CPU
//! features and returns the one to use. The frozen program has the answers for the CPU it came from, but the other versions are still in the file, and so
//! are the functions that choose. While the process stands still after the restore we have it call them again, twice: as things are, and with the table
//! reduced to what this CPU has. Where the answers differ, calls of the first go to the second from now on. Both do the same by contract, and the second is
//! what a program started here would use. Threads that are inside the first go on in its translation.
//!
//! `memcmp` keeps its version. C promises only the sign of what it returns; the versions with AVX-512 return the difference of two bytes, the one with AVX2
//! sometimes just -1 or 1, and a program could print that.
use crate::{elf::{self, Map}, state::Mem};

/// Functions that choose, the one that returns the table of features, and the one that returns a part of it (glibc 2.33 and later).
pub struct Choosers { pub table: u64, pub leaf: u64, /// address and name
    pub all: Vec<(u64, String)> }
pub fn choosers(pid: i32, maps: &[Map], m: &mut dyn Mem) -> Option<Choosers> {
    let table = elf::linker_base(pid, m).and_then(|b| elf::exported(m, b)).and_then(|v| v.into_iter().find(|s| s.name == "_dl_x86_get_cpu_features"))?.at; let mut leaf = None; let mut all = vec![];
    for x in maps.iter().filter(|x| x.off == 0) { let n = x.name.rsplit('/').next().unwrap_or(""); if n.starts_with("libc.so.") || n.starts_with("libm.so.") { for s in elf::exported(m, x.start).unwrap_or_default() { if s.kind == 10 { all.push((s.at, s.name)) } else if s.name == "__x86_get_cpuid_feature_leaf" { leaf = Some(s.at) } } } }
    let not: Vec<u64> = all.iter().filter(|x| x.1 == "memcmp").map(|x| x.0).collect(); all.retain(|x| !not.contains(&x.0)); all.sort(); all.dedup_by_key(|x| x.0); (!all.is_empty() && all.len() <= 400).then_some(Choosers { table, leaf: leaf?, all })
}
/// Call every function in a list that ends with 0 (`rbx`) with its place in the list (`r13`), store what they return (`r12`), and stop.
pub const LOOP: [u8; 31] = [0x48, 0x8b, 0x03, 0x48, 0x85, 0xc0, 0x74, 0x16, 0x44, 0x89, 0xef, 0x41, 0xff, 0xc5, 0xff, 0xd0, 0x49, 0x89, 0x04, 0x24, 0x48, 0x83, 0xc3, 0x08, 0x49, 0x83, 0xc4, 0x08, 0xeb, 0xe2, 0xcc];
/// The features of this CPU, as one number.
pub fn cpu() -> u64 {
    let mut h = crate::cache::START; for (leaf, sub) in LEAVES { let c = cpuid(leaf, sub); /* the rest of leaf 1 differs from core to core */ for v in if leaf == 1 { &c[2..] } else { &c[..] } { h = crate::cache::hash(h, &v.to_le_bytes()) } } h
}
const LEAVES: [(u32, u32); GROUPS] = [(1, 0), (7, 0), (0x8000_0001, 0), (0xd, 1), (0x8000_0007, 0), (0x8000_0008, 0), (7, 1), (0x19, 0), (0x14, 0), (0x24, 0)];
fn cpuid(leaf: u32, sub: u32) -> [u32; 4] { let c = unsafe { if leaf & 0x7fff_ffff > std::arch::x86_64::__cpuid(leaf & 0x8000_0000).eax & 0x7fff_ffff { return [0; 4] } std::arch::x86_64::__cpuid_count(leaf, sub) }; [c.eax, c.ebx, c.ecx, c.edx] }
/// The most groups of CPUID bits we know. Version 2.33 of glibc has 8, 2.35 has 9, 2.39 has 10.
pub const GROUPS: usize = 10;
/// How many groups there are, from where the library says each of them is.
pub fn groups(table: u64, leaves: &[u64]) -> Option<usize> { Some((0..leaves.len()).take_while(|k| leaves[*k] == table + 20 + 32 * *k as u64).count()).filter(|n| (7..=GROUPS).contains(n)) }
pub const fn size(groups: usize) -> usize { 20 + 32 * groups + 4 }
/// The table with the features this CPU does not have taken out. For each group of CPUID bits it holds those of the CPU and those in use; behind them are
/// preferences. `None` if it does not look the way we know it.
pub fn reduced(t: &[u8]) -> Option<Vec<u8>> {
    let groups = (t.len() - 24) / 32; let w = |o: usize| u32::from_le_bytes(t[o..o + 4].try_into().unwrap()); let at = |k: usize, r: usize| 20 + 32 * k + 16 + 4 * r; let (has, uses) = (w(20 + 32 + 4), w(at(1, 1))); if uses & !has != 0 || uses & (1 << 5 | 1 << 16) != 1 << 5 | 1 << 16 || w(0) > 8 || !(7..256).contains(&w(4)) { return None }
    let mut o = t.to_vec(); for (k, (leaf, sub)) in LEAVES.into_iter().enumerate().take(groups) { for (r, v) in cpuid(leaf, sub).into_iter().enumerate() { o[at(k, r)..at(k, r) + 4].copy_from_slice(&(w(at(k, r)) & v).to_le_bytes()) } }
    // On Intel CPUs with transactional memory glibc prefers versions that avoid `vzeroupper`, and there is none with AVX2 for a CPU without it. The preference is
    // bit 10 until 2.36 and bit 11 from 2.38 on; the other one of the two only a user can set, and no choice for such a CPU depends on it.
    if o[at(1, 1) + 1] & 8 == 0 { let p = 20 + 32 * groups; let v = w(p) & !(3 << 10); o[p..p + 4].copy_from_slice(&v.to_le_bytes()) } Some(o)
}
