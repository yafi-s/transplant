//! `rcpps` and `rsqrtps` with the other vendor's table, looked up in registers. Zeros, denormals, infinities, NaNs, negative roots and tiny
//! results go to the model.
use super::*;

impl Gen<'_> {
    pub(super) fn approximate(&mut self, i: &Instruction) -> Result<bool, IcedError> {
        use Code::*; use Mnemonic::*; if !self.soft || !crate::soft::covers(i) { return Ok(false) }
        let (scalar, root, vex) = match i.mnemonic() { Rcpps => (false, false, false), Rcpss => (true, false, false), Rsqrtps => (false, true, false), Rsqrtss => (true, true, false), Vrcpps => (false, false, true), Vrcpss => (true, false, true), Vrsqrtps => (false, true, true), Vrsqrtss => (true, true, true), _ => return Ok(false) };
        let last = i.op_count() - 1; let inmem = i.op_kind(last) == OpKind::Memory; let place = if inmem { match mem(i, 0) { Some(m) => Some(m), None => return Ok(false) } } else { None }; let wide = i.op0_register().is_ymm(); let d = i.op0_register().number();
        let Some(rcx) = self.gpr_rcx(i)? else { return Ok(false) }; let base = self.gpr(i)?; let t = self.take(i, 5)?; let r = |k: usize| if wide { t[k] } else { x(t[k].number()) }; let (src, bad, val, idx, all) = (r(0), r(1), r(2), r(3), r(4));
        let pick = |a: Code, b: Code| if wide { b } else { a }; let c = |p: &mut Pool, v: u32| rip(p.at(c32(|_| v)));
        // The operand; a scalar in every lane.
        let from = if inmem { Register::None } else { i.op_register(last) }; let load = match (scalar, place) { (true, Some(m)) => Instruction::with2(VEX_Vbroadcastss_xmm_m32, src, m), (true, None) => Instruction::with2(VEX_Vbroadcastss_xmm_xmm, src, x(from.number())), (false, Some(m)) => Instruction::with2(pick(VEX_Vmovdqu_xmm_xmmm128, VEX_Vmovdqu_ymm_ymmm256), src, m), (false, None) => Instruction::with2(pick(VEX_Vmovdqa_xmm_xmmm128, VEX_Vmovdqa_ymm_ymmm256), src, from) }; self.i(load)?;
        // Anything but an ordinary number?
        let (and, or, gt, sub, add) = (pick(VEX_Vpand_xmm_xmm_xmmm128, VEX_Vpand_ymm_ymm_ymmm256), pick(VEX_Vpor_xmm_xmm_xmmm128, VEX_Vpor_ymm_ymm_ymmm256), pick(VEX_Vpcmpgtd_xmm_xmm_xmmm128, VEX_Vpcmpgtd_ymm_ymm_ymmm256), pick(VEX_Vpsubd_xmm_xmm_xmmm128, VEX_Vpsubd_ymm_ymm_ymmm256), pick(VEX_Vpaddd_xmm_xmm_xmmm128, VEX_Vpaddd_ymm_ymm_ymmm256));
        let (shr, shl) = (pick(VEX_Vpsrld_xmm_xmm_imm8, VEX_Vpsrld_ymm_ymm_imm8), pick(VEX_Vpslld_xmm_xmm_imm8, VEX_Vpslld_ymm_ymm_imm8)); let mut look = src; if !root { let m = c(self.pool, 0x7fff_ffff); self.i3(and, val, src, m)?; look = val }
        let m = c(self.pool, if root { 0x7f7f_ffff } else { 0x7e7f_ffff }); self.i3(gt, bad, look, m)?; let m = c(self.pool, 0x0080_0000); self.i(Instruction::with2(pick(VEX_Vmovdqu_xmm_xmmm128, VEX_Vmovdqu_ymm_ymmm256), all, m))?; self.i3(gt, all, all, look)?; self.i3(or, bad, bad, all)?;
        self.i(Instruction::with2(pick(VEX_Vmovmskps_r32_xmm, VEX_Vmovmskps_r32_ymm), rcx.full_register32(), bad))?; let mut ok = self.a.create_label(); let mut slow = self.a.create_label(); let mut end = self.a.create_label(); self.a.jrcxz(ok)?; self.a.jmp(slow)?; self.a.set_label(&mut ok)?; self.a.nop()?;
        // Which entry: the leading bits of the significand, for roots below the parity of the exponent.
        let (n, off) = crate::approx::table(root); let bits = n.trailing_zeros(); let v = if root { let m = c(self.pool, 0x0080_0000); self.i3(add, idx, src, m)?; 24 } else { self.i(Instruction::with2(pick(VEX_Vmovdqa_xmm_xmmm128, VEX_Vmovdqa_ymm_ymmm256), idx, src))?; 23 };
        let m = c(self.pool, (1 << v) - 1); self.i3(and, idx, idx, m)?; self.i(Instruction::with3(shr, idx, idx, v - bits))?; self.i3(pick(VEX_Vpcmpeqd_xmm_xmm_xmmm128, VEX_Vpcmpeqd_ymm_ymm_ymmm256), all, all, all)?; self.i3(pick(VEX_Vpxor_xmm_xmm_xmmm128, VEX_Vpxor_ymm_ymm_ymmm256), val, val, val)?;
        self.i(Instruction::with2(Mov_r64_rm64, base, gs(S_TAB)))?; self.i(Instruction::with3(pick(VEX_Vpgatherdd_xmm_vm32x_xmm, VEX_Vpgatherdd_ymm_vm32y_ymm), val, MemoryOperand::new(base, idx, 4, off, 8, false, Register::None), all))?;
        // Scale it.
        if root { let m = c(self.pool, 0x0080_0000); self.i3(add, idx, src, m)?; self.i(Instruction::with3(shr, idx, idx, 24u32))?; self.i(Instruction::with3(shl, idx, idx, 23u32))?; let m = c(self.pool, 64 << 23); self.i3(add, val, val, m)?; self.i3(sub, val, val, idx)? }
        else { let m = c(self.pool, 0x7f80_0000); self.i3(and, idx, src, m)?; let m = c(self.pool, 127 << 23); self.i3(add, val, val, m)?; self.i3(sub, val, val, idx)?; let m = c(self.pool, 0x8000_0000); self.i3(and, src, src, m)?; self.i3(or, val, val, src)? }
        // The old forms leave the rest of the destination as it is.
        let (dx, vx) = (x(d), x(val.number())); self.i(match (vex, scalar) { (true, false) => Instruction::with2(pick(VEX_Vmovdqa_xmm_xmmm128, VEX_Vmovdqa_ymm_ymmm256), i.op0_register(), val), (true, true) => Instruction::with3(VEX_Vmovss_xmm_xmm_xmm, dx, x(i.op1_register().number()), vx), _ => return self.old(d, val, scalar, end, slow, i) })?;
        self.hand_over(i, slow, &mut end)?; Ok(true)
    }
    /// Legacy moves cannot name a scratch register the way `opt` renames them safely for every encoding, so the value goes through the area.
    fn old(&mut self, d: usize, val: Register, scalar: bool, mut end: CodeLabel, slow: CodeLabel, i: &Instruction) -> Result<bool, IcedError> {
        self.i(Instruction::with2(Code::VEX_Vmovdqu_xmmm128_xmm, gs(BUF), x(val.number())))?; let m = Instruction::with2(if scalar { Code::Movss_xmm_xmmm32 } else { Code::Movups_xmm_xmmm128 }, x(d), gs(BUF))?;
        if scalar { // `movss` from memory clears the rest: insert instead
            self.i(Instruction::with3(Code::Insertps_xmm_xmmm32_imm8, x(d), gs(BUF), 0u32))? } else { self.a.add_instruction(m)? }
        self.hand_over(i, slow, &mut end)?; Ok(true)
    }
    /// The end of a lowering that may also leave everything to the model: `slow` is where that begins.
    fn hand_over(&mut self, i: &Instruction, mut slow: CodeLabel, end: &mut CodeLabel) -> E {
        self.a.jmp(*end)?; self.a.set_label(&mut slow)?; self.a.nop()?; let keep = self.gp.clone(); self.asked = true; self.unborrow()?; self.mark(mark::OUT)?; let r = self.call_soft(i)?; self.recs.push(r); self.mark(mark::BACK)?; self.reborrow(&keep)?; self.a.set_label(end)?; self.a.nop()
    }
}
