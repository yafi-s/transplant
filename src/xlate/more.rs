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
        let from = self.a.instructions().len(); let quiet = i.suppress_all_exceptions() && i.rounding_control() == iced_x86::RoundingControl::None; if quiet { self.i(Instruction::with1(Code::VEX_Vstmxcsr_m32, gs(BUF + 168)))? }
        let r = self.lower2(i).unwrap_or(false); if r && quiet { self.i(Instruction::with1(Code::VEX_Vldmxcsr_m32, gs(BUF + 168)))? } self.done()?; if !r { self.log = Default::default(); let to = self.a.instructions().len(); if to > from { self.drop.push((from, to)) } } Ok(r)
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
            Kaddb | Kaddw | Kaddd | Kaddq | Ktestb | Ktestw | Ktestd | Ktestq => self.kadd_ktest(i),
            Vpmovb2m | Vpmovw2m | Vpmovd2m | Vpmovq2m => self.vector_to_mask(i),
            Vpbroadcastmb2q | Vpbroadcastmw2d => self.mask_to_vector(i),
            Vmovss | Vmovsd => self.move_scalar(i),
            Vcmpss | Vcmpsd => self.compare_scalar(i),
            Vcomiss | Vcomisd | Vucomiss | Vucomisd => self.compare_flags(i),
            Vpinsrb | Vpinsrw | Vpinsrd | Vpinsrq | Vinsertps => self.insert_element(i),
            Vpextrb | Vpextrw | Vpextrd | Vpextrq | Vextractps => self.extract_element(i),
            Vmovlps | Vmovlpd | Vmovhps | Vmovhpd => self.move_half(i),
            Vpopcntb | Vpopcntw | Vpopcntd | Vpopcntq => self.popcount(i),
            Vplzcntd | Vplzcntq => self.leading_zeros(i),
            Vpconflictd | Vpconflictq => self.conflict(i),
            Vpcompressb | Vpcompressw | Vpcompressd | Vpcompressq | Vcompressps | Vcompresspd | Vpexpandb | Vpexpandw | Vpexpandd | Vpexpandq | Vexpandps | Vexpandpd => self.pack_elements(i),
            Vaesenc | Vaesenclast | Vaesdec | Vaesdeclast | Vpclmulqdq => self.lanes128(i),
            Vpmadd52luq | Vpmadd52huq => self.madd52(i),
            Vdbpsadbw => self.double_sad(i),
            Vpdpbusds | Vpdpwssds => self.dot_saturating(i),
            // `lower1` leaves those with a masked memory operand
            Vpminsq | Vpmaxsq | Vpminuq | Vpmaxuq => self.min_max_q(i),
            Vgf2p8affineqb | Vgf2p8affineinvqb => self.affine(i),
            Vgf2p8mulb => self.multiply_bytes(i),
            Vpshufbitqmb => self.shuffle_bits(i),
            Vrcp14ps | Vrcp14pd | Vrcp14ss | Vrcp14sd | Vrsqrt14ps | Vrsqrt14pd | Vrsqrt14ss | Vrsqrt14sd => self.reciprocal(i),
            Vfpclassps | Vfpclasspd | Vfpclassss | Vfpclasssd => self.classify(i),
            // `lower1` has the ones without a scale
            Vrndscaleps | Vrndscalepd | Vrndscaless | Vrndscalesd => self.round_scaled(i),
            Vgetexpps | Vgetexppd | Vgetexpss | Vgetexpsd => self.get_exponent(i),
            Vgetmantps | Vgetmantpd | Vgetmantss | Vgetmantsd => self.get_mantissa(i),
            Vrangeps | Vrangepd | Vrangess | Vrangesd => self.range(i),
            Vreduceps | Vreducepd | Vreducess | Vreducesd => self.reduce(i),
            Vscalefpd | Vscalefsd => self.scale_double(i),
            Valignd | Valignq => self.align(i),
            Vpscatterdd | Vpscatterdq | Vpscatterqd | Vpscatterqq | Vscatterdps | Vscatterdpd | Vscatterqps | Vscatterqpd => self.scatter(i),
            Vpgatherdd | Vpgatherdq | Vpgatherqd | Vpgatherqq | Vgatherdps | Vgatherdpd | Vgatherqps | Vgatherqpd => self.gathers(i),
            _ => self.convert(i),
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
        for (scan, last) in [(Bsr_r32_rm32, es - 1), (Bsf_r32_rm32, 0)] { self.i(Instruction::with2(scan, j32, m32))?; let mut p = Instruction::with2(Or_rm8_imm8, MemoryOperand::new(a, j, es as u32, last as i64, 1, false, i.segment_prefix()), 0u32)?; p.set_has_lock_prefix(true); self.i(Ok(p))? }
        self.a.set_label(&mut top)?; self.i(Instruction::with2(Bsf_r32_rm32, j32, m32))?; let from = MemoryOperand::new(Register::None, j, es as u32, BUF, 8, false, Register::GS); let to = in_segment(i.segment_prefix(), MemoryOperand::with_base_index_scale(a, j, es as u32));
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
        if !var { let n = i.immediate8() as u32 % w; let n = if right { (w - n) % w } else { n };
            // a rotation by whole bytes moves bytes: one shuffle instead of two shifts and an or
            if n % 8 == 0 { let (size, by) = (w as usize / 8, n as usize / 8); let order = self.kbytes(c8(|j| (j % 16 / size * size + (j % size + size - by) % size) as u8)); return self.each(i, size, &[1], 0, |g, s, out, _| g.i3(VEX_Vpshufb_ymm_ymm_ymmm256, out, s[0], order)) }
            return self.each(i, w as usize / 8, &[1], 1, |g, s, out, t| { g.by(sl, t[0], s[0], n)?; g.by(sr, out, s[0], w - n)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, out, out, t[0]) }) }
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

// ---- conversions between integers and floating point that have no VEX twin, and widening moves with a mask or a broadcast ----
const TWO31: u64 = 0x41e0_0000_0000_0000; const TWO32: u64 = 0x41f0_0000_0000_0000; const TWO52: u64 = 0x4330_0000_0000_0000; const TWO63: u64 = 0x43e0_0000_0000_0000; const TWO64: u64 = 0x43f0_0000_0000_0000;
const SIGN: u64 = 1 << 63;
fn twice(v: u32) -> u64 { v as u64 | (v as u64) << 32 }
/// The inverse of every byte in GF(2^8), and 0 for 0.
fn inverses() -> [u8; 256] {
    let times = |a: u8, mut b: u8| { let (mut a, mut p) = (a, 0u8); while b != 0 { if b & 1 != 0 { p ^= a } a = a << 1 ^ if a & 0x80 != 0 { 0x1b } else { 0 }; b >>= 1 } p };
    let mut o = [0u8; 256]; for a in 1..=255u8 { for b in 1..=255u8 { if times(a, b) == 1 { o[a as usize] = b; break } } } o
}
/// Predicates of vcmpps and vcmppd, both quiet.
const GE: u32 = 29; const LT: u32 = 17;

impl Gen<'_> {
    pub(super) fn convert(&mut self, i: &Instruction) -> R {
        use Mnemonic::*; let to = if i.op0_kind() == OpKind::Register { i.op0_register() } else { Register::None };
        match i.mnemonic() {
            Vcvtpd2dq | Vcvttpd2dq | Vcvtpd2udq | Vcvttpd2udq | Vcvtpd2ps | Vcvtqq2ps | Vcvtuqq2ps => self.convert_down(i),
            Vcvtps2udq | Vcvttps2udq => self.ps_to_udq(i),
            Vcvtps2qq | Vcvttps2qq | Vcvtps2uqq | Vcvttps2uqq | Vcvtpd2qq | Vcvttpd2qq | Vcvtpd2uqq | Vcvttpd2uqq => self.to_qword(i),
            Vcvtqq2pd | Vcvtuqq2pd => self.qq_to_pd(i),
            Vcvtudq2ps => self.udq_to_ps(i),
            Vcvtudq2pd | Vcvtdq2pd | Vcvtps2pd | Vcvtph2ps | Vpmovzxbw | Vpmovzxbd | Vpmovzxbq | Vpmovzxwd | Vpmovzxwq | Vpmovzxdq | Vpmovsxbw | Vpmovsxbd | Vpmovsxbq | Vpmovsxwd | Vpmovsxwq | Vpmovsxdq => self.widen(i),
            Vcvtss2si | Vcvtsd2si | Vcvttss2si | Vcvttsd2si if to.is_gpr() => self.to_int(i),
            Vcvtss2usi | Vcvtsd2usi | Vcvttss2usi | Vcvttsd2usi if to.is_gpr64() => self.to_u64(i),
            Vcvtsi2ss | Vcvtsi2sd | Vcvtusi2ss | Vcvtusi2sd => self.from_int(i),
            _ => Ok(false),
        }
    }

    /// `r` without what takes no part: elements the writemask turns off become zero, and for a 128-bit operation so does everything above.
    /// A floating-point instruction then raises no exception flags for them. The result is in `t` if anything had to be done.
    fn active(&mut self, i: &Instruction, es: usize, h: usize, r: Register, t: Register, m: Register) -> Result<Register, IcedError> {
        let (masked, small) = (i.op_mask() != Register::None, shape(i).0 == 16); if !masked && !small { return Ok(r) }
        if masked { self.mask(i.op_mask().number(), es, h, m)?; self.i3(Code::VEX_Vpand_ymm_ymm_ymmm256, t, m, r)? } else { self.ld(t, r)? }
        if small { self.low128(t)? } Ok(t)
    }
    /// Converting a denormal single to double raises the denormal flag, which converting it to an integer does not. Put in its place what
    /// rounds the same way: the smallest normal number of its sign, or with MXCSR.DAZ a zero. `BUF + 96` is used.
    fn tame(&mut self, v: Register, a: Register, b: Register, c: Register) -> E {
        use Code::*; let (abs, least, sign, zero) = (self.k64(twice(0x7fff_ffff)), self.k64(twice(0x0080_0000)), self.k64(twice(1 << 31)), self.kbytes([0; 32]));
        self.i(Instruction::with1(VEX_Vstmxcsr_m32, gs(BUF + 96)))?; self.i(Instruction::with2(VEX_Vpbroadcastd_ymm_xmmm32, a, gs(BUF + 96)))?; self.by(VEX_Vpslld_ymm_ymm_imm8, a, a, 25)?; self.by(VEX_Vpsrad_ymm_ymm_imm8, a, a, 31)?;
        // b = denormal: below the least normal number and above zero. `abs` is below 2^31, so signed compares do
        self.i3(VEX_Vpand_ymm_ymm_ymmm256, b, v, abs)?; self.i3(VEX_Vpcmpgtd_ymm_ymm_ymmm256, c, b, zero)?; let below = self.k64(twice(0x007f_ffff)); self.i3(VEX_Vpcmpgtd_ymm_ymm_ymmm256, b, b, below)?; self.i3(VEX_Vpandn_ymm_ymm_ymmm256, b, b, c)?;
        self.i3(VEX_Vpandn_ymm_ymm_ymmm256, a, a, least)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, c, v, sign)?; self.i3(VEX_Vpor_ymm_ymm_ymmm256, a, a, c)?; self.i(Instruction::with4(VEX_Vpblendvb_ymm_ymm_ymmm256_ymm, v, v, a, b))
    }
    /// The dword halves of four qword compare results.
    fn narrow_mask(&mut self, d: Register, q: Register, t: Register) -> E { self.i(Instruction::with3(Code::VEX_Vextracti128_xmmm128_ymm_imm8, x(t.number()), q, 1u32))?; self.i(Instruction::with4(Code::VEX_Vshufps_xmm_xmm_xmmm128_imm8, x(d.number()), x(q.number()), x(t.number()), 0x88u32)) }
    fn cmp_at(&mut self, pd: bool, d: Register, a: Register, b: MemoryOperand, p: u32) -> E { self.i(Instruction::with4(if pd { Code::VEX_Vcmppd_ymm_ymm_ymmm256_imm8 } else { Code::VEX_Vcmpps_ymm_ymm_ymmm256_imm8 }, d, a, b, p)) }

    /// Results half as wide as their sources: each half of the source gives four dwords.
    fn convert_down(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let m = i.mnemonic(); let (vl, halves) = shape(i); let part = i.op_mask() != Register::None && !i.is_broadcast() && in_mem(i, 1);
        let t = self.take_early(i, 9, part.then_some(8))?; let (mut src, r, high, t0, t1, t2, t3) = ([t[0], t[1]], t[2], t[3], t[4], t[5], t[6], t[7]);
        for h in 0..halves { src[h] = if part && h == 0 { self.mask(i.op_mask().number(), 8, 0, t[8])?; self.load_masked(t[0], t[8], mem(i, 0).unwrap(), 8, vl == 16)?; t[0] } else { self.load(i, 1, h, src[h])? } }
        for h in 0..halves { src[h] = self.active(i, 8, h, src[h], t[h], t[8])? }
        let rc = self.round_in(i)?;
        for h in 0..halves {
            let a = src[h]; let out = if h == 0 { r } else { high };
            match m {
                Vcvtpd2dq => self.i(Instruction::with2(VEX_Vcvtpd2dq_xmm_ymmm256, x(out.number()), a))?,
                Vcvttpd2dq => self.i(Instruction::with2(VEX_Vcvttpd2dq_xmm_ymmm256, x(out.number()), a))?,
                Vcvtpd2ps => self.i(Instruction::with2(VEX_Vcvtpd2ps_xmm_ymmm256, x(out.number()), a))?,
                Vcvtpd2udq | Vcvttpd2udq => {
                    // Round once quietly to see which elements fit, then round those again, which raises the precision flag for them alone.
                    // Everything after that is exact: values from 2^31 up are converted 2^31 lower and get the top bit back, and those
                    // that do not fit are made NaN, so that the conversion raises the invalid flag.
                    let how = if m == Vcvttpd2udq { 3u32 } else { 4 }; let (two31, two32, sign, ones) = (self.k64(TWO31), self.k64(TWO32), self.k64(twice(1 << 31)), self.kbytes([0xff; 32])); let zero = self.kbytes([0; 32]);
                    let (v, good, ge, spare) = (t0, t1, t2, t3);
                    self.i(Instruction::with3(VEX_Vroundpd_ymm_ymmm256_imm8, v, a, how | 8))?; self.cmp_at(true, good, v, zero, GE)?; self.cmp_at(true, ge, v, two32, LT)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, good, good, ge)?;
                    self.i3(VEX_Vpand_ymm_ymm_ymmm256, ge, a, good)?; self.i(Instruction::with3(VEX_Vroundpd_ymm_ymmm256_imm8, v, ge, how))?;
                    self.cmp_at(true, ge, v, two31, GE)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, spare, ge, two31)?; self.i3(VEX_Vsubpd_ymm_ymm_ymmm256, v, v, spare)?; self.i3(VEX_Vpandn_ymm_ymm_ymmm256, spare, good, ones)?; self.i3(VEX_Vpor_ymm_ymm_ymmm256, v, v, spare)?;
                    self.i(Instruction::with2(VEX_Vcvttpd2dq_xmm_ymmm256, x(out.number()), v))?;
                    self.narrow_mask(ge, ge, spare)?; self.i3(VEX_Vpand_xmm_xmm_xmmm128, x(ge.number()), x(ge.number()), sign)?; self.i3(VEX_Vpxor_xmm_xmm_xmmm128, x(out.number()), x(out.number()), x(ge.number()))?;
                    self.narrow_mask(good, good, spare)?; self.i3(VEX_Vpandn_xmm_xmm_xmmm128, x(good.number()), x(good.number()), ones)?; self.i3(VEX_Vpor_xmm_xmm_xmmm128, x(out.number()), x(out.number()), x(good.number()))?;
                }
                _ => { let unsigned = m == Vcvtuqq2ps; let value = if unsigned {
                        // halve values with the top bit set, keeping the lost bit, and double the result
                        let one = self.k64(1); self.i3(VEX_Vpxor_ymm_ymm_ymmm256, t0, t0, t0)?; self.i3(VEX_Vpcmpgtq_ymm_ymm_ymmm256, t0, t0, a)?; self.by(VEX_Vpsrlq_ymm_ymm_imm8, t1, a, 1)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, t2, a, one)?; self.i3(VEX_Vpor_ymm_ymm_ymmm256, t1, t1, t2)?; self.i(Instruction::with4(VEX_Vblendvpd_ymm_ymm_ymmm256_ymm, t1, a, t1, t0))?; t1 } else { a };
                    self.st(gs(BUF), value)?;
                    for j in 0..vl.min(32) as i64 / 8 { self.i(Instruction::with3(VEX_Vcvtsi2ss_xmm_xmm_rm64, x(t2.number()), x(t2.number()), gs(BUF + 8 * j)))?; self.i(Instruction::with2(VEX_Vmovss_m32_xmm, gs(BUF + 64 + 4 * j), x(t2.number())))? }
                    self.i(Instruction::with2(if vl == 16 { VEX_Vmovq_xmm_xmmm64 } else { VEX_Vmovdqu_xmm_xmmm128 }, x(out.number()), gs(BUF + 64)))?;
                    if unsigned { self.narrow_mask(t2, t0, t3)?; self.i3(VEX_Vpand_xmm_xmm_xmmm128, x(t2.number()), x(t2.number()), x(out.number()))?; self.i3(VEX_Vaddps_xmm_xmm_xmmm128, x(out.number()), x(out.number()), x(t2.number()))? } }
            }
        }
        self.round_out(rc)?;
        // two elements from an xmm source: nothing above them
        if vl == 16 { self.i(Instruction::with2(VEX_Vmovq_xmm_xmmm64, x(r.number()), x(r.number())))? }
        if halves == 2 { self.i(Instruction::with4(VEX_Vinserti128_ymm_ymm_xmmm128_imm8, r, r, x(high.number()), 1u32))? }
        self.finish(i, r, vl / 2, 4, t0, t1)?; Ok(true)
    }

    fn ps_to_udq(&mut self, i: &Instruction) -> R {
        use Code::*; let how = if i.mnemonic() == Mnemonic::Vcvttps2udq { 3u32 } else { 4 };
        let (two31, two32, sign, ones) = (self.k64(twice(0x4f00_0000)), self.k64(twice(0x4f80_0000)), self.k64(twice(1 << 31)), self.kbytes([0xff; 32])); let zero = self.kbytes([0; 32]);
        let rc = self.round_in(i)?; let mut half = 0;
        self.each(i, 4, &[1], 4, |g, s, out, t| {
            let (v, good, ge, copy) = (t[0], t[1], t[2], t[3]); let a = g.active(i, 4, half, s[0], copy, out)?; half += 1;
            // as for doubles, see `convert_down`
            g.i(Instruction::with3(VEX_Vroundps_ymm_ymmm256_imm8, v, a, how | 8))?; g.cmp_at(false, good, v, zero, GE)?; g.cmp_at(false, ge, v, two32, LT)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, good, good, ge)?;
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, ge, a, good)?; g.i(Instruction::with3(VEX_Vroundps_ymm_ymmm256_imm8, v, ge, how))?;
            g.cmp_at(false, ge, v, two31, GE)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, out, ge, two31)?; g.i3(VEX_Vsubps_ymm_ymm_ymmm256, v, v, out)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, out, good, ones)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, v, v, out)?;
            g.i(Instruction::with2(VEX_Vcvttps2dq_ymm_ymmm256, out, v))?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, ge, ge, sign)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, out, out, ge)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, good, good, ones)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, out, out, good)
        })?;
        self.round_out(rc)?; Ok(true)
    }

    /// The source of a conversion that widens, `bytes` long, copied to BUF + 64, reading no more memory than it has and none for elements
    /// of four bytes or more that the mask turns off.
    fn gather_source(&mut self, i: &Instruction, bytes: usize, from: usize, t: Register, m: Register) -> E {
        use Code::*; let w = x(t.number()); let masked = i.op_mask() != Register::None; let valid = self.kbytes(first(bytes));
        if i.is_broadcast() { let r = self.reg(i, 1, 0, t)?; self.ld(t, r)? }
        else if in_mem(i, 1) {
            let q = mem(i, 0).unwrap();
            if masked && from >= 4 { self.mask(i.op_mask().number(), from, 0, m)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, m, m, valid)?; self.load_masked(t, m, q, from, bytes <= 16)? }
            else { match bytes { 32 => self.ld(t, q)?, 16 => self.i(Instruction::with2(VEX_Vmovdqu_xmm_xmmm128, w, q))?, 8 => self.i(Instruction::with2(VEX_Vmovq_xmm_xmmm64, w, q))?, 4 => self.i(Instruction::with2(VEX_Vmovd_xmm_rm32, w, q))?, _ => { self.i3(VEX_Vpxor_xmm_xmm_xmmm128, w, w, w)?; self.i(Instruction::with4(VEX_Vpinsrw_xmm_xmm_r32m16_imm8, w, w, q, 0u32))? } } }
        } else { let r = i.op1_register().number(); let s: Src = if r < 16 { y(r).into() } else { gs(half(r, 0)).into() }; self.ld(t, s)? }
        // what is beyond the source or turned off must not raise exception flags
        if masked { self.mask(i.op_mask().number(), from, 0, m)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, m, m, valid)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, t, t, m)? } else if bytes < 32 { self.i3(VEX_Vpand_ymm_ymm_ymmm256, t, t, valid)? }
        self.st(gs(BUF + 64), t)
    }
    /// ps to qq and uqq and pd to the same: each element goes through a 64-bit general register.
    fn to_qword(&mut self, i: &Instruction) -> R {
        use Code::*; let m = i.mnemonic(); let (vl, halves) = shape(i); let nm = format!("{m:?}"); let trunc = nm.starts_with("Vcvtt"); let unsigned = nm.ends_with("uqq"); let single = nm.contains("ps2");
        let part = !single && i.op_mask() != Register::None && !i.is_broadcast() && in_mem(i, 1);
        // the register before the first load: recovery from a fault restores every register borrowed. A source of singles is half as long
        let g = self.gpr(i)?; let t = if single { self.take(i, 9)? } else { self.take_early(i, 9, part.then_some(8))? }; let (mut src, out, t0, t1, t2, flip, bad) = ([t[0], t[1]], t[2], t[3], t[4], t[5], [t[6], t[7]], t[8]);
        let spare = self.take(i, 2)?;
        if single { self.gather_source(i, vl / 2, 4, src[0], spare[0])?; self.ld(t0, gs(BUF + 64))?; self.tame(t0, t1, t2, spare[1])?; self.st(gs(BUF + 64), t0)? }
        else { for h in 0..halves { src[h] = if part && h == 0 { self.mask(i.op_mask().number(), 8, 0, spare[0])?; self.load_masked(t[0], spare[0], mem(i, 0).unwrap(), 8, vl == 16)?; t[0] } else { self.load(i, 1, h, src[h])? } } for h in 0..halves { src[h] = self.active(i, 8, h, src[h], t[h], spare[0])? } }
        let rc = self.round_in(i)?; let done = [out, spare[1]];
        for h in 0..halves {
            let mut a = src[h]; if single { self.i(Instruction::with2(VEX_Vcvtps2pd_ymm_xmmm128, t[h], gs(BUF + 64 + 16 * h as i64)))?; a = t[h] }
            if unsigned {
                // as in `convert_down`: round quietly to see what fits, round that again for the precision flag, make the rest NaN
                let (two63, two64, sign, ones) = (self.k64(TWO63), self.k64(TWO64), self.k64(SIGN), self.kbytes([0xff; 32])); let zero = self.kbytes([0; 32]); let how = if trunc { 3u32 } else { 4 };
                let (v, good, ge) = (t0, t1, t2);
                self.i(Instruction::with3(VEX_Vroundpd_ymm_ymmm256_imm8, v, a, how | 8))?; self.cmp_at(true, good, v, zero, GE)?; self.cmp_at(true, ge, v, two64, LT)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, good, good, ge)?;
                self.i3(VEX_Vpand_ymm_ymm_ymmm256, ge, a, good)?; self.i(Instruction::with3(VEX_Vroundpd_ymm_ymmm256_imm8, v, ge, how))?;
                self.cmp_at(true, ge, v, two63, GE)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, flip[h], ge, sign)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, ge, ge, two63)?; self.i3(VEX_Vsubpd_ymm_ymm_ymmm256, v, v, ge)?; self.i3(VEX_Vpandn_ymm_ymm_ymmm256, bad, good, ones)?; self.i3(VEX_Vpor_ymm_ymm_ymmm256, v, v, bad)?; self.st(gs(BUF), v)?;
            } else { self.st(gs(BUF), a)? }
            let c = if trunc || unsigned { VEX_Vcvttsd2si_r64_xmmm64 } else { VEX_Vcvtsd2si_r64_xmmm64 };
            for j in 0..vl.min(32) as i64 / 8 { self.i(Instruction::with2(c, g, gs(BUF + 8 * j)))?; self.i(Instruction::with2(Mov_rm64_r64, gs(BUF + 8 * j), g))? }
            self.ld(done[h], gs(BUF))?;
            if unsigned { self.i3(VEX_Vpxor_ymm_ymm_ymmm256, done[h], done[h], flip[h])?; self.i3(VEX_Vpor_ymm_ymm_ymmm256, done[h], done[h], bad)? }
            if vl == 16 { self.low128(done[h])? }
        }
        self.round_out(rc)?;
        for h in 0..halves { self.hold(i, h, done[h], 8, t0)? } Ok(true)
    }

    /// Two exact parts, high and low dword, and one addition that rounds.
    fn qq_to_pd(&mut self, i: &Instruction) -> R {
        use Code::*; let unsigned = i.mnemonic() == Mnemonic::Vcvtuqq2pd; let (two52, two32) = (self.k64(TWO52), self.k64(TWO32)); let odd = self.kbytes(c32(|j| (2 * (j % 4) + 1) as u32));
        let rc = self.round_in(i)?;
        let mut half = 0;
        self.each(i, 8, &[1], 5, |g, s, out, t| {
            let (hi, lo, z) = (t[0], t[1], t[2]); let a = g.active(i, 8, half, s[0], t[3], t[4])?; half += 1;
            if unsigned { g.by(VEX_Vpsrlq_ymm_ymm_imm8, hi, a, 32)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, hi, hi, two52)?; g.i3(VEX_Vsubpd_ymm_ymm_ymmm256, hi, hi, two52)? }
            else { g.ld(z, odd)?; g.i3(VEX_Vpermd_ymm_ymm_ymmm256, hi, z, a)?; g.i(Instruction::with2(VEX_Vcvtdq2pd_ymm_xmmm128, hi, x(hi.number())))? }
            g.i3(VEX_Vmulpd_ymm_ymm_ymmm256, hi, hi, two32)?;
            g.i3(VEX_Vpxor_ymm_ymm_ymmm256, z, z, z)?; g.i(Instruction::with4(VEX_Vpblendd_ymm_ymm_ymmm256_imm8, lo, a, z, 0xaau32))?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, lo, lo, two52)?; g.i3(VEX_Vsubpd_ymm_ymm_ymmm256, lo, lo, two52)?;
            // rounding downward, a sum of zero would be negative; only zero gives zero
            g.i3(VEX_Vpcmpeqq_ymm_ymm_ymmm256, z, z, a)?; g.i3(VEX_Vaddpd_ymm_ymm_ymmm256, out, hi, lo)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, out, z, out)
        })?;
        self.round_out(rc)?; Ok(true)
    }

    fn udq_to_ps(&mut self, i: &Instruction) -> R {
        use Code::*; let scale = self.k64(twice(0x4780_0000)); let rc = self.round_in(i)?;
        let mut half = 0;
        self.each(i, 4, &[1], 5, |g, s, out, t| {
            let (hi, lo, z) = (t[0], t[1], t[2]); let a = g.active(i, 4, half, s[0], t[3], t[4])?; half += 1; g.by(VEX_Vpsrld_ymm_ymm_imm8, hi, a, 16)?; g.i(Instruction::with2(VEX_Vcvtdq2ps_ymm_ymmm256, hi, hi))?; g.i3(VEX_Vmulps_ymm_ymm_ymmm256, hi, hi, scale)?;
            g.i3(VEX_Vpxor_ymm_ymm_ymmm256, z, z, z)?; g.i(Instruction::with4(VEX_Vpblendw_ymm_ymm_ymmm256_imm8, lo, a, z, 0xaau32))?; g.i(Instruction::with2(VEX_Vcvtdq2ps_ymm_ymmm256, lo, lo))?; g.i3(VEX_Vaddps_ymm_ymm_ymmm256, out, hi, lo)
        })?;
        self.round_out(rc)?; Ok(true)
    }

    /// Moves and conversions whose result elements are wider than the source's.
    fn widen(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let m = i.mnemonic(); let (vl, halves) = shape(i);
        let (c, from, to) = match m {
            Vpmovzxbw => (VEX_Vpmovzxbw_ymm_xmmm128, 1, 2), Vpmovzxbd => (VEX_Vpmovzxbd_ymm_xmmm64, 1, 4), Vpmovzxbq => (VEX_Vpmovzxbq_ymm_xmmm32, 1, 8), Vpmovzxwd => (VEX_Vpmovzxwd_ymm_xmmm128, 2, 4), Vpmovzxwq => (VEX_Vpmovzxwq_ymm_xmmm64, 2, 8), Vpmovzxdq => (VEX_Vpmovzxdq_ymm_xmmm128, 4, 8),
            Vpmovsxbw => (VEX_Vpmovsxbw_ymm_xmmm128, 1, 2), Vpmovsxbd => (VEX_Vpmovsxbd_ymm_xmmm64, 1, 4), Vpmovsxbq => (VEX_Vpmovsxbq_ymm_xmmm32, 1, 8), Vpmovsxwd => (VEX_Vpmovsxwd_ymm_xmmm128, 2, 4), Vpmovsxwq => (VEX_Vpmovsxwq_ymm_xmmm64, 2, 8), Vpmovsxdq => (VEX_Vpmovsxdq_ymm_xmmm128, 4, 8),
            Vcvtph2ps => (VEX_Vcvtph2ps_ymm_xmmm128, 2, 4), Vcvtps2pd => (VEX_Vcvtps2pd_ymm_xmmm128, 4, 8), _ => (VEX_Vcvtdq2pd_ymm_xmmm128, 4, 8) };
        if in_mem(i, 0) { return Ok(false) }
        let t = self.take(i, 4)?; self.gather_source(i, vl / to * from, from, t[0], t[1])?;
        for h in 0..halves {
            let at = gs(BUF + 64 + (32 * from / to * h) as i64); let out = t[1];
            if m == Vcvtudq2pd {
                // as a signed number 2^31 lower; the sum is never negative, but rounding downward may call zero that
                let (top, two31, abs) = (self.k64(twice(1 << 31)), self.k64(TWO31), self.k64(!SIGN)); self.ld(t[2], at)?; self.i3(VEX_Vpxor_ymm_ymm_ymmm256, t[2], t[2], top)?; self.i(Instruction::with2(c, out, x(t[2].number())))?; self.i3(VEX_Vaddpd_ymm_ymm_ymmm256, out, out, two31)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, out, out, abs)?
            } else { self.i(Instruction::with2(c, out, at))? }
            if vl == 16 { self.low128(out)? } self.hold(i, h, out, to, t[3])?;
        }
        Ok(true)
    }

    fn scalar_source(&self, i: &Instruction, n: u32) -> Src { if in_mem(i, n) { mem(i, 0).unwrap().into() } else { let r = i.op_register(n).number(); if r < 16 { x(r).into() } else { gs(half(r, 0)).into() } } }
    fn two(&mut self, c: Code, d: Register, s: Src) -> E { match s { Src::R(r) => self.i(Instruction::with2(c, d, r)), Src::M(m) => self.i(Instruction::with2(c, d, m)) } }

    /// To a signed integer: the VEX instructions do exactly this.
    fn to_int(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let wide = i.op0_register().is_gpr64(); let c = match (i.mnemonic(), wide) { (Vcvtss2si, false) => VEX_Vcvtss2si_r32_xmmm32, (Vcvtss2si, true) => VEX_Vcvtss2si_r64_xmmm32, (Vcvtsd2si, false) => VEX_Vcvtsd2si_r32_xmmm64, (Vcvtsd2si, true) => VEX_Vcvtsd2si_r64_xmmm64, (Vcvttss2si, false) => VEX_Vcvttss2si_r32_xmmm32, (Vcvttss2si, true) => VEX_Vcvttss2si_r64_xmmm32, (Vcvttsd2si, false) => VEX_Vcvttsd2si_r32_xmmm64, _ => VEX_Vcvttsd2si_r64_xmmm64 };
        let rc = self.round_in(i)?; let s = self.scalar_source(i, 1); self.two(c, i.op0_register(), s)?; self.round_out(rc)?; Ok(true)
    }
    /// To an unsigned 64-bit integer: round as a double, take 2^63 off large values and put it back as a bit.
    fn to_u64(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let m = i.mnemonic(); let single = matches!(m, Vcvtss2usi | Vcvttss2usi); let how = if matches!(m, Vcvttss2usi | Vcvttsd2usi) { 3u32 } else { 4 };
        let t = self.take(i, 8)?; let [v, r, big, u, good] = [x(t[0].number()), x(t[1].number()), x(t[2].number()), x(t[3].number()), x(t[4].number())];
        let (two63, two64, sign, ones, zero) = (self.k64(TWO63), self.k64(TWO64), self.k64(SIGN), self.kbytes([0xff; 32]), self.kbytes([0; 32]));
        let rc = self.round_in(i)?; let s = self.scalar_source(i, 1);
        if single { self.two(if in_mem(i, 1) { VEX_Vmovd_xmm_rm32 } else { VEX_Vmovq_xmm_xmmm64 }, v, s)?; self.tame(t[0], t[5], t[6], t[7])?; self.i(Instruction::with3(VEX_Vcvtss2sd_xmm_xmm_xmmm32, v, v, v))? } else { self.two(VEX_Vmovq_xmm_xmmm64, v, s)? }
        // as in `convert_down`: round quietly to see whether it fits, again for the precision flag, and make it NaN if it does not
        self.i(Instruction::with4(VEX_Vroundsd_xmm_xmm_xmmm64_imm8, r, v, v, how | 8))?; self.i(Instruction::with4(VEX_Vcmpsd_xmm_xmm_xmmm64_imm8, good, r, zero, GE))?; self.i(Instruction::with4(VEX_Vcmpsd_xmm_xmm_xmmm64_imm8, u, r, two64, LT))?; self.i3(VEX_Vpand_xmm_xmm_xmmm128, good, good, u)?;
        self.i3(VEX_Vpand_xmm_xmm_xmmm128, v, v, good)?; self.i(Instruction::with4(VEX_Vroundsd_xmm_xmm_xmmm64_imm8, r, v, v, how))?;
        self.i(Instruction::with4(VEX_Vcmpsd_xmm_xmm_xmmm64_imm8, big, r, two63, GE))?; self.i3(VEX_Vpand_xmm_xmm_xmmm128, u, big, two63)?; self.i3(VEX_Vsubsd_xmm_xmm_xmmm64, u, r, u)?; self.i3(VEX_Vpandn_xmm_xmm_xmmm128, good, good, ones)?; self.i3(VEX_Vpor_xmm_xmm_xmmm128, u, u, good)?;
        let g = i.op0_register(); self.i(Instruction::with2(VEX_Vcvttsd2si_r64_xmmm64, g, u))?; self.i(Instruction::with2(VEX_Vmovq_xmm_rm64, u, g))?; self.i3(VEX_Vpand_xmm_xmm_xmmm128, big, big, sign)?; self.i3(VEX_Vpxor_xmm_xmm_xmmm128, u, u, big)?; self.i3(VEX_Vpor_xmm_xmm_xmmm128, u, u, good)?; self.i(Instruction::with2(VEX_Vmovq_rm64_xmm, g, u))?;
        self.round_out(rc)?; Ok(true)
    }
    /// From an integer to a scalar, the rest of the low 128 bits from the first source.
    fn from_int(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let m = i.mnemonic(); let unsigned = matches!(m, Vcvtusi2ss | Vcvtusi2sd); let single = matches!(m, Vcvtsi2ss | Vcvtusi2ss);
        let wide = if in_mem(i, 2) { i.memory_size().size() == 8 } else { i.op2_register().is_gpr64() }; if unsigned && !wide { return Ok(false) }
        let c = match (single, wide || unsigned) { (true, false) => VEX_Vcvtsi2ss_xmm_xmm_rm32, (true, true) => VEX_Vcvtsi2ss_xmm_xmm_rm64, (false, false) => VEX_Vcvtsi2sd_xmm_xmm_rm32, _ => VEX_Vcvtsi2sd_xmm_xmm_rm64 };
        let t = self.take(i, 6)?; let d = x(t[0].number()); let a = self.reg(i, 1, 0, t[1])?; let a = x(a.number()); let s: Src = if in_mem(i, 2) { mem(i, 0).unwrap().into() } else { i.op2_register().into() };
        let (v, top, low, u) = (x(t[2].number()), x(t[3].number()), x(t[4].number()), x(t[5].number()));
        if unsigned {
            // halve a number with the top bit set, keeping the lost bit, and double the result
            let one = self.k64(1); self.two(VEX_Vmovq_xmm_rm64, v, s)?; self.i3(VEX_Vpxor_xmm_xmm_xmmm128, top, top, top)?; self.i3(VEX_Vpcmpgtq_xmm_xmm_xmmm128, top, top, v)?; self.i(Instruction::with3(VEX_Vpsrlq_xmm_xmm_imm8, low, v, 1u32))?; self.i3(VEX_Vpand_xmm_xmm_xmmm128, u, v, one)?; self.i3(VEX_Vpor_xmm_xmm_xmmm128, low, low, u)?; self.i(Instruction::with4(VEX_Vblendvpd_xmm_xmm_xmmm128_xmm, v, v, low, top))?; self.i(Instruction::with2(VEX_Vmovq_xmmm64_xmm, gs(BUF), v))?;
        }
        let rc = self.round_in(i)?;
        if unsigned { self.i(Instruction::with3(c, d, a, gs(BUF)))?; self.i3(VEX_Vpand_xmm_xmm_xmmm128, u, d, top)?; self.i3(if single { VEX_Vaddss_xmm_xmm_xmmm32 } else { VEX_Vaddsd_xmm_xmm_xmmm64 }, d, d, u)? }
        else { match s { Src::R(q) => self.i(Instruction::with3(c, d, a, q))?, Src::M(q) => self.i(Instruction::with3(c, d, a, q))? } }
        self.round_out(rc)?; self.hold(i, 0, t[0], 4, t[1])?; Ok(true)
    }
}

// ---- opmasks and single elements ----
/// Opmask instructions `lower1` lacks, and the instructions that move, compare or take apart single elements.
impl Gen<'_> {
    /// Opmask slot `r` cut to `bits` bits in the low qword of `d`, zeros above.
    fn kload(&mut self, d: Register, r: Register, bits: u32) -> E {
        let w = x(d.number()); self.i(Instruction::with2(Code::VEX_Vmovq_xmm_xmmm64, w, gs(K + 8 * r.number() as i64)))?;
        if bits < 64 { let a = self.pool.at(c64(|j| if j % 2 == 0 { (1 << bits) - 1 } else { 0 })); self.i3(Code::VEX_Vpand_xmm_xmm_xmmm128, w, w, rip(a))? } Ok(())
    }
    fn kadd_ktest(&mut self, i: &Instruction) -> R {
        use Code::*; let nm = format!("{:?}", i.mnemonic()); let bits = match nm.as_bytes()[nm.len() - 1] { b'b' => 8u32, b'w' => 16, b'd' => 32, _ => 64 };
        // without a vector register to spare, `lea` adds in general registers
        if nm.starts_with("Kadd") && self.low.is_empty() {
            let slot = |r: Register| gs(K + 8 * r.number() as i64); let g = self.gpr(i)?; let c = self.gpr(i)?; self.load_mask(g, slot(i.op1_register()), bits)?; self.load_mask(c, slot(i.op2_register()), bits)?;
            self.i(Instruction::with2(Lea_r64_m, g, MemoryOperand::with_base_index(g, c)))?; self.narrow_gpr(g, bits)?; self.i(Instruction::with2(Mov_rm64_r64, slot(i.op0_register()), g))?; return Ok(true)
        }
        let t = self.take(i, 2)?; let (a, b) = (x(t[0].number()), x(t[1].number()));
        if nm.starts_with("Kadd") {
            self.kload(t[0], i.op1_register(), bits)?; self.kload(t[1], i.op2_register(), bits)?; self.i3(VEX_Vpaddq_xmm_xmm_xmmm128, a, a, b)?;
            if bits < 64 { let m = self.pool.at(c64(|j| if j % 2 == 0 { (1 << bits) - 1 } else { 0 })); self.i3(VEX_Vpand_xmm_xmm_xmmm128, a, a, rip(m))? }
            self.i(Instruction::with2(VEX_Vmovq_xmmm64_xmm, gs(K + 8 * i.op0_register().number() as i64), a))?;
        } else {
            // vptest sets ZF for a & b == 0 and CF for !a & b == 0 and clears the other status flags, as ktest does
            self.kload(t[0], i.op0_register(), bits)?; self.kload(t[1], i.op1_register(), bits)?; self.i(Instruction::with2(VEX_Vptest_xmm_xmmm128, a, b))?;
        }
        Ok(true)
    }
    /// vpmovb2m and friends: the top bit of every element.
    fn vector_to_mask(&mut self, i: &Instruction) -> R {
        use Code::*; let (vl, halves) = shape(i); let es = match i.mnemonic() { Mnemonic::Vpmovb2m => 1usize, Mnemonic::Vpmovw2m => 2, Mnemonic::Vpmovd2m => 4, _ => 8 };
        let t = self.take(i, 3)?; let g0 = self.gpr(i)?; let g1 = self.gpr(i)?;
        for h in 0..halves {
            let a = self.load(i, 1, h, t[0])?; let e = if h == 0 { g0 } else { g1 }.full_register32();
            match es { 1 => self.i(Instruction::with2(VEX_Vpmovmskb_r32_ymm, e, a))?, 4 => self.i(Instruction::with2(VEX_Vmovmskps_r32_ymm, e, a))?, 8 => self.i(Instruction::with2(VEX_Vmovmskpd_r32_ymm, e, a))?,
                _ => { self.i3(VEX_Vpxor_ymm_ymm_ymmm256, t[1], t[1], t[1])?; self.i3(VEX_Vpacksswb_ymm_ymm_ymmm256, t[2], a, t[1])?; self.i(Instruction::with3(VEX_Vpermq_ymm_ymmm256_imm8, t[2], t[2], 0xd8u32))?; self.i(Instruction::with2(VEX_Vpmovmskb_r32_ymm, e, t[2]))? } }
        }
        if halves == 2 { self.i(Instruction::with3(VEX_Rorx_r64_rm64_imm8, g1, g1, 64 - 32 / es as u32))?; self.i(Instruction::with2(Lea_r64_m, g0, MemoryOperand::with_base_index(g0, g1)))? }
        let w = x(t[0].number()); self.i(Instruction::with2(VEX_Vmovq_xmm_rm64, w, g0))?; let n = vl / es; if n < 64 { let m = self.pool.at(c64(|j| if j % 2 == 0 { (1 << n) - 1 } else { 0 })); self.i3(VEX_Vpand_xmm_xmm_xmmm128, w, w, rip(m))? }
        self.i(Instruction::with2(VEX_Vmovq_xmmm64_xmm, gs(K + 8 * i.op0_register().number() as i64), w))?; Ok(true)
    }
    fn mask_to_vector(&mut self, i: &Instruction) -> R {
        let (es, bits) = if i.mnemonic() == Mnemonic::Vpbroadcastmb2q { (8, 0xffu64) } else { (4, 0xffff) }; let (vl, halves) = shape(i); let t = self.take(i, 2)?;
        let m = self.k64(if es == 8 { bits } else { bits | bits << 32 }); self.i(Instruction::with2(if es == 8 { Code::VEX_Vpbroadcastq_ymm_xmmm64 } else { Code::VEX_Vpbroadcastd_ymm_xmmm32 }, t[0], gs(K + 8 * i.op1_register().number() as i64)))?; self.i3(Code::VEX_Vpand_ymm_ymm_ymmm256, t[0], t[0], m)?;
        if vl == 16 { self.low128(t[0])? } for h in 0..halves { self.hold(i, h, t[0], es, t[1])? } Ok(true)
    }
    /// Write a whole xmm result (upper half zero) with no writemask.
    fn set_low(&mut self, i: &Instruction, r: Register) -> E { let d = i.op0_register().number(); if d < 16 { self.ld(y(d), r) } else { self.st(gs(half(d, 0)), r) } }
    /// vmovss and vmovsd: element 0 under the mask, the rest from the first source, or zero.
    fn move_scalar(&mut self, i: &Instruction) -> R {
        use Code::*; let es = if i.mnemonic() == Mnemonic::Vmovss { 4 } else { 8 }; let masked = i.op_mask() != Register::None; let t = self.take(i, 4)?; let (m, v, w) = (t[0], t[1], t[2]); let (xm, xv) = (x(m.number()), x(v.number()));
        let only = self.kbytes(first(es)); if masked { self.mask(i.op_mask().number(), es, 0, m)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, m, m, only)? }
        if in_mem(i, 0) {
            let s = self.load(i, 1, 0, v)?; let to = mem(i, 0).unwrap(); let s = x(s.number());
            if masked { self.i(Instruction::with3(if es == 4 { VEX_Vpmaskmovd_m128_xmm_xmm } else { VEX_Vpmaskmovq_m128_xmm_xmm }, to, xm, s))? } else { self.i(Instruction::with2(if es == 4 { VEX_Vmovd_rm32_xmm } else { VEX_Vmovq_xmmm64_xmm }, to, s))? }
            return Ok(true);
        }
        // the new element, then the old one of the destination where the mask is off and merging
        if in_mem(i, 1) { let q = mem(i, 0).unwrap(); if masked { self.i(Instruction::with3(if es == 4 { VEX_Vpmaskmovd_xmm_xmm_m128 } else { VEX_Vpmaskmovq_xmm_xmm_m128 }, xv, xm, q))? } else { self.i(Instruction::with2(if es == 4 { VEX_Vmovd_xmm_rm32 } else { VEX_Vmovq_xmm_xmmm64 }, xv, q))? } }
        else { let r = self.load(i, 2, 0, v)?; self.ld(v, r)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, v, v, if masked { Src::R(m) } else { Src::M(only) })? }
        if masked && !i.zeroing_masking() { let d = i.op0_register().number(); let old: Src = if d < 16 { y(d).into() } else { gs(half(d, 0)).into() }; self.i3(VEX_Vpandn_ymm_ymm_ymmm256, w, m, only)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, w, w, old)?; self.i3(VEX_Vpor_ymm_ymm_ymmm256, v, v, w)? }
        if i.op_count() == 3 { let a = self.load(i, 1, 0, w)?; self.ld(t[3], only)?; self.i3(VEX_Vpandn_xmm_xmm_xmmm128, x(t[3].number()), x(t[3].number()), x(a.number()))?; self.i3(VEX_Vpor_xmm_xmm_xmmm128, xv, xv, x(t[3].number()))? }
        self.set_low(i, v)?; Ok(true)
    }
    /// vcmpss and vcmpsd into a mask register.
    fn compare_scalar(&mut self, i: &Instruction) -> R {
        use Code::*; let es = if i.mnemonic() == Mnemonic::Vcmpss { 4 } else { 8 }; let masked = i.op_mask() != Register::None; let t = self.take(i, 4)?; let mut a = self.load(i, 1, 0, t[0])?; let v = x(t[1].number()); let m = t[2];
        // with the mask off both operands are zero, so that no exception flag is raised and no memory read
        if masked { self.mask(i.op_mask().number(), es, 0, m)?; let only = self.kbytes(first(es)); self.i3(VEX_Vpand_ymm_ymm_ymmm256, m, m, only)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, t[0], m, a)?; a = t[0] }
        if in_mem(i, 2) { let q = mem(i, 0).unwrap(); if masked { self.i(Instruction::with3(if es == 4 { VEX_Vpmaskmovd_xmm_xmm_m128 } else { VEX_Vpmaskmovq_xmm_xmm_m128 }, v, x(m.number()), q))? } else { self.i(Instruction::with2(if es == 4 { VEX_Vmovd_xmm_rm32 } else { VEX_Vmovq_xmm_xmmm64 }, v, q))? } }
        else { let r = self.load(i, 2, 0, t[1])?; if masked { self.i3(VEX_Vpand_ymm_ymm_ymmm256, t[1], m, r)? } else { self.ld(t[1], r)? } }
        let r = x(t[3].number()); self.i(Instruction::with4(if es == 4 { VEX_Vcmpss_xmm_xmm_xmmm32_imm8 } else { VEX_Vcmpsd_xmm_xmm_xmmm64_imm8 }, r, x(a.number()), v, i.immediate8() as u32))?;
        let one = self.pool.at(c64(|j| (j % 2 == 0) as u64)); self.i3(VEX_Vpand_xmm_xmm_xmmm128, r, r, rip(one))?; if masked { self.i(Instruction::with2(VEX_Vmovq_xmm_xmmm64, v, kslot(i)))?; self.i3(VEX_Vpand_xmm_xmm_xmmm128, r, r, v)? }
        self.i(Instruction::with2(VEX_Vmovq_xmmm64_xmm, gs(K + 8 * i.op0_register().number() as i64), r))?; Ok(true)
    }
    /// vcomiss and friends: the VEX instruction sets the flags the same way.
    fn compare_flags(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let c = match i.mnemonic() { Vcomiss => VEX_Vcomiss_xmm_xmmm32, Vcomisd => VEX_Vcomisd_xmm_xmmm64, Vucomiss => VEX_Vucomiss_xmm_xmmm32, _ => VEX_Vucomisd_xmm_xmmm64 };
        let t = self.take(i, 1)?; let a = self.load_low(i, 0, t[0])?; let b = self.scalar_source(i, 1); self.two(c, a, b)?; Ok(true)
    }
    /// Operand `n`, an xmm register, as a real register.
    fn load_low(&mut self, i: &Instruction, n: u32, t: Register) -> Result<Register, IcedError> { let r = i.op_register(n).number(); if r < 16 { return Ok(x(r)) } self.i(Instruction::with2(Code::VEX_Vmovdqu_xmm_xmmm128, x(t.number()), gs(half(r, 0))))?; Ok(x(t.number())) }
    fn insert_element(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let c = match i.mnemonic() { Vpinsrb => VEX_Vpinsrb_xmm_xmm_r32m8_imm8, Vpinsrw => VEX_Vpinsrw_xmm_xmm_r32m16_imm8, Vpinsrd => VEX_Vpinsrd_xmm_xmm_rm32_imm8, Vpinsrq => VEX_Vpinsrq_xmm_xmm_rm64_imm8, _ => VEX_Vinsertps_xmm_xmm_xmmm32_imm8 };
        let t = self.take(i, 3)?; let a = self.load_low(i, 1, t[0])?; let d = x(t[1].number()); let n = i.immediate8() as u32;
        if in_mem(i, 2) { self.i(Instruction::with4(c, d, a, mem(i, 0).unwrap(), n))? } else { let r = i.op2_register(); // the VEX forms name the 32-bit register, except for qwords
            let b = if r.is_vector_register() { self.load_low(i, 2, t[2])? } else if i.mnemonic() == Vpinsrq { r } else { r.full_register32() }; self.i(Instruction::with4(c, d, a, b, n))? }
        self.set_low(i, t[1])?; Ok(true)
    }
    fn extract_element(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let c = match i.mnemonic() { Vpextrb => VEX_Vpextrb_r32m8_xmm_imm8, Vpextrw => if format!("{:?}", i.code()).contains("r32m16") || format!("{:?}", i.code()).contains("r64m16") { VEX_Vpextrw_r32m16_xmm_imm8 } else { VEX_Vpextrw_r32_xmm_imm8 }, Vpextrd => VEX_Vpextrd_rm32_xmm_imm8, Vpextrq => VEX_Vpextrq_rm64_xmm_imm8, _ => VEX_Vextractps_rm32_xmm_imm8 };
        let t = self.take(i, 1)?; let a = self.load_low(i, 1, t[0])?; let n = i.immediate8() as u32;
        if in_mem(i, 0) { self.i(Instruction::with3(c, mem(i, 0).unwrap(), a, n))? } else { let r = i.op0_register(); self.i(Instruction::with3(c, if i.mnemonic() == Vpextrq { r } else { r.full_register32() }, a, n))? }
        Ok(true)
    }
    /// vmovlps, vmovhps and their pd forms: eight bytes of memory and one half of an xmm register.
    fn move_half(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let m = i.mnemonic(); let t = self.take(i, 2)?;
        if in_mem(i, 0) { let c = match m { Vmovlps => VEX_Vmovlps_m64_xmm, Vmovlpd => VEX_Vmovlpd_m64_xmm, Vmovhps => VEX_Vmovhps_m64_xmm, _ => VEX_Vmovhpd_m64_xmm }; let a = self.load_low(i, 1, t[0])?; self.i(Instruction::with2(c, mem(i, 0).unwrap(), a))?; return Ok(true) }
        if !in_mem(i, 2) { return Ok(false) }
        let c = match m { Vmovlps => VEX_Vmovlps_xmm_xmm_m64, Vmovlpd => VEX_Vmovlpd_xmm_xmm_m64, Vmovhps => VEX_Vmovhps_xmm_xmm_m64, _ => VEX_Vmovhpd_xmm_xmm_m64 }; let a = self.load_low(i, 1, t[0])?; self.i(Instruction::with3(c, x(t[1].number()), a, mem(i, 0).unwrap()))?; self.set_low(i, t[1])?; Ok(true)
    }
}

// ---- bit counting, element packing, AES, carry-less multiplication, 52-bit multiply-add ----
/// Bit counting, conflict detection, byte and word compress and expand, AES, carry-less multiply and 52-bit multiply-add.
impl Gen<'_> {
    /// Ones counted per element of `es` bytes, from a nibble table. `u` and `v` are scratch.
    fn count_ones(&mut self, out: Register, a: Register, es: usize, u: Register, v: Register) -> E {
        use Code::*; let (nibble, table) = (self.kbytes([0x0f; 32]), self.kbytes(c8(|j| (j % 16).count_ones() as u8)));
        self.i3(VEX_Vpand_ymm_ymm_ymmm256, u, a, nibble)?; self.by(VEX_Vpsrlw_ymm_ymm_imm8, v, a, 4)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, v, v, nibble)?;
        self.ld(out, table)?; self.i3(VEX_Vpshufb_ymm_ymm_ymmm256, u, out, u)?; self.i3(VEX_Vpshufb_ymm_ymm_ymmm256, v, out, v)?; self.i3(VEX_Vpaddb_ymm_ymm_ymmm256, out, u, v)?;
        match es {
            1 => Ok(()), 8 => { self.i3(VEX_Vpxor_ymm_ymm_ymmm256, u, u, u)?; self.i3(VEX_Vpsadbw_ymm_ymm_ymmm256, out, out, u) }
            _ => { let ones = self.kbytes([1; 32]); self.i3(VEX_Vpmaddubsw_ymm_ymm_ymmm256, out, out, ones)?; if es == 4 { let w = self.k64(0x0001_0001_0001_0001); self.i3(VEX_Vpmaddwd_ymm_ymm_ymmm256, out, out, w)? } Ok(()) }
        }
    }
    fn popcount(&mut self, i: &Instruction) -> R {
        let es = match i.mnemonic() { Mnemonic::Vpopcntb => 1, Mnemonic::Vpopcntw => 2, Mnemonic::Vpopcntd => 4, _ => 8 };
        self.each(i, es, &[1], 2, |g, s, out, t| g.count_ones(out, s[0], es, t[0], t[1]))
    }
    /// Leading zeros: copy the highest one into every bit below it, then count the zeros left.
    fn leading_zeros(&mut self, i: &Instruction) -> R {
        use Code::*; let q = i.mnemonic() == Mnemonic::Vplzcntq; let (es, shift) = if q { (8, VEX_Vpsrlq_ymm_ymm_imm8) } else { (4, VEX_Vpsrld_ymm_ymm_imm8) };
        self.each(i, es, &[1], 4, |g, s, out, t| {
            let (w, u, v, p) = (t[0], t[1], t[2], t[3]); g.ld(w, s[0])?; for n in [1u32, 2, 4, 8, 16, 32].into_iter().take_while(|n| *n < 8 * es as u32) { g.by(shift, u, w, n)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, w, w, u)? }
            let ones = g.kbytes([0xff; 32]); g.i3(VEX_Vpxor_ymm_ymm_ymmm256, p, w, ones)?; g.count_ones(out, p, es, u, v)
        })
    }
    /// Element `j` gets a bit for every earlier element equal to it. The source is copied to BUF and compared one element at a time.
    fn conflict(&mut self, i: &Instruction) -> R {
        use Code::*; let (vl, halves) = shape(i); let q = i.mnemonic() == Mnemonic::Vpconflictq; let es = if q { 8 } else { 4 };
        let (bc, eq, gt, sub, add) = if q { (VEX_Vpbroadcastq_ymm_xmmm64, VEX_Vpcmpeqq_ymm_ymm_ymmm256, VEX_Vpcmpgtq_ymm_ymm_ymmm256, VEX_Vpsubq_ymm_ymm_ymmm256, VEX_Vpaddq_ymm_ymm_ymmm256) } else { (VEX_Vpbroadcastd_ymm_xmmm32, VEX_Vpcmpeqd_ymm_ymm_ymmm256, VEX_Vpcmpgtd_ymm_ymm_ymmm256, VEX_Vpsubd_ymm_ymm_ymmm256, VEX_Vpaddd_ymm_ymm_ymmm256) };
        // the whole source is read, whatever the writemask: elements that are off still count for the others
        let t = self.take_early(i, 9, None)?;
        for h in 0..halves { let a = self.load(i, 1, h, t[0])?; self.st(gs(BUF + 32 * h as i64), a)? }
        for h in 0..halves {
            let (v, seen, cur, bit, ones, b, after, index) = (t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7]);
            self.ld(v, gs(BUF + 32 * h as i64))?; self.i3(VEX_Vpxor_ymm_ymm_ymmm256, seen, seen, seen)?; self.i3(VEX_Vpxor_ymm_ymm_ymmm256, cur, cur, cur)?; self.i3(VEX_Vpcmpeqd_ymm_ymm_ymmm256, ones, ones, ones)?;
            let first_one = if q { self.k64(1) } else { self.k64(0x0000_0001_0000_0001) }; self.ld(bit, first_one)?;
            let at = if q { c64(|j| (4 * h + j) as u64) } else { c32(|j| (8 * h + j) as u32) }; let at = self.kbytes(at); self.ld(index, at)?;
            // element k is compared only for the elements after it: `cur` is k and `bit` is 1 << k
            for k in 0..vl / es { self.i(Instruction::with2(bc, b, gs(BUF + (es * k) as i64)))?; self.i3(eq, b, b, v)?; self.i3(gt, after, index, cur)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, b, b, after)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, b, b, bit)?; self.i3(VEX_Vpor_ymm_ymm_ymmm256, seen, seen, b)?; self.i3(sub, cur, cur, ones)?; self.i3(add, bit, bit, bit)? }
            if vl == 16 { self.low128(seen)? } self.hold(i, h, seen, es, t[8])?;
        }
        Ok(true)
    }
    /// Compress and expand, one element at a time through BUF: what `lower1` leaves of them (bytes and words, no writemask, or a source
    /// in memory).
    fn pack_elements(&mut self, i: &Instruction) -> R {
        use Code::*; let (vl, halves) = shape(i); let nm = format!("{:?}", i.mnemonic()); let expand = nm.contains("expand"); let es: usize = match nm.as_bytes()[nm.len() - 1] { b'b' => 1, b'w' => 2, b'd' if !nm.ends_with("pd") => 4, b's' => 4, _ => 8 };
        let n = vl / es; let tomem = in_mem(i, 0); let from_mem = in_mem(i, 1); if tomem && expand { return Ok(false) }
        let t = self.take(i, 2)?; let m = self.gpr(i)?; let c = self.gpr(i)?; let j = self.gpr(i)?; let v = self.gpr(i)?; let a = if tomem || from_mem { Some(self.gpr(i)?) } else { None };
        // BUF: the source in the first 64 bytes, what becomes of the destination in the next 64
        if !from_mem { for h in 0..halves { let r = self.load(i, 1, h, t[0])?; self.st(gs(BUF + 32 * h as i64), r)? } }
        if !tomem { let d = i.op0_register().number(); for h in 0..halves { if i.zeroing_masking() || i.op_mask() == Register::None { self.i3(VEX_Vpxor_ymm_ymm_ymmm256, t[0], t[0], t[0])? } else { let s: Src = if d < 16 && h == 0 { y(d).into() } else { gs(half(d, h)).into() }; self.ld(t[0], s)? } self.st(gs(BUF + 64 + 32 * h as i64), t[0])? } }
        self.save_flags()?; if tomem { self.i(Instruction::with2(Lea_r64_m, a.unwrap(), mem(i, 0).unwrap()))? } if from_mem { self.i(Instruction::with2(Lea_r64_m, a.unwrap(), mem(i, 0).unwrap()))? }
        // the selected elements, as bits of m
        let select = |g: &mut Self| -> E { if i.op_mask() == Register::None { g.i(Instruction::with2(Mov_r64_imm64, m, if n == 64 { !0u64 } else { (1 << n) - 1 })) } else { g.i(Instruction::with2(Mov_r64_rm64, m, kslot(i)))?; if n < 64 { g.i(Instruction::with2(Mov_r64_imm64, c, n as u64))?; g.i(Instruction::with3(VEX_Bzhi_r64_rm64_r64, m, m, c))? } Ok(()) } };
        let element = |base: i64, index: Register| MemoryOperand::new(Register::None, index, es as u32, base, 8, false, Register::GS);
        let move_element = |g: &mut Self, to: MemoryOperand, from: MemoryOperand| -> E { let (v32, v16) = (v.full_register32(), Register::AX + v.number() as u32);
            match es { 1 => { g.i(Instruction::with2(Movzx_r32_rm8, v32, from))?; g.i(Instruction::with2(Mov_rm8_r8, to, low8(v))) } 2 => { g.i(Instruction::with2(Movzx_r32_rm16, v32, from))?; g.i(Instruction::with2(Mov_rm16_r16, to, v16)) } 4 => { g.i(Instruction::with2(Mov_r32_rm32, v32, from))?; g.i(Instruction::with2(Mov_rm32_r32, to, v32)) } _ => { g.i(Instruction::with2(Mov_r64_rm64, v, from))?; g.i(Instruction::with2(Mov_rm64_r64, to, v)) } } };
        if from_mem {
            // as many elements as are selected, from consecutive addresses, all read before anything is written
            select(self)?; self.i(Instruction::with2(Popcnt_r64_rm64, m, m))?; self.i(Instruction::with2(Xor_r32_rm32, c.full_register32(), c.full_register32()))?;
            let mut top = self.a.create_label(); let mut end = self.a.create_label(); self.i(Instruction::with2(Test_rm64_r64, m, m))?; self.a.je(end)?; self.a.set_label(&mut top)?;
            move_element(self, element(BUF, c), in_segment(i.segment_prefix(), MemoryOperand::with_base_index_scale(a.unwrap(), c, es as u32)))?; self.i(Instruction::with1(Inc_rm64, c))?; self.i(Instruction::with1(Dec_rm64, m))?; self.a.jne(top)?; self.a.set_label(&mut end)?; self.a.nop()?;
        }
        select(self)?; self.i(Instruction::with2(Xor_r32_rm32, c.full_register32(), c.full_register32()))?;
        { let mut top = self.a.create_label(); let mut end = self.a.create_label(); self.i(Instruction::with2(Test_rm64_r64, m, m))?; self.a.je(end)?; self.a.set_label(&mut top)?; self.i(Instruction::with2(Tzcnt_r64_rm64, j, m))?;
            if expand { move_element(self, element(BUF + 64, j), element(BUF, c))? } else { move_element(self, element(BUF + 64, c), element(BUF, j))? }
            self.i(Instruction::with1(Inc_rm64, c))?; self.i(Instruction::with2(VEX_Blsr_r64_rm64, m, m))?; self.a.jne(top)?; self.a.set_label(&mut end)?; self.a.nop()?; }
        if tomem {
            // c elements to consecutive addresses: the first and last byte are probed before anything is written
            let mut top = self.a.create_label(); let mut end = self.a.create_label(); self.i(Instruction::with2(Test_rm64_r64, c, c))?; self.a.je(end)?;
            self.i(Instruction::with2(Lea_r64_m, j, MemoryOperand::with_base_index_scale(a.unwrap(), c, es as u32)))?;
            for probe in [MemoryOperand::with_base_displ(j, -1), MemoryOperand::with_base(a.unwrap())].map(|m| in_segment(i.segment_prefix(), m)) { let mut p = Instruction::with2(Or_rm8_imm8, probe, 0u32)?; p.set_has_lock_prefix(true); self.i(Ok(p))? }
            self.i(Instruction::with2(Xor_r32_rm32, j.full_register32(), j.full_register32()))?; self.a.set_label(&mut top)?;
            move_element(self, in_segment(i.segment_prefix(), MemoryOperand::with_base_index_scale(a.unwrap(), j, es as u32)), element(BUF + 64, j))?; self.i(Instruction::with1(Inc_rm64, j))?; self.i(Instruction::with2(Cmp_r64_rm64, j, c))?; self.a.jb(top)?; self.a.set_label(&mut end)?; self.a.nop()?;
        }
        self.restore_flags()?;
        if !tomem { let d = i.op0_register().number(); for h in 0..halves { self.ld(t[h], gs(BUF + 64 + 32 * h as i64))?; if vl == 16 { self.low128(t[h])? } if d < 16 && h == 0 { self.ld(y(d), t[h])? } else { self.st(gs(half(d, h)), t[h])? } } }
        Ok(true)
    }
    /// vpcompress of dwords and qwords: `vpermd` with the order from a table, by the mask of each half; a qword is two dwords. The upper half's
    /// elements follow the lower one's by a rotation. To memory, two copies that may overlap write exactly the elements there are:
    /// `vpmaskmovd` is slow. No flags are touched, except by the two probes of a store.
    pub(super) fn compress_by_table(&mut self, i: &Instruction) -> R {
        use Code::*; let (vl, halves) = shape(i); let quad = matches!(i.mnemonic(), Mnemonic::Vpcompressq | Mnemonic::Vcompresspd); let tomem = in_mem(i, 0);
        // eight index bytes for every mask of a half, then how many dwords that is
        let (entries, lanes) = if quad { (16usize, 4u32) } else { (256, 8) };
        let mut table = vec![0u8; entries * 9]; for m in 0..entries { let mut at = 0; for bit in 0..lanes { if m >> bit & 1 != 0 { for half in 0..8 / lanes { table[m * 8 + at] = (bit * (8 / lanes) + half) as u8; at += 1 } } } table[entries * 8 + m] = at as u8 } table.resize(table.len().next_multiple_of(32), 0); let table = self.pool.table(&table);
        let iota = self.kbytes(c32(|j| j as u32)); let upper = self.kbytes(c32(|j| j as u32 + 8));
        // rcx first, for `jrcxz`: `gpr` would hand it out for something else
        let t = self.take(i, 8)?; let rcx = if tomem { match self.gpr_rcx(i)? { Some(r) => Some(r), None => return Ok(false) } } else { None };
        let base = self.gpr(i)?; let lo = self.gpr(i)?; let hi = self.gpr(i)?; let spare = self.gpr(i)?; let count = match rcx { Some(r) => Some((r, self.gpr(i)?)), None => None };
        // the elements of a half as `vl` has them
        let each_half = (vl.min(32) * 8) / if quad { 64 } else { 32 };
        let k = K + 8 * i.op_mask().number() as i64; let low_bits = |g: &mut Self, r: Register, n: usize| -> E { g.i(Instruction::with2(Mov_r32_imm32, spare.full_register32(), 32 - n as u32))?; g.i(Instruction::with3(VEX_Shlx_r32_rm32_r32, r.full_register32(), r.full_register32(), spare.full_register32()))?; g.i(Instruction::with3(VEX_Shrx_r32_rm32_r32, r.full_register32(), r.full_register32(), spare.full_register32())) };
        self.i(Instruction::with2(Movzx_r32_rm8, lo.full_register32(), gs(k)))?;
        if halves == 2 {
            if quad { self.i(Instruction::with2(Mov_r32_imm32, spare.full_register32(), 4u32))?; self.i(Instruction::with3(VEX_Shrx_r32_rm32_r32, hi.full_register32(), lo.full_register32(), spare.full_register32()))?; low_bits(self, lo, 4)? } else { self.i(Instruction::with2(Movzx_r32_rm8, hi.full_register32(), gs(k + 1)))? }
        } else if each_half < 8 { low_bits(self, lo, each_half)? }
        self.i(Instruction::with2(Lea_r64_m, base, rip(table)))?;
        // half `h` compressed into `out`, and its number of dwords into the register that held its mask
        let one = |g: &mut Self, h: usize, out: Register, m: Register| -> E {
            let data = g.load(i, 1, h, t[0])?; g.i(Instruction::with2(VEX_Vpmovzxbd_ymm_xmmm64, t[1], MemoryOperand::with_base_index_scale(base, m, 8)))?; g.i3(VEX_Vpermd_ymm_ymm_ymmm256, out, t[1], data)?;
            g.i(Instruction::with2(Movzx_r32_rm8, m.full_register32(), MemoryOperand::with_base_index_scale_displ_size(base, m, 1, entries as i64 * 8, 1)))
        };
        let (first, second, n, valid, number) = (t[2], t[3], t[4], t[5], t[6]);
        one(self, 0, first, lo)?;
        if halves == 2 {
            one(self, 1, second, hi)?;
            // lane j of the upper one, rotated up by the lower one's count: below the count it is what follows in the upper half of the result
            self.i(Instruction::with2(VEX_Vmovd_xmm_rm32, x(n.number()), lo.full_register32()))?; self.i(Instruction::with2(VEX_Vpbroadcastd_ymm_xmmm32, n, x(n.number())))?;
            self.ld(valid, iota)?; self.i3(VEX_Vpsubd_ymm_ymm_ymmm256, valid, valid, n)?; self.i3(VEX_Vpermd_ymm_ymm_ymmm256, second, valid, second)?;
            self.i3(VEX_Vpcmpgtd_ymm_ymm_ymmm256, valid, n, iota)?; self.i(Instruction::with4(VEX_Vpblendvb_ymm_ymm_ymmm256_ymm, first, second, first, valid))?;
            self.i(Instruction::with2(Lea_r64_m, lo, MemoryOperand::with_base_index(lo, hi)))?;
        }
        if let Some((rcx, address)) = count {
            // the elements one after another in `BUF`, then copied to memory, exactly as many as there are
            for (h, v) in [first, second].into_iter().enumerate().take(halves) { self.st(gs(BUF + 32 * h as i64), v)? }
            self.save_flags()?; self.i(Instruction::with2(Lea_r64_m, address, mem(i, 0).unwrap()))?; let at = |m: MemoryOperand| in_segment(i.segment_prefix(), m);
            // the first and the last byte are probed before anything is written; with no elements, nothing is touched
            self.i(Instruction::with2(Mov_r32_rm32, rcx.full_register32(), lo.full_register32()))?; let mut end = self.a.create_label(); self.a.jrcxz(end)?;
            for probe in [MemoryOperand::with_base_index_scale_displ_size(address, rcx, 4, -1, 1), MemoryOperand::with_base(address)] { let mut p = Instruction::with2(Or_rm8_imm8, at(probe), 0u32)?; p.set_has_lock_prefix(true); self.i(Ok(p))? }
            // two copies that may overlap, of the largest width that the count fills: 32, 16, 8 or 4 bytes
            let from = |index: Register, back: i64| MemoryOperand::new(Register::None, index, if index == Register::None { 1 } else { 4 }, BUF - back, 8, false, Register::GS);
            let to = |index: Register, back: i64| if index == Register::None { at(MemoryOperand::with_base(address)) } else { at(MemoryOperand::with_base_index_scale_displ_size(address, index, 4, -back, 1)) };
            for (shift, bytes) in [(3u32, 32i64), (2, 16), (1, 8)] {
                if bytes == 32 && halves == 1 && each_half < 8 { continue }
                let mut smaller = self.a.create_label(); self.i(Instruction::with2(Mov_r32_imm32, spare.full_register32(), shift))?; self.i(Instruction::with3(VEX_Shrx_r32_rm32_r32, rcx.full_register32(), lo.full_register32(), spare.full_register32()))?; self.a.jrcxz(smaller)?;
                for (index, back) in [(Register::None, 0), (lo, bytes)] {
                    match bytes { 32 => { self.ld(valid, from(index, back))?; self.i(Instruction::with2(VEX_Vmovdqu_ymmm256_ymm, to(index, back), valid))? }
                        16 => { self.i(Instruction::with2(VEX_Vmovdqu_xmm_xmmm128, x(valid.number()), from(index, back)))?; self.i(Instruction::with2(VEX_Vmovdqu_xmmm128_xmm, to(index, back), x(valid.number())))? }
                        _ => { self.i(Instruction::with2(Mov_r64_rm64, hi, from(index, back)))?; self.i(Instruction::with2(Mov_rm64_r64, to(index, back), hi))? } }
                }
                self.a.jmp(end)?; self.a.set_label(&mut smaller)?; self.a.nop()?;
            }
            // what is left is one dword
            self.i(Instruction::with2(Mov_r32_rm32, rcx.full_register32(), lo.full_register32()))?; self.a.jrcxz(end)?;
            self.i(Instruction::with2(Mov_r32_rm32, hi.full_register32(), from(Register::None, 0)))?; self.i(Instruction::with2(Mov_rm32_r32, to(Register::None, 0), hi.full_register32()))?;
            self.a.set_label(&mut end)?; self.a.nop()?; self.restore_flags()?;
        } else {
            self.i(Instruction::with2(VEX_Vmovd_xmm_rm32, x(n.number()), lo.full_register32()))?; self.i(Instruction::with2(VEX_Vpbroadcastd_ymm_xmmm32, n, x(n.number())))?;
            let d = i.op0_register().number();
            for (h, v) in [first, second].into_iter().enumerate().take(halves) {
                self.i3(VEX_Vpcmpgtd_ymm_ymm_ymmm256, valid, n, if h == 0 { iota } else { upper })?;
                if i.zeroing_masking() { self.i3(VEX_Vpand_ymm_ymm_ymmm256, number, v, valid)? } else { let old: Src = if d < 16 && h == 0 { y(d).into() } else { gs(half(d, h)).into() }; self.ld(number, old)?; self.i(Instruction::with4(VEX_Vpblendvb_ymm_ymm_ymmm256_ymm, number, number, v, valid))? }
                if vl == 16 { self.low128(number)? } if d < 16 && h == 0 { self.ld(y(d), number)? } else { self.st(gs(half(d, h)), number)? }
            }
        }
        Ok(true)
    }
    /// AES rounds and carry-less multiplication, one 128-bit lane at a time with the VEX.128 instructions.
    fn lanes128(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let vl = shape(i).0; let m = i.mnemonic(); let have = if m == Vpclmulqdq { std::arch::is_x86_feature_detected!("pclmulqdq") } else { std::arch::is_x86_feature_detected!("aes") }; if !have { return Ok(false) }
        let c = match m { Vaesenc => VEX_Vaesenc_xmm_xmm_xmmm128, Vaesenclast => VEX_Vaesenclast_xmm_xmm_xmmm128, Vaesdec => VEX_Vaesdec_xmm_xmm_xmmm128, Vaesdeclast => VEX_Vaesdeclast_xmm_xmm_xmmm128, _ => VEX_Vpclmulqdq_xmm_xmm_xmmm128_imm8 };
        let imm = if m == Vpclmulqdq { Some(i.immediate8() as u32) } else { None };
        let one = |g: &mut Self, d: Register, a: Register, b: Register| -> E { let (d, a, b) = (x(d.number()), x(a.number()), x(b.number())); match imm { Some(n) => g.i(Instruction::with4(c, d, a, b, n)), None => g.i(Instruction::with3(c, d, a, b)) } };
        // VAES and VPCLMULQDQ do both lanes at once
        let both = vl > 16 && if m == Vpclmulqdq { std::arch::is_x86_feature_detected!("vpclmulqdq") } else { std::arch::is_x86_feature_detected!("vaes") };
        let wide = match m { Vaesenc => VEX_Vaesenc_ymm_ymm_ymmm256, Vaesenclast => VEX_Vaesenclast_ymm_ymm_ymmm256, Vaesdec => VEX_Vaesdec_ymm_ymm_ymmm256, Vaesdeclast => VEX_Vaesdeclast_ymm_ymm_ymmm256, _ => VEX_Vpclmulqdq_ymm_ymm_ymmm256_imm8 };
        self.each(i, 8, &[1, 2], 3, |g, s, out, t| {
            if both { return match imm { Some(n) => g.i(Instruction::with4(wide, out, s[0], s[1], n)), None => g.i(Instruction::with3(wide, out, s[0], s[1])) } }
            one(g, out, s[0], s[1])?; if vl == 16 { return Ok(()) }
            for (k, r) in [s[0], s[1]].into_iter().enumerate() { g.i(Instruction::with3(VEX_Vextracti128_xmmm128_ymm_imm8, x(t[k].number()), r, 1u32))? }
            one(g, t[2], t[0], t[1])?; g.i(Instruction::with4(VEX_Vinserti128_ymm_ymm_xmmm128_imm8, out, out, x(t[2].number()), 1u32))
        })?; Ok(true)
    }
    /// vpmadd52, from products of the 32-bit halves. vpmuludq reads the low dword of each qword, so the low halves of the operands need
    /// no masking.
    fn madd52(&mut self, i: &Instruction) -> R {
        use Code::*; let upper = i.mnemonic() == Mnemonic::Vpmadd52huq; let m52 = self.k64((1 << 52) - 1);
        if shape(i).0 == 32 && i.op_mask() == Register::None && !i.is_broadcast() && i.op1_register().number() < 16 { return self.madd52_ymm(i, upper, m52) }
        self.each(i, 8, &[0, 1, 2], 4, |g, s, out, t| {
            let (d, a, b) = (s[0], s[1], s[2]); let (x, y, u, v) = (t[0], t[1], t[2], t[3]);
            if !upper {
                // the low 52 bits of aL bL + ((aH bL + aL bH) << 32): what is above bit 19 of a high half cannot reach them
                g.by(VEX_Vpsrlq_ymm_ymm_imm8, x, a, 32)?; g.i3(VEX_Vpmuludq_ymm_ymm_ymmm256, x, x, b)?; g.by(VEX_Vpsrlq_ymm_ymm_imm8, y, b, 32)?; g.i3(VEX_Vpmuludq_ymm_ymm_ymmm256, y, y, a)?; g.i3(VEX_Vpaddq_ymm_ymm_ymmm256, x, x, y)?; g.by(VEX_Vpsllq_ymm_ymm_imm8, x, x, 32)?;
                g.i3(VEX_Vpmuludq_ymm_ymm_ymmm256, out, a, b)?; g.i3(VEX_Vpaddq_ymm_ymm_ymmm256, out, out, x)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, out, out, m52)?;
            } else {
                // with the high halves cut to 20 bits, t = (aL bL >> 32) + aL bH + aH bL fits, and the result is (t >> 20) + (aH bH << 12)
                g.by(VEX_Vpsllq_ymm_ymm_imm8, x, a, 12)?; g.by(VEX_Vpsrlq_ymm_ymm_imm8, x, x, 44)?; g.by(VEX_Vpsllq_ymm_ymm_imm8, y, b, 12)?; g.by(VEX_Vpsrlq_ymm_ymm_imm8, y, y, 44)?;
                g.i3(VEX_Vpmuludq_ymm_ymm_ymmm256, out, a, b)?; g.by(VEX_Vpsrlq_ymm_ymm_imm8, out, out, 32)?; g.i3(VEX_Vpmuludq_ymm_ymm_ymmm256, u, y, a)?; g.i3(VEX_Vpaddq_ymm_ymm_ymmm256, out, out, u)?; g.i3(VEX_Vpmuludq_ymm_ymm_ymmm256, v, x, b)?; g.i3(VEX_Vpaddq_ymm_ymm_ymmm256, out, out, v)?; g.by(VEX_Vpsrlq_ymm_ymm_imm8, out, out, 20)?;
                g.i3(VEX_Vpmuludq_ymm_ymm_ymmm256, u, x, y)?; g.by(VEX_Vpsllq_ymm_ymm_imm8, u, u, 12)?; g.i3(VEX_Vpaddq_ymm_ymm_ymmm256, out, out, u)?;
            }
            g.i3(VEX_Vpaddq_ymm_ymm_ymmm256, out, out, d)
        })
    }
    /// The plain `ymm` form, with three scratch registers: a loop of them over `ymm16..23`, as OpenSSL has it, needs those in registers,
    /// and every scratch register asked for here is one less for them. The memory operand is read once.
    fn madd52_ymm(&mut self, i: &Instruction, upper: bool, m52: MemoryOperand) -> R {
        use Code::*; // huq needs a fourth register for a second operand that is not in one already
        let far = in_mem(i, 2) || i.op2_register().number() >= 16; let t = self.take(i, if upper && far { 4 } else { 3 })?; let (x, y, z) = (t[0], t[1], t[2]); let a = y_of(i.op1_register()); let d = i.op0_register().number(); let old: Src = if d < 16 { y_of(i.op0_register()).into() } else { gs(half(d, 0)).into() };
        // a memory operand is read once
        let b: Src = match self.src(i, 2, 0) { Some(Src::R(r)) => r.into(), Some(Src::M(q)) => { let into = if upper { t[t.len() - 1] } else { x }; self.ld(into, q)?; into.into() } None => return Ok(false) };
        let sum = if !upper {
            // the low 52 bits of aL bL + ((aH bL + aL bH) << 32): what is above bit 19 of a high half cannot reach them
            let Src::R(b) = b else { return Ok(false) };
            self.by(VEX_Vpsrlq_ymm_ymm_imm8, y, a, 32)?; self.i3(VEX_Vpmuludq_ymm_ymm_ymmm256, y, y, b)?; self.by(VEX_Vpsrlq_ymm_ymm_imm8, z, b, 32)?; self.i3(VEX_Vpmuludq_ymm_ymm_ymmm256, z, z, a)?; self.i3(VEX_Vpaddq_ymm_ymm_ymmm256, y, y, z)?; self.by(VEX_Vpsllq_ymm_ymm_imm8, y, y, 32)?;
            self.i3(VEX_Vpmuludq_ymm_ymm_ymmm256, z, a, b)?; self.i3(VEX_Vpaddq_ymm_ymm_ymmm256, y, y, z)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, y, y, m52)?; y
        } else {
            // with the high halves cut to 20 bits, t = (aL bL >> 32) + aL bH + aH bL fits, and the result is (t >> 20) + (aH bH << 12)
            let cut = self.k64((1 << 20) - 1); self.i(Instruction::with3(VEX_Vpshufd_ymm_ymmm256_imm8, y, a, 0xf5u32))?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, y, y, cut)?;
            self.i(match b { Src::R(r) => Instruction::with3(VEX_Vpshufd_ymm_ymmm256_imm8, z, r, 0xf5u32), Src::M(q) => Instruction::with3(VEX_Vpshufd_ymm_ymmm256_imm8, z, q, 0xf5u32) })?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, z, z, cut)?;
            // for a register operand, `x` is free until here
            let top = x; self.i3(VEX_Vpmuludq_ymm_ymm_ymmm256, top, y, z)?; self.i3(VEX_Vpmuludq_ymm_ymm_ymmm256, y, y, b)?; self.i3(VEX_Vpmuludq_ymm_ymm_ymmm256, z, z, a)?; self.i3(VEX_Vpaddq_ymm_ymm_ymmm256, y, y, z)?;
            self.i3(VEX_Vpmuludq_ymm_ymm_ymmm256, z, a, b)?; self.by(VEX_Vpsrlq_ymm_ymm_imm8, z, z, 32)?; self.i3(VEX_Vpaddq_ymm_ymm_ymmm256, y, y, z)?; self.by(VEX_Vpsrlq_ymm_ymm_imm8, y, y, 20)?;
            self.by(VEX_Vpsllq_ymm_ymm_imm8, top, top, 12)?; self.i3(VEX_Vpaddq_ymm_ymm_ymmm256, y, y, top)?; y
        };
        match old { Src::R(r) => self.i3(VEX_Vpaddq_ymm_ymm_ymmm256, r, sum, r)?, Src::M(q) => { self.i3(VEX_Vpaddq_ymm_ymm_ymmm256, sum, sum, q)?; self.st(q, sum)? } }
        Ok(true)
    }
    /// vdbpsadbw: sums of absolute differences of four bytes. The second operand's dwords are picked as vpshufd picks them; four times
    /// vpsadbw, each on the four bytes of one operand against four bytes of the other one byte further on.
    fn double_sad(&mut self, i: &Instruction) -> R {
        use Code::*; let low = self.k64(0xffff_ffff); let order = i.immediate8() as u32;
        self.each(i, 2, &[1, 2], 5, |g, s, out, t| {
            let (a, b, picked, a0, a1, u, v) = (s[0], s[1], t[0], t[1], t[2], t[3], t[4]); g.i(Instruction::with3(VEX_Vpshufd_ymm_ymmm256_imm8, picked, b, order))?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, a0, a, low)?; g.by(VEX_Vpsrlq_ymm_ymm_imm8, a1, a, 32)?;
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, picked, low)?; g.i3(VEX_Vpsadbw_ymm_ymm_ymmm256, out, a0, u)?;
            for (n, half) in [(1u32, a0), (2, a1), (3, a1)] { g.by(VEX_Vpsrlq_ymm_ymm_imm8, u, picked, 8 * n)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, u, low)?; g.i3(VEX_Vpsadbw_ymm_ymm_ymmm256, v, half, u)?; g.by(VEX_Vpsllq_ymm_ymm_imm8, v, v, 16 * n)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, out, out, v)? }
            Ok(())
        })
    }
    /// vpdpbusds and vpdpwssds: the products as for the forms without saturation, then an addition that saturates.
    fn dot_saturating(&mut self, i: &Instruction) -> R {
        use Code::*; let bytes = i.mnemonic() == Mnemonic::Vpdpbusds; let (most, least, byte) = (self.k64(twice(0x7fff_ffff)), self.k64(twice(1 << 31)), self.k64(0x00ff_00ff_00ff_00ff));
        self.each(i, 4, &[0, 1, 2], 4, |g, s, out, t| {
            let (d, a, b) = (s[0], s[1], s[2]); let (p, u, v, over) = (t[0], t[1], t[2], t[3]);
            if bytes {
                // even and odd bytes as words: unsigned ones of `a` times signed ones of `b`
                g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, a, byte)?; g.by(VEX_Vpsllw_ymm_ymm_imm8, v, b, 8)?; g.by(VEX_Vpsraw_ymm_ymm_imm8, v, v, 8)?; g.i3(VEX_Vpmaddwd_ymm_ymm_ymmm256, p, u, v)?;
                g.by(VEX_Vpsrlw_ymm_ymm_imm8, u, a, 8)?; g.by(VEX_Vpsraw_ymm_ymm_imm8, v, b, 8)?; g.i3(VEX_Vpmaddwd_ymm_ymm_ymmm256, u, u, v)?; g.i3(VEX_Vpaddd_ymm_ymm_ymmm256, p, p, u)?;
            } else { g.i3(VEX_Vpmaddwd_ymm_ymm_ymmm256, p, a, b)? }
            // overflow: both operands differ in sign from the sum. The limit then is the one on the side the sum came from
            g.i3(VEX_Vpaddd_ymm_ymm_ymmm256, out, d, p)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, u, d, out)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, over, p, out)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, over, over, u)?;
            g.by(VEX_Vpsrad_ymm_ymm_imm8, u, out, 31)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, u, u, least)?; g.i(Instruction::with4(VEX_Vblendvps_ymm_ymm_ymmm256_ymm, out, out, u, over))?;
            if !bytes {
                // vpmaddwd wraps in one case only, both products 2^30, which no other sum gives: then a negative `d` takes it, others saturate
                g.ld(u, least)?; g.i3(VEX_Vpcmpeqd_ymm_ymm_ymmm256, over, p, u)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, u, d, least)?; g.ld(v, most)?; g.i(Instruction::with4(VEX_Vblendvps_ymm_ymm_ymmm256_ymm, u, v, u, d))?; g.i(Instruction::with4(VEX_Vpblendvb_ymm_ymm_ymmm256_ymm, out, out, u, over))?;
            }
            Ok(())
        })
    }
}

// ---- floating-point functions without a VEX twin ----
fn xmm(r: Register) -> Register { x(r.number()) }
fn y_of(r: Register) -> Register { y(r.number()) }
/// The constants of a floating-point format, repeated over a qword.
#[derive(Clone, Copy)]
struct Format { double: bool, fraction: u32, abs: u64, sign: u64, inf: u64, quiet: u64, least: u64, one: u64 }
impl Format {
    fn new(es: usize) -> Format {
        if es == 8 { Format { double: true, fraction: 52, abs: !SIGN, sign: SIGN, inf: 0x7ff0 << 48, quiet: 1 << 51, least: 1 << 52, one: 0x3ff0 << 48 } }
        else { Format { double: false, fraction: 23, abs: twice(0x7fff_ffff), sign: twice(1 << 31), inf: twice(0x7f80_0000), quiet: twice(1 << 22), least: twice(1 << 23), one: twice(0x3f80_0000) } }
    }
}

impl Gen<'_> {
    /// Element-wise functions of floating-point values. Packed forms run the kernel on each half, with the elements that take no part
    /// made zero; scalar forms run it on element 0 with everything else zero. No kernel raises a flag for zeros.
    fn kernel(&mut self, i: &Instruction, es: usize, ops: &[u32], ntmp: usize, mut f: impl FnMut(&mut Self, &[Register], Register, &[Register]) -> E) -> R {
        use Code::*; let n = ops.len();
        if !i.code().op_code().is_lig() {
            let mut half = 0;
            return self.each(i, es, ops, n + ntmp, |g, s, out, t| { for j in 0..n { let r = g.active(i, es, half, s[j], t[j], out)?; g.ld(t[j], r)? } half += 1; f(g, &t[..n], out, &t[n..]) });
        }
        let t = self.take(i, n + 2 + ntmp.max(3))?; let (m, out, tmp) = (t[n], t[n + 1], &t[n + 2..]); let masked = i.op_mask() != Register::None; let only = self.kbytes(first(es));
        if masked { self.mask(i.op_mask().number(), es, 0, m)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, m, m, only)? } else { self.ld(m, only)? }
        for (j, &o) in ops.iter().enumerate() {
            if in_mem(i, o) { let (q, to) = (mem(i, 0).unwrap(), x(t[j].number())); if masked { self.i(Instruction::with3(if es == 4 { VEX_Vpmaskmovd_xmm_xmm_m128 } else { VEX_Vpmaskmovq_xmm_xmm_m128 }, to, x(m.number()), q))? } else { self.i(Instruction::with2(if es == 4 { VEX_Vmovd_xmm_rm32 } else { VEX_Vmovq_xmm_xmmm64 }, to, q))? } }
            else { let r = self.load(i, o, 0, t[j])?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, t[j], m, r)? }
        }
        f(self, &t[..n], out, tmp)?;
        // element 0: the result, or the old one; the rest of the low 128 bits from the first source
        self.i3(VEX_Vpand_ymm_ymm_ymmm256, out, out, m)?;
        if masked && !i.zeroing_masking() { let d = i.op0_register().number(); let old: Src = if d < 16 { y(d).into() } else { gs(half(d, 0)).into() }; self.i3(VEX_Vpandn_ymm_ymm_ymmm256, tmp[0], m, only)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, tmp[0], tmp[0], old)?; self.i3(VEX_Vpor_ymm_ymm_ymmm256, out, out, tmp[0])? }
        let a = self.load(i, 1, 0, tmp[1])?; self.ld(tmp[2], only)?; self.i3(VEX_Vpandn_xmm_xmm_xmmm128, x(tmp[2].number()), x(tmp[2].number()), x(a.number()))?; self.i3(VEX_Vpor_xmm_xmm_xmmm128, x(out.number()), x(out.number()), x(tmp[2].number()))?;
        self.set_low(i, out)?; Ok(true)
    }
    /// All ones if MXCSR.DAZ is set. Raises nothing. `stmxcsr` is slow, so a denormal is rounded up instead, without the precision
    /// exception: the result is 1.0, or zero if denormals are zeros.
    fn daz_mask(&mut self, d: Register) -> E {
        let (tiny, zero) = (self.k64(twice(1)), self.kbytes([0; 32])); self.i(Instruction::with3(Code::VEX_Vroundps_ymm_ymmm256_imm8, d, tiny, 0x0au32))?; self.i3(Code::VEX_Vpcmpeqd_ymm_ymm_ymmm256, d, d, zero)
    }
    fn gt(&mut self, f: Format, d: Register, a: Register, b: impl Into<Src>) -> E { self.i3(if f.double { Code::VEX_Vpcmpgtq_ymm_ymm_ymmm256 } else { Code::VEX_Vpcmpgtd_ymm_ymm_ymmm256 }, d, a, b) }
    fn eq(&mut self, f: Format, d: Register, a: Register, b: impl Into<Src>) -> E { self.i3(if f.double { Code::VEX_Vpcmpeqq_ymm_ymm_ymmm256 } else { Code::VEX_Vpcmpeqd_ymm_ymm_ymmm256 }, d, a, b) }
    /// `d = m ? yes : no`, where `m` is all ones or all zeros in each element.
    fn choose(&mut self, d: Register, no: Register, yes: Register, m: Register) -> E { self.i(Instruction::with4(Code::VEX_Vpblendvb_ymm_ymm_ymmm256_ymm, d, no, yes, m)) }
    /// All ones where `x` is negative.
    fn negative(&mut self, f: Format, d: Register, x: Register) -> E { if f.double { self.i3(Code::VEX_Vpxor_ymm_ymm_ymmm256, d, d, d)?; self.gt(f, d, d, x) } else { self.by(Code::VEX_Vpsrad_ymm_ymm_imm8, d, x, 31) } }
    /// Unordered compare: the mask of NaN pairs, and the flags that looking at the operands raises (signalling NaN, denormal).
    fn unordered(&mut self, f: Format, d: Register, a: Register, b: Register) -> E { self.i(Instruction::with4(if f.double { Code::VEX_Vcmppd_ymm_ymm_ymmm256_imm8 } else { Code::VEX_Vcmpps_ymm_ymm_ymmm256_imm8 }, d, a, b, 3u32)) }
    fn shift_elements(&mut self, f: Format, left: bool, d: Register, s: Register, n: u32) -> E { use Code::*; self.by(match (f.double, left) { (true, true) => VEX_Vpsllq_ymm_ymm_imm8, (true, false) => VEX_Vpsrlq_ymm_ymm_imm8, (false, true) => VEX_Vpslld_ymm_ymm_imm8, _ => VEX_Vpsrld_ymm_ymm_imm8 }, d, s, n) }
    fn multiply(&mut self, f: Format, d: Register, a: Register, b: impl Into<Src>) -> E { self.i3(if f.double { Code::VEX_Vmulpd_ymm_ymm_ymmm256 } else { Code::VEX_Vmulps_ymm_ymm_ymmm256 }, d, a, b) }
    /// Replace the denormals that `den` marks in `v` by 2^64 times their value, which is normal and exact.
    fn normalize(&mut self, f: Format, v: Register, den: Register, t: Register) -> E {
        let big = self.k64(if f.double { 0x43f0 << 48 } else { twice(0x5f80_0000) }); self.i3(Code::VEX_Vpand_ymm_ymm_ymmm256, t, v, den)?; self.multiply(f, t, t, big)?; self.choose(v, v, t, den)
    }
    /// vpminsq and friends: compare and pick, unsigned ones with the sign bits turned.
    fn min_max_q(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let m = i.mnemonic(); let top = self.k64(1 << 63);
        self.each(i, 8, &[1, 2], 3, |g, s, out, t| {
            let (a, b) = (s[0], s[1]); let (mut p, mut q) = (a, b); if matches!(m, Vpminuq | Vpmaxuq) { g.i3(VEX_Vpxor_ymm_ymm_ymmm256, t[0], a, top)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, t[1], b, top)?; (p, q) = (t[0], t[1]) }
            g.i3(VEX_Vpcmpgtq_ymm_ymm_ymmm256, t[2], p, q)?; let (first, second) = if matches!(m, Vpminsq | Vpminuq) { (a, b) } else { (b, a) }; g.choose(out, first, second, t[2])
        })
    }
    /// Exchange row and column in each 8x8 bit matrix that a qword of `m` is, by swapping ever larger blocks. `t` is scratch.
    fn transpose(&mut self, m: Register, t: Register) -> E {
        use Code::*; for (n, mask) in [(7u32, 0x00AA_00AA_00AA_00AAu64), (14, 0x0000_CCCC_0000_CCCC), (28, 0x0000_0000_F0F0_F0F0)] {
            let mask = self.k64(mask); self.by(VEX_Vpsrlq_ymm_ymm_imm8, t, m, n)?; self.i3(VEX_Vpxor_ymm_ymm_ymmm256, t, t, m)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, t, t, mask)?; self.i3(VEX_Vpxor_ymm_ymm_ymmm256, m, m, t)?; self.by(VEX_Vpsllq_ymm_ymm_imm8, t, t, n)?; self.i3(VEX_Vpxor_ymm_ymm_ymmm256, m, m, t)? } Ok(())
    }
    /// vgf2p8affineqb: bit `j` of a result byte is the parity of the byte and row `7 - j` of the qword's matrix. Turned around, the result
    /// is the sum of the columns that the byte's bits select. With one matrix for all qwords, two tables of nibbles do; otherwise each bit
    /// is taken in turn. vgf2p8affineinvqb inverts the byte first.
    fn affine(&mut self, i: &Instruction) -> R {
        use Code::*; let inverse = i.mnemonic() == Mnemonic::Vgf2p8affineinvqb; let constant = i.immediate8(); let same = i.is_broadcast() && !inverse;
        // rows in the order of the result's bits
        let rows = self.kbytes(c8(|j| (j % 16 / 8 * 8 + 7 - j % 8) as u8)); let added = self.kbytes([constant; 32]); let mut half = 0;
        self.each(i, 1, &[1, 2], if inverse { 8 } else { 5 }, |g, s, out, t| {
            let (x_, matrix) = (s[0], s[1]);
            if same {
                let (lo, hi, m, c, u) = (t[0], t[1], t[2], t[3], t[4]);
                if half == 0 {
                    g.i3(VEX_Vpshufb_ymm_ymm_ymmm256, m, matrix, rows)?; g.transpose(m, c)?; g.ld(lo, added)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, hi, hi, hi)?;
                    for n in 0..4u8 { let (first, second, picked) = (g.kbytes([n; 32]), g.kbytes([n + 4; 32]), g.kbytes(c8(|j| if j % 16 >> n & 1 != 0 { 0xff } else { 0 })));
                        for (table, column) in [(lo, first), (hi, second)] { g.i3(VEX_Vpshufb_ymm_ymm_ymmm256, c, m, column)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, c, c, picked)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, table, table, c)? } }
                }
                half += 1; let nibble = g.kbytes([0x0f; 32]);
                g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, x_, nibble)?; g.i3(VEX_Vpshufb_ymm_ymm_ymmm256, out, lo, u)?; g.by(VEX_Vpsrlw_ymm_ymm_imm8, u, x_, 4)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, u, nibble)?; g.i3(VEX_Vpshufb_ymm_ymm_ymmm256, u, hi, u)?; return g.i3(VEX_Vpxor_ymm_ymm_ymmm256, out, out, u);
            }
            let (m, c, mask, zero, v) = (t[0], t[1], t[2], t[3], t[4]); let mut cur = x_;
            if inverse {
                // inverses from 16 rows of 16, one row for every value of the high nibble
                let (low, high, sum) = (t[5], t[6], t[7]); let nibble = g.kbytes([0x0f; 32]); g.i3(VEX_Vpand_ymm_ymm_ymmm256, low, x_, nibble)?; g.by(VEX_Vpsrlw_ymm_ymm_imm8, high, x_, 4)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, high, high, nibble)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, sum, sum, sum)?;
                let inverses = inverses();
                for row in 0..16u8 { let (table, this) = (g.kbytes(c8(|j| inverses[row as usize * 16 + j % 16])), g.kbytes([row; 32])); g.ld(c, table)?; g.i3(VEX_Vpshufb_ymm_ymm_ymmm256, c, c, low)?; g.i3(VEX_Vpcmpeqb_ymm_ymm_ymmm256, mask, high, this)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, c, c, mask)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, sum, sum, c)? }
                cur = sum;
            }
            g.i3(VEX_Vpshufb_ymm_ymm_ymmm256, m, matrix, rows)?; g.transpose(m, c)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, zero, zero, zero)?; g.ld(out, added)?;
            for bit in (0..8usize).rev() {
                let column = g.kbytes(c8(|j| (j % 16 / 8 * 8 + bit) as u8));
                g.i3(VEX_Vpcmpgtb_ymm_ymm_ymmm256, mask, zero, cur)?; g.i3(VEX_Vpshufb_ymm_ymm_ymmm256, c, m, column)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, mask, mask, c)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, out, out, mask)?;
                if bit > 0 { g.i3(VEX_Vpaddb_ymm_ymm_ymmm256, v, cur, cur)?; cur = v }
            }
            Ok(())
        })
    }
    /// vgf2p8mulb: shift and add, from the highest bit of the second factor, reducing by x^8 + x^4 + x^3 + x + 1.
    fn multiply_bytes(&mut self, i: &Instruction) -> R {
        use Code::*; let reduce = self.kbytes([0x1b; 32]);
        self.each(i, 1, &[1, 2], 4, |g, s, out, t| {
            let (a, b) = (s[0], s[1]); let (zero, mask, v) = (t[0], t[1], t[2]); let mut cur = b;
            g.i3(VEX_Vpxor_ymm_ymm_ymmm256, zero, zero, zero)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, out, out, out)?;
            for bit in 0..8 {
                if bit > 0 { g.i3(VEX_Vpcmpgtb_ymm_ymm_ymmm256, mask, zero, out)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, mask, mask, reduce)?; g.i3(VEX_Vpaddb_ymm_ymm_ymmm256, out, out, out)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, out, out, mask)? }
                g.i3(VEX_Vpcmpgtb_ymm_ymm_ymmm256, mask, zero, cur)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, mask, mask, a)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, out, out, mask)?;
                if bit < 7 { g.i3(VEX_Vpaddb_ymm_ymm_ymmm256, v, cur, cur)?; cur = v }
            }
            Ok(())
        })
    }
    /// vpshufbitqmb: for each byte of the second source, that bit of the first source's qword. The byte holding it comes by `vpshufb`, and
    /// the bit within it is tested against one from a table.
    fn shuffle_bits(&mut self, i: &Instruction) -> R {
        use Code::*; let (vl, halves) = shape(i); let t = self.take(i, 6)?; let g0 = self.gpr(i)?; let g1 = self.gpr(i)?;
        let (seven, lanes, bits) = (self.kbytes([7; 32]), self.kbytes(c8(|j| (j % 16 / 8 * 8) as u8)), self.kbytes(c8(|j| 1 << (j % 8))));
        for h in 0..halves {
            let data = self.load(i, 1, h, t[0])?; let index = self.load(i, 2, h, t[1])?; let (byte, bit, at) = (t[2], t[3], t[4]);
            self.by(VEX_Vpsrlw_ymm_ymm_imm8, at, index, 3)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, at, at, seven)?; self.i3(VEX_Vpor_ymm_ymm_ymmm256, at, at, lanes)?; self.i3(VEX_Vpshufb_ymm_ymm_ymmm256, byte, data, at)?;
            self.i3(VEX_Vpand_ymm_ymm_ymmm256, at, index, seven)?; self.ld(bit, bits)?; self.i3(VEX_Vpshufb_ymm_ymm_ymmm256, bit, bit, at)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, byte, byte, bit)?; self.i3(VEX_Vpcmpeqb_ymm_ymm_ymmm256, byte, byte, bit)?;
            self.i(Instruction::with2(VEX_Vpmovmskb_r32_ymm, if h == 0 { g0 } else { g1 }.full_register32(), byte))?
        }
        if halves == 2 { self.i(Instruction::with3(VEX_Rorx_r64_rm64_imm8, g1, g1, 32u32))?; self.i(Instruction::with2(Lea_r64_m, g0, MemoryOperand::with_base_index(g0, g1)))? }
        let w = x(t[5].number()); self.i(Instruction::with2(VEX_Vmovq_xmm_rm64, w, g0))?; if vl < 64 { let only = self.pool.at(c64(|j| if j == 0 { (1 << vl) - 1 } else { 0 })); self.i3(VEX_Vpand_xmm_xmm_xmmm128, w, w, rip(only))? }
        if i.op_mask() != Register::None { self.i3(VEX_Vpand_xmm_xmm_xmmm128, w, w, kslot(i))? }
        self.i(Instruction::with2(VEX_Vmovq_xmmm64_xmm, gs(K + 8 * i.op0_register().number() as i64), w))?; Ok(true)
    }
    /// vrcp14 and vrsqrt14, as the model computes them: the leading bits of the significand choose a line, packed here into one dword per
    /// entry. Only integer operations, apart from two conversions that are exact, so no flag is raised.
    fn reciprocal(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let m = i.mnemonic(); let root = matches!(m, Vrsqrt14ps | Vrsqrt14pd | Vrsqrt14ss | Vrsqrt14sd); let es = if matches!(m, Vrcp14pd | Vrcp14sd | Vrsqrt14pd | Vrsqrt14sd) { 8 } else { 4 };
        let f = Format::new(es); let d = f.double; let op = if i.code().op_code().is_lig() { 2 } else { 1 }; let fr = f.fraction;
        let lines = if root { &crate::interp::RSQRT14 } else { &crate::interp::RCP14 }; let bytes: Vec<u8> = lines.iter().flat_map(|(a, b)| (a / 128 << 10 | b).to_le_bytes()).collect(); let table = self.pool.table(&bytes);
        let each = |v: u32| if d { v as u64 } else { twice(v) }; let bias: u32 = if d { 1023 } else { 127 };
        let (abs, inf, quiet, sign, least, frac) = (self.k64(f.abs), self.k64(f.inf), self.k64(f.quiet), self.k64(f.sign), self.k64(f.least), self.k64(if d { (1 << 52) - 1 } else { twice(0x007f_ffff) }));
        let (ten, fixed, one) = (self.k64(twice(1023)), self.k64(twice(!1023)), self.k64(each(1)));
        let (add, sub, or, and, andn, xor) = if d { (VEX_Vpaddq_ymm_ymm_ymmm256, VEX_Vpsubq_ymm_ymm_ymmm256, VEX_Vpor_ymm_ymm_ymmm256, VEX_Vpand_ymm_ymm_ymmm256, VEX_Vpandn_ymm_ymm_ymmm256, VEX_Vpxor_ymm_ymm_ymmm256) } else { (VEX_Vpaddd_ymm_ymm_ymmm256, VEX_Vpsubd_ymm_ymm_ymmm256, VEX_Vpor_ymm_ymm_ymmm256, VEX_Vpand_ymm_ymm_ymmm256, VEX_Vpandn_ymm_ymm_ymmm256, VEX_Vpxor_ymm_ymm_ymmm256) };
        // before any memory of the program is read
        let g = self.gpr(i)?; let mut half = 0;
        self.kernel(i, es, &[op], 9, |g_, s, out, t| {
            let x_ = s[0]; let (mag, e, sig, pow2, den, u, v, w, z) = (t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7], t[8]); let s_ = g_;
            s_.i3(and, mag, x_, abs)?; s_.shift_elements(f, false, e, mag, fr)?; s_.i3(and, sig, x_, frac)?;
            // denormals: the value of the integer in the fraction, converted to floating point, has exponent and fraction in place
            // only FTZ needs MXCSR itself
            if !root && half == 0 { s_.i(Instruction::with1(VEX_Vstmxcsr_m32, gs(BUF + 96)))? } half += 1;
            s_.ld(u, least)?; s_.gt(f, den, u, mag)?; s_.i3(xor, u, u, u)?; s_.eq(f, v, mag, u)?; s_.i3(andn, den, v, den)?; s_.daz_mask(w)?; s_.i3(andn, den, w, den)?;
            s_.i3(and, u, sig, den)?;
            if d { let big = s_.k64(0x4330 << 48); s_.i3(VEX_Vpor_ymm_ymm_ymmm256, u, u, big)?; s_.i3(VEX_Vsubpd_ymm_ymm_ymmm256, u, u, big)? } else { s_.i(Instruction::with2(VEX_Vcvtdq2ps_ymm_ymmm256, u, u))? }
            s_.shift_elements(f, false, v, u, fr)?; let low = s_.k64(each(bias + fr - 1 + if d { 0 } else { 0 })); s_.i3(sub, v, v, low)?; s_.choose(e, e, v, den)?; s_.i3(and, u, u, frac)?; s_.choose(sig, sig, u, den)?;
            // pow2: the significand is one
            s_.i3(xor, u, u, u)?; s_.eq(f, pow2, sig, u)?;
            // the line: its number in `u`, the argument's low ten bits in `v`
            if root {
                // the exponent's lowest bit goes above the fraction: the exponent is `e - bias`, and the bias is odd
                s_.i3(andn, w, e, one)?; s_.shift_elements(f, true, w, w, 5)?; s_.shift_elements(f, false, u, sig, fr - 5)?; s_.i3(VEX_Vpor_ymm_ymm_ymmm256, u, u, w)?; s_.shift_elements(f, false, v, sig, fr - 15)?;
            } else { s_.shift_elements(f, false, u, sig, fr - 6)?; s_.shift_elements(f, false, v, sig, fr - 16)? }
            s_.i3(VEX_Vpand_ymm_ymm_ymmm256, v, v, ten)?;
            s_.i(Instruction::with2(Lea_r64_m, g, rip(table)))?; s_.i3(VEX_Vpcmpeqd_ymm_ymm_ymmm256, w, w, w)?;
            if d { s_.i(Instruction::with3(VEX_Vpgatherqd_xmm_vm64y_xmm, x(z.number()), MemoryOperand::with_base_index_scale(g, u, 4), x(w.number())))?; s_.i(Instruction::with2(VEX_Vpmovzxdq_ymm_xmmm128, z, x(z.number())))? }
            else { s_.i(Instruction::with3(VEX_Vpgatherdd_ymm_vm32y_ymm, z, MemoryOperand::with_base_index_scale(g, u, 4), w))? }
            // (a - b * low) >> 9, the fraction's leading sixteen bits
            s_.i3(VEX_Vpand_ymm_ymm_ymmm256, w, z, ten)?; s_.i3(VEX_Vpmaddwd_ymm_ymm_ymmm256, w, w, v)?; s_.i3(VEX_Vpand_ymm_ymm_ymmm256, z, z, fixed)?; s_.by(VEX_Vpsrld_ymm_ymm_imm8, z, z, 3)?; s_.i3(VEX_Vpsubd_ymm_ymm_ymmm256, z, z, w)?; s_.by(VEX_Vpsrld_ymm_ymm_imm8, z, z, 9)?;
            s_.shift_elements(f, true, z, z, fr - 16)?;
            if root {
                // the exact case: an even exponent and a significand of one
                s_.i3(and, w, e, one)?; s_.eq(f, w, w, one)?; s_.i3(and, pow2, pow2, w)?; s_.i3(andn, z, pow2, z)?;
                // bias - ((exponent) >> 1) - 1, and one more where exact. The shift is made unsigned first.
                let up = s_.k64(each(4096 - bias)); s_.i3(add, v, e, up)?; s_.shift_elements(f, false, v, v, 1)?; let top = s_.k64(each(bias - 1 + 2048)); s_.ld(w, top)?; s_.i3(sub, w, w, v)?; s_.i3(sub, w, w, pow2)?;
                s_.shift_elements(f, true, w, w, fr)?; s_.i3(or, out, w, z)?;
                // zeros give infinities of their sign, other negative numbers the default NaN, and infinity gives zero
                s_.i3(xor, u, u, u)?; s_.eq(f, v, mag, u)?; s_.i3(and, z, x_, sign)?;
                s_.negative(f, w, x_)?; let nan = s_.k64(f.sign | f.inf | f.quiet); s_.ld(u, nan)?; s_.choose(out, out, u, w)?;
                s_.eq(f, w, x_, inf)?; s_.i3(andn, out, w, out)?;
                // a denormal that MXCSR.DAZ makes a zero
                s_.daz_mask(w)?; s_.ld(u, least)?; s_.gt(f, u, u, mag)?; s_.i3(and, w, w, u)?; s_.i3(VEX_Vpor_ymm_ymm_ymmm256, v, v, w)?;
                s_.i3(or, z, z, inf)?; s_.choose(out, out, z, v)?;
            } else {
                s_.i3(andn, z, pow2, z)?;
                // the exponent of the result, one less unless the significand is one: at most one bit too low for a normal number
                let top = s_.k64(each(2 * bias - 1)); s_.ld(w, top)?; s_.i3(sub, w, w, e)?; s_.i3(sub, w, w, pow2)?;
                // `v`: denormal results, where the exponent is 0 or -1. The bits below are zero, so the shift is exact
                s_.ld(u, one)?; s_.gt(f, v, u, w)?; s_.i3(sub, u, u, w)?; s_.i3(or, pow2, z, least)?; s_.i3(if d { VEX_Vpsrlvq_ymm_ymm_ymmm256 } else { VEX_Vpsrlvd_ymm_ymm_ymmm256 }, pow2, pow2, u)?;
                // which MXCSR.FTZ makes zeros
                s_.i(Instruction::with2(VEX_Vpbroadcastd_ymm_xmmm32, u, gs(BUF + 96)))?; s_.by(VEX_Vpslld_ymm_ymm_imm8, u, u, 16)?; s_.by(VEX_Vpsrad_ymm_ymm_imm8, u, u, 31)?; s_.i3(andn, pow2, u, pow2)?;
                // too large: infinity
                let most = s_.k64(each(2 * bias)); s_.gt(f, u, w, most)?; s_.shift_elements(f, true, w, w, fr)?; s_.i3(or, out, w, z)?; s_.choose(out, out, pow2, v)?; s_.ld(w, inf)?; s_.choose(out, out, w, u)?;
                // zeros, and denormals that MXCSR.DAZ makes zeros, give infinity; infinity gives zero
                s_.daz_mask(w)?; s_.ld(u, least)?; s_.gt(f, u, u, mag)?; s_.i3(and, w, w, u)?; s_.i3(xor, u, u, u)?; s_.eq(f, v, mag, u)?; s_.i3(VEX_Vpor_ymm_ymm_ymmm256, v, v, w)?; s_.ld(w, inf)?; s_.choose(out, out, w, v)?;
                s_.eq(f, w, mag, inf)?; s_.i3(andn, out, w, out)?; s_.i3(and, u, x_, sign)?; s_.i3(or, out, out, u)?;
            }
            // NaNs keep everything and become quiet
            s_.gt(f, w, mag, inf)?; s_.i3(or, u, x_, quiet)?; s_.choose(out, out, u, w)
        })
    }
    /// vfpclass: each class of the immediate as a compare on the bits, with denormals counted as zeros under MXCSR.DAZ. No flags.
    fn classify(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let m = i.mnemonic(); let es = if matches!(m, Vfpclasspd | Vfpclasssd) { 8 } else { 4 }; let f = Format::new(es); let lig = i.code().op_code().is_lig(); let (vl, halves) = shape(i);
        let masked = i.op_mask() != Register::None; let memory = in_mem(i, 1); if masked && memory && i.is_broadcast() { return Ok(false) }
        let want = i.immediate8(); let t = self.take(i, 7)?; let g0 = self.gpr(i)?; let g1 = self.gpr(i)?;
        let (abs, inf, ninf, quiet, least) = (self.k64(f.abs), self.k64(f.inf), self.k64(f.sign | f.inf), self.k64(f.quiet), self.k64(f.least));
        for h in 0..halves {
            let (acc, mag, p, q, n, u) = (t[1], t[2], t[3], t[4], t[5], t[6]);
            // a masked memory operand: what is off is not read
            let a = if masked && memory {
                self.mask(i.op_mask().number(), es, h, u)?; if lig { let only = self.kbytes(first(es)); self.i3(VEX_Vpand_ymm_ymm_ymmm256, u, u, only)? }
                self.load_masked(t[0], u, mem(i, 32 * h as i64).unwrap(), es, vl == 16)?; t[0]
            } else if lig && memory {
                // a scalar is no more than itself: what follows may be another page
                self.i(Instruction::with2(if es == 8 { VEX_Vmovq_xmm_xmmm64 } else { VEX_Vmovd_xmm_rm32 }, x(t[0].number()), mem(i, 0).unwrap()))?; t[0]
            } else { self.load(i, 1, h, t[0])? };
            self.i3(VEX_Vpxor_ymm_ymm_ymmm256, acc, acc, acc)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, mag, a, abs)?;
            let add = |s: &mut Self, r: Register| s.i3(VEX_Vpor_ymm_ymm_ymmm256, acc, acc, r);
            // NaNs, quiet (bit 0) and signalling (bit 7)
            if want & 0x81 != 0 {
                self.gt(f, p, mag, inf)?;
                if want & 0x81 == 0x81 { add(self, p)? } else { self.i3(VEX_Vpand_ymm_ymm_ymmm256, q, a, quiet)?; self.i3(VEX_Vpxor_ymm_ymm_ymmm256, u, u, u)?; self.eq(f, q, q, u)?; self.i3(if want & 1 != 0 { VEX_Vpandn_ymm_ymm_ymmm256 } else { VEX_Vpand_ymm_ymm_ymmm256 }, p, q, p)?; add(self, p)? }
            }
            for (bit, v) in [(8u8, inf), (16, ninf)] { if want & bit != 0 { self.eq(f, p, a, v)?; add(self, p)? } }
            if want & 0x66 != 0 {
                // q = zero, p = denormal
                self.ld(u, least)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, p, a, inf)?; self.gt(f, p, u, p)?; self.i3(VEX_Vpxor_ymm_ymm_ymmm256, u, u, u)?; self.eq(f, q, mag, u)?;
                self.daz_mask(u)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, u, u, p)?; self.i3(VEX_Vpor_ymm_ymm_ymmm256, q, q, u)?; self.i3(VEX_Vpandn_ymm_ymm_ymmm256, p, q, p)?;
                if want & 0x20 != 0 { add(self, p)? }
                if want & 0x46 != 0 { self.negative(f, n, a)? }
                match want & 6 { 6 => add(self, q)?, 2 => { self.i3(VEX_Vpandn_ymm_ymm_ymmm256, p, n, q)?; add(self, p)? } 4 => { self.i3(VEX_Vpand_ymm_ymm_ymmm256, p, n, q)?; add(self, p)? } _ => {} }
                // negative and finite, but not zero
                if want & 0x40 != 0 { self.ld(u, inf)?; self.gt(f, p, u, mag)?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, p, p, n)?; self.i3(VEX_Vpandn_ymm_ymm_ymmm256, p, q, p)?; add(self, p)? }
            }
            self.i(Instruction::with2(if es == 8 { VEX_Vmovmskpd_r32_ymm } else { VEX_Vmovmskps_r32_ymm }, if h == 0 { g0 } else { g1 }.full_register32(), acc))?
        }
        if halves == 2 { self.i(Instruction::with3(VEX_Rorx_r64_rm64_imm8, g1, g1, 64 - 32 / es as u32))?; self.i(Instruction::with2(Lea_r64_m, g0, MemoryOperand::with_base_index(g0, g1)))? }
        let w = x(t[0].number()); self.i(Instruction::with2(VEX_Vmovq_xmm_rm64, w, g0))?; let n = if lig { 1 } else { vl / es }; let keep = self.k64(0); let _ = keep; let only = self.pool.at(c64(|j| if j == 0 { (1 << n) - 1 } else { 0 })); self.i3(VEX_Vpand_xmm_xmm_xmmm128, w, w, rip(only))?;
        if masked { self.i3(VEX_Vpand_xmm_xmm_xmmm128, w, w, kslot(i))? }
        self.i(Instruction::with2(VEX_Vmovq_xmmm64_xmm, gs(K + 8 * i.op0_register().number() as i64), w))?; Ok(true)
    }
    /// vrndscale with a scale: scaled by adding to the exponent, which raises nothing, rounded by `vroundp`, and scaled back the same way.
    fn round_scaled(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let m = i.mnemonic(); let es = if matches!(m, Vrndscalepd | Vrndscalesd) { 8 } else { 4 }; let f = Format::new(es); let d = f.double; let imm = i.immediate8() as u32; let scale = (imm >> 4) as u64;
        let op = if i.code().op_code().is_lig() { 2 } else { 1 }; let each = |v: u64| if d { v } else { twice(v as u32) }; let (bias, fr) = (if d { 1023u64 } else { 127 }, f.fraction as u64);
        let (abs, least, by) = (self.k64(f.abs), self.k64(f.least), self.k64(each(scale << fr)));
        // from here on a magnitude is a multiple of 2^-scale already, and from the next one on it is infinite or a NaN
        let (whole, finite) = (self.k64(each(((bias + fr - scale) << fr) - 1)), self.k64(if d { f.inf - 1 } else { f.inf - twice(1) }));
        let (add, sub) = if d { (VEX_Vpaddq_ymm_ymm_ymmm256, VEX_Vpsubq_ymm_ymm_ymmm256) } else { (VEX_Vpaddd_ymm_ymm_ymmm256, VEX_Vpsubd_ymm_ymm_ymmm256) };
        self.kernel(i, es, &[op], 5, |g, s, out, t| {
            let a = s[0]; let (mag, big, odd, v, u) = (t[0], t[1], t[2], t[3], t[4]);
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, mag, a, abs)?; g.gt(f, big, mag, whole)?; g.gt(f, odd, mag, finite)?;
            // scaled: neither that large nor below the smallest normal number
            g.ld(u, least)?; g.gt(f, u, u, mag)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, u, u, big)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, u, u, by)?; g.i3(add, v, a, u)?;
            // large and finite numbers keep their value, and must not be rounded to integers
            g.i3(VEX_Vpandn_ymm_ymm_ymmm256, big, odd, big)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, v, big, v)?;
            g.i(Instruction::with3(if d { VEX_Vroundpd_ymm_ymmm256_imm8 } else { VEX_Vroundps_ymm_ymmm256_imm8 }, out, v, imm & 15))?;
            // back, unless the result is zero, infinite or a NaN
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, out, abs)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, v, v, v)?; g.eq(f, u, u, v)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, u, u, odd)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, u, u, by)?; g.i3(sub, out, out, u)?;
            g.choose(out, out, a, big)
        })
    }
    /// vgetexp: the unbiased exponent as a number.
    fn get_exponent(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let m = i.mnemonic(); let es = if matches!(m, Vgetexppd | Vgetexpsd) { 8 } else { 4 }; let f = Format::new(es); let op = if i.code().op_code().is_lig() { 2 } else { 1 };
        let (abs, least, inf, quiet, sign_inf, bias, adjust) = (self.k64(f.abs), self.k64(f.least), self.k64(f.inf), self.k64(f.quiet), self.k64(f.sign | f.inf), self.k64(if f.double { 1023 } else { twice(127) }), self.k64(if f.double { 64 } else { twice(64) }));
        let even = self.kbytes(c32(|j| (2 * (j % 4)) as u32));
        self.kernel(i, es, &[op], 6, |g, s, out, t| {
            let (x, nan, mag, zero, den, v, u) = (s[0], t[0], t[1], t[2], t[3], t[4], t[5]);
            g.unordered(f, nan, x, x)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, mag, x, abs)?;
            g.ld(u, least)?; g.gt(f, v, u, mag)?; g.daz_mask(den)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, den, den, v)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, u, u, u)?; g.eq(f, zero, mag, u)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, zero, zero, den)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, den, zero, v)?;
            g.ld(v, mag)?; g.normalize(f, v, den, u)?;
            g.shift_elements(f, false, v, v, f.fraction)?; g.i3(if f.double { VEX_Vpsubq_ymm_ymm_ymmm256 } else { VEX_Vpsubd_ymm_ymm_ymmm256 }, v, v, bias)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, den, adjust)?; g.i3(if f.double { VEX_Vpsubq_ymm_ymm_ymmm256 } else { VEX_Vpsubd_ymm_ymm_ymmm256 }, v, v, u)?;
            if f.double { g.ld(u, even)?; g.i3(VEX_Vpermd_ymm_ymm_ymmm256, v, u, v)?; g.i(Instruction::with2(VEX_Vcvtdq2pd_ymm_xmmm128, out, xmm(v)))? } else { g.i(Instruction::with2(VEX_Vcvtdq2ps_ymm_ymmm256, out, v))? }
            g.ld(u, inf)?; g.eq(f, v, mag, u)?; g.choose(out, out, u, v)?; g.ld(u, sign_inf)?; g.choose(out, out, u, zero)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, u, x, quiet)?; g.choose(out, out, u, nan)
        })
    }
    /// vgetmant: the significand, brought into the interval the immediate names.
    fn get_mantissa(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let m = i.mnemonic(); let es = if matches!(m, Vgetmantpd | Vgetmantsd) { 8 } else { 4 }; let f = Format::new(es); let op = if i.code().op_code().is_lig() { 2 } else { 1 }; let imm = i.immediate8();
        let (abs, least, inf, quiet, one, minus) = (self.k64(f.abs), self.k64(f.least), self.k64(f.inf), self.k64(f.quiet), self.k64(f.one), self.k64(f.one | f.sign)); let sign = self.k64(f.sign);
        let (fraction, low, top, step) = (self.k64(if f.double { (1 << 52) - 1 } else { twice(0x007f_ffff) }), self.k64(if f.double { 1 } else { twice(1) }), self.k64(if f.double { 1 << 51 } else { twice(1 << 22) }), self.k64(f.least));
        self.kernel(i, es, &[op], 8, |g, s, out, t| {
            let (x, nan, mag, zero, den, v, u, invalid, root) = (s[0], t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7]);
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, mag, x, abs)?;
            g.ld(u, least)?; g.gt(f, v, u, mag)?; g.daz_mask(den)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, den, den, v)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, u, u, u)?; g.eq(f, zero, mag, u)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, zero, zero, den)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, den, zero, v)?;
            // negative numbers the immediate refuses raise the invalid flag and nothing else
            if imm & 8 != 0 {
                g.negative(f, invalid, x)?; g.ld(u, inf)?; g.gt(f, v, mag, u)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, invalid, v, invalid)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, invalid, zero, invalid)?;
                g.ld(u, one)?; g.ld(v, minus)?; g.choose(u, u, v, invalid)?; g.i(Instruction::with2(if f.double { VEX_Vsqrtpd_ymm_ymmm256 } else { VEX_Vsqrtps_ymm_ymmm256 }, root, u))?;
                g.i3(VEX_Vpandn_ymm_ymm_ymmm256, u, invalid, x)?; g.unordered(f, nan, u, u)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, den, invalid, den)?;
            } else { g.unordered(f, nan, x, x)? }
            g.ld(v, mag)?; g.normalize(f, v, den, u)?;
            // the result's exponent is 0, or -1 where the interval says so
            match imm & 3 {
                0 => g.ld(out, one)?,
                1 => { g.shift_elements(f, false, u, v, f.fraction)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, u, low)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, out, out, out)?; g.eq(f, u, u, out)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, u, step)?; g.ld(out, one)?; g.i3(if f.double { VEX_Vpsubq_ymm_ymm_ymmm256 } else { VEX_Vpsubd_ymm_ymm_ymmm256 }, out, out, u)? }
                2 => { g.ld(out, one)?; g.i3(if f.double { VEX_Vpsubq_ymm_ymm_ymmm256 } else { VEX_Vpsubd_ymm_ymm_ymmm256 }, out, out, step)? }
                _ => { g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, v, top)?; g.eq(f, u, u, top)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, u, step)?; g.ld(out, one)?; g.i3(if f.double { VEX_Vpsubq_ymm_ymm_ymmm256 } else { VEX_Vpsubd_ymm_ymm_ymmm256 }, out, out, u)? }
            }
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, v, v, fraction)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, out, out, v)?;
            // the sign, and the values that give a signed one
            if imm & 4 != 0 { g.i3(VEX_Vpxor_ymm_ymm_ymmm256, v, v, v)? } else { g.i3(VEX_Vpand_ymm_ymm_ymmm256, v, x, sign)? }
            g.i3(VEX_Vpor_ymm_ymm_ymmm256, out, out, v)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, v, v, one)?; g.ld(u, inf)?; g.eq(f, u, mag, u)?; g.choose(out, out, v, u)?;
            if imm & 8 != 0 { g.choose(out, out, root, invalid)? }
            g.choose(out, out, v, zero)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, u, x, quiet)?; g.choose(out, out, u, nan)
        })
    }
    /// vrange: minimum or maximum, by value or by magnitude, with the sign the immediate asks for.
    fn range(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let es = if matches!(i.mnemonic(), Vrangepd | Vrangesd) { 8 } else { 4 }; let f = Format::new(es); let imm = i.immediate8();
        let (abs, least, inf, quiet, sign) = (self.k64(f.abs), self.k64(f.least), self.k64(f.inf), self.k64(f.quiet), self.k64(f.sign));
        self.kernel(i, es, &[1, 2], 6, |g, s, out, t| {
            let (a, b, ka, kb, less, u, v, nan) = (s[0], s[1], t[0], t[1], t[2], t[3], t[4], t[5]);
            g.unordered(f, nan, a, b)?;
            // denormals are zeros with MXCSR.DAZ, also in what is returned
            g.daz_mask(v)?; for x in [a, b] { g.ld(u, least)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, ka, x, abs)?; g.gt(f, ka, u, ka)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, ka, ka, v)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, x, sign)?; g.choose(x, x, u, ka)? }
            // a total order on the encodings: negative numbers have their other bits inverted
            for (x, k) in [(a, ka), (b, kb)] { g.negative(f, u, x)?; g.shift_elements(f, false, u, u, 1)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, k, x, u)? }
            g.gt(f, less, kb, ka)?;
            if imm & 2 != 0 { g.i3(VEX_Vpand_ymm_ymm_ymmm256, ka, a, abs)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, kb, b, abs)?; g.eq(f, u, ka, kb)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, less, less, u)?; g.gt(f, u, kb, ka)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, less, less, u)? }
            if imm & 1 == 0 { g.choose(out, b, a, less)? } else { g.choose(out, a, b, less)? }
            // a NaN gives way to a number; `b` is looked at first
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, ka, a, abs)?; g.gt(f, ka, ka, inf)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, ka, ka, nan)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, kb, b, abs)?; g.gt(f, kb, kb, inf)?; g.choose(out, out, b, ka)?; g.choose(out, out, a, kb)?;
            match imm >> 2 & 3 { 0 => { g.i3(VEX_Vpand_ymm_ymm_ymmm256, out, out, abs)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, a, sign)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, out, out, u)? } 1 => {} 2 => g.i3(VEX_Vpand_ymm_ymm_ymmm256, out, out, abs)?, _ => g.i3(VEX_Vpor_ymm_ymm_ymmm256, out, out, sign)? }
            // signalling NaNs win, `a` before `b`
            for (x, is) in [(b, kb), (a, ka)] { g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, x, quiet)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, v, v, v)?; g.eq(f, u, u, v)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, u, is)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, v, x, quiet)?; g.choose(out, out, v, u)? }
            Ok(())
        })
    }
    /// vreduce: what rounding to a multiple of 2^-M takes away. Only the subtraction can count as inexact.
    fn reduce(&mut self, i: &Instruction) -> R {
        use Code::*; use Mnemonic::*; let es = if matches!(i.mnemonic(), Vreducepd | Vreducesd) { 8 } else { 4 }; let f = Format::new(es); let op = if i.code().op_code().is_lig() { 2 } else { 1 }; let imm = i.immediate8() as u32; let m = (imm >> 4) as u64; let how = if imm & 4 != 0 { 4 } else { imm & 3 };
        let (abs, inf, sign, least) = (self.k64(f.abs), self.k64(f.inf), self.k64(f.sign), self.k64(f.least));
        // 2^M, 2^-M, from where on a number has no bits below 2^-M, below what it rounds like a quarter, and a quarter
        let power = |e: i64| if f.double { ((1023 + e) as u64) << 52 } else { twice(((127 + e) as u32) << 23) };
        let (up, down, large, tiny, quarter) = (self.k64(power(m as i64)), self.k64(power(-(m as i64))), self.k64(power(f.fraction as i64 - m as i64) - 1), self.k64(power(-(m as i64) - 2)), self.k64(power(-2)));
        let (rest, rc, keep) = (self.k64(twice(!0x6000)), self.k64(twice((imm & 3) << 13)), self.k64(twice(1 | if imm & 8 == 0 { 32 } else { 0 })));
        let round = if f.double { VEX_Vroundpd_ymm_ymmm256_imm8 } else { VEX_Vroundps_ymm_ymmm256_imm8 };
        self.kernel(i, es, &[op], 6, |g, s, out, t| {
            let (x, v, whole, mag, big, u, w) = (s[0], t[0], t[1], t[2], t[3], t[4], t[5]);
            g.i(Instruction::with1(VEX_Vstmxcsr_m32, gs(BUF + 96)))?;
            // infinities reduce to +0 quietly
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, mag, x, abs)?; g.ld(u, inf)?; g.eq(f, u, mag, u)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, v, u, x)?;
            if m == 0 { g.i(Instruction::with3(round, whole, v, how | 8))? } else {
                g.ld(u, large)?; g.gt(f, big, mag, u)?;
                // magnitudes too small to matter are replaced by a quarter, so that flushing and denormals play no part
                g.ld(u, tiny)?; g.gt(f, w, u, mag)?; g.ld(u, least)?; g.gt(f, u, u, mag)?; g.daz_mask(out)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, u, out)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, out, out, out)?; g.eq(f, out, mag, out)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, u, u, out)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, w, u, w)?;
                g.i3(VEX_Vpandn_ymm_ymm_ymmm256, whole, big, v)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, whole, w, whole)?; g.multiply(f, whole, whole, up)?;
                g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, v, sign)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, u, u, quarter)?; g.choose(whole, whole, u, w)?; g.i(Instruction::with3(round, whole, whole, how | 8))?; g.multiply(f, whole, whole, down)?; g.choose(whole, whole, v, big)?;
            }
            if imm & 4 == 0 { let w_ = xmm(w); g.i(Instruction::with2(VEX_Vmovd_xmm_rm32, w_, gs(BUF + 96)))?; g.i3(VEX_Vpand_xmm_xmm_xmmm128, w_, w_, rest)?; g.i3(VEX_Vpor_xmm_xmm_xmmm128, w_, w_, rc)?; g.i(Instruction::with2(VEX_Vmovd_rm32_xmm, gs(BUF + 100), w_))?; g.i(Instruction::with1(VEX_Vldmxcsr_m32, gs(BUF + 100)))? }
            g.i3(if f.double { VEX_Vsubpd_ymm_ymm_ymmm256 } else { VEX_Vsubps_ymm_ymm_ymmm256 }, out, v, whole)?;
            // MXCSR as it was, plus the flags that count
            let (w_, u_) = (xmm(w), xmm(u)); g.i(Instruction::with1(VEX_Vstmxcsr_m32, gs(BUF + 104)))?; g.i(Instruction::with2(VEX_Vmovd_xmm_rm32, w_, gs(BUF + 104)))?; g.i3(VEX_Vpand_xmm_xmm_xmmm128, w_, w_, keep)?; g.i(Instruction::with2(VEX_Vmovd_xmm_rm32, u_, gs(BUF + 96)))?; g.i3(VEX_Vpor_xmm_xmm_xmmm128, w_, w_, u_)?; g.i(Instruction::with2(VEX_Vmovd_rm32_xmm, gs(BUF + 104), w_))?; g.i(Instruction::with1(VEX_Vldmxcsr_m32, gs(BUF + 104)))?;
            g.ld(u, inf)?; g.eq(f, u, mag, u)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, out, u, out)
        })
    }
    /// vscalefpd: a * 2^floor(b). The significand of `a`, in [1, 2), is scaled by its exponent plus floor(b) in two multiplications, the
    /// first exact, so that the value is rounded once.
    fn scale_double(&mut self, i: &Instruction) -> R {
        use Code::*; let f = Format::new(8);
        let (abs, inf, sign, least, one, minus, quiet) = (self.k64(f.abs), self.k64(f.inf), self.k64(f.sign), self.k64(f.least), self.k64(f.one), self.k64(f.one | f.sign), self.k64(f.quiet));
        let (two54, plus, under) = (self.k64(0x4350 << 48), self.k64(2200f64.to_bits()), self.k64((-2200f64).to_bits()));
        let (bias, most, least_step, lowest, fifty) = (self.k64(1023), self.k64(1023), self.k64(-60i64 as u64), self.k64(-1022i64 as u64), self.k64(54)); let kept = self.k64(SIGN | ((1 << 52) - 1));
        let rc = self.round_in(i)?;
        self.kernel(i, 8, &[1, 2], 6, |g, s, out, t| {
            let (a, b, u, v, w, main, den, z) = (s[0], s[1], t[0], t[1], t[2], t[3], t[4], t[5]);
            // what looking at the operands raises: of `b` only a signalling NaN shows
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, b, abs)?; g.gt(f, u, u, inf)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, u, b)?; g.unordered(f, z, a, u)?;
            // main: both finite and `a` not zero
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, a, abs)?; g.ld(v, inf)?; g.gt(f, main, v, u)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, w, b, abs)?; g.gt(f, w, v, w)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, main, main, w)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, main, z, main)?;
            g.ld(v, least)?; g.gt(f, den, v, u)?; g.daz_mask(w)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, w, w, den)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, v, v, v)?; g.eq(f, v, u, v)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, w, w, v)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, main, w, main)?;
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, out, a, main)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, den, den, main)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, out, den)?; g.multiply(f, u, u, two54)?; g.choose(out, out, u, den)?;
            // u = the exponent of `a`, less 54 where it was scaled up; out = its significand, or zero
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, out, abs)?; g.by(VEX_Vpsrlq_ymm_ymm_imm8, u, u, 52)?; g.i3(VEX_Vpsubq_ymm_ymm_ymmm256, u, u, bias)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, den, den, fifty)?; g.i3(VEX_Vpsubq_ymm_ymm_ymmm256, u, u, den)?;
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, out, out, kept)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, out, out, one)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, out, out, main)?;
            // v = floor(b), limited, as qwords, plus that exponent
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, v, b, main)?; g.i(Instruction::with3(VEX_Vroundpd_ymm_ymmm256_imm8, v, v, 9u32))?; g.i3(VEX_Vminpd_ymm_ymm_ymmm256, v, v, plus)?; g.i3(VEX_Vmaxpd_ymm_ymm_ymmm256, v, v, under)?; g.i(Instruction::with2(VEX_Vcvtpd2dq_xmm_ymmm256, xmm(v), v))?; g.i(Instruction::with2(VEX_Vpmovsxdq_ymm_xmmm128, v, xmm(v)))?; g.i3(VEX_Vpaddq_ymm_ymm_ymmm256, v, v, u)?;
            // k1 = that, limited to [-1022, 1023], where the significand stays normal; k2 = the rest, limited to what matters
            g.ld(den, lowest)?; g.gt(f, w, den, v)?; g.choose(u, v, den, w)?; g.ld(den, most)?; g.gt(f, w, u, den)?; g.choose(u, u, den, w)?; g.i3(VEX_Vpsubq_ymm_ymm_ymmm256, v, v, u)?;
            g.gt(f, w, v, den)?; g.choose(v, v, den, w)?; g.ld(den, least_step)?; g.gt(f, w, den, v)?; g.choose(v, v, den, w)?;
            for k in [u, v] { g.i3(VEX_Vpaddq_ymm_ymm_ymmm256, k, k, bias)?; g.by(VEX_Vpsllq_ymm_ymm_imm8, k, k, 52)?; g.multiply(f, out, out, k)? }
            // special values, the ones that win last. An infinite or zero `a` stays, zero also where DAZ made it
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, a, abs)?; g.ld(v, least)?; g.gt(f, v, v, u)?; g.daz_mask(w)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, w, w, v)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, v, v, v)?; g.eq(f, v, u, v)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, den, w, v)?; // den = a counts as zero
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, w, a, sign)?; g.choose(w, a, w, den)?; g.ld(v, inf)?; g.eq(f, u, u, v)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, main, u, den)?; g.choose(out, out, w, main)?; // main = a infinite or zero
            // b infinite: signed zero or infinity, unless that is 0 times infinity
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, v, b, abs)?; g.eq(f, v, v, inf)?; g.negative(f, w, b)?;
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, z, a, sign)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, main, z, inf)?; g.choose(main, main, z, w)?; g.choose(out, out, main, v)?;
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, u, w)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, den, w, den)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, u, u, den)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, u, v)?;
            g.ld(v, one)?; g.ld(w, minus)?; g.choose(v, v, w, u)?; g.i(Instruction::with2(VEX_Vsqrtpd_ymm_ymmm256, v, v))?; g.choose(out, out, v, u)?;
            // NaNs: b's gives way to a's, and a quiet NaN `a` to an infinite b
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, b, abs)?; g.gt(f, u, u, inf)?; g.i3(VEX_Vpor_ymm_ymm_ymmm256, v, b, quiet)?; g.choose(out, out, v, u)?;
            // main = a NaN that keeps itself: b is NaN or not infinite, or a signals
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, v, b, abs)?; g.eq(f, v, v, inf)?; g.i3(VEX_Vpand_ymm_ymm_ymmm256, w, a, quiet)?; g.i3(VEX_Vpxor_ymm_ymm_ymmm256, den, den, den)?; g.eq(f, w, w, den)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, main, w, v)?; // main = b infinite and a quiet
            g.negative(f, w, b)?; g.ld(v, inf)?; g.i3(VEX_Vpandn_ymm_ymm_ymmm256, v, w, v)?; // v = +0 for b = -inf, else +inf
            g.i3(VEX_Vpor_ymm_ymm_ymmm256, w, a, quiet)?; g.choose(v, w, v, main)?;
            g.i3(VEX_Vpand_ymm_ymm_ymmm256, u, a, abs)?; g.gt(f, u, u, inf)?; g.choose(out, out, v, u)
        })?;
        self.round_out(rc)?; Ok(true)
    }
}

// ---- concatenate and shift, gathers and scatters ----
impl Gen<'_> {
    /// valignd and valignq: the elements of both operands as one long number, shifted down. In bytes that is vpalignr, which works within
    /// 128-bit lanes, fed with the pair of lanes next to each other. Nothing goes through memory.
    fn align(&mut self, i: &Instruction) -> R {
        use Code::*; let (vl, halves) = shape(i); let es = if i.mnemonic() == Mnemonic::Valignq { 8 } else { 4 }; let k = (i.immediate8() as usize & (vl / es - 1)) * es;
        let t = self.take(i, 8)?; let (middle, out, sc) = (t[4], [t[5], t[6]], t[7]);
        // the halves from the least significant one up: the second operand's, then the first's. All before anything is written
        let mut c = [Register::None; 4]; for h in 0..halves { c[h] = self.load(i, 2, h, t[h])?; c[halves + h] = self.load(i, 1, h, t[2 + h])?; }
        if vl == 16 { self.i(Instruction::with4(VEX_Vpalignr_xmm_xmm_xmmm128_imm8, x(out[0].number()), x(c[1].number()), x(c[0].number()), k as u32))? }
        else { for h in 0..halves { let (q, r) = ((k + 32 * h) / 32, ((k + 32 * h) % 32) as u32);
                if r == 0 { self.ld(out[h], c[q])?; continue }
                let (low, high) = (c[q], c[q + 1]); self.i(Instruction::with4(VEX_Vperm2i128_ymm_ymm_ymmm256_imm8, middle, low, high, 0x21u32))?;
                if r < 16 { self.i(Instruction::with4(VEX_Vpalignr_ymm_ymm_ymmm256_imm8, out[h], middle, low, r))? } else if r == 16 { self.ld(out[h], middle)? } else { self.i(Instruction::with4(VEX_Vpalignr_ymm_ymm_ymmm256_imm8, out[h], high, middle, r - 16))? } } }
        for h in 0..halves { self.hold(i, h, out[h], es, sc)? } Ok(true)
    }
    /// What a gather or scatter needs: bytes per value and per index, the number of elements, and the address of an element whose index is
    /// in `at`. `None` for the forms this does not handle.
    fn elements(&self, i: &Instruction, at: Register) -> Option<(usize, usize, usize, MemoryOperand)> {
        let nm = format!("{:?}", i.mnemonic()); let rest = nm.split_once("gather").or_else(|| nm.split_once("scatter"))?.1; let is = if rest.starts_with('q') { 8 } else { 4 }; let es = if rest.ends_with("pd") || rest == "dq" || rest == "qq" { 8 } else { 4 };
        // without a base register the index may hold whole addresses
        let base = i.memory_base(); if i.op_mask() == Register::None { return None } let short = base.is_gpr32() || base == Register::None && i.memory_displ_size() == 4;
        let d = if short { i.memory_displacement32() as i32 as i64 } else { i.memory_displacement64() as i64 }; if d != d as i32 as i64 { return None }
        // with 32-bit addressing the sum wraps there, so the low half of the index is all that counts
        let at = if short && at.is_gpr() { at.full_register32() } else { at };
        Some((es, is, shape(i).0 / es.max(is), MemoryOperand::new(base, at, i.memory_index_scale(), d, if short { 4 } else { 8 }, false, i.segment_prefix())))
    }
    /// The index vector to `BUF`, then element `j`'s index into a general register.
    fn save_indices(&mut self, i: &Instruction, is: usize, n: usize, t: Register) -> E {
        let ix = i.memory_index().number(); for h in 0..(n * is).div_ceil(32) { let s: Src = if ix < 16 && h == 0 { y(ix).into() } else { gs(half(ix, h)).into() }; self.ld(t, s)?; self.st(gs(BUF + 32 * h as i64), t)? } Ok(())
    }
    /// The elements the mask selects, lowest first: `m` holds the bits that are left, `j` gets the number of the next one.
    fn selected(&mut self, i: &Instruction, n: usize, m: Register, j: Register, mut one: impl FnMut(&mut Self) -> E) -> E {
        use Code::*; let m32 = m.full_register32(); self.i(Instruction::with2(Mov_r32_rm32, m32, kslot(i)))?; if n < 32 { self.i(Instruction::with2(And_rm32_imm32, m32, (1u32 << n) - 1))? }
        let mut top = self.a.create_label(); let mut end = self.a.create_label(); self.i(Instruction::with2(Test_rm32_r32, m32, m32))?; self.a.je(end)?; self.a.set_label(&mut top)?; self.i(Instruction::with2(Tzcnt_r32_rm32, j.full_register32(), m32))?;
        one(self)?; self.i(Instruction::with2(VEX_Blsr_r32_rm32, m32, m32))?; self.a.jne(top)?; self.a.set_label(&mut end)?; self.a.nop()
    }
    fn index_into(&mut self, a: Register, j: Register, is: usize) -> E {
        let from = MemoryOperand::new(Register::None, j, is as u32, BUF, 8, false, Register::GS); self.i(if is == 8 { Instruction::with2(Code::Mov_r64_rm64, a, from) } else { Instruction::with2(Code::Movsxd_r64_rm32, a, from) })
    }
    fn clear_mask(&mut self, i: &Instruction) -> E { self.i(Instruction::with2(Code::Mov_rm64_imm32, kslot(i), 0)) }
    /// Elements are stored one at a time, lowest first, and the mask is cleared only after the last one. So a fault leaves the mask as it
    /// was, and the model, which then executes the whole instruction, stores the same values again up to the same fault.
    fn scatter(&mut self, i: &Instruction) -> R {
        use Code::*; let Some((es, is, n, _)) = self.elements(i, Register::RAX) else { return Ok(false) };
        // rcx first: it is the only register a branch can test without the flags
        let t = self.take(i, 1)?[0]; let all = self.gpr_rcx(i)?; let [m, j, a, v] = [self.gpr(i)?, self.gpr(i)?, self.gpr(i)?, self.gpr(i)?]; let (_, _, _, to) = self.elements(i, a).unwrap();
        self.save_indices(i, is, n, t)?; let src = i.op1_register().number(); for h in 0..(n * es).div_ceil(32) { let s: Src = if src < 16 && h == 0 { y(src).into() } else { gs(half(src, h)).into() }; self.ld(t, s)?; self.st(gs(BUF + 64 + 32 * h as i64), t)? }
        // saved before the branch: recovery from a fault restores them on either path
        self.save_flags()?;
        let store = |g: &mut Self, from: MemoryOperand| -> E { if es == 8 { g.i(Instruction::with2(Mov_r64_rm64, v, from))?; g.i(Instruction::with2(Mov_rm64_r64, to, v)) } else { g.i(Instruction::with2(Mov_r32_rm32, v.full_register32(), from))?; g.i(Instruction::with2(Mov_rm32_r32, to, v.full_register32())) } };
        let (mut some, mut end) = (self.a.create_label(), self.a.create_label());
        if let Some(c) = all {
            // c = 0 if the low n bits of the mask are all set
            let mut fast = self.a.create_label(); self.i(Instruction::with2(Mov_r64_rm64, c, kslot(i)))?; self.i(Instruction::with1(Not_rm64, c))?; self.i(Instruction::with2(Mov_r32_imm32, v.full_register32(), 64 - n as u32))?; self.i(Instruction::with3(VEX_Shlx_r64_rm64_r64, c, c, v))?;
            self.a.jrcxz(fast)?; self.a.jmp(some)?; self.a.set_label(&mut fast)?;
            for e in 0..n as i64 { let at = gs(BUF + is as i64 * e); self.i(if is == 8 { Instruction::with2(Mov_r64_rm64, a, at) } else { Instruction::with2(Movsxd_r64_rm32, a, at) })?; store(self, gs(BUF + 64 + es as i64 * e))? }
            self.clear_mask(i)?; self.a.jmp(end)?;
        }
        self.a.set_label(&mut some)?; self.a.nop()?;
        self.selected(i, n, m, j, |g| { g.index_into(a, j, is)?; store(g, MemoryOperand::new(Register::None, j, es as u32, BUF + 64, 8, false, Register::GS)) })?;
        self.clear_mask(i)?; self.restore_flags()?; self.a.set_label(&mut end)?; self.a.nop()?; Ok(true)
    }
    /// Gathers, with the AVX2 instructions where there are four elements or more: they take the mask as a vector, and nothing has to go
    /// through memory on the way. Everything is loaded before the destination or the mask changes.
    fn gathers(&mut self, i: &Instruction) -> R {
        use Code::*; let Some((es, is, n, _)) = self.elements(i, Register::XMM0) else { return Ok(false) }; if n < 4 { return self.gather_one_by_one(i) }
        let (d, ix, k) = (i.op0_register().number(), i.memory_index().number(), kslot(i));
        // elements per AVX2 instruction, and the bytes of values and of indices it takes
        let step = if es == 4 && is == 4 && n >= 8 { 8 } else { 4 }; let (values, indices) = (step * es, step * is);
        let c = match (es, is, step) { (4, 4, 4) => VEX_Vpgatherdd_xmm_vm32x_xmm, (4, 4, _) => VEX_Vpgatherdd_ymm_vm32y_ymm, (8, 4, _) => VEX_Vpgatherdq_ymm_vm32x_ymm, (4, ..) => VEX_Vpgatherqd_xmm_vm64y_xmm, _ => VEX_Vpgatherqq_ymm_vm64y_ymm };
        let t = self.take(i, 5)?; let (index, mask, out, part) = (t[0], t[1], [t[2], t[3]], t[4]);
        for s in 0..n / step {
            // the indices and the old values of these elements: a half register, or one lane of it
            for (register, size, into) in [(ix, indices, index), (d, values, out[s])] {
                let at = s * size; let (h, lane) = (at / 32, at % 32 / 16); let from: Src = if register < 16 && h == 0 { y(register).into() } else { gs(half(register, h)).into() };
                if lane == 0 { self.ld(into, from)? } else { self.ld(part, from)?; self.i(Instruction::with3(VEX_Vextracti128_xmmm128_ymm_imm8, x(into.number()), part, 1u32))? }
            }
            let bit = self.pool.at(if es == 4 { c32(|j| 1 << (j + s * step)) } else { c64(|j| 1 << (j + s * step)) }); let (broadcast, equal) = if es == 4 { (VEX_Vpbroadcastd_ymm_xmmm32, VEX_Vpcmpeqd_ymm_ymm_ymmm256) } else { (VEX_Vpbroadcastq_ymm_xmmm64, VEX_Vpcmpeqq_ymm_ymm_ymmm256) };
            self.i(Instruction::with2(broadcast, mask, k))?; self.i3(VEX_Vpand_ymm_ymm_ymmm256, mask, mask, rip(bit))?; self.i3(equal, mask, mask, rip(bit))?;
            let wide = |r: Register, bytes: usize| if bytes <= 16 { x(r.number()) } else { r }; let (_, _, _, from) = self.elements(i, wide(index, indices)).unwrap();
            self.i(Instruction::with3(c, wide(out[s], values), from, wide(mask, values)))?;
        }
        // nothing can fault any more. Lanes are joined into halves; what is above the elements is zero
        if values == 16 { if n / step == 2 { self.i(Instruction::with4(VEX_Vinserti128_ymm_ymm_xmmm128_imm8, out[0], out[0], x(out[1].number()), 1u32))? } else { self.low128(out[0])? } }
        // `opt` must not let the gathers write the program's registers: a faulting one has written part of its target
        for h in 0..(n * es).div_ceil(32) { if d < 16 && h == 0 { self.ld(y(d), out[h])? } else { self.st(gs(half(d, h)), out[h])? } }
        self.clear_mask(i)?; Ok(true)
    }
    /// Gathers of fewer than four elements: all elements are read before the destination or the mask changes.
    fn gather_one_by_one(&mut self, i: &Instruction) -> R {
        use Code::*; let Some((es, is, n, _)) = self.elements(i, Register::RAX) else { return Ok(false) };
        let t = self.take(i, 1)?[0]; let [m, j, a, v] = [self.gpr(i)?, self.gpr(i)?, self.gpr(i)?, self.gpr(i)?]; let (_, _, _, from) = self.elements(i, a).unwrap(); let d = i.op0_register().number(); let halves = (n * es).div_ceil(32);
        self.save_indices(i, is, n, t)?; for h in 0..halves { let s: Src = if d < 16 && h == 0 { y(d).into() } else { gs(half(d, h)).into() }; self.ld(t, s)?; self.st(gs(BUF + 64 + 32 * h as i64), t)? }
        self.save_flags()?;
        self.selected(i, n, m, j, |g| { g.index_into(a, j, is)?; let to = MemoryOperand::new(Register::None, j, es as u32, BUF + 64, 8, false, Register::GS);
            if es == 8 { g.i(Instruction::with2(Mov_r64_rm64, v, from))?; g.i(Instruction::with2(Mov_rm64_r64, to, v)) } else { g.i(Instruction::with2(Mov_r32_rm32, v.full_register32(), from))?; g.i(Instruction::with2(Mov_rm32_r32, to, v.full_register32())) } })?;
        self.clear_mask(i)?; self.restore_flags()?;
        // everything above the elements becomes zero
        for h in 0..halves { self.ld(t, gs(BUF + 64 + 32 * h as i64))?; if n * es < 32 { let keep = self.kbytes(first(n * es)); self.i3(VEX_Vpand_ymm_ymm_ymmm256, t, t, keep)? } if d < 16 && h == 0 { self.ld(y(d), t)? } else { self.st(gs(half(d, h)), t)? } }
        Ok(true)
    }
}
