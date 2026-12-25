//! Nanoseconds per instruction of translated forms, each in a loop of its own. Then every form again, also masked, in a function that uses
//! all 32 registers, so that the translator has none to spare: it must still translate, and the result is compared with the model.
//! `formbench corners`: the arithmetic of the newest forms on every combination of values at the edges, against the model.
//! `formbench every`: that second test for every form there is, with registers and with memory, plain and masked.
use iced_x86::*;
use std::arch::global_asm;
use transplant::xlate::{area, translate, Pool};
use transplant::{interp, state::*};

global_asm!(
    ".globl fb_run", "fb_run:", // rdi: ymm0-15, in and out; rsi: the code; rdx: the buffer; rcx: rounds
    "push rbx; push rbp; push r12; push r13; push r14; push r15; push rdi",
    ".irp i,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15", "vmovdqu ymm\\i, [rdi + 32*\\i]", ".endr",
    "mov rax, rsi; mov rsi, rdx; mov r11, rcx; call rax", "pop rdi",
    ".irp i,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15", "vmovdqu [rdi + 32*\\i], ymm\\i", ".endr",
    "vzeroupper; pop r15; pop r14; pop r13; pop r12; pop rbp; pop rbx; ret",
);
extern "C" { fn fb_run(ymm: *mut [[u8; 32]; 16], code: *const u8, buf: *mut u8, rounds: u64); }

const ORIG: u64 = 0x1000_0000;
const CODE: u64 = 0x2000_0000;
const SIZE: usize = 1 << 20;

/// `body`, then `dec r11; jne body; ret`, as it would lie at `ORIG`.
fn program(body: &[Instruction]) -> Vec<Instruction> {
    let tail = vec![Instruction::with1(Code::Dec_rm64, Register::R11).unwrap(), Instruction::with_branch(Code::Jne_rel32_64, ORIG).unwrap(), Instruction::with(Code::Retnq)];
    let mut bytes = vec![];
    for i in body.iter().chain(tail.iter()) {
        let mut e = Encoder::new(64);
        e.encode(i, ORIG + bytes.len() as u64).unwrap();
        bytes.extend(e.take_buffer());
    }
    Decoder::with_ip(64, &bytes, ORIG, DecoderOptions::NONE).into_iter().collect()
}

struct Built { entry: u64, slow: usize }
fn build(ins: &[Instruction]) -> Result<Built, String> {
    let mut pool = Pool::new(CODE);
    let at = CODE + Pool::SIZE as u64;
    let t = translate(ins, ORIG, at, &mut pool, |_| false).map_err(|e| e.to_string())?;
    assert!(Pool::SIZE + t.code.len() <= SIZE);
    unsafe {
        std::ptr::copy_nonoverlapping(pool.bytes.as_ptr(), CODE as *mut u8, pool.bytes.len());
        std::ptr::copy_nonoverlapping(t.code.as_ptr(), at as *mut u8, t.code.len());
    }
    Ok(Built { entry: t.entry, slow: t.slow })
}

/// The same state for the translation and for the model: small numbers and bit patterns, no special floating-point values.
fn state() -> (Vec<[u8; 64]>, [u64; 8]) {
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x };
    let z = (0..32).map(|_| { let mut v = [0u8; 64]; for c in v.chunks_mut(8) { c.copy_from_slice(&next().to_le_bytes()) } v }).collect();
    (z, [!0, 0x5A5A_C33C_0FF0_9669, !0, !0, !0, !0, !0, !0])
}

fn run(entry: u64, gs: *mut u8, buf: *mut u8, rounds: u64) -> (Vec<[u8; 64]>, [u64; 8], f64) { run_from(&state(), entry, gs, buf, rounds) }

fn run_from(start: &(Vec<[u8; 64]>, [u64; 8]), entry: u64, gs: *mut u8, buf: *mut u8, rounds: u64) -> (Vec<[u8; 64]>, [u64; 8], f64) {
    let (mut z, k) = start.clone();
    let packed = area::pack(&z, &k);
    let mut ymm = [[0u8; 32]; 16];
    for n in 0..16 { ymm[n].copy_from_slice(&z[n][..32]) }
    unsafe { std::ptr::copy_nonoverlapping(packed.as_ptr(), gs, packed.len()) };
    let start = std::time::Instant::now();
    unsafe { fb_run(&mut ymm, entry as *const u8, buf, rounds) };
    let took = start.elapsed().as_secs_f64();
    let mut after = [0u8; area::USED];
    unsafe { std::ptr::copy_nonoverlapping(gs, after.as_mut_ptr(), after.len()) };
    let (upper, k) = area::unpack(&after);
    for n in 0..32 { if n < 16 { z[n][..32].copy_from_slice(&ymm[n]); z[n][32..].copy_from_slice(&upper[n][32..]) } else { z[n] = upper[n] } }
    (z, k, took)
}

fn forms() -> Vec<(&'static str, Instruction)> {
    use Register::*;
    let mem = MemoryOperand::with_base(RSI);
    let three = |c, a, b, d: Register| Instruction::with3(c, a, b, d).unwrap();
    let mut v = vec![
        ("vpmadd52luq ymm,ymm,m256", Instruction::with3(Code::EVEX_Vpmadd52luq_ymm_k1z_ymm_ymmm256b64, YMM1, YMM2, mem).unwrap()),
        ("vpmadd52huq ymm,ymm,m256", Instruction::with3(Code::EVEX_Vpmadd52huq_ymm_k1z_ymm_ymmm256b64, YMM1, YMM2, mem).unwrap()),
        ("vpmadd52luq zmm,zmm,zmm", three(Code::EVEX_Vpmadd52luq_zmm_k1z_zmm_zmmm512b64, ZMM1, ZMM2, ZMM3)),
        ("vpmadd52huq zmm,zmm,zmm", three(Code::EVEX_Vpmadd52huq_zmm_k1z_zmm_zmmm512b64, ZMM1, ZMM2, ZMM3)),
    ];
    for (name, c, n) in [("vprold zmm,zmm,16", Code::EVEX_Vprold_zmm_k1z_zmmm512b32_imm8, 16u32), ("vprold zmm,zmm,8", Code::EVEX_Vprold_zmm_k1z_zmmm512b32_imm8, 8), ("vprold zmm,zmm,12 (unchanged)", Code::EVEX_Vprold_zmm_k1z_zmmm512b32_imm8, 12), ("vprolq zmm,zmm,32", Code::EVEX_Vprolq_zmm_k1z_zmmm512b64_imm8, 32)] {
        v.push((name, Instruction::with3(c, ZMM1, ZMM2, n).unwrap()));
    }
    v.push(("vdbpsadbw zmm,zmm,zmm,0x39", Instruction::with4(Code::EVEX_Vdbpsadbw_zmm_k1z_zmm_zmmm512_imm8, ZMM1, ZMM2, ZMM3, 0x39u32).unwrap()));
    v.push(("vpdpbusds zmm,zmm,zmm", three(Code::EVEX_Vpdpbusds_zmm_k1z_zmm_zmmm512b32, ZMM1, ZMM2, ZMM3)));
    v.push(("vpdpwssds zmm,zmm,zmm", three(Code::EVEX_Vpdpwssds_zmm_k1z_zmm_zmmm512b32, ZMM1, ZMM2, ZMM3)));
    v
}

/// One instruction of this form with fixed operands. `memory`: the operand that can be in memory is, at `[rsi]`.
fn make(code: Code, memory: bool, masked: bool) -> Option<Instruction> {
    use OpCodeOperandKind as K;
    let o = code.op_code();
    if !o.is_instruction() || !o.mode64() { return None }
    let mut i = Instruction::default();
    i.set_code(code);
    let mut in_memory = false;
    for n in 0..o.op_count() {
        let kind = o.op_kind(n);
        let number = [1u32, 2, 3, 5, 6][n as usize];
        let name = format!("{kind:?}");
        if name.starts_with("mem_vsib") {
            let base = if name.ends_with('x') { Register::XMM4 } else if name.ends_with('y') { Register::YMM4 } else { Register::ZMM4 };
            i.set_op_kind(n, OpKind::Memory); i.set_memory_base(Register::RSI); i.set_memory_index(base); i.set_memory_index_scale(1);
            continue;
        }
        if kind == K::imm8 { i.set_op_kind(n, OpKind::Immediate8); i.set_immediate8(0x39); continue }
        if kind == K::mem || (memory && name.ends_with("_or_mem")) {
            i.set_op_kind(n, OpKind::Memory); i.set_memory_base(Register::RSI); in_memory = true; continue;
        }
        let register = if name.starts_with("xmm") { Register::XMM0 + number } else if name.starts_with("ymm") { Register::YMM0 + number } else if name.starts_with("zmm") { Register::ZMM0 + number }
            else if name.starts_with("k") { Register::K0 + 2 * ((number + 1) / 2).min(3) } else if name.starts_with("r32") { Register::EAX } else if name.starts_with("r64") { Register::RAX } else { return None };
        i.set_op_kind(n, OpKind::Register);
        i.set_op_register(n, register);
    }
    if memory != in_memory && memory { return None }
    if o.require_op_mask_register() || masked { if !o.can_use_op_mask_register() { return None } i.set_op_mask(Register::K1) }
    Encoder::new(64).encode(&i, ORIG).ok()?;
    Some(i)
}

/// 32 additions that use every register, with `i` in the middle. A gather's or scatter's index register is only read.
fn crowded(i: Instruction) -> (Vec<Instruction>, Vec<Instruction>) {
    let index = if i.memory_index().is_vector_register() { i.memory_index().number() as u32 } else { 32 };
    let mut body: Vec<Instruction> = (0..32u32).filter(|r| *r != index).map(|r| Instruction::with3(Code::EVEX_Vpaddd_zmm_k1z_zmm_zmmm512b32, Register::ZMM0 + r, Register::ZMM0 + r, Register::ZMM0 + (r + 1) % 32).unwrap()).collect();
    body.insert(16, i);
    let ins = program(&body);
    let body = ins[..body.len()].to_vec();
    (ins, body)
}

/// Translate the crowded function, run it and the model, and compare registers, masks and memory.
fn compare(i: Instruction, gs: *mut u8, buf: *mut u8) -> Result<&'static str, String> {
    let (ins, body) = crowded(i);
    let b = build(&ins)?;
    if b.slow > 0 { return Ok("model") }
    // operands in general registers are not set up here
    if (0..i.op_count()).any(|n| i.op_kind(n) == OpKind::Register && i.op_register(n).is_gpr()) { return Ok("translated") }
    let fill = || for n in 0..4096 { unsafe { *buf.add(n) = (n * 37 + 11) as u8 } };
    let mut start = state();
    // small indices for gathers and scatters, whatever their width
    for (n, c) in start.0[4].chunks_mut(4).enumerate() { c.copy_from_slice(&if i.memory_index().is_vector_register() && format!("{:?}", i.code()).contains("vm64") { if n % 2 == 0 { (n as u32 * 24) % 256 } else { 0 } } else { (n as u32 * 12) % 256 }.to_le_bytes()) }
    fill();
    const ROUNDS: u64 = 3;
    let (z, k, _) = run_from(&start, b.entry, gs, buf, ROUNDS);
    let mut memory = vec![0u8; 4096];
    unsafe { std::ptr::copy_nonoverlapping(buf, memory.as_mut_ptr(), 4096) };
    fill();
    let mut c = Cpu::default();
    for n in 0..32 { c.z[n] = start.0[n] }
    c.k = start.1;
    c.gpr[6] = buf as u64;
    for _ in 0..ROUNDS { for i in &body { if !matches!(interp::step(&mut c, i, &mut Local), Ok(true)) { return Ok("translated") } } }
    let after = unsafe { std::slice::from_raw_parts(buf, 4096) };
    let wrong: Vec<usize> = (0..32).filter(|n| c.z[*n] != z[*n]).collect();
    if wrong.is_empty() && c.k == k && after == memory { Ok("agrees") } else { Err(format!("WRONG: zmm {wrong:?}, masks {}, memory {}", c.k == k, after == memory)) }
}

fn every(gs: *mut u8, buf: *mut u8) -> bool {
    let mut count = std::collections::BTreeMap::<&str, u32>::new();
    let mut failed = false;
    for code in Code::values().filter(|c| transplant::needs_avx512(*c) && !c.cpuid_features().iter().any(|f| format!("{f:?}").contains("FP16"))) {
        for (memory, masked) in [(false, false), (false, true), (true, false), (true, true)] {
            let Some(i) = make(code, memory, masked) else { continue };
            eprintln!("at {code:?} {memory} {masked}: {i}");
            match compare(i, gs, buf) {
                Ok(what) => *count.entry(what).or_default() += 1,
                Err(e) => { println!("{code:?} memory {memory} masked {masked}: {e}"); if e.starts_with("WRONG") { failed = true } *count.entry(if e.starts_with("WRONG") { "wrong" } else { "refused" }).or_default() += 1 }
            }
        }
    }
    println!("every form with no register to spare: {count:?}");
    failed
}

/// Every triple of edge values in the three operands, lane by lane, against the model.
fn corners(gs: *mut u8, buf: *mut u8) -> bool {
    const D: [u64; 13] = [0, 1, 0xffff_ffff, 0x7fff_ffff, 0x8000_0000, 0x8000_0001, 0x7fff_fffe, 0x7fff_0000, 0x8001_0000, 0x4000_0000, 0xc000_0000, 0x7ffe_8001, 0x8001_7fff];
    const AB: [u64; 13] = [0, 0x8000_8000, 0x7fff_7fff, 0xffff_ffff, 0x8080_8080, 0x7f7f_7f7f, 0x0001_0001, 0x8000_7fff, 0x0101_0101, 0x8000_0000, 0xff7f_ff80, 0x7fff_8000, 0x8000_0001];
    const M: u64 = (1 << 52) - 1;
    const Q: [u64; 13] = [0, 1, M, 1 << 51, !0, !M, (1 << 26) - 1, 1 << 26, 0xffff_ffff, 1 << 32, M - 1, 0x000f_ffff_0000_0000, 0x0008_0000_0000_0001];
    let zmm = |c| Instruction::with3(c, Register::ZMM1, Register::ZMM2, Register::ZMM3).unwrap();
    let sad = |n: u32| Instruction::with4(Code::EVEX_Vdbpsadbw_zmm_k1z_zmm_zmmm512_imm8, Register::ZMM1, Register::ZMM2, Register::ZMM3, n).unwrap();
    // the form, the size of a lane, whether the operands are qwords, and the form that does the same without saturating
    let list = [("vpdpbusds", zmm(Code::EVEX_Vpdpbusds_zmm_k1z_zmm_zmmm512b32), false, Some(Code::EVEX_Vpdpbusd_zmm_k1z_zmm_zmmm512b32)), ("vpdpwssds", zmm(Code::EVEX_Vpdpwssds_zmm_k1z_zmm_zmmm512b32), false, Some(Code::EVEX_Vpdpwssd_zmm_k1z_zmm_zmmm512b32)),
        ("vpmadd52luq", zmm(Code::EVEX_Vpmadd52luq_zmm_k1z_zmm_zmmm512b64), true, None), ("vpmadd52huq", zmm(Code::EVEX_Vpmadd52huq_zmm_k1z_zmm_zmmm512b64), true, None),
        ("vdbpsadbw 0x39", sad(0x39), false, None), ("vdbpsadbw 0x00", sad(0x00), false, None), ("vdbpsadbw 0xff", sad(0xff), false, None)];
    let mut failed = false;
    for (name, i, q, wrapping) in list {
        for masked in [false, true] {
            let mut i = i;
            if masked { i.set_op_mask(Register::K1) }
            let ins = program(&[i]);
            let b = build(&ins).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(b.slow, 0, "{name} is left to the model");
            let lanes = if q { 8 } else { 16 };
            let (mut wrong, mut saturated) = (0u32, 0u32);
            let triples = 13 * 13 * 13;
            for first in (0..triples).step_by(lanes) {
                let mut start = state();
                for j in 0..lanes {
                    let t = (first + j) % triples;
                    let pick = [if q { Q } else { D }[t % 13], if q { Q } else { AB }[t / 13 % 13], if q { Q } else { AB }[t / 169]];
                    for (r, v) in pick.iter().enumerate() { let w = 64 / lanes; start.0[r + 1][j * w..][..w].copy_from_slice(&v.to_le_bytes()[..w]) }
                }
                let (z, k, _) = run_from(&start, b.entry, gs, buf, 1);
                let step = |i: &Instruction| { let mut c = Cpu::default(); for n in 0..32 { c.z[n] = start.0[n] } c.k = start.1; c.gpr[6] = buf as u64; assert!(matches!(interp::step(&mut c, i, &mut Local), Ok(true))); c };
                let model = step(&ins[0]);
                wrong += (0..32).filter(|n| model.z[*n] != z[*n]).count() as u32 + (model.k != k) as u32;
                if let Some(code) = wrapping { let mut w = ins[0]; w.set_code(code); let w = step(&w); saturated += (0..16).filter(|j| w.z[1][4 * j..4 * j + 4] != model.z[1][4 * j..4 * j + 4]).count() as u32 }
            }
            println!("corners {name:16} {} {triples} triples, {saturated} lanes saturate: {}", if masked { "masked" } else { "plain " }, if wrong == 0 { "agrees".into() } else { failed = true; format!("WRONG {wrong}") });
        }
    }
    failed
}

fn main() {
    let map = |a: u64, n: usize, p: i32| unsafe { let r = libc::mmap(a as _, n, p, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_FIXED_NOREPLACE, -1, 0); assert_eq!(r as u64, a, "address range is taken"); r as *mut u8 };
    map(CODE, SIZE, 7);
    let gs = map(0x2400_0000, area::SIZE, 3);
    let buf = map(0x2500_0000, 4096, 3);
    unsafe { libc::syscall(libc::SYS_arch_prctl, 0x1001, gs) }; // ARCH_SET_GS
    for n in 0..64 { unsafe { *buf.add(n) = (n * 37 + 11) as u8 } }

    if std::env::args().nth(1).as_deref() == Some("corners") { std::process::exit(corners(gs, buf) as i32) }
    if std::env::args().nth(1).as_deref() == Some("every") { std::process::exit(every(gs, buf) as i32) }
    const COPIES: usize = 16;
    println!("ns per instruction, {COPIES} copies in a loop");
    for (name, i) in forms() {
        let ins = program(&vec![i; COPIES]);
        match build(&ins) {
            Err(e) => println!("{name:36} not translated: {e}"),
            Ok(b) if b.slow > 0 => {
                // left to the model: what the model alone takes, without the way there
                let (z, k) = state();
                let mut c = Cpu::default();
                for n in 0..32 { c.z[n] = z[n] }
                c.k = k;
                c.gpr[6] = buf as u64;
                let mut p = program(&[i]);
                let first = p.remove(0);
                let start = std::time::Instant::now();
                for _ in 0..200_000 { assert!(matches!(interp::step(&mut c, &first, &mut Local), Ok(true))) }
                println!("{name:36} model, {:.0} ns in the model alone", start.elapsed().as_secs_f64() * 1e9 / 200_000.0)
            }
            Ok(b) => {
                let mut rounds = 1000u64;
                while run(b.entry, gs, buf, rounds).2 < 0.02 { rounds *= 2 }
                let best = (0..9).map(|_| run(b.entry, gs, buf, rounds).2).fold(f64::MAX, f64::min);
                println!("{name:36} {:.2}", best * 1e9 / (rounds * COPIES as u64) as f64)
            }
        }
    }

    println!("no register to spare, against the model");
    let mut failed = false;
    for (name, i) in forms() {
        for masked in [false, true] {
            let mut i = i;
            if masked { i.set_op_mask(Register::K1) }
            // every register is read and written, so none is left for the translator
            let mut body: Vec<Instruction> = (0..32u32).map(|r| Instruction::with3(Code::EVEX_Vpaddd_zmm_k1z_zmm_zmmm512b32, Register::ZMM0 + r, Register::ZMM0 + r, Register::ZMM0 + (r + 1) % 32).unwrap()).collect();
            body.insert(16, i);
            let ins = program(&body);
            let what = if masked { "masked" } else { "plain " };
            let b = match build(&ins) { Ok(b) => b, Err(e) => { println!("{name:36} {what} NOT TRANSLATED: {e}"); failed = true; continue } };
            if b.slow > 0 { println!("{name:36} {what} left to the model"); continue }
            const ROUNDS: u64 = 3;
            let (z, k, _) = run(b.entry, gs, buf, ROUNDS);
            let (z0, k0) = state();
            let mut c = Cpu::default();
            for n in 0..32 { c.z[n] = z0[n] }
            c.k = k0;
            c.gpr[6] = buf as u64;
            for _ in 0..ROUNDS { for i in ins.iter().take(body.len()) { assert!(matches!(interp::step(&mut c, i, &mut Local), Ok(true))) } }
            let wrong: Vec<usize> = (0..32).filter(|n| c.z[*n] != z[*n]).collect();
            if wrong.is_empty() && c.k == k { println!("{name:36} {what} agrees") } else { println!("{name:36} {what} WRONG in zmm {wrong:?}"); failed = true }
        }
    }
    if failed { std::process::exit(1) }
}
