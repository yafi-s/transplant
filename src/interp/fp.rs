//! Floating-point arithmetic, conversions and compares.
//!
//! Results must match hardware bit for bit, including NaN payloads and denormals, so arithmetic is done by the host's own
//! VEX instructions through inline assembly (which keeps operand order), under the MXCSR value in `Ctx::mxcsr`.
use super::*;
use iced_x86::Mnemonic::*;
use std::arch::asm;

/// Run `$op ymm_d, ymm_a, ymm_b` on both halves under the given MXCSR.
macro_rules! twin3 { ($x:expr, $op:literal, $a:expr, $b:expr) => {{
    let (a, b) = ($a, $b); let mut o = [0u8; 64]; let old = 0x1f80u32; let new = $x.mxcsr;
    for h in 0..2 { unsafe { asm!("ldmxcsr [{n}]", "vmovups {p}, [{a}]", "vmovups {q}, [{b}]", concat!($op, " {p}, {p}, {q}"), "vmovups [{o}], {p}", "ldmxcsr [{r}]",
        n = in(reg) &new, r = in(reg) &old, a = in(reg) a.as_ptr().add(h * 32), b = in(reg) b.as_ptr().add(h * 32), o = in(reg) o.as_mut_ptr().add(h * 32), p = out(ymm_reg) _, q = out(ymm_reg) _, options(nostack)) } }
    o
}}}

pub fn step(x: &mut Ctx) -> R {
    let (vl, all) = (if x.i.rounding_control() != RoundingControl::None { 64 } else { x.vl }, !0u64);
    match x.i.mnemonic() {
        Vaddps if x.evex() => { let a = x.src(1, vl, 4, all)?; let b = x.src(2, vl, 4, x.mask)?; let r = twin3!(x, "vaddps", a, b); x.put(&r, vl, 4) }
        _ => Ok(false),
    }
}
