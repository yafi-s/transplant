//! Ask the C library once more.
//!
//! glibc has several versions of `memcpy`, `strlen` and sixty others, and when a program starts, a small function for each looks at a table of CPU
//! features and returns the one to use. The frozen program has the answers for the CPU it came from, but the other versions are still in the file, and so
//! are the functions that choose. While the process stands still after the restore we have it call them again, twice: as things are, and with the table
//! reduced to what this CPU has. Where the answers differ, calls of the first go to the second from now on. Both do the same by contract, and the second is
//! what a program started here would use. Threads that are inside the first go on in its translation.
use crate::{elf::{self, Map}, state::Mem};

/// Functions that choose, and the one that returns the table of features (glibc 2.33 and later).
pub struct Choosers { pub table: u64, /// address and name
    pub all: Vec<(u64, String)> }
pub fn choosers(pid: i32, maps: &[Map], m: &mut dyn Mem) -> Option<Choosers> {
    let table = elf::linker_base(pid, m).and_then(|b| elf::exported(m, b)).and_then(|v| v.into_iter().find(|s| s.name == "_dl_x86_get_cpu_features"))?.at; let mut all = vec![];
    for x in maps.iter().filter(|x| x.off == 0) { let n = x.name.rsplit('/').next().unwrap_or(""); if n.starts_with("libc.so.") || n.starts_with("libm.so.") { all.extend(elf::exported(m, x.start).unwrap_or_default().into_iter().filter(|s| s.kind == 10).map(|s| (s.at, s.name))) } } all.sort(); all.dedup_by_key(|x| x.0); (!all.is_empty() && all.len() <= 400).then_some(Choosers { table, all })
}
/// Call every function in a list that ends with 0 (`rbx`), store what they return (`r12`), and stop.
pub const LOOP: [u8; 25] = [0x48, 0x8b, 0x03, 0x48, 0x85, 0xc0, 0x74, 0x10, 0xff, 0xd0, 0x49, 0x89, 0x04, 0x24, 0x48, 0x83, 0xc3, 0x08, 0x49, 0x83, 0xc4, 0x08, 0xeb, 0xe8, 0xcc];
pub const TABLE: usize = 20 + 32 * 7;
/// The table with the features this CPU does not have taken out. For each group of CPUID bits it holds those of the CPU and those in use. `None` if it does not
/// look the way we know it.
pub fn reduced(t: &[u8; TABLE]) -> Option<[u8; TABLE]> {
    let w = |o: usize| u32::from_le_bytes(t[o..o + 4].try_into().unwrap()); let (has, uses) = (w(20 + 32 + 4), w(20 + 32 + 16 + 4)); if uses & !has != 0 || uses & (1 << 5 | 1 << 16) != 1 << 5 | 1 << 16 || w(0) > 8 || !(7..256).contains(&w(4)) { return None }
    let mut o = *t; for (k, (leaf, sub)) in [(1, 0), (7, 0), (0x8000_0001, 0), (0xd, 1), (0x8000_0007, 0), (0x8000_0008, 0), (7, 1)].into_iter().enumerate() { let c = unsafe { std::arch::x86_64::__cpuid_count(leaf, sub) }; for (r, v) in [c.eax, c.ebx, c.ecx, c.edx].into_iter().enumerate() { let at = 20 + 32 * k + 16 + 4 * r; o[at..at + 4].copy_from_slice(&(w(at) & v).to_le_bytes()) } } Some(o)
}
