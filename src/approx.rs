//! `rcpps` and `rsqrtps`: the same instruction, other numbers.
//!
//! These instructions return an approximation, and the manuals only bound its error. AMD and Intel use different tables, so a program that is
//! moved between them silently goes on with other numbers, even if both CPUs have every feature it uses. The tables here were measured over
//! every input (`eval/vendor/approx.c`); with them a woken program keeps the approximations of the CPU it was frozen on.
//! The x87 functions (`fsin`, `fpatan` ...) differ too, by one unit in the last place of 64 bits; there is no table for those, so the first use
//! of each is reported instead.
//! (`vrcp14ps` and `vrsqrt14ps` do not have this problem: both vendors return the same.)
use crate::interp::R;
use crate::state::{Cpu, Fault, Mem};
use iced_x86::{Code, Instruction, Mnemonic, OpKind};
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

pub const INTEL: u8 = 1;
pub const AMD: u8 = 2;
/// Whose approximations the program expects. 0: those of this CPU, nothing to do.
static SOURCE: AtomicU8 = AtomicU8::new(0);
pub fn source() -> u8 { SOURCE.load(Relaxed) }
/// The program comes from a CPU of this vendor.
pub fn expect(vendor: u8) { SOURCE.store(if vendor == here() { 0 } else { vendor }, Relaxed) }
/// Use this vendor's tables even on a CPU of that vendor, and 0 for none: for tests that are to give the same everywhere.
pub fn force(vendor: u8) { SOURCE.store(vendor, Relaxed) }
/// The vendor of this CPU.
pub fn here() -> u8 { match &std::arch::x86_64::__cpuid(0).ebx.to_le_bytes() { b"Genu" => INTEL, b"Auth" => AMD, _ => 0 } }
pub fn is(c: Code) -> bool { matches!(c.mnemonic(), Mnemonic::Rcpps | Mnemonic::Rcpss | Mnemonic::Rsqrtps | Mnemonic::Rsqrtss | Mnemonic::Vrcpps | Mnemonic::Vrcpss | Mnemonic::Vrsqrtps | Mnemonic::Vrsqrtss) }

/// Functions of the old floating-point unit whose last bit depends on the vendor (measured, `eval/vendor`).
pub fn inexact(c: Code) -> bool { matches!(c.mnemonic(), Mnemonic::Fsin | Mnemonic::Fcos | Mnemonic::Fsincos | Mnemonic::Fptan | Mnemonic::Fpatan | Mnemonic::F2xm1 | Mnemonic::Fyl2x | Mnemonic::Fyl2xp1) }
/// Offsets in machine code where one of these instructions may stand; whether it does depends on where instructions begin. The x87 functions are
/// only looked for in files of ordinary size: their pattern is so common that in PyTorch's 300 MB it matches 38,000 times for nothing.
pub fn large(n: usize) -> bool { n > 16 << 20 }
pub fn find(b: &[u8]) -> Vec<usize> {
    use std::arch::x86_64::*; let old = !large(b.len()); let mut v = vec![]; let (n, at) = (b.len(), |p: usize, k: usize| if p >= k { b[p - k] } else { 0 });
    let mut look = |p: usize| if b[p] & 0xfe == 0x52 { if at(p, 1) == 0x0f { v.push(p - 1) } else if at(p, 2) == 0xc5 { v.push(p - 2) } else if at(p, 3) == 0xc4 && at(p, 2) & 31 == 1 { v.push(p - 3) } } else if b[p] == 0xd9 && p + 1 < n && matches!(b[p + 1], 0xf0..=0xf3 | 0xf9 | 0xfb | 0xfe | 0xff) { v.push(p) };
    let mut p = 0; while p + 32 <= n { let mut m = unsafe { let x = _mm256_loadu_si256(b.as_ptr().add(p) as *const __m256i); let m = _mm256_cmpeq_epi8(_mm256_and_si256(x, _mm256_set1_epi8(0xfeu8 as i8)), _mm256_set1_epi8(0x52)); _mm256_movemask_epi8(if old { _mm256_or_si256(m, _mm256_cmpeq_epi8(x, _mm256_set1_epi8(0xd9u8 as i8))) } else { m }) } as u32;
        while m != 0 { look(p + m.trailing_zeros() as usize); m &= m - 1 } p += 32 } for p in p..n { look(p) } v
}

/// The table a program from `source` needs: number of entries, and where it lies behind the first one (`tables`).
pub fn table(root: bool) -> (usize, i64) { let v = source() as usize - 1; let t = if root { RSQRT[v] } else { RCP[v] }; (t.len() / 4, t.as_ptr() as i64 - tables() as i64) }
/// Address of the first table, in this process.
pub fn tables() -> u64 { RCP[0].as_ptr() as u64 }

/// Results for equal parts of the inputs from 1 to 2 (`rcp`) or 1 to 4 (`rsqrt`).
static RCP: [&[u8]; 2] = [include_bytes!("approx/intel-rcpps.bin"), include_bytes!("approx/amd-rcpps.bin")];
static RSQRT: [&[u8]; 2] = [include_bytes!("approx/intel-rsqrtps.bin"), include_bytes!("approx/amd-rsqrtps.bin")];
fn look(t: &[u8], k: u32, bits: u32) -> u32 { let n = (t.len() / 4) as u32; let i = (k >> (bits - n.trailing_zeros())) as usize * 4; u32::from_le_bytes([t[i], t[i + 1], t[i + 2], t[i + 3]]) }

pub fn rcp(x: u32, vendor: u8) -> u32 {
    let (s, e, m) = (x & 1 << 31, (x >> 23 & 255) as i32, x & 0x7f_ffff);
    if e == 255 { return if m != 0 { x | 1 << 22 } else { s } } if e == 0 { return s | 0x7f80_0000 }
    let r = look(RCP[vendor as usize - 1], m, 23) as i32 - ((e - 127) << 23); s | if r < 1 << 23 { 0 } else { r as u32 } // tiny results become zero
}
pub fn rsqrt(x: u32, vendor: u8) -> u32 {
    let (s, e, m) = (x & 1 << 31, (x >> 23 & 255) as i32, x & 0x7f_ffff);
    if e == 255 && m != 0 { return x | 1 << 22 } if e == 0 { return s | 0x7f80_0000 } if s != 0 { return 0xffc0_0000 } if e == 255 { return 0 }
    let e = e - 127; (look(RSQRT[vendor as usize - 1], ((e & 1) as u32) << 23 | m, 24) as i32 - ((e >> 1) << 23)) as u32
}

/// Execute one of these instructions as the given vendor's CPU does.
pub fn step(c: &mut Cpu, i: &Instruction, m: &mut dyn Mem, vendor: u8) -> R {
    use Mnemonic::*; let (scalar, root, vex) = match i.mnemonic() { Rcpps => (false, false, false), Rcpss => (true, false, false), Rsqrtps => (false, true, false), Rsqrtss => (true, true, false), Vrcpps => (false, false, true), Vrcpss => (true, false, true), Vrsqrtps => (false, true, true), Vrsqrtss => (true, true, true), _ => return Ok(false) };
    let last = i.op_count() - 1; let d = i.op0_register(); let n = if scalar { 4 } else if d.is_ymm() { 32 } else { 16 }; let mut v = [0u8; 32];
    if i.op_kind(last) == OpKind::Memory { let a = crate::interp::address(c, i); m.read(a, &mut v[..n]).map_err(|Fault(a)| Fault(a))? } else { v[..n].copy_from_slice(&c.z[i.op_register(last).number()][..n]) }
    let mut z = if !vex { c.z[d.number()] } else { let mut z = [0u8; 64]; if scalar { z[..16].copy_from_slice(&c.z[i.op1_register().number()][..16]) } z };
    for k in (0..n).step_by(4) { let x = u32::from_le_bytes([v[k], v[k + 1], v[k + 2], v[k + 3]]); z[k..k + 4].copy_from_slice(&if root { rsqrt(x, vendor) } else { rcp(x, vendor) }.to_le_bytes()) }
    c.z[d.number()] = z; Ok(true)
}
