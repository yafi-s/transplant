//! The part of a thread's state that AVX-512 code can touch, and access to its memory.

/// Architectural state as an AVX-512 machine would hold it.
#[repr(C, align(64))]
#[derive(Clone, PartialEq)]
pub struct Cpu {
    pub z: [[u8; 64]; 32],
    pub k: [u64; 8],
    /// rax rcx rdx rbx rsp rbp rsi rdi r8..r15 (hardware numbering)
    pub gpr: [u64; 16],
    pub rip: u64,
    pub rflags: u64,
    pub fs_base: u64,
    pub gs_base: u64,
    pub mxcsr: u32,
}

impl Default for Cpu {
    fn default() -> Self {
        Cpu { z: [[0; 64]; 32], k: [0; 8], gpr: [0; 16], rip: 0, rflags: 2, fs_base: 0, gs_base: 0, mxcsr: 0x1f80 }
    }
}

/// The instruction could not complete because this address is not accessible. No state has been changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fault(pub u64);

pub trait Mem {
    fn read(&mut self, addr: u64, buf: &mut [u8]) -> Result<(), Fault>;
    fn write(&mut self, addr: u64, buf: &[u8]) -> Result<(), Fault>;
}

/// Memory of the current process, for tests and for code that runs inside the target.
pub struct Local;
impl Local {
    /// One access of 1, 2, 4 or 8 bytes, as the program's own `mov` would do it. A copy routine may go byte by byte, and then another thread could see
    /// half of a number, or we half of its.
    #[inline(always)]
    unsafe fn get(p: u64, n: usize) -> u64 { let v: u64; match n { 8 => std::arch::asm!("mov {v}, [{p}]", v = out(reg) v, p = in(reg) p, options(nostack, preserves_flags, readonly)), 4 => std::arch::asm!("mov {v:e}, [{p}]", v = out(reg) v, p = in(reg) p, options(nostack, preserves_flags, readonly)),
        2 => std::arch::asm!("movzx {v:e}, word ptr [{p}]", v = out(reg) v, p = in(reg) p, options(nostack, preserves_flags, readonly)), _ => std::arch::asm!("movzx {v:e}, byte ptr [{p}]", v = out(reg) v, p = in(reg) p, options(nostack, preserves_flags, readonly)) } v }
    #[inline(always)]
    unsafe fn put(p: u64, n: usize, v: u64) { match n { 8 => std::arch::asm!("mov [{p}], {v}", v = in(reg) v, p = in(reg) p, options(nostack, preserves_flags)), 4 => std::arch::asm!("mov [{p}], {v:e}", v = in(reg) v, p = in(reg) p, options(nostack, preserves_flags)),
        2 => std::arch::asm!("mov [{p}], {v:x}", v = in(reg) v, p = in(reg) p, options(nostack, preserves_flags)), _ => std::arch::asm!("mov byte ptr [{p}], {v}", v = in(reg_byte) v as u8, p = in(reg) p, options(nostack, preserves_flags)) } }
    /// The next piece of an access of `left` bytes at `p`: all of it if it is as long as a register, else as much as is aligned.
    #[inline(always)]
    fn piece(p: u64, left: usize) -> usize { match left { 1 | 2 | 4 | 8 => left, _ => { let a = 1usize << p.trailing_zeros().min(3); if a <= left { a } else { 1 << left.ilog2() } } } }
}
impl Mem for Local {
    fn read(&mut self, addr: u64, buf: &mut [u8]) -> Result<(), Fault> {
        let mut k = 0; while k < buf.len() { let p = addr.wrapping_add(k as u64); let n = Local::piece(p, buf.len() - k); let v = unsafe { Local::get(p, n) }; buf[k..k + n].copy_from_slice(&v.to_le_bytes()[..n]); k += n } Ok(())
    }
    fn write(&mut self, addr: u64, buf: &[u8]) -> Result<(), Fault> {
        let mut k = 0; while k < buf.len() { let p = addr.wrapping_add(k as u64); let n = Local::piece(p, buf.len() - k); let mut v = [0u8; 8]; v[..n].copy_from_slice(&buf[k..k + n]); unsafe { Local::put(p, n, u64::from_le_bytes(v)) }; k += n } Ok(())
    }
}
