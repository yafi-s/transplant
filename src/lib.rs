//! Wake a frozen x86-64 process on a CPU that lacks the vector instructions it was using.
pub mod criu;
pub mod elf;
pub mod interp;
pub mod opt;
pub mod soft;
pub mod state;
pub mod trace;
pub mod xlate;

use iced_x86::{Code, CpuidFeature, EncodingKind};
/// Instructions that raise #UD on a CPU without AVX-512: everything EVEX-encoded, and the VEX-encoded opmask instructions.
pub fn needs_avx512(c: Code) -> bool {
    match c.encoding() {
        EncodingKind::EVEX => true,
        EncodingKind::VEX => c.cpuid_features().iter().any(|f| matches!(f, CpuidFeature::AVX512F | CpuidFeature::AVX512BW | CpuidFeature::AVX512DQ)),
        _ => false,
    }
}
