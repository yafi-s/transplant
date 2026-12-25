//! Wake a frozen x86-64 process on a CPU that lacks the vector instructions it was using.
pub mod approx;
pub mod criu;
pub mod elf;
pub mod interp;
pub mod opt;
pub mod soft;
pub mod state;
pub mod trace;
pub mod xlate;

use iced_x86::{Code, CpuidFeature, EncodingKind};
/// Instructions of the program that this CPU cannot be left to execute: it lacks them, or would give other results than the CPU before.
pub fn foreign(c: Code) -> bool { needs_avx512(c) || approx::source() != 0 && approx::is(c) }
/// Instructions that raise #UD on a CPU without AVX-512: everything EVEX-encoded, and the VEX-encoded opmask instructions.
pub fn needs_avx512(c: Code) -> bool {
    match c.encoding() {
        EncodingKind::EVEX => true,
        EncodingKind::VEX => c.cpuid_features().iter().any(|f| matches!(f, CpuidFeature::AVX512F | CpuidFeature::AVX512BW | CpuidFeature::AVX512DQ)),
        _ => false,
    }
}
