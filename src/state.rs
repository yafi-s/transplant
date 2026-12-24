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
impl Mem for Local {
    fn read(&mut self, addr: u64, buf: &mut [u8]) -> Result<(), Fault> {
        unsafe { std::ptr::copy_nonoverlapping(addr as *const u8, buf.as_mut_ptr(), buf.len()) };
        Ok(())
    }
    fn write(&mut self, addr: u64, buf: &[u8]) -> Result<(), Fault> {
        unsafe { std::ptr::copy_nonoverlapping(buf.as_ptr(), addr as *mut u8, buf.len()) };
        Ok(())
    }
}
