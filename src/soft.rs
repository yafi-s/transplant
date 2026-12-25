//! The software model, running inside the program it helps.
//!
//! An instruction without an AVX2 translation would otherwise stop the program and wake the supervisor, which costs tens of microseconds.
//! Instead, translated code jumps to `transplant_soft_entry`, which saves the registers in the thread's area, switches to a stack there
//! (the program's stack may have a red zone in use), and calls the same verified model. The code is this very executable, mapped into the
//! target: that needs a static position-independent build, so other builds fall back to trapping.
use crate::interp::{self, Shape};
use crate::state::{Cpu, Fault, Local, Mem};
use crate::xlate::area::*;
use iced_x86::Instruction;
use std::arch::global_asm;

/// What translated code leaves next to itself for each instruction the model is to execute.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Record { pub ins: Instruction, pub shape: Shape }
impl Record {
    pub fn bytes(&self) -> Vec<u8> { let mut b = vec![0u8; std::mem::size_of::<Record>()]; unsafe { (b.as_mut_ptr() as *mut Record).write_unaligned(*self) }; b }
    pub fn from(b: &[u8]) -> Record { assert!(b.len() >= std::mem::size_of::<Record>()); unsafe { (b.as_ptr() as *const Record).read_unaligned() } }
}

global_asm!(
    ".globl transplant_soft_entry", "transplant_soft_entry:",
    "mov gs:[{REC}], rax", "mov rax, gs:[{RAX}]",
    "mov gs:[{G}+0],rax; mov gs:[{G}+8],rcx; mov gs:[{G}+16],rdx; mov gs:[{G}+24],rbx; mov gs:[{G}+32],rsp; mov gs:[{G}+40],rbp; mov gs:[{G}+48],rsi; mov gs:[{G}+56],rdi",
    "mov gs:[{G}+64],r8; mov gs:[{G}+72],r9; mov gs:[{G}+80],r10; mov gs:[{G}+88],r11; mov gs:[{G}+96],r12; mov gs:[{G}+104],r13; mov gs:[{G}+112],r14; mov gs:[{G}+120],r15",
    "mov rsp, gs:[{ME}]; lea rsp, [rsp + {TOP}]; pushfq; pop rax; mov gs:[{FL}], rax; cld; vstmxcsr dword ptr gs:[{MX}]",
    "test byte ptr gs:[{OK}], 1; jz 9f; .byte 0xf3, 0x48, 0x0f, 0xae, 0xc0; mov gs:[{FS}], rax; 9:", // rdfsbase rax
    ".irp i,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15", "vmovdqu ymmword ptr gs:[{Y} + 32*\\i], ymm\\i", ".endr",
    "mov rdi, gs:[{ME}]; call {body}",
    ".irp i,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15", "vmovdqu ymm\\i, ymmword ptr gs:[{Y} + 32*\\i]", ".endr",
    "vldmxcsr dword ptr gs:[{MX}]; mov rax, gs:[{FL}]; push rax; popfq",
    "mov rcx,gs:[{G}+8]; mov rdx,gs:[{G}+16]; mov rbx,gs:[{G}+24]; mov rbp,gs:[{G}+40]; mov rsi,gs:[{G}+48]; mov rdi,gs:[{G}+56]",
    "mov r8,gs:[{G}+64]; mov r9,gs:[{G}+72]; mov r10,gs:[{G}+80]; mov r11,gs:[{G}+88]; mov r12,gs:[{G}+96]; mov r13,gs:[{G}+104]; mov r14,gs:[{G}+112]; mov r15,gs:[{G}+120]",
    "mov rax,gs:[{G}+0]; mov rsp,gs:[{G}+32]; jmp qword ptr gs:[{RET}]", ".globl transplant_soft_stop", "transplant_soft_stop: int3",
    REC = const S_REC, RAX = const S_RAX, G = const S_GPR, ME = const S_SELF, TOP = const SIZE as i64 - 64, FL = const S_FLAGS, MX = const S_MXCSR, Y = const S_YMM, FS = const S_FS, OK = const S_FSOK, RET = const S_RET, body = sym transplant_soft,
);
// The same for a CPU with AVX-512, where only instructions like `rcpps` are left to the model. It is compiled for AVX2 and so touches nothing
// but zmm0-15.
global_asm!(
    ".globl transplant_soft_entry_native", "transplant_soft_entry_native:",
    "mov gs:[{REC}], rax", "mov rax, gs:[{RAX}]",
    "mov gs:[{G}+0],rax; mov gs:[{G}+8],rcx; mov gs:[{G}+16],rdx; mov gs:[{G}+24],rbx; mov gs:[{G}+32],rsp; mov gs:[{G}+40],rbp; mov gs:[{G}+48],rsi; mov gs:[{G}+56],rdi",
    "mov gs:[{G}+64],r8; mov gs:[{G}+72],r9; mov gs:[{G}+80],r10; mov gs:[{G}+88],r11; mov gs:[{G}+96],r12; mov gs:[{G}+104],r13; mov gs:[{G}+112],r14; mov gs:[{G}+120],r15",
    "mov rsp, gs:[{ME}]; lea rsp, [rsp + {TOP}]; pushfq; pop rax; mov gs:[{FL}], rax; cld",
    "test byte ptr gs:[{OK}], 1; jz 9f; .byte 0xf3, 0x48, 0x0f, 0xae, 0xc0; mov gs:[{FS}], rax; 9:",
    ".irp i,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15", "vmovdqu64 zmmword ptr gs:[{Z} + 64*\\i], zmm\\i", ".endr",
    "mov rdi, gs:[{ME}]; call {body}",
    ".irp i,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15", "vmovdqu64 zmm\\i, zmmword ptr gs:[{Z} + 64*\\i]", ".endr",
    "mov rax, gs:[{FL}]; push rax; popfq",
    "mov rcx,gs:[{G}+8]; mov rdx,gs:[{G}+16]; mov rbx,gs:[{G}+24]; mov rbp,gs:[{G}+40]; mov rsi,gs:[{G}+48]; mov rdi,gs:[{G}+56]",
    "mov r8,gs:[{G}+64]; mov r9,gs:[{G}+72]; mov r10,gs:[{G}+80]; mov r11,gs:[{G}+88]; mov r12,gs:[{G}+96]; mov r13,gs:[{G}+104]; mov r14,gs:[{G}+112]; mov r15,gs:[{G}+120]",
    "mov rax,gs:[{G}+0]; mov rsp,gs:[{G}+32]; jmp qword ptr gs:[{RET}]",
    REC = const S_REC, RAX = const S_RAX, G = const S_GPR, ME = const S_SELF, TOP = const SIZE as i64 - 64, FL = const S_FLAGS, Z = const S_ZMM, FS = const S_FS, OK = const S_FSOK, RET = const S_RET, body = sym transplant_soft_native,
);
/// The state the native entry saved.
pub fn saved_native(b: &[u8], c: &mut Cpu) { let q = |o: i64| u64::from_le_bytes(b[o as usize..][..8].try_into().unwrap()); for n in 0..16 { c.z[n].copy_from_slice(&b[S_ZMM as usize + 64 * n..][..64]); c.gpr[n] = q(S_GPR + 8 * n as i64) } c.rflags = q(S_FLAGS); c.fs_base = if q(S_FSOK) & 1 != 0 { q(S_FS) } else { 0 } }
pub const NATIVE_STATE: usize = S_ZMM as usize + 1024;
unsafe extern "C" fn transplant_soft_native(a: *mut u8) {
    let b = std::slice::from_raw_parts_mut(a, NATIVE_STATE); let rec = ((a.add(S_REC as usize) as *const u64).read() as *const Record).read_unaligned(); let mut c = Cpu::default(); saved_native(b, &mut c); c.rip = rec.ins.ip();
    if !matches!(crate::approx::step(&mut c, &rec.ins, &mut Local, rec.shape.approx), Ok(true)) { std::arch::asm!("ud2", options(noreturn)) } let d = rec.ins.op0_register().number(); b[S_ZMM as usize + 64 * d..][..64].copy_from_slice(&c.z[d]);
}
extern "C" { fn transplant_soft_entry_native(); pub fn transplant_soft_entry(); /// where the supervisor lets the model return to when it needs to know that it is done
    fn transplant_soft_stop(); }

/// The state saved by the entry code, together with the slots, as one CPU state.
pub fn saved(b: &[u8], c: &mut Cpu) {
    let q = |o: i64| u64::from_le_bytes(b[o as usize..][..8].try_into().unwrap());
    for n in 0..16 { c.z[n][..32].copy_from_slice(&b[S_YMM as usize + 32 * n..][..32]); if b[V as usize + n] != 0 { c.z[n][32..].copy_from_slice(&b[UP as usize + 32 * n..][..32]) } else { c.z[n][32..].fill(0) } }
    for n in 16..32 { c.z[n].copy_from_slice(&b[HI as usize + 64 * (n - 16)..][..64]); if b[V as usize + n] == 0 { c.z[n][32..].fill(0) } }
    for n in 0..8 { c.k[n] = q(K + 8 * n as i64) } for n in 0..16 { c.gpr[n] = q(S_GPR + 8 * n as i64) } c.rflags = q(S_FLAGS); c.mxcsr = q(S_MXCSR) as u32; c.fs_base = if q(S_FSOK) & 1 != 0 { q(S_FS) } else { 0 };
}
/// May programs read their fs base themselves? Since Linux 5.9, on CPUs that can.
pub fn fs_known() -> bool { static K: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *K.get_or_init(|| unsafe { libc::getauxval(26) } & 2 != 0) }
unsafe extern "C" fn transplant_soft(a: *mut u8) {
    let b = std::slice::from_raw_parts_mut(a, STATE); let rec = ((a.add(S_REC as usize) as *const u64).read() as *const Record).read_unaligned(); let mut c = Cpu::default(); saved(b, &mut c); c.rip = rec.ins.ip();
    if !matches!(interp::step_shaped(&mut c, &rec.ins, &mut Local, rec.shape), Ok(true)) { std::arch::asm!("ud2", options(noreturn)) }
    // Slots are exact afterwards; their validity bytes are set for the same reason as in `pack`.
    for n in 0..16 { b[S_YMM as usize + 32 * n..][..32].copy_from_slice(&c.z[n][..32]); b[UP as usize + 32 * n..][..32].copy_from_slice(&c.z[n][32..]) } for n in 16..32 { b[HI as usize + 64 * (n - 16)..][..64].copy_from_slice(&c.z[n]) } b[V as usize..][..32].fill(1);
    let mut w = |o: i64, v: u64| b[o as usize..][..8].copy_from_slice(&v.to_le_bytes()); for n in 0..8 { w(K + 8 * n as i64, c.k[n]) } for n in 0..16 { w(S_GPR + 8 * n as i64, c.gpr[n]) } w(S_FLAGS, c.rflags); b[S_MXCSR as usize..][..4].copy_from_slice(&c.mxcsr.to_le_bytes());
}

/// Can the model run this instruction from inside the program? Not if it does not know it, or if it addresses thread-local storage and there is
/// no way to find out where that is.
pub fn covers(i: &Instruction) -> bool {
    struct Zeros; impl Mem for Zeros { fn read(&mut self, _: u64, b: &mut [u8]) -> Result<(), Fault> { b.fill(0); Ok(()) } fn write(&mut self, _: u64, _: &[u8]) -> Result<(), Fault> { Ok(()) } }
    (i.segment_prefix() == iced_x86::Register::None || i.segment_prefix() == iced_x86::Register::FS && fs_known()) && matches!(interp::step(&mut Cpu::default(), i, &mut Zeros), Ok(true))
}

/// This executable as it must look in memory at a chosen address.
pub struct Blob { file: &'static [u8], pub len: usize, entry: u64 }
impl Blob {
    /// `None` unless this is a static position-independent executable.
    pub fn new() -> Option<Blob> {
        let file = Some(crate::cache::myself()).filter(|f| f.len() > 64)?; let me = std::fs::read_link("/proc/self/exe").ok()?; let base = crate::elf::maps(std::process::id() as i32).ok()?.iter().find(|m| m.off == 0 && std::path::Path::new(&m.name) == me).map(|m| m.start)?;
        let b = Blob { len: 0, entry: transplant_soft_entry as *const () as u64 - base, file }; if b.u16(16) != 3 || b.phdrs().any(|p| p.0 == 3) { return None } let len = b.phdrs().filter(|p| p.0 == 1).map(|p| p.2 + p.4).max()? as usize; Some(Blob { len: (len + 4095) & !4095, ..b })
    }
    fn u16(&self, o: usize) -> u16 { u16::from_le_bytes(self.file[o..o + 2].try_into().unwrap()) }
    fn u64(&self, o: usize) -> u64 { u64::from_le_bytes(self.file[o..o + 8].try_into().unwrap()) }
    /// (type, file offset, address, size in the file, size in memory)
    fn phdrs(&self) -> impl Iterator<Item = (u32, u64, u64, u64, u64)> + '_ { let (o, s, n) = (self.u64(32) as usize, self.u16(54) as usize, self.u16(56) as usize); (0..n).map(move |i| { let p = o + i * s; (u32::from_le_bytes(self.file[p..p + 4].try_into().unwrap()), self.u64(p + 8), self.u64(p + 16), self.u64(p + 32), self.u64(p + 40)) }) }
    /// How far behind the entry point the breakpoint is.
    pub fn stop() -> u64 { transplant_soft_stop as *const () as u64 - transplant_soft_entry as *const () as u64 }
    /// How far behind the entry point the one for this CPU is.
    pub fn door() -> u64 { if crate::native() { (transplant_soft_entry_native as *const () as u64).wrapping_sub(transplant_soft_entry as *const () as u64) } else { 0 } }
    /// How far behind the entry point the tables of `approx` are.
    pub fn tables() -> u64 { crate::approx::tables().wrapping_sub(transplant_soft_entry as *const () as u64) }
    /// The image for address `at`, and the address of the entry point in it.
    pub fn image(&self, at: u64) -> (Vec<u8>, u64) {
        let mut m = vec![0u8; self.len]; for (t, off, va, fs, _) in self.phdrs() { if t == 1 { m[va as usize..(va + fs) as usize].copy_from_slice(&self.file[off as usize..(off + fs) as usize]) } }
        let mut tag = HashMapish::default(); if let Some(d) = self.phdrs().find(|p| p.0 == 2) { for i in 0..d.3 / 16 { let o = (d.1 + i * 16) as usize; tag.0.push((self.u64(o), self.u64(o + 8))) } }
        let rd = |m: &[u8], o: u64| u64::from_le_bytes(m[o as usize..][..8].try_into().unwrap()); let mut fix = |m: &mut Vec<u8>, o: u64, v: u64| m[o as usize..][..8].copy_from_slice(&v.to_le_bytes());
        if let (Some(r), Some(n)) = (tag.get(7), tag.get(8)) { for i in 0..n / 24 { let e = r + i * 24; let (o, k, a) = (rd(&m, e), rd(&m, e + 8), rd(&m, e + 16)); if k as u32 == 8 { fix(&mut m, o, at.wrapping_add(a)) } } }
        if let (Some(r), Some(n)) = (tag.get(36), tag.get(35)) { let mut w = 0u64; for i in 0..n / 8 { let e = rd(&m, r + i * 8); let mut add = |m: &mut Vec<u8>, o: u64| { let v = rd(m, o); fix(m, o, at.wrapping_add(v)) }; if e & 1 == 0 { add(&mut m, e); w = e + 8 } else { for b in 0..63 { if e >> (b + 1) & 1 != 0 { add(&mut m, w + 8 * b) } } w += 63 * 8 } } }
        (m, at + self.entry)
    }
}
#[derive(Default)] struct HashMapish(Vec<(u64, u64)>);
impl HashMapish { fn get(&self, k: u64) -> Option<u64> { self.0.iter().find(|x| x.0 == k).map(|x| x.1) } }
