//! Lowerings for the forms `lower1` does not take.
//!
//! The rules are those of the rest of the translator (see `Back`): everything is loaded from program memory before anything the program can
//! see is written; every borrowed register is borrowed before the first access to program memory and before any branch; flags are saved
//! around whatever changes them. The software model in `interp` says what each form does.
use super::*;

type R = Result<bool, IcedError>;

fn shape(i: &Instruction) -> (usize, usize) { let o = i.code().op_code(); let vl = if o.is_lig() { 16 } else { 16usize << o.l() }; (vl, if vl == 64 { 2 } else { 1 }) }
/// Is operand `n` in program memory?
fn in_mem(i: &Instruction, n: u32) -> bool { i.op_kind(n) == OpKind::Memory }
fn kslot(i: &Instruction) -> MemoryOperand { gs(K + 8 * i.op_mask().number() as i64) }
/// The first `n` bytes set.
fn first(n: usize) -> [u8; 32] { c8(|j| if j < n { 0xff } else { 0 }) }

impl Gen<'_> {
    /// Called when `lower1` declined. What either attempt emitted before giving up is dropped.
    pub(super) fn lower_more(&mut self, i: &Instruction) -> R {
        let from = self.a.instructions().len(); let r = self.lower2(i).unwrap_or(false); self.done()?; if !r { self.log = Default::default(); let to = self.a.instructions().len(); if to > from { self.drop.push((from, to)) } } Ok(r)
    }

    fn lower2(&mut self, i: &Instruction) -> R {
        use Mnemonic::*;
        if i.op_kinds().any(|k| k == OpKind::Memory) && (mem(i, 0).is_none() || mem(i, 63).is_none()) { return Ok(false) }
        match i.mnemonic() {
            Vpmovwb => self.narrow(i, 2, 1, Sat::No), Vpmovdb => self.narrow(i, 4, 1, Sat::No), Vpmovqb => self.narrow(i, 8, 1, Sat::No), Vpmovdw => self.narrow(i, 4, 2, Sat::No), Vpmovqw => self.narrow(i, 8, 2, Sat::No), Vpmovqd => self.narrow(i, 8, 4, Sat::No),
            Vpmovswb => self.narrow(i, 2, 1, Sat::Signed), Vpmovsdb => self.narrow(i, 4, 1, Sat::Signed), Vpmovsqb => self.narrow(i, 8, 1, Sat::Signed), Vpmovsdw => self.narrow(i, 4, 2, Sat::Signed), Vpmovsqw => self.narrow(i, 8, 2, Sat::Signed), Vpmovsqd => self.narrow(i, 8, 4, Sat::Signed),
            Vpmovuswb => self.narrow(i, 2, 1, Sat::Unsigned), Vpmovusdb => self.narrow(i, 4, 1, Sat::Unsigned), Vpmovusqb => self.narrow(i, 8, 1, Sat::Unsigned), Vpmovusdw => self.narrow(i, 4, 2, Sat::Unsigned), Vpmovusqw => self.narrow(i, 8, 2, Sat::Unsigned), Vpmovusqd => self.narrow(i, 8, 4, Sat::Unsigned),
            Vpermb | Vpermw | Vpermd | Vpermps | Vpermq | Vpermpd if i.op_kind(2) != OpKind::Immediate8 => self.permute_bytes(i),
            // by immediate: `lower1` leaves those with a broadcast or a masked memory operand
            Vpermq | Vpermpd => { let n = i.immediate8() as u32; self.each(i, 8, &[1], 0, |g, s, out, _| g.by(Code::VEX_Vpermq_ymm_ymmm256_imm8, out, s[0], n)) }
            Vpermi2b | Vpermi2w | Vpermi2d | Vpermi2q | Vpermi2ps | Vpermi2pd | Vpermt2b | Vpermt2w | Vpermt2d | Vpermt2q | Vpermt2ps | Vpermt2pd => self.permute_bytes(i),
            Vpmultishiftqb => self.multishift(i),
            Vpsllvw | Vpsrlvw | Vpsravw => self.shift_words(i),
            Vpsraq | Vpsravq => self.sraq(i),
            Vpslld | Vpsllq | Vpsllw | Vpsrld | Vpsrlq | Vpsrlw | Vpsrad | Vpsraw if i.op_kind(2) == OpKind::Immediate8 => self.shift_imm(i),
            Vprold | Vprolq | Vprord | Vprorq | Vprolvd | Vprolvq | Vprorvd | Vprorvq => self.rotate(i),
            Vpslldq | Vpsrldq => self.shift_bytes(i),
            Vpabsq => self.abs_q(i),
            Vpshldw | Vpshldd | Vpshldq | Vpshrdw | Vpshrdd | Vpshrdq | Vpshldvw | Vpshldvd | Vpshldvq | Vpshrdvw | Vpshrdvd | Vpshrdvq => self.funnel(i),
            _ => Ok(false),
        }
    }

    // ---- shared pieces ----
    /// A constant of eight bytes repeated over the register.
    fn k64(&mut self, v: u64) -> MemoryOperand { let a = self.pool.at(c64(|_| v)); rip(a) }
    fn kbytes(&mut self, v: [u8; 32]) -> MemoryOperand { let a = self.pool.at(v); rip(a) }
    /// Clear bits 128.. of a scratch register.
    fn low128(&mut self, r: Register) -> E { self.i(Instruction::with2(Code::VEX_Vmovdqa_xmm_xmmm128, x(r.number()), x(r.number()))) }
    /// Half `h` of vector operand `o` in a register, reading no more memory than the operand has.
    fn load(&mut self, i: &Instruction, o: u32, h: usize, t: Register) -> Result<Register, IcedError> {
        if in_mem(i, o) && !i.is_broadcast() && shape(i).0 == 16 { self.i(Instruction::with2(Code::VEX_Vmovdqu_xmm_xmmm128, x(t.number()), mem(i, 0).unwrap()))?; return Ok(t) }
        self.reg(i, o, h, t)
    }
    /// Operations whose elements are as wide in the result as in the operands: half `h` of the destination is `f` of half `h` of `ops`,
    /// with `ntmp` scratch registers to work with. `es` is the size the writemask counts in. A masked memory operand of dwords or
    /// qwords is read with its faults suppressed; with bytes and words a fault on an element that is off is undone by the supervisor.
    fn each(&mut self, i: &Instruction, es: usize, ops: &[u32], ntmp: usize, mut f: impl FnMut(&mut Self, &[Register], Register, &[Register]) -> E) -> R {
        let (vl, halves) = shape(i); let n = ops.len(); let part = i.op_mask() != Register::None && es >= 4 && !i.is_broadcast() && ops.iter().any(|o| in_mem(i, *o));
        // (a memory operand that is not among `ops`, such as a shift count, is the caller's to load)
        let want = n + 2 + ntmp; let t = if ops.iter().any(|o| in_mem(i, *o)) { self.take_early(i, want, part.then_some(es))? } else { self.take(i, want)? }; let (out, sc) = (t[n], t[n + 1]);
        for h in 0..halves {
            let mut s = [Register::None; 4];
            for (j, &o) in ops.iter().enumerate() {
                s[j] = if part && h == 0 && in_mem(i, o) { self.mask(i.op_mask().number(), es, 0, out)?; self.load_masked(t[j], out, mem(i, 0).unwrap(), es, vl == 16)?; t[j] } else { self.load(i, o, h, t[j])? };
            }
            f(self, &s[..n], out, &t[n + 2..n + 2 + ntmp])?; if vl == 16 { self.low128(out)? } self.hold(i, h, out, es, sc)?;
        }
        Ok(true)
    }
    /// Dwords or qwords whose element in `m` has its top bit set; the others are zero and their memory is not touched.
    fn load_masked(&mut self, d: Register, m: Register, from: MemoryOperand, es: usize, small: bool) -> E {
        use Code::*; let c = match (es, small) { (8, false) => VEX_Vpmaskmovq_ymm_ymm_m256, (8, true) => VEX_Vpmaskmovq_xmm_xmm_m128, (_, false) => VEX_Vpmaskmovd_ymm_ymm_m256, _ => VEX_Vpmaskmovd_xmm_xmm_m128 };
        if small { self.i(Instruction::with3(c, x(d.number()), x(m.number()), from)) } else { self.i(Instruction::with3(c, d, m, from)) }
    }
    /// `vpshift` by an immediate.
    fn by(&mut self, c: Code, d: Register, s: Register, n: u32) -> E { self.i(Instruction::with3(c, d, s, n)) }

    /// Write a register result of `bytes` bytes (the rest of `r` must not matter), applying a mask of `es`-byte elements. Everything above
    /// the result becomes zero: bits 256.. are the caller's business, as for every destination narrower than 512 bits.
    fn finish(&mut self, i: &Instruction, r: Register, bytes: usize, es: usize, t: Register, u: Register) -> E {
        use Code::*; let d = i.op0_register().number();
        if i.op_mask() != Register::None {
            self.mask(i.op_mask().number(), es, 0, t)?; let valid = self.kbytes(first(bytes)); self.i3(VEX_Vpand_ymm_ymm_ymmm256, t, t, valid)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, r, r, t)?;
            if !i.zeroing_masking() { self.i3(VEX_Vpandn_ymm_ymm_ymmm256, u, t, valid)?; let old: Src = if d < 16 { y(d).into() } else { gs(half(d, 0)).into() }; self.i3(VEX_Vpand_ymm_ymm_ymmm256, u, u, old)?; self.i3(VEX_Vpor_ymm_ymm_ymmm256, r, r, u)? }
        }
        if d < 16 { self.ld(y(d), r) } else { self.st(gs(half(d, 0)), r) }
    }
    /// Store the low `bytes` (2, 4, 8, 16 or 32) of a scratch register with one instruction, which either happens completely or faults.
    fn store(&mut self, m: MemoryOperand, r: Register, bytes: usize) -> E {
        use Code::*; let w = x(r.number());
        match bytes { 32 => self.st(m, r), 16 => self.i(Instruction::with2(VEX_Vmovdqu_xmmm128_xmm, m, w)), 8 => self.i(Instruction::with2(VEX_Vmovq_xmmm64_xmm, m, w)), 4 => self.i(Instruction::with2(VEX_Vmovd_rm32_xmm, m, w)), _ => self.i(Instruction::with3(VEX_Vpextrw_r32m16_xmm_imm8, m, w, 0u32)) }
    }
    /// Masked store of the `n` elements of `es` bytes (1 or 2) in BUF, one at a time. The first and the last element that is selected are
    /// probed before anything is written, so an inaccessible page is found while memory is still untouched: the two can only lie on two
    /// pages, and every other element lies on one of those.
    fn store_elements(&mut self, i: &Instruction, es: usize, n: usize, g: [Register; 4]) -> E {
        use Code::*; let [m, j, a, v] = g; let (m32, j32) = (m.full_register32(), j.full_register32()); let Some(mm) = mem(i, 0) else { unreachable!() };
        self.save_flags()?; self.i(Instruction::with2(Lea_r64_m, a, mm))?; self.i(Instruction::with2(Mov_r32_rm32, m32, kslot(i)))?; if n < 32 { self.i(Instruction::with2(And_rm32_imm32, m32, (1u32 << n) - 1))? }
        let mut top = self.a.create_label(); let mut end = self.a.create_label(); self.i(Instruction::with2(Test_rm32_r32, m32, m32))?; self.a.je(end)?;
        for (scan, last) in [(Bsr_r32_rm32, es - 1), (Bsf_r32_rm32, 0)] { self.i(Instruction::with2(scan, j32, m32))?; let mut p = Instruction::with2(Or_rm8_imm8, MemoryOperand::new(a, j, es as u32, last as i64, 1, false, Register::None), 0u32)?; p.set_has_lock_prefix(true); self.i(Ok(p))? }
        self.a.set_label(&mut top)?; self.i(Instruction::with2(Bsf_r32_rm32, j32, m32))?; let from = MemoryOperand::new(Register::None, j, es as u32, BUF, 8, false, Register::GS); let to = MemoryOperand::with_base_index_scale(a, j, es as u32);
        if es == 1 { self.i(Instruction::with2(Movzx_r32_rm8, v.full_register32(), from))?; self.i(Instruction::with2(Mov_rm8_r8, to, low8(v)))? } else { self.i(Instruction::with2(Movzx_r32_rm16, v.full_register32(), from))?; self.i(Instruction::with2(Mov_rm16_r16, to, Register::AX + v.number() as u32))? }
        self.i(Instruction::with2(VEX_Blsr_r32_rm32, m32, m32))?; self.a.jne(top)?; self.a.set_label(&mut end)?; self.a.nop()?; self.restore_flags()
    }

    // ---- narrowing moves ----
    /// vpmov{,s,us}{wb,dw,db,qd,qw,qb}: saturate in place, gather the low bytes of each lane, then join lanes and halves.
    fn narrow(&mut self, i: &Instruction, from: usize, to: usize, sat: Sat) -> R {
        use Code::*; let (vl, halves) = shape(i); let src = i.op1_register().number(); let tomem = in_mem(i, 0); let bytes = vl / from * to; let masked = i.op_mask() != Register::None;
        let t = self.take(i, 4)?; let g = if tomem && masked && to < 4 { Some([self.gpr(i)?, self.gpr(i)?, self.gpr(i)?, self.gpr(i)?]) } else { None };
        // bytes of one source lane that are kept: the first `keep` of each result lane, placed behind the other lane's in the upper one
        let keep = 16 * to / from; let ctl = c8(|j| { let (lane, b) = (j / 16, j % 16); let b = b.wrapping_sub(lane * keep); if b < keep { (b / to * from + b % to) as u8 } else { 0x80 } });
        for h in 0..halves {
            let a: Register = if src < 16 && h == 0 { y(src) } else { self.ld(t[h], gs(half(src, h)))?; t[h] };
            let bits = to * 8; let max = (1u64 << bits) - 1; let rep = |v: u64| if from == 8 { v } else if from == 4 { v & 0xffff_ffff | v << 32 } else { let v = v & 0xffff; v | v << 16 | v << 32 | v << 48 };
            let out = t[h];
            match sat {
                Sat::No => self.ld(out, a)?,
                Sat::Signed => { let (hi, lo) = (self.k64(rep(max >> 1)), self.k64(rep(!(max >> 1))));
                    if from == 8 { self.i3(VEX_Vpcmpgtq_ymm_ymm_ymmm256, t[2], a, hi)?; self.i(Instruction::with4(VEX_Vpblendvb_ymm_ymm_ymmm256_ymm, out, a, hi, t[2]))?; self.ld(t[3], lo)?; self.i3(VEX_Vpcmpgtq_ymm_ymm_ymmm256, t[2], t[3], out)?; self.i(Instruction::with4(VEX_Vpblendvb_ymm_ymm_ymmm256_ymm, out, out, t[3], t[2]))? }
                    else { let (mn, mx) = if from == 4 { (VEX_Vpminsd_ymm_ymm_ymmm256, VEX_Vpmaxsd_ymm_ymm_ymmm256) } else { (VEX_Vpminsw_ymm_ymm_ymmm256, VEX_Vpmaxsw_ymm_ymm_ymmm256) }; self.i3(mn, out, a, hi)?; self.i3(mx, out, out, lo)? } }
                Sat::Unsigned => {
                    if from == 8 { self.i(Instruction::with3(VEX_Vpsrlq_ymm_ymm_imm8, t[2], a, bits as u32))?; self.i3(VEX_Vpxor_ymm_ymm_ymmm256, t[3], t[3], t[3])?; self.i3(VEX_Vpcmpeqq_ymm_ymm_ymmm256, t[2], t[2], t[3])?; let ones = self.kbytes([0xff; 32]); self.i3(VEX_Vpandn_ymm_ymm_ymmm256, t[2], t[2], ones)?; self.i3(VEX_Vpor_ymm_ymm_ymmm256, out, a, t[2])? }
                    else { let m = self.k64(rep(max)); self.i3(if from == 4 { VEX_Vpminud_ymm_ymm_ymmm256 } else { VEX_Vpminuw_ymm_ymm_ymmm256 }, out, a, m)? } }
            }
            let c = self.kbytes(ctl);
            if vl == 16 { self.i3(VEX_Vpshufb_xmm_xmm_xmmm128, x(out.number()), x(out.number()), c)? }
            else { self.i3(VEX_Vpshufb_ymm_ymm_ymmm256, out, out, c)?; self.i(Instruction::with3(VEX_Vextracti128_xmmm128_ymm_imm8, x(t[2].number()), out, 1u32))?; self.i3(VEX_Vpor_xmm_xmm_xmmm128, x(out.number()), x(out.number()), x(t[2].number()))? }
        }
        let r = t[0];
        if halves == 2 { let (a, b) = (x(t[0].number()), x(t[1].number()));
            match 32 * to / from { 16 => self.i(Instruction::with4(VEX_Vinserti128_ymm_ymm_xmmm128_imm8, r, r, b, 1u32))?, 8 => self.i3(VEX_Vpunpcklqdq_xmm_xmm_xmmm128, a, a, b)?, _ => self.i3(VEX_Vpunpckldq_xmm_xmm_xmmm128, a, a, b)? } }
        if !tomem { self.finish(i, r, bytes, to, t[2], t[3])?; return Ok(true) }
        if !masked { self.store(mem(i, 0).unwrap(), r, bytes)? }
        else if to == 4 {
            self.mask(i.op_mask().number(), 4, 0, t[2])?; let valid = self.kbytes(first(bytes)); self.i3(VEX_Vpand_ymm_ymm_ymmm256, t[2], t[2], valid)?; let (small, m) = (bytes <= 16, mem(i, 0).unwrap());
            self.i(if small { Instruction::with3(VEX_Vpmaskmovd_m128_xmm_xmm, m, x(t[2].number()), x(r.number())) } else { Instruction::with3(VEX_Vpmaskmovd_m256_ymm_ymm, m, t[2], r) })?
        } else { self.st(gs(BUF), r)?; self.store_elements(i, to, bytes / to, g.unwrap())? }
        Ok(true)
    }
}

/// Shifts, rotates and funnel shifts.
impl Gen<'_> {
    /// vpsllvw, vpsrlvw, vpsravw: each dword holds two words, shifted apart with the dword shifts.
    fn shift_words(&mut self, i: &Instruction) -> R {
        use Code::*; let m = i.mnemonic(); let (low, high) = (self.k64(0x0000_ffff_0000_ffff), self.k64(0xffff_0000_ffff_0000));
        self.each(i, 2, &[1, 2], 3, |g, s, out, t| {
            let (a, c, ce, co, e) = (s[0], s[1], t[0], t[1], t[2]); g.i3(VEX_Vpand_ymm_ymm_ymmm256, ce, c, low)?; g.by(VEX_Vpsrld_ymm_ymm_imm8, co, c, 16)?;
            match m {
                Mnemonic::Vpsllvw => { g.i3(VEX_Vpsllvd_ymm_ymm_ymmm256, e, a, ce)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, e, e, low)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, out, a, high)?; g.i3(VEX_Vpsllvd_ymm_ymm_ymmm256, out, out, co)? }
                Mnemonic::Vpsrlvw => { g.i3(VEX_Vpand_ymm_ymm_ymmm256, e, a, low)?; g.i3(VEX_Vpsrlvd_ymm_ymm_ymmm256, e, e, ce)?; g.i3(VEX_Vpsrlvd_ymm_ymm_ymmm256, out, a, co)?; g.high_words(out, co)? }
                _ => { g.by(VEX_Vpslld_ymm_ymm_imm8, e, a, 16)?; g.by(VEX_Vpsrad_ymm_ymm_imm8, e, e, 16)?; g.i3(VEX_Vpsravd_ymm_ymm_ymmm256, e, e, ce)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, e, e, low)?; g.i3(VEX_Vpsravd_ymm_ymm_ymmm256, out, a, co)?; g.high_words(out, co)? }
            }
            g.i3(VEX_Vpor_ymm_ymm_ymmm256, out, out, e)
        })
    }
    /// Keep the upper word of every dword. `t` is scratch.
    fn high_words(&mut self, r: Register, t: Register) -> E { self.i3(Code::VEX_Vpxor_ymm_ymm_ymmm256, t, t, t)?; self.i(Instruction::with4(Code::VEX_Vpblendw_ymm_ymm_ymmm256_imm8, r, r, t, 0x55u32)) }
    /// Arithmetic shifts of qwords: flip negative numbers, shift in zeros, flip back.
    fn sraq(&mut self, i: &Instruction) -> R {
        use Code::*; let var = i.mnemonic() == Mnemonic::Vpsravq; let imm = i.op_kind(2) == OpKind::Immediate8;
        let count = if var || imm { None } else { let c = self.take(i, 1)?[0]; if in_mem(i, 2) { self.i(Instruction::with2(VEX_Vmovdqu_xmm_xmmm128, x(c.number()), mem(i, 0).unwrap()))? } else { let r = i.op2_register().number(); self.i(if r < 16 { Instruction::with2(VEX_Vmovdqa_xmm_xmmm128, x(c.number()), x(r)) } else { Instruction::with2(VEX_Vmovdqu_xmm_xmmm128, x(c.number()), gs(half(r, 0))) })? } Some(c) };
        let n = if imm { i.immediate8() as u32 } else { 0 };
        self.each(i, 8, if var { &[1, 2] } else { &[1] }, 2, |g, s, out, t| {
            let (a, sign, flipped) = (s[0], t[0], t[1]); g.i3(VEX_Vpxor_ymm_ymm_ymmm256, sign, sign, sign)?; g.i3(VEX_Vpcmpgtq_ymm_ymm_ymmm256, sign, sign, a)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, flipped, a, sign)?;
            if var { g.i3(VEX_Vpsrlvq_ymm_ymm_ymmm256, out, flipped, s[1])? } else if imm { g.by(VEX_Vpsrlq_ymm_ymm_imm8, out, flipped, n)? } else { g.i3(VEX_Vpsrlq_ymm_ymm_xmmm128, out, flipped, x(count.unwrap().number()))? }
            g.i3(VEX_Vpxor_ymm_ymm_ymmm256, out, out, sign)
        })
    }
    /// Shifts by an immediate that `lower1` leaves: those with a masked memory operand.
    fn shift_imm(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let (c, es) = match i.mnemonic() { Vpslld => (VEX_Vpslld_ymm_ymm_imm8, 4), Vpsllq => (VEX_Vpsllq_ymm_ymm_imm8, 8), Vpsllw => (VEX_Vpsllw_ymm_ymm_imm8, 2), Vpsrld => (VEX_Vpsrld_ymm_ymm_imm8, 4), Vpsrlq => (VEX_Vpsrlq_ymm_ymm_imm8, 8), Vpsrlw => (VEX_Vpsrlw_ymm_ymm_imm8, 2), Vpsrad => (VEX_Vpsrad_ymm_ymm_imm8, 4), _ => (VEX_Vpsraw_ymm_ymm_imm8, 2) };
        let n = i.immediate8() as u32; self.each(i, es, &[1], 0, |g, s, out, _| g.by(c, out, s[0], n))
    }
    /// vprold and friends: two shifts and an or. A count of zero leaves a shift by the whole width, which gives zero.
    fn rotate(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let m = i.mnemonic(); let q = matches!(m, Vprolq | Vprorq | Vprolvq | Vprorvq); let right = matches!(m, Vprord | Vprorq | Vprorvd | Vprorvq); let var = matches!(m, Vprolvd | Vprolvq | Vprorvd | Vprorvq); let w = if q { 64u32 } else { 32 };
        let (sl, sr, vl, vr, sub) = if q { (VEX_Vpsllq_ymm_ymm_imm8, VEX_Vpsrlq_ymm_ymm_imm8, VEX_Vpsllvq_ymm_ymm_ymmm256, VEX_Vpsrlvq_ymm_ymm_ymmm256, VEX_Vpsubq_ymm_ymm_ymmm256) } else { (VEX_Vpslld_ymm_ymm_imm8, VEX_Vpsrld_ymm_ymm_imm8, VEX_Vpsllvd_ymm_ymm_ymmm256, VEX_Vpsrlvd_ymm_ymm_ymmm256, VEX_Vpsubd_ymm_ymm_ymmm256) };
        let (top, width) = if q { (self.k64(63), self.k64(64)) } else { (self.k64(0x0000_001f_0000_001f), self.k64(0x0000_0020_0000_0020)) };
        if !var { let n = i.immediate8() as u32 % w; let n = if right { (w - n) % w } else { n }; return self.each(i, w as usize / 8, &[1], 1, |g, s, out, t| { g.by(sl, t[0], s[0], n)?; g.by(sr, out, s[0], w - n)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, out, out, t[0]) }) }
        self.each(i, w as usize / 8, &[1, 2], 3, |g, s, out, t| {
            let (a, c, n, back, u) = (s[0], s[1], t[0], t[1], t[2]); g.i3(VEX_Vpand_ymm_ymm_ymmm256, n, c, top)?; g.ld(back, width)?; g.i3(sub, back, back, n)?;
            g.i3(if right { vr } else { vl }, u, a, n)?; g.i3(if right { vl } else { vr }, out, a, back)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, out, out, u)
        })
    }
    /// vpslldq and vpsrldq work within 128-bit lanes, but the VEX forms take no memory operand.
    fn shift_bytes(&mut self, i: &Instruction) -> R {
        let c = if i.mnemonic() == Mnemonic::Vpslldq { Code::VEX_Vpslldq_ymm_ymm_imm8 } else { Code::VEX_Vpsrldq_ymm_ymm_imm8 }; let n = i.immediate8() as u32; self.each(i, 8, &[1], 0, |g, s, out, _| g.by(c, out, s[0], n))
    }
    fn abs_q(&mut self, i: &Instruction) -> R {
        use Code::*; self.each(i, 8, &[1], 1, |g, s, out, t| { g.i3(VEX_Vpxor_ymm_ymm_ymmm256, t[0], t[0], t[0])?; g.i3(VEX_Vpcmpgtq_ymm_ymm_ymmm256, t[0], t[0], s[0])?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, out, s[0], t[0])?; g.i3(VEX_Vpsubq_ymm_ymm_ymmm256, out, out, t[0]) })
    }
    /// vpshld, vpshrd and their variable forms: a shift of each operand towards the other, and an or.
    fn funnel(&mut self, i: &Instruction) -> R {
        use Code::*; let nm = format!("{:?}", i.mnemonic()); let right = nm.starts_with("Vpshr"); let var = nm.len() == 8; let w: u32 = match nm.as_bytes()[nm.len() - 1] { b'w' => 16, b'd' => 32, _ => 64 }; let es = w as usize / 8;
        // the operand that keeps its place and the one whose bits come in: immediate forms shift op1 and feed from op2, variable
        // forms shift the destination and feed from op1
        let ops: &[u32] = if var { &[0, 1, 2] } else { &[1, 2] };
        if !var {
            let n = i.immediate8() as u32 % w; let (sl, sr) = match w { 16 => (VEX_Vpsllw_ymm_ymm_imm8, VEX_Vpsrlw_ymm_ymm_imm8), 32 => (VEX_Vpslld_ymm_ymm_imm8, VEX_Vpsrld_ymm_ymm_imm8), _ => (VEX_Vpsllq_ymm_ymm_imm8, VEX_Vpsrlq_ymm_ymm_imm8) };
            let (keep, feed) = if right { (sr, sl) } else { (sl, sr) };
            return self.each(i, es, ops, 1, |g, s, out, t| { g.by(keep, t[0], s[0], n)?; g.by(feed, out, s[1], w - n)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, out, out, t[0]) });
        }
        if w > 16 {
            let (vl, vr, sub) = if w == 32 { (VEX_Vpsllvd_ymm_ymm_ymmm256, VEX_Vpsrlvd_ymm_ymm_ymmm256, VEX_Vpsubd_ymm_ymm_ymmm256) } else { (VEX_Vpsllvq_ymm_ymm_ymmm256, VEX_Vpsrlvq_ymm_ymm_ymmm256, VEX_Vpsubq_ymm_ymm_ymmm256) };
            let (top, width) = if w == 64 { (self.k64(63), self.k64(64)) } else { (self.k64(0x0000_001f_0000_001f), self.k64(0x0000_0020_0000_0020)) };
            let (keep, feed) = if right { (vr, vl) } else { (vl, vr) };
            return self.each(i, es, ops, 3, |g, s, out, t| { let (n, back, u) = (t[0], t[1], t[2]); g.i3(VEX_Vpand_ymm_ymm_ymmm256, n, s[2], top)?; g.ld(back, width)?; g.i3(sub, back, back, n)?; g.i3(keep, u, s[0], n)?; g.i3(feed, out, s[1], back)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, out, out, u) });
        }
        // words: build both words of a dword next to each other and shift the dword
        let (low, high, fifteen) = (self.k64(0x0000_ffff_0000_ffff), self.k64(0xffff_0000_ffff_0000), self.k64(0x0000_000f_0000_000f));
        self.each(i, es, ops, 4, |g, s, out, t| {
            // `hi:lo` is the value shifted: the destination is on top for a left shift and at the bottom for a right shift
            let (hi, lo) = if right { (s[1], s[0]) } else { (s[0], s[1]) }; let (e, n, u, c) = (t[0], t[1], t[2], t[3]); g.ld(c, s[2])?;
            g.by(VEX_Vpslld_ymm_ymm_imm8, e, hi, 16)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, lo, low)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, e, e, u)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, n, c, fifteen)?;
            g.i3(if right { VEX_Vpsrlvd_ymm_ymm_ymmm256 } else { VEX_Vpsllvd_ymm_ymm_ymmm256 }, e, e, n)?; if right { g.i3(VEX_Vpand_ymm_ymm_ymmm256, e, e, low)? } else { g.by(VEX_Vpsrld_ymm_ymm_imm8, e, e, 16)? }
            g.by(VEX_Vpsrld_ymm_ymm_imm8, u, lo, 16)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, out, hi, high)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, out, out, u)?; g.by(VEX_Vpsrld_ymm_ymm_imm8, n, c, 16)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, n, n, fifteen)?;
            g.i3(if right { VEX_Vpsrlvd_ymm_ymm_ymmm256 } else { VEX_Vpsllvd_ymm_ymm_ymmm256 }, out, out, n)?; if right { g.by(VEX_Vpslld_ymm_ymm_imm8, out, out, 16)? } else { g.high_words(out, n)? }
            g.i3(VEX_Vpor_ymm_ymm_ymmm256, out, out, e)
        })
    }
}

/// Permutes.
impl Gen<'_> {
    /// Every element permute as a permute of bytes. The table (both tables for vpermi2 and vpermt2) is copied to BUF, up to 128 bytes;
    /// each 16-byte piece of it is then shuffled with the low four bits of the byte index and kept where the higher bits name it.
    fn permute_bytes(&mut self, i: &Instruction) -> R {
        use Code::*; let (vl, halves) = shape(i); let nm = format!("{:?}", i.mnemonic()); let es: usize = if nm.ends_with("pd") { 8 } else if nm.ends_with("ps") { 4 } else { match nm.as_bytes()[nm.len() - 1] { b'b' => 1, b'w' => 2, b'd' => 4, _ => 8 } };
        let (index, tables): (u32, &[u32]) = if nm.starts_with("Vpermi2") { (0, &[1, 2]) } else if nm.starts_with("Vpermt2") { (1, &[0, 2]) } else { (1, &[2]) };
        let t = self.take(i, 7)?; let (tab, ix, v, hi, out, part, sc) = (t[0], t[1], t[2], t[3], t[4], t[5], t[6]);
        // all of the tables first: nothing is written while memory may still fault
        let mut size = 0; for &o in tables { for h in 0..halves { let r = self.load(i, o, h, tab)?; if vl == 16 { self.i(Instruction::with2(VEX_Vmovdqu_xmmm128_xmm, gs(BUF + size), x(r.number())))? } else { self.st(gs(BUF + size), r)? } size += vl.min(32) as i64 } }
        let lanes = size as usize / 16; let last = size as usize / es - 1;
        let count = self.kbytes(match es { 1 => [last as u8; 32], 2 => c16(|_| last as u16), 4 => c32(|_| last as u32), _ => c64(|_| last as u64) });
        let (spread, offsets) = (self.kbytes(c8(|j| (j % 16 / es * es) as u8)), self.kbytes(c8(|j| (j % es) as u8))); let high = self.kbytes([0x70; 32]);
        for h in 0..halves {
            let r = self.load(i, index, h, ix)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, v, r, count)?;
            if es > 1 { let (c, n) = match es { 2 => (VEX_Vpsllw_ymm_ymm_imm8, 1), 4 => (VEX_Vpslld_ymm_ymm_imm8, 2), _ => (VEX_Vpsllq_ymm_ymm_imm8, 3) }; self.by(c, v, v, n)?; self.i3(VEX_Vpshufb_ymm_ymm_ymmm256, v, v, spread)?; self.i3(VEX_Vpaddb_ymm_ymm_ymmm256, v, v, offsets)? }
            // byte indices are below 128, so vpshufb takes their low four bits
            if lanes > 1 { self.i3(VEX_Vpand_ymm_ymm_ymmm256, hi, v, high)? }
            for l in 0..lanes {
                let into = if l == 0 { out } else { part }; self.i(Instruction::with2(VEX_Vbroadcasti128_ymm_m128, into, gs(BUF + 16 * l as i64)))?; self.i3(VEX_Vpshufb_ymm_ymm_ymmm256, into, into, v)?;
                if lanes > 1 { let is = self.kbytes([(16 * l) as u8; 32]); self.i3(VEX_Vpcmpeqb_ymm_ymm_ymmm256, sc, hi, is)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, into, into, sc)? }
                if l > 0 { self.i3(VEX_Vpor_ymm_ymm_ymmm256, out, out, part)? }
            }
            if vl == 16 { self.low128(out)? } self.hold(i, h, out, es, sc)?;
        }
        Ok(true)
    }
    /// Byte `j` of the result is the eight bits of the qword of `b` around it that start where byte `j` of `a` says, wrapping around.
    /// Fetch the two bytes those bits lie in and shift the word with a multiplication.
    fn multishift(&mut self, i: &Instruction) -> R {
        use Code::*; let seven = self.kbytes([7; 32]); let one = self.kbytes([1; 32]); let base = self.kbytes(c8(|j| (j & 8) as u8));
        let (under, over) = (self.kbytes(c8(|j| [0u8, 128, 64, 32, 16, 8, 4, 2][j % 16 % 8] * (j % 16 < 8) as u8)), self.kbytes(c8(|j| (j % 16 == 0) as u8)));
        self.each(i, 1, &[1, 2], 7, |g, s, out, t| {
            let (a, b, shift, first, second, low, high, factor, u) = (s[0], s[1], t[0], t[1], t[2], t[3], t[4], t[5], t[6]);
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, shift, a, seven)?; g.by(VEX_Vpsrlw_ymm_ymm_imm8, u, a, 3)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, u, seven)?;
            g.i3(VEX_Vpaddb_ymm_ymm_ymmm256, first, u, one)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, first, first, seven)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, first, first, base)?; g.i3(VEX_Vpshufb_ymm_ymm_ymmm256, second, b, first)?;
            g.i3(VEX_Vpor_ymm_ymm_ymmm256, u, u, base)?; g.i3(VEX_Vpshufb_ymm_ymm_ymmm256, first, b, u)?;
            // factor 2^(8 - shift), as a low and a high byte
            g.ld(low, under)?; g.i3(VEX_Vpshufb_ymm_ymm_ymmm256, low, low, shift)?; g.ld(high, over)?; g.i3(VEX_Vpshufb_ymm_ymm_ymmm256, high, high, shift)?;
            g.i3(VEX_Vpunpcklbw_ymm_ymm_ymmm256, out, first, second)?; g.i3(VEX_Vpunpcklbw_ymm_ymm_ymmm256, factor, low, high)?; g.i3(VEX_Vpmullw_ymm_ymm_ymmm256, out, out, factor)?; g.by(VEX_Vpsrlw_ymm_ymm_imm8, out, out, 8)?;
            g.i3(VEX_Vpunpckhbw_ymm_ymm_ymmm256, u, first, second)?; g.i3(VEX_Vpunpckhbw_ymm_ymm_ymmm256, factor, low, high)?; g.i3(VEX_Vpmullw_ymm_ymm_ymmm256, u, u, factor)?; g.by(VEX_Vpsrlw_ymm_ymm_imm8, u, u, 8)?;
            g.i3(VEX_Vpackuswb_ymm_ymm_ymmm256, out, out, u)
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Sat { No, Signed, Unsigned }
