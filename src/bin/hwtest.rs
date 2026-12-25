//! Compare the software model with a real AVX-512 CPU, one instruction form at a time, on random inputs.
//! usage: hwtest [cases-per-form] [name-filter]    prints one JSON line per instruction form
//! With HWTEST_FAULTS=1, memory operands are placed across an inaccessible page: hardware and model must agree on which accesses fault.
//! HWTEST_SEED=n selects other random inputs.
use iced_x86::*;
use std::arch::global_asm;
use std::collections::BTreeMap;
use transplant::{interp, needs_avx512, state::*};

global_asm!(
    ".globl run_native", "run_native:",
    "push rbx; push rbp; push r12; push r13; push r14; push r15; push rdi; push rsi",
    "mov rax, rsp; mov [rip + SAVED_RSP], rax; mov [rip + SAVED_CPU], rdi; mov [rip + TARGET], rsi",
    "stmxcsr [rip + SAVED_MXCSR]", "ldmxcsr [rdi + {MX}]",
    ".irp i,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31", "vmovups zmm\\i, [rdi + 64*\\i]", ".endr",
    ".irp i,0,1,2,3,4,5,6,7", "kmovq k\\i, [rdi + {K} + 8*\\i]", ".endr",
    "push qword ptr [rdi + {FL}]; popfq",
    "mov rax,[rdi+{G}+0]; mov rcx,[rdi+{G}+8]; mov rdx,[rdi+{G}+16]; mov rbx,[rdi+{G}+24]; mov rbp,[rdi+{G}+40]; mov rsi,[rdi+{G}+48]",
    "mov r8,[rdi+{G}+64]; mov r9,[rdi+{G}+72]; mov r10,[rdi+{G}+80]; mov r11,[rdi+{G}+88]; mov r12,[rdi+{G}+96]; mov r13,[rdi+{G}+104]; mov r14,[rdi+{G}+112]; mov r15,[rdi+{G}+120]",
    "mov rdi,[rdi+{G}+56]",
    "jmp qword ptr [rip + TARGET]",
    ".globl native_done", "native_done:",
    "mov [rip + TMP], rdi; mov rdi, [rip + SAVED_CPU]",
    "mov [rdi+{G}+0],rax; mov [rdi+{G}+8],rcx; mov [rdi+{G}+16],rdx; mov [rdi+{G}+24],rbx; mov [rdi+{G}+40],rbp; mov [rdi+{G}+48],rsi",
    "mov [rdi+{G}+64],r8; mov [rdi+{G}+72],r9; mov [rdi+{G}+80],r10; mov [rdi+{G}+88],r11; mov [rdi+{G}+96],r12; mov [rdi+{G}+104],r13; mov [rdi+{G}+112],r14; mov [rdi+{G}+120],r15",
    "mov rax, [rip + TMP]; mov [rdi+{G}+56], rax", "pushfq; pop qword ptr [rdi + {FL}]",
    ".irp i,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31", "vmovups [rdi + 64*\\i], zmm\\i", ".endr",
    ".irp i,0,1,2,3,4,5,6,7", "kmovq [rdi + {K} + 8*\\i], k\\i", ".endr",
    "stmxcsr [rdi + {MX}]", "ldmxcsr [rip + SAVED_MXCSR]", "vzeroupper",
    "pop rsi; pop rdi; pop r15; pop r14; pop r13; pop r12; pop rbp; pop rbx; ret",
    ".bss", ".balign 8", "SAVED_RSP: .quad 0", "SAVED_CPU: .quad 0", "TARGET: .quad 0", "TMP: .quad 0", "SAVED_MXCSR: .quad 0", ".text",
    K = const std::mem::offset_of!(Cpu, k), G = const std::mem::offset_of!(Cpu, gpr), FL = const std::mem::offset_of!(Cpu, rflags), MX = const std::mem::offset_of!(Cpu, mxcsr),
);
extern "C" { fn run_native(cpu: *mut Cpu, code: *const u8); fn native_done(); }

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0.wrapping_mul(0x2545F4914F6CDD1D) }
    fn below(&mut self, n: u64) -> u64 { (self.next() >> 11) % n }
    /// 64 bytes that exercise corner cases: special floats, small integers, saturation edges, raw bits.
    fn vector(&mut self) -> [u8; 64] {
        let mut v = [0u8; 64];
        const S32: [u32; 18] = [0, 0x8000_0000, 1, 0x007f_ffff, 0x0080_0000, 0x3f80_0000, 0xbf80_0000, 0x7f7f_ffff, 0x7f80_0000, 0xff80_0000, 0x7fc0_0001, 0xffc1_2345, 0x7f80_0001, 0x3f00_0000, 0x4b00_0001, 0x4f00_0000, 0xcf00_0000, 0x4f80_0000];
        const S64: [u64; 16] = [0, 1 << 63, 1, 0x000f_ffff_ffff_ffff, 0x0010_0000_0000_0000, 0x3ff0_0000_0000_0000, 0xbff0_0000_0000_0000, 0x7fef_ffff_ffff_ffff, 0x7ff0_0000_0000_0000, 0xfff0_0000_0000_0000, 0x7ff8_0000_0000_0001, 0x7ff0_0000_0000_0001, 0x43e0_0000_0000_0000, 0xc3e0_0000_0000_0000, 0x43f0_0000_0000_0000, 0x3fe0_0000_0000_0000];
        match self.below(10) {
            0 => for c in v.chunks_mut(4) { let x = if self.below(2) == 0 { S32[self.below(18) as usize] } else { f32::to_bits((self.next() as i32 as f32) / 65536.0) }; c.copy_from_slice(&x.to_le_bytes()) },
            1 => for c in v.chunks_mut(8) { let x = if self.below(2) == 0 { S64[self.below(16) as usize] } else { f64::to_bits((self.next() as i64 as f64) / 4294967296.0) }; c.copy_from_slice(&x.to_le_bytes()) },
            2 => for c in v.chunks_mut(4) { c.copy_from_slice(&((self.below(97) as i32) - 32).to_le_bytes()) },
            3 => for c in v.chunks_mut(8) { c.copy_from_slice(&((self.below(97) as i64) - 32).to_le_bytes()) },
            4 => for c in v.chunks_mut(4) { let e = 64 + self.below(128) as u32; c.copy_from_slice(&((e << 23) | (self.next() as u32 & 0x807f_ffff)).to_le_bytes()) },
            5 => { let a = self.next().to_le_bytes(); for (i, b) in v.iter_mut().enumerate() { *b = if self.below(3) == 0 { a[i & 3] } else { self.next() as u8 } } }
            // Quarter-integers (rounding ties, useful scale factors), then sums of a few powers of two (denormals, ties at any precision).
            6 => for c in v.chunks_mut(4) { c.copy_from_slice(&((self.below(1601) as f32 - 800.0) / 4.0).to_le_bytes()) },
            7 => for c in v.chunks_mut(8) { c.copy_from_slice(&((self.below(9601) as f64 - 4800.0) / 4.0).to_le_bytes()) },
            8 => { let w = 4 << self.below(2); for c in v.chunks_mut(w) { let mut x = 0u64; for _ in 0..1 + self.below(3) { x = x.wrapping_add(1 << self.below(w as u64 * 8)) } if self.below(3) == 0 { x = x.wrapping_neg() } c.copy_from_slice(&x.to_le_bytes()[..w]) } }
            _ => for c in v.chunks_mut(8) { c.copy_from_slice(&self.next().to_le_bytes()) },
        }
        v
    }
}

/// Build one concrete instruction of this form with random operands. `None` if the form is out of scope.
fn build(code: Code, r: &mut Rng) -> Option<Instruction> {
    let oc = code.op_code();
    if !oc.is_instruction() || !oc.mode64() { return None; }
    let mut i = Instruction::default(); i.set_code(code); let mut has_mem = false; let zmm = |r: &mut Rng, b: Register| b + r.below(32) as u32;
    let mut index = None;
    let gprs = [0u32, 2, 3, 5, 8, 9, 10, 11, 12, 13, 14, 15];
    for n in 0..oc.op_count() {
        use OpCodeOperandKind::*;
        let k = oc.op_kind(n); let rm_mem = r.below(3) == 0;
        let mut set_mem = |i: &mut Instruction| { has_mem = true; i.set_op_kind(n, OpKind::Memory); i.set_memory_base(Register::RSI); i.set_memory_displ_size(8); i.set_memory_displacement64(0); };
        let reg = |i: &mut Instruction, x: Register| { i.set_op_kind(n, OpKind::Register); i.set_op_register(n, x); };
        match k {
            xmm_or_mem if !rm_mem => { let x = zmm(r, Register::XMM0); reg(&mut i, x) } ymm_or_mem if !rm_mem => { let x = zmm(r, Register::YMM0); reg(&mut i, x) } zmm_or_mem if !rm_mem => { let x = zmm(r, Register::ZMM0); reg(&mut i, x) }
            k_or_mem if !rm_mem => { let x = Register::K0 + r.below(8) as u32; reg(&mut i, x) }
            r32_or_mem if !rm_mem => { let x = Register::EAX + gprs[r.below(12) as usize]; reg(&mut i, x) } r64_or_mem if !rm_mem => { let x = Register::RAX + gprs[r.below(12) as usize]; reg(&mut i, x) }
            xmm_or_mem | ymm_or_mem | zmm_or_mem | k_or_mem | r32_or_mem | r64_or_mem | OpCodeOperandKind::mem => set_mem(&mut i),
            xmm_reg | xmm_rm | xmm_vvvv => { let x = zmm(r, Register::XMM0); reg(&mut i, x) } ymm_reg | ymm_rm | ymm_vvvv => { let x = zmm(r, Register::YMM0); reg(&mut i, x) } zmm_reg | zmm_rm | zmm_vvvv => { let x = zmm(r, Register::ZMM0); reg(&mut i, x) }
            k_reg | k_rm | k_vvvv => { let x = Register::K0 + r.below(8) as u32; reg(&mut i, x) }
            r32_reg | r32_rm => { let x = Register::EAX + gprs[r.below(12) as usize]; reg(&mut i, x) } r64_reg | r64_rm => { let x = Register::RAX + gprs[r.below(12) as usize]; reg(&mut i, x) }
            r32_or_mem_mpx => return Option::None,
            mem_vsib32x | mem_vsib64x | mem_vsib32y | mem_vsib64y | mem_vsib32z | mem_vsib64z => {
                let b = match k { mem_vsib32x | mem_vsib64x => Register::XMM0, mem_vsib32y | mem_vsib64y => Register::YMM0, _ => Register::ZMM0 };
                // A gather whose destination is its own index register is undefined.
                let mut x = r.below(32) as u32; if n > 0 && i.op0_register().is_vector_register() && i.op0_register().number() as u32 == x { x = (x + 1) % 32 }
                set_mem(&mut i); i.set_memory_index(b + x); i.set_memory_index_scale(1 << r.below(4)); index = Some(b + x);
            }
            kp1_reg => { let x = Register::K0 + 2 * r.below(4) as u32; reg(&mut i, x) }
            imm8 => { i.set_op_kind(n, OpKind::Immediate8); i.set_immediate8((r.next() & if r.below(3) == 0 { 15 } else { 255 }) as u8) }
            _ => return Option::None, // register lists and tile forms
        }
    }
    if oc.can_use_op_mask_register() && (oc.require_op_mask_register() || r.below(3) != 0) { i.set_op_mask(Register::K1 + r.below(7) as u32); if oc.can_use_zeroing_masking() && !mem_dest(&i) && r.below(2) == 0 { i.set_zeroing_masking(true) } }
    // Other addressing modes: scaled index, displacement, 32-bit address. The caller sets rsi so that the address stays the same.
    if has_mem && r.below(2) == 0 {
        if index.is_none() && r.below(2) == 0 { i.set_memory_index(Register::RDI); i.set_memory_index_scale(1 << r.below(4)) }
        i.set_memory_displacement64((r.next() as i32 >> (8 + 8 * r.below(3))) as i64 as u64);
        if r.below(3) == 0 { i.set_memory_base(Register::ESI); i.set_memory_displ_size(4); i.set_memory_displacement64(i.memory_displacement64() & 0xffff_ffff); if i.memory_index() == Register::RDI { i.set_memory_index(Register::EDI) } }
    }
    if has_mem { if oc.can_broadcast() && r.below(2) == 0 { i.set_is_broadcast(true) } } else if oc.can_use_rounding_control() && r.below(4) == 0 {
        i.set_rounding_control([RoundingControl::RoundToNearest, RoundingControl::RoundDown, RoundingControl::RoundUp, RoundingControl::RoundTowardZero][r.below(4) as usize]);
    } else if oc.can_suppress_all_exceptions() && !oc.can_use_rounding_control() && r.below(4) == 0 { i.set_suppress_all_exceptions(true) }
    Some(i)
}
fn mem_dest(i: &Instruction) -> bool { i.op0_kind() == OpKind::Memory }

/// Accessible memory `[lo, hi)`; everything else faults, as it does for the native run.
struct Window { lo: u64, hi: u64 }
impl Window { fn ok(&self, a: u64, n: usize) -> Result<(), Fault> { if a >= self.lo && a <= self.hi && n as u64 <= self.hi - a { Ok(()) } else { Err(Fault(a)) } } }
impl Mem for Window {
    fn read(&mut self, a: u64, b: &mut [u8]) -> Result<(), Fault> { self.ok(a, b.len())?; Local.read(a, b) }
    fn write(&mut self, a: u64, b: &[u8]) -> Result<(), Fault> { self.ok(a, b.len())?; Local.write(a, b) }
}

/// Is every extension this form needs listed in /proc/cpuinfo? Only then may an illegal-instruction signal count as "cpu-lacks-it".
fn cpu_has(code: Code, flags: &[String]) -> bool {
    code.cpuid_features().iter().all(|f| { let f = format!("{f:?}").to_lowercase().replace('_', ""); flags.iter().any(|x| *x == f) })
}

fn main() {
    let seed: u64 = std::env::var("HWTEST_SEED").ok().and_then(|x| x.parse().ok()).unwrap_or(0);
    let faults = std::env::var("HWTEST_FAULTS").is_ok_and(|x| x == "1");
    let flags: Vec<String> = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default().lines().find(|l| l.starts_with("flags")).unwrap_or("").split_whitespace().map(|x| x.replace('_', "")).collect();
    let n: u64 = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(400); let filt = std::env::args().nth(2).unwrap_or_default().to_lowercase();
    let native = std::is_x86_feature_detected!("avx512f") && std::is_x86_feature_detected!("avx512bw") && std::is_x86_feature_detected!("avx512dq") && std::is_x86_feature_detected!("avx512vl");
    let page = unsafe { libc::mmap(std::ptr::null_mut(), 8192, 7, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_32BIT, -1, 0) as *mut u8 };
    // Two usable pages between two inaccessible ones, below 4 GiB so that 32-bit addressing reaches them. The operand normally sits in the middle.
    let area = unsafe { libc::mmap(std::ptr::null_mut(), 16384, 3, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_32BIT, -1, 0) as *mut u8 }; assert!(area as isize != -1);
    unsafe { libc::mprotect(area as _, 4096, 0); libc::mprotect(area.add(12288) as _, 4096, 0); }
    let (lo, hi) = (area as u64 + 4096, area as u64 + 12288); let usable = lo as *mut [u8; 8192]; let mut win = Window { lo, hi };
    const GS_BASE: u64 = 0x1234_5678; unsafe { libc::syscall(libc::SYS_arch_prctl, 0x1001, GS_BASE) }; // ARCH_SET_GS
    let get = || unsafe { usable.read_volatile() }; let set = |v: &[u8; 8192]| unsafe { usable.write_volatile(*v) };
    let mut tot: BTreeMap<&str, u64> = BTreeMap::new(); let mut jit = std::env::var("HWTEST_JIT").is_ok_and(|x| x == "1").then(Jit::new);
    for code in Code::values() {
        if !needs_avx512(code) || !format!("{code:?}").to_lowercase().contains(&filt) { continue; }
        let feats: Vec<String> = code.cpuid_features().iter().map(|f| format!("{f:?}")).collect();
        let mut r = Rng((0x9E37_79B9_7F4A_7C15 ^ (code as u64) << 20 ^ seed.wrapping_mul(0xD6E8_FEB8_6659_FD93)) | 1); let (mut ran, mut bad, mut unsup, mut noenc) = (0u64, 0u64, 0u64, 0u64); let mut first = String::new(); let mut illegal = false; let (mut flagbad, mut early) = (0u64, 0u64); let (mut slow, mut rewound, mut declined) = (0u64, 0u64, 0u64); let mut dig = 0xcbf29ce484222325u64;
        for _ in 0..n {
            let Some(mut ins) = build(code, &mut r) else { noenc += 1; break }; let mem = ins.op_kinds().any(|k| k == OpKind::Memory); if faults && !mem { continue }
            let vsib = ins.memory_index().is_vector_register();
            let mut mem0 = [0u8; 8192]; if mem { for part in if faults { [0..256, 7936..8192] } else { [3584..4096, 4096..4608] } { for c in mem0[part].chunks_mut(64) { c.copy_from_slice(&r.vector()) } } }
            let aligned = format!("{code:?}").to_lowercase(); let aligned = ["movdqa", "movap", "movnt"].iter().any(|x| aligned.contains(x));
            let addr = if !faults { lo + 4096 } else { let d = if aligned { 0 } else { r.below(65) & (!0 << r.below(5)) }; if r.below(2) == 0 { hi - d } else { lo - if aligned { 64 } else { d } } };
            // Some operands are relative to the instruction pointer, to GS, or have no base register.
            let gs = mem && r.below(8) == 0; if gs { ins.set_segment_prefix(Register::GS) }
            if mem && !gs && r.below(12) == 0 { ins.set_memory_base(if vsib { Register::None } else { Register::RIP }); if !vsib { ins.set_memory_index(Register::None); ins.set_memory_index_scale(1) } ins.set_memory_displ_size(8); ins.set_memory_displacement64(addr) }
            let mut enc = Encoder::new(64); if let Err(e) = enc.encode(&ins, page as u64) { if noenc == 0 { eprintln!("{code:?}: {e}") } noenc += 1; continue }
            let bytes = enc.take_buffer(); ins = Decoder::with_ip(64, &bytes, page as u64, DecoderOptions::NONE).decode();
            let mut c = Cpu::default(); for z in c.z.iter_mut() { *z = r.vector() } for k in c.k.iter_mut() { *k = match r.below(8) { 0 | 1 => !0, 2 => r.next() & r.next(), 3 => 0, 4 => 1 << r.below(64), 5 => r.next() >> r.below(64), _ => r.next() } } for g in c.gpr.iter_mut() { *g = if r.below(3) == 0 { r.below(100) } else { r.next() } }
            let mut off = ins.memory_displacement64(); if mem && !vsib && ins.memory_index() != Register::None { off = off.wrapping_add(c.gpr[7].wrapping_mul(ins.memory_index_scale() as u64)) }
            // Indices of gathers and scatters: small, sometimes overlapping, in both directions.
            if vsib { let z = &mut c.z[ins.memory_index().number()]; let wide = matches!(ins.memory_index_scale(), 1 | 2); let q = matches!(code.op_code().op_kind(if mem_dest(&ins) { 0 } else { 1 }), OpCodeOperandKind::mem_vsib64x | OpCodeOperandKind::mem_vsib64y | OpCodeOperandKind::mem_vsib64z);
                let e = |r: &mut Rng| r.below(if wide { 128 } else { 33 }) as i64 - if wide { 64 } else { 16 };
                if q { for x in z.chunks_mut(8) { x.copy_from_slice(&e(&mut r).to_le_bytes()) } } else { for x in z.chunks_mut(4) { x.copy_from_slice(&(e(&mut r) as i32).to_le_bytes()) } } }
            c.gs_base = GS_BASE; if gs { off = off.wrapping_add(GS_BASE) }
            c.gpr[6] = addr.wrapping_sub(off); if ins.memory_base() == Register::ESI { c.gpr[6] = c.gpr[6] & 0xffff_ffff | r.next() << 32 }
            c.rflags = 0x202 | (r.next() & 0x8d5); c.mxcsr = 0x1f80 | if r.below(4) == 0 { (r.below(4) as u32) << 13 } else { 0 } | [0, 0, 0, 0x40, 0x8000, 0x8040][r.below(6) as usize];
            c.mxcsr |= if r.below(2) == 0 { 0 } else { r.next() as u32 & 0x3f }; // exception flags only accumulate
            let start = c.clone(); let mut soft = c.clone(); if mem { set(&mem0) }
            let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| interp::step(&mut soft, &ins, &mut win)));
            let softmem = if mem { let v = get(); set(&mem0); v } else { mem0 }; let mut soft_fault = false;
            match done { Ok(Ok(true)) => {} Ok(Err(_)) => { soft_fault = true; if soft != start { bad += 1; first = format!("{ins}: the model faulted after changing state") } } _ => { unsup += 1; if matches!(done, Ok(Ok(false))) && soft != start { eprintln!("{ins}: declined after changing state") } if first.is_empty() { first = format!("{ins}") } continue } }
            for b in soft.z.iter().flatten().copied().chain(soft.k.iter().flat_map(|x| x.to_le_bytes())) { dig = (dig ^ b as u64).wrapping_mul(0x100000001b3) }
            if jit.is_none() && !native { ran += 1; continue }
            if let Some(j) = &mut jit {
                if gs { continue } // programs that use gs themselves are not translated
                match j.run(&mut c, &ins, page as u64) { None => { slow += 1; continue } Some(libc::SIGILL) => { declined += 1; if mem { set(&mem0) } continue } Some(0) => {} Some(_) => { rewound += 1; if !soft_fault && ins.op_mask() == Register::None && !vsib { bad += 1; if bad == 1 { first = format!("{ins}: the translation faulted") } } if mem { set(&mem0) } continue } }
                if soft_fault { bad += 1; if bad == 1 { first = format!("{ins}: the translation should have faulted") } continue }
            } else {
            unsafe {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), page, bytes.len()); let j = page.add(bytes.len()); *(j as *mut [u8; 6]) = [0xff, 0x25, 0, 0, 0, 0]; (j.add(6) as *mut u64).write_unaligned(native_done as *const () as usize as u64);
                let sig = guarded(&mut c, page);
                if sig == libc::SIGILL && !cpu_has(code, &flags) { illegal = true; break }
                if (sig != 0) != soft_fault { ran += 1; bad += 1; if bad == 1 { first = format!("{ins} mask={:x} operand at {} | hw signal {sig}, model fault {soft_fault}", start.k[ins.op_mask().number() & 7], if addr > lo + 4096 { format!("end-{}", hi - addr) } else { format!("start{:+}", addr as i64 - lo as i64) }) } continue }
                if sig != 0 {
                    // Both faulted: neither may have stored anything, except scatters, which complete element by element.
                    ran += 1; if unsafe { (&raw const MX_AT).read() } != start.mxcsr { early += 1 } let (h, m) = (get() != mem0, softmem != mem0);
                    if (h || m) && !(vsib && mem_dest(&ins)) { bad += 1; if bad == 1 { first = format!("{ins} mask={:x} | stored before faulting: hw {h}, model {m}", start.k[ins.op_mask().number() & 7]) } }
                    continue
                }
            } }
            let hwmem = if mem { get() } else { mem0 };
            ran += 1; c.rip = 0; soft.rip = 0; c.gpr[4] = 0; soft.gpr[4] = 0; c.rflags &= 0x8d5; soft.rflags &= 0x8d5;
            // Exception flags that differ while everything else agrees are counted on their own.
            let keep = (c.mxcsr, soft.mxcsr); if (keep.0 ^ keep.1) & !0x3f == 0 && keep.0 != keep.1 { soft.mxcsr = keep.0; if c == soft && hwmem == softmem { flagbad += 1; soft.mxcsr = keep.1; if flagbad == 1 && bad == 0 { first = diff(&ins, &start, &c, &soft, false) } continue } soft.mxcsr = keep.1 }
            if c != soft || hwmem != softmem { bad += 1; if first.is_empty() || bad == 1 { first = diff(&ins, &start, &c, &soft, hwmem != softmem) } }
        }
        let st = if jit.is_some() && slow > 0 && ran == 0 && bad == 0 { "software" } else if jit.is_some() && bad > 0 { "WRONG" } else if illegal { "cpu-lacks-it" } else if noenc > 0 && ran == 0 && unsup == 0 { "not-built" } else if unsup > 0 { "unsupported" } else if ran == 0 { "no-memory-form" } else if bad > 0 { "WRONG" } else if flagbad > 0 { "FLAGS" } else if native || jit.is_some() { "ok" } else { "runs" }; let _ = rewound;
        *tot.entry(st).or_default() += 1;
        println!("{{\"form\":\"{code:?}\",\"features\":\"{}\",\"status\":\"{st}\",\"ran\":{ran},\"unencodable\":{noenc},\"bad\":{bad},\"flagbad\":{flagbad},\"flags_despite_fault\":{early},\"software\":{slow},\"rewound\":{rewound},\"declined\":{declined},\"digest\":\"{dig:x}\",\"first\":{:?}}}", feats.join("+"), first);
    }
    eprintln!("native={native} seed={seed} {tot:?}");
}
fn diff(i: &Instruction, s: &Cpu, hw: &Cpu, sw: &Cpu, m: bool) -> String {
    let h = |b: &[u8; 64]| b.chunks(8).rev().map(|c| format!("{:016x}", u64::from_le_bytes(c.try_into().unwrap()))).collect::<Vec<_>>().join("_"); let mut o = format!("{i} mxcsr={:x}", s.mxcsr);
    for r in i.op_kinds().zip(0..).filter(|x| x.0 == OpKind::Register).map(|x| i.op_register(x.1)) { if r.is_vector_register() { o += &format!(" | in {r:?}={}", h(&s.z[r.number()])) } else if r.is_k() { o += &format!(" | in {r:?}={:x}", s.k[r.number()]) } }
    if i.op_mask() != Register::None { o += &format!(" | mask={:x}", s.k[i.op_mask().number()]) }
    for n in 0..32 { if hw.z[n] != sw.z[n] { o += &format!(" | z{n} hw={} sw={}", h(&hw.z[n]), h(&sw.z[n])); break } } for n in 0..8 { if hw.k[n] != sw.k[n] { o += &format!(" | k{n} hw={:x} sw={:x}", hw.k[n], sw.k[n]) } }
    for n in 0..16 { if hw.gpr[n] != sw.gpr[n] { o += &format!(" | g{n} hw={:x} sw={:x}", hw.gpr[n], sw.gpr[n]) } } if hw.rflags != sw.rflags { o += &format!(" | flags hw={:x} sw={:x}", hw.rflags, sw.rflags) } if hw.mxcsr != sw.mxcsr { o += &format!(" | mxcsr hw={:x} sw={:x}", hw.mxcsr, sw.mxcsr) } if m { o += " | memory differs" } o
}

// ---- survive an instruction this CPU does not have ----
extern "C" { fn sigsetjmp_shim(b: *mut u64) -> i32; }
global_asm!(".globl sigsetjmp_shim", "sigsetjmp_shim:", "mov [rdi],rbx; mov [rdi+8],rbp; mov [rdi+16],r12; mov [rdi+24],r13; mov [rdi+32],r14; mov [rdi+40],r15; lea rdx,[rsp+8]; mov [rdi+48],rdx; mov rdx,[rsp]; mov [rdi+56],rdx; xor eax,eax; ret");
static mut JB: [u64; 8] = [0; 8]; static mut SIG: i32 = 0; static mut MX_AT: u32 = 0; // MXCSR when the signal came
extern "C" fn on_ill(sig: i32, _: *mut libc::siginfo_t, u: *mut libc::c_void) {
    unsafe { SIG = sig; MX_AT = *(*((&raw const (*(u as *mut libc::ucontext_t)).uc_mcontext as *const u8).add(23 * 8) as *const *const u32)).add(6); let g = &mut (*(u as *mut libc::ucontext_t)).uc_mcontext.gregs; let j = &raw const JB; let j = &*j;
        for (r, v) in [(libc::REG_RBX, 0), (libc::REG_RBP, 1), (libc::REG_R12, 2), (libc::REG_R13, 3), (libc::REG_R14, 4), (libc::REG_R15, 5), (libc::REG_RSP, 6), (libc::REG_RIP, 7)] { g[r as usize] = j[v] as i64 } g[libc::REG_RAX as usize] = 1; }
}
unsafe fn install() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| { let mut a: libc::sigaction = std::mem::zeroed(); a.sa_sigaction = on_ill as extern "C" fn(i32, *mut libc::siginfo_t, *mut libc::c_void) as usize; a.sa_flags = libc::SA_SIGINFO | libc::SA_NODEFER; for s in [libc::SIGILL, libc::SIGSEGV, libc::SIGBUS, libc::SIGFPE] { libc::sigaction(s, &a, std::ptr::null_mut()); } });
}
/// Run the code at `page`; 0, or the signal that stopped it.
#[inline(never)]
unsafe fn guarded(c: &mut Cpu, page: *const u8) -> i32 {
    install();
    if sigsetjmp_shim(&raw mut JB as *mut u64) != 0 { let mx = 0x1f80u32; std::arch::asm!("ldmxcsr [{}]", in(reg) &mx); return (&raw const SIG).read_volatile() }
    run_native(c, page); 0
}

// ---- run the AVX2 translation of one instruction on this CPU ----
global_asm!(
    ".globl run_avx2", "run_avx2:",
    "push rbx; push rbp; push r12; push r13; push r14; push r15; push rdi; push rsi",
    "mov [rip + SAVED_CPU], rdi; mov [rip + TARGET], rsi; stmxcsr [rip + SAVED_MXCSR]", "ldmxcsr [rdi + {MX}]",
    ".irp i,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15", "vmovups ymm\\i, [rdi + 64*\\i]", ".endr", "push qword ptr [rdi + {FL}]; popfq",
    "mov rax,[rdi+{G}+0]; mov rcx,[rdi+{G}+8]; mov rdx,[rdi+{G}+16]; mov rbx,[rdi+{G}+24]; mov rbp,[rdi+{G}+40]; mov rsi,[rdi+{G}+48]",
    "mov r8,[rdi+{G}+64]; mov r9,[rdi+{G}+72]; mov r10,[rdi+{G}+80]; mov r11,[rdi+{G}+88]; mov r12,[rdi+{G}+96]; mov r13,[rdi+{G}+104]; mov r14,[rdi+{G}+112]; mov r15,[rdi+{G}+120]; mov rdi,[rdi+{G}+56]",
    "call qword ptr [rip + TARGET]", "mov [rip + TMP], rdi; mov rdi, [rip + SAVED_CPU]",
    "mov [rdi+{G}+0],rax; mov [rdi+{G}+8],rcx; mov [rdi+{G}+16],rdx; mov [rdi+{G}+24],rbx; mov [rdi+{G}+40],rbp; mov [rdi+{G}+48],rsi",
    "mov [rdi+{G}+64],r8; mov [rdi+{G}+72],r9; mov [rdi+{G}+80],r10; mov [rdi+{G}+88],r11; mov [rdi+{G}+96],r12; mov [rdi+{G}+104],r13; mov [rdi+{G}+112],r14; mov [rdi+{G}+120],r15; mov rax,[rip + TMP]; mov [rdi+{G}+56],rax; pushfq; pop qword ptr [rdi + {FL}]",
    ".irp i,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15", "vmovups [rdi + 64*\\i], ymm\\i", ".endr", "stmxcsr [rdi + {MX}]; ldmxcsr [rip + SAVED_MXCSR]; vzeroupper", "pop rsi; pop rdi; pop r15; pop r14; pop r13; pop r12; pop rbp; pop rbx; ret",
    G = const std::mem::offset_of!(Cpu, gpr), FL = const std::mem::offset_of!(Cpu, rflags), MX = const std::mem::offset_of!(Cpu, mxcsr),
);
extern "C" { fn run_avx2(cpu: *mut Cpu, code: *const u8); }
struct Jit { code: *mut u8, area: *mut u8 }
impl Jit {
    fn new() -> Self { let m = |p| unsafe { libc::mmap(std::ptr::null_mut(), 65536, p, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_32BIT, -1, 0) as *mut u8 }; let (code, area) = (m(7), m(3)); unsafe { libc::syscall(libc::SYS_arch_prctl, 0x1001, area as u64) }; Jit { code, area } }
    /// `None`: left to software. `Some(signal)`: 0 if it ran.
    fn run(&mut self, c: &mut Cpu, i: &Instruction, ip: u64) -> Option<i32> {
        use transplant::xlate::{area, translate, Pool}; let mut p = Pool::new(self.code as u64); let mut ret = Instruction::with(Code::Retnq); ret.set_len(1); ret.set_ip(i.next_ip()); assert_eq!(ret.ip(), i.next_ip()); let at = self.code as u64 + Pool::SIZE as u64; let _ = ip;
        let t = translate(&[*i, ret], i.ip(), at, &mut p, |_| false).unwrap_or_else(|e| panic!("{i}: {e}")); if t.slow > 0 { return None }
        // Where a lowering leaves some values to the original instruction, that has to trap here too, and not run with registers nobody has filled.
        let mut code = t.code.clone(); for from in [Some(0), t.second].into_iter().flatten() { let mut d = Decoder::with_ip(64, &t.code[from..], from as u64, DecoderOptions::NONE); while d.can_decode() { let i = d.decode(); if i.code() == Code::Ud2 { break } if needs_avx512(i.code()) { code[i.ip() as usize..][..2].copy_from_slice(&[0x0f, 0x0b]) } } }
        unsafe {
            std::ptr::copy_nonoverlapping(p.bytes.as_ptr(), self.code, p.bytes.len()); std::ptr::copy_nonoverlapping(code.as_ptr(), at as *mut u8, code.len()); let b = area::pack(&c.z, &c.k); std::ptr::copy_nonoverlapping(b.as_ptr(), self.area, b.len());
            if sigsetjmp_shim(&raw mut JB as *mut u64) != 0 { return Some(SIG) } install(); run_avx2(c, t.entry as *const u8); let mut b = [0u8; area::USED]; std::ptr::copy_nonoverlapping(self.area, b.as_mut_ptr(), b.len()); let (z, k) = area::unpack(&b); for n in 0..32 { if n < 16 { c.z[n][32..].copy_from_slice(&z[n][32..]) } else { c.z[n] = z[n] } } c.k = k;
        }
        Some(0)
    }
}
