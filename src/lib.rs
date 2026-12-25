//! Wake a frozen x86-64 process on a CPU that lacks the vector instructions it was using.
pub mod approx;
pub mod cache;
pub mod criu;
pub mod elf;
pub mod interp;
pub mod opt;
pub mod soft;
pub mod state;
pub mod redispatch;
pub mod trace;
pub mod xlate;

use iced_x86::{Code, CpuidFeature, EncodingKind};
/// Instructions of the program that this CPU cannot be left to execute: it lacks them, or would give other results than the CPU before.
pub fn foreign(c: Code) -> bool { needs_avx512(c) && !native() || approx::source() != 0 && approx::is(c) }
/// This CPU has AVX-512, so that all registers are real and nothing has to be kept elsewhere.
pub fn native() -> bool { NATIVE.load(std::sync::atomic::Ordering::Relaxed) }
pub static NATIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Instructions that raise #UD on a CPU without AVX-512: everything EVEX-encoded, and the VEX-encoded opmask instructions.
pub fn needs_avx512(c: Code) -> bool {
    match c.encoding() {
        EncodingKind::EVEX => true,
        EncodingKind::VEX => c.cpuid_features().iter().any(|f| matches!(f, CpuidFeature::AVX512F | CpuidFeature::AVX512BW | CpuidFeature::AVX512DQ)),
        _ => false,
    }
}
