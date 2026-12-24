//! Moves, integer arithmetic, permutes, compares into masks, opmask instructions.
use super::*;
use iced_x86::Mnemonic::*;

pub fn step(x: &mut Ctx) -> R {
    let (vl, all) = (x.vl, !0u64);
    match x.i.mnemonic() {
        Vmovdqu32 | Vmovdqa32 | Vmovups | Vmovaps if x.evex() => { let v = x.src(1, vl, 4, x.mask)?; x.put(&v, vl, 4) }
        Vpaddd if x.evex() => { let a = u32s(&x.src(1, vl, 4, all)?); let b = u32s(&x.src(2, vl, 4, x.mask)?); x.put(&of32(std::array::from_fn(|j| a[j].wrapping_add(b[j]))), vl, 4) }
        Vpcmpeqb if x.evex() => { let a = x.src(1, vl, 1, all)?; let b = x.src(2, vl, 1, x.mask)?; x.putk((0..vl).fold(0, |k, j| k | ((a[j] == b[j]) as u64) << j), vl) }
        _ => Ok(false),
    }
}
