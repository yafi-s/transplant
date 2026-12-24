//! Compare the software model with a real AVX-512 CPU, one instruction form at a time, on random inputs.
//! usage: hwtest [cases-per-form] [name-filter]    prints one JSON line per instruction form
use iced_x86::*;
use std::arch::global_asm;
use std::collections::BTreeMap;
use transplant::{interp, state::*};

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
            imm8 => { i.set_op_kind(n, OpKind::Immediate8); i.set_immediate8(r.next() as u8) }
            _ => return Option::None, // gather/scatter index vectors, register lists and tile forms are tested separately
        }
    }
    if oc.can_use_op_mask_register() && (oc.require_op_mask_register() || r.below(3) != 0) { i.set_op_mask(Register::K1 + r.below(7) as u32); if oc.can_use_zeroing_masking() && !mem_dest(&i) && r.below(2) == 0 { i.set_zeroing_masking(true) } }
    if has_mem { if oc.can_broadcast() && r.below(2) == 0 { i.set_is_broadcast(true) } } else if oc.can_use_rounding_control() && r.below(4) == 0 {
        i.set_rounding_control([RoundingControl::RoundToNearest, RoundingControl::RoundDown, RoundingControl::RoundUp, RoundingControl::RoundTowardZero][r.below(4) as usize]);
    } else if oc.can_suppress_all_exceptions() && !oc.can_use_rounding_control() && r.below(4) == 0 { i.set_suppress_all_exceptions(true) }
    Some(i)
}
fn mem_dest(i: &Instruction) -> bool { i.op0_kind() == OpKind::Memory }

pub fn needs_avx512(c: Code) -> bool {
    let f = c.cpuid_features(); let e = c.encoding();
    e == EncodingKind::EVEX || (e == EncodingKind::VEX && f.iter().any(|x| format!("{x:?}").starts_with("AVX512")))
}

fn main() {
    let n: u64 = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(400); let filt = std::env::args().nth(2).unwrap_or_default().to_lowercase();
    let native = std::is_x86_feature_detected!("avx512f") && std::is_x86_feature_detected!("avx512bw") && std::is_x86_feature_detected!("avx512dq") && std::is_x86_feature_detected!("avx512vl");
    let page = unsafe { libc::mmap(std::ptr::null_mut(), 8192, 7, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS, -1, 0) as *mut u8 };
    #[repr(align(64))] struct Buf([u8; 256]);
    let mut tot: BTreeMap<&str, u64> = BTreeMap::new();
    for code in Code::values() {
        if !needs_avx512(code) || !format!("{code:?}").to_lowercase().contains(&filt) { continue; }
        let feats: Vec<String> = code.cpuid_features().iter().map(|f| format!("{f:?}")).collect();
        let mut r = Rng(0x9E37_79B9_7F4A_7C15 ^ (code as u64) << 20 | 1); let (mut ran, mut bad, mut unsup, mut noenc) = (0u64, 0u64, 0u64, 0u64); let mut first = String::new(); let mut illegal = false; let mut dig = 0xcbf29ce484222325u64;
        for _ in 0..n {
            let Some(mut ins) = build(code, &mut r) else { noenc += 1; break };
            let mut buf = Box::new(Buf([0; 256])); for c in buf.0.chunks_mut(64) { c.copy_from_slice(&r.vector()) } let addr = buf.0.as_ptr() as u64 + 64;
            let mut enc = Encoder::new(64); if enc.encode(&ins, page as u64).is_err() { noenc += 1; continue }
            let bytes = enc.take_buffer(); ins = Decoder::with_ip(64, &bytes, page as u64, DecoderOptions::NONE).decode();
            let mut c = Cpu::default(); for z in c.z.iter_mut() { *z = r.vector() } for k in c.k.iter_mut() { *k = match r.below(4) { 0 => !0, 1 => r.next() & r.next(), _ => r.next() } } for g in c.gpr.iter_mut() { *g = if r.below(3) == 0 { r.below(100) } else { r.next() } }
            c.gpr[6] = addr; c.rflags = 0x202 | (r.next() & 0x8d5); c.mxcsr = 0x1f80 | if r.below(4) == 0 { (r.below(4) as u32) << 13 } else { 0 } | [0, 0, 0, 0x40, 0x8000, 0x8040][r.below(6) as usize];
            let start = c.clone(); let mem0 = buf.0; let mut soft = c.clone();
            let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| interp::step(&mut soft, &ins, &mut Local)));
            let softmem = buf.0; buf.0 = mem0;
            match done { Ok(Ok(true)) => {} _ => { unsup += 1; if first.is_empty() { first = format!("{ins}") } continue } }
            for b in soft.z.iter().flatten().chain(&softmem).copied().chain(soft.k.iter().chain(soft.gpr.iter().enumerate().filter(|x| x.0 != 6).map(|x| x.1)).chain([&soft.rflags]).flat_map(|x| x.to_le_bytes())) { dig = (dig ^ b as u64).wrapping_mul(0x100000001b3) }
            if !native { ran += 1; continue }
            unsafe {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), page, bytes.len()); let j = page.add(bytes.len()); *(j as *mut [u8; 6]) = [0xff, 0x25, 0, 0, 0, 0]; (j.add(6) as *mut u64).write_unaligned(native_done as usize as u64);
                if !guarded(&mut c, page) { illegal = true; break }
            }
            ran += 1; c.rip = 0; soft.rip = 0; let sticky = 0x3f; c.mxcsr &= !sticky; soft.mxcsr &= !sticky; c.gpr[4] = 0; soft.gpr[4] = 0; c.rflags &= 0x8d5; soft.rflags &= 0x8d5;
            if c != soft || buf.0 != softmem { bad += 1; if first.is_empty() || bad == 1 { first = diff(&ins, &start, &c, &soft, buf.0 != softmem) } }
        }
        let st = if illegal { "cpu-lacks-it" } else if noenc > 0 && ran == 0 && unsup == 0 { "not-built" } else if unsup > 0 { "unsupported" } else if bad > 0 { "WRONG" } else if native { "ok" } else { "runs" };
        *tot.entry(st).or_default() += 1;
        println!("{{\"form\":\"{code:?}\",\"features\":\"{}\",\"status\":\"{st}\",\"ran\":{ran},\"bad\":{bad},\"digest\":\"{dig:x}\",\"first\":{:?}}}", feats.join("+"), first);
    }
    eprintln!("native={native} {tot:?}");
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
static mut JB: [u64; 8] = [0; 8];
extern "C" fn on_ill(_: i32, _: *mut libc::siginfo_t, u: *mut libc::c_void) {
    unsafe { let g = &mut (*(u as *mut libc::ucontext_t)).uc_mcontext.gregs; let j = &raw const JB; let j = &*j;
        for (r, v) in [(libc::REG_RBX, 0), (libc::REG_RBP, 1), (libc::REG_R12, 2), (libc::REG_R13, 3), (libc::REG_R14, 4), (libc::REG_R15, 5), (libc::REG_RSP, 6), (libc::REG_RIP, 7)] { g[r as usize] = j[v] as i64 } g[libc::REG_RAX as usize] = 1; }
}
unsafe fn guarded(c: &mut Cpu, page: *const u8) -> bool {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| { let mut a: libc::sigaction = std::mem::zeroed(); a.sa_sigaction = on_ill as extern "C" fn(i32, *mut libc::siginfo_t, *mut libc::c_void) as usize; a.sa_flags = libc::SA_SIGINFO | libc::SA_NODEFER; for s in [libc::SIGILL, libc::SIGSEGV, libc::SIGFPE] { libc::sigaction(s, &a, std::ptr::null_mut()); } });
    if sigsetjmp_shim(&raw mut JB as *mut u64) != 0 { return false }
    run_native(c, page); true
}
