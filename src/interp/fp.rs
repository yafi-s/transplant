//! Floating-point arithmetic, conversions and compares.
//!
//! Results must match hardware bit for bit, including NaN payloads and denormals. Instructions with a VEX twin are run by the
//! host itself through inline assembly (which keeps operand order), under the MXCSR value in `Ctx::mxcsr`. The rest is integer
//! arithmetic on the encodings, element by element, so it does not depend on the host.
use super::*;
use iced_x86::{MemorySize, Mnemonic::*};
use std::arch::asm;

/// Run one VEX instruction on both 256-bit halves under MXCSR `$mx`. In the template `{d}` starts as the old destination and
/// also takes the result, `{p}` and `{q}` hold the sources. `$si` and `$so` are the bytes consumed and produced per half.
macro_rules! host { ($mx:expr, $op:expr, $d:expr, $p:expr, $q:expr, $si:literal, $so:literal) => {{
    let (d, p, q, new, mut old) = (&$d, &$p, &$q, $mx, 0u32); let mut o = [0u8; 96];
    for h in 0..2 { unsafe { asm!("stmxcsr [{o}]", "ldmxcsr [{n}]", "vmovups {d}, [{a}]", "vmovups {p}, [{b}]", "vmovups {q}, [{c}]", $op, "vmovups [{t}], {d}", "ldmxcsr [{o}]",
        n = in(reg) &new, o = in(reg) &mut old, a = in(reg) d.as_ptr().add(h * $si), b = in(reg) p.as_ptr().add(h * $si), c = in(reg) q.as_ptr().add(h * $si), t = in(reg) o.as_mut_ptr().add(h * $so),
        d = out(ymm_reg) _, p = out(ymm_reg) _, q = out(ymm_reg) _, options(nostack)) } }
    let mut r = [0u8; 64]; r.copy_from_slice(&o[..64]); r
}}}

/// A binary floating-point format: number of fraction bits and exponent bits. Values are handled as their encodings in a `u64`.
#[derive(Clone, Copy)]
struct F { m: u32, e: u32 }
const S: F = F { m: 23, e: 8 };
const D: F = F { m: 52, e: 11 };

/// `v * 2^-d` as an integer, rounded in mode `rc` for a number of sign `neg`. For `d <= 0` the result must fit.
fn shr(v: u64, d: i64, neg: bool, rc: u32) -> u64 {
    if d <= 0 { return v << -d }
    let (d, v) = (d.min(100), v as u128); let (q, rem, half) = ((v >> d) as u64, v & ((1 << d) - 1), 1u128 << (d - 1));
    q + match rc { 0 => rem > half || rem == half && q & 1 == 1, 1 => neg && rem != 0, 2 => !neg && rem != 0, _ => false } as u64
}
fn rc(mx: u32) -> u32 { mx >> 13 & 3 }

impl F {
    fn es(self) -> usize { (1 + self.m + self.e) as usize / 8 }
    fn sign(self) -> u64 { 1 << (self.m + self.e) }
    fn inf(self) -> u64 { ((1 << self.e) - 1) << self.m }
    fn quiet(self) -> u64 { 1 << (self.m - 1) }
    /// The default NaN produced by invalid operations.
    fn indef(self) -> u64 { self.sign() | self.inf() | self.quiet() }
    fn bias(self) -> i64 { (1 << (self.e - 1)) - 1 }
    fn one(self) -> u64 { (self.bias() as u64) << self.m }
    fn neg(self, x: u64) -> bool { x & self.sign() != 0 }
    fn nan(self, x: u64) -> bool { x & !self.sign() > self.inf() }
    fn snan(self, x: u64) -> bool { self.nan(x) && x & self.quiet() == 0 }
    fn is_inf(self, x: u64) -> bool { x & !self.sign() == self.inf() }
    fn zero(self, x: u64) -> bool { x & !self.sign() == 0 }
    /// Denormals become signed zeros when MXCSR.DAZ is set.
    fn daz(self, x: u64, mx: u32) -> u64 { if mx & 0x40 != 0 && x & self.inf() == 0 { x & self.sign() } else { x } }
    /// Exponent and significand of a finite non-zero number: `sig / 2^63 * 2^exp` with bit 63 of `sig` set.
    fn unpack(self, x: u64) -> (i64, u64) {
        let (e, f) = ((x & self.inf()) >> self.m, x & ((1 << self.m) - 1));
        if e != 0 { return (e as i64 - self.bias(), (f | 1 << self.m) << (63 - self.m)) }
        let lz = f.leading_zeros(); (1 - self.bias() - self.m as i64 + 63 - lz as i64, f << lz)
    }
    /// The inverse of `unpack`, rounded and range-checked as MXCSR says. Tininess is detected after rounding.
    fn pack(self, neg: bool, exp: i64, sig: u64, mx: u32) -> u64 {
        let (s, rc, drop) = (if neg { self.sign() } else { 0 }, rc(mx), 63 - self.m as i64); let r = shr(sig, drop, neg, rc); let top = exp + (r >> (self.m + 1)) as i64;
        if top > self.bias() { return s | self.inf() - (rc == 3 || rc == 1 && !neg || rc == 2 && neg) as u64 }
        if top < 1 - self.bias() { return s | if mx & 0x8000 != 0 { 0 } else { shr(sig, drop + 1 - self.bias() - exp, neg, rc) } }
        s | (((exp + self.bias() - 1) << self.m) as u64).wrapping_add(r)
    }
    fn from_int(self, v: u64, signed: bool, mx: u32) -> u64 {
        let neg = signed && (v as i64) < 0; let a = if neg { v.wrapping_neg() } else { v }; if a == 0 { return 0 }
        let lz = a.leading_zeros(); self.pack(neg, 63 - lz as i64, a << lz, mx)
    }
    /// Convert to a `w`-bit integer; NaN and out-of-range values give the integer indefinite.
    fn to_int(self, x: u64, w: u32, signed: bool, rc: u32, mx: u32) -> u64 {
        let (x, max) = (self.daz(x, mx), ones(w as usize)); let bad = if signed { 1 << (w - 1) } else { max };
        if self.zero(x) { return 0 } if x & self.inf() == self.inf() { return bad }
        let (exp, sig) = self.unpack(x); if exp > 63 { return bad } let neg = self.neg(x); let q = shr(sig, 63 - exp, neg, rc);
        match (signed, neg) { (true, true) if q <= bad => q.wrapping_neg() & max, (true, false) if q < bad => q, (false, false) if q <= max => q, (false, true) if q == 0 => 0, _ => bad }
    }
    /// How `a` compares with `b`: 1 less, 2 equal, 4 greater, 8 unordered.
    fn rel(self, a: u64, b: u64, mx: u32) -> u8 {
        if self.nan(a) || self.nan(b) { return 8 }
        let key = |x: u64| { let x = self.daz(x, mx); let a = (x & !self.sign()) as i64; if self.neg(x) { -a } else { a } };
        match key(a).cmp(&key(b)) { std::cmp::Ordering::Less => 1, std::cmp::Ordering::Equal => 2, _ => 4 }
    }
    /// Round to a multiple of `2^-M`, where the immediate holds M and the rounding mode.
    fn rndscale(self, x: u64, imm: u8, mx: u32) -> u64 {
        if self.nan(x) { return x | self.quiet() }
        let x = self.daz(x, mx); if self.is_inf(x) || self.zero(x) { return x }
        let ((exp, sig), m, neg) = (self.unpack(x), (imm >> 4) as i64, self.neg(x)); if exp + m >= self.m as i64 { return x }
        let q = shr(sig, 63 - exp - m, neg, imm_rc(imm, mx)); if q == 0 { return x & self.sign() }
        let lz = q.leading_zeros(); self.pack(neg, 63 - lz as i64 - m, q << lz, mx)
    }
    fn scalef(self, a: u64, b: u64, mx: u32) -> u64 {
        let (a, b, q) = (self.daz(a, mx), self.daz(b, mx), self.quiet()); let s = a & self.sign();
        if self.nan(a) { return if self.nan(b) || self.snan(a) || !self.is_inf(b) { a | q } else if self.neg(b) { 0 } else { self.inf() } }
        if self.nan(b) { return b | q }
        if self.is_inf(b) { return match (self.neg(b), self.is_inf(a), self.zero(a)) { (true, true, _) | (false, _, true) => self.indef(), (true, ..) => s, _ => s | self.inf() } }
        if self.is_inf(a) || self.zero(a) { return a }
        let by = if self.zero(b) { 0 } else if self.unpack(b).0 > 15 { if self.neg(b) { -40000 } else { 40000 } } else { self.to_int(b, 64, true, 1, 0) as i64 };
        let (e, sig) = self.unpack(a); self.pack(s != 0, e + by, sig, mx)
    }
    fn getexp(self, x: u64, mx: u32) -> u64 {
        let x = self.daz(x, mx);
        if self.nan(x) { x | self.quiet() } else if self.is_inf(x) { self.inf() } else if self.zero(x) { self.sign() | self.inf() } else { self.from_int(self.unpack(x).0 as u64, true, 0) }
    }
    fn getmant(self, x: u64, imm: u8, mx: u32) -> u64 {
        if self.nan(x) { return x | self.quiet() }
        let x = self.daz(x, mx); let s = if imm & 4 != 0 { 0 } else { x & self.sign() }; if self.zero(x) { return s | self.one() }
        if self.neg(x) && imm & 8 != 0 { return self.indef() } if self.is_inf(x) { return s | self.one() }
        let (exp, sig) = self.unpack(x); let half = match imm & 3 { 0 => false, 1 => exp & 1 != 0, 2 => true, _ => sig >> 62 & 1 != 0 };
        s | self.one() - ((half as u64) << self.m) | sig << 1 >> (64 - self.m)
    }
    /// vrange: immediate bits 1:0 choose min, max, min or max by magnitude; bits 3:2 choose the sign.
    fn range(self, a: u64, b: u64, imm: u8, mx: u32) -> u64 {
        let (q, m) = (self.quiet(), !self.sign());
        if self.snan(a) { return a | q } if self.snan(b) { return b | q }
        let (a, b) = (self.daz(a, mx), self.daz(b, mx));
        let v = if self.nan(a) { b } else if self.nan(b) { a } else {
            let key = |x: u64| { let k = (x & m) as i64; if self.neg(x) { -k - 1 } else { k } }; let abs = |x: u64| ((x & m) as i64, key(x));
            let less = if imm & 2 != 0 { abs(a) < abs(b) } else { key(a) < key(b) }; if less == (imm & 1 == 0) { a } else { b }
        };
        match imm >> 2 & 3 { 0 => v & m | a & self.sign(), 1 => v, 2 => v & m, _ => v | self.sign() }
    }
    fn class(self, x: u64, imm: u8, mx: u32) -> bool {
        let (x, neg) = (self.daz(x, mx), self.neg(x)); let (zero, fin, den) = (self.zero(x), x & self.inf() != self.inf(), x & self.inf() == 0);
        let is = [self.nan(x) && !self.snan(x), zero && !neg, zero && neg, self.is_inf(x) && !neg, self.is_inf(x) && neg, den && !zero, neg && fin && !zero, self.snan(x)];
        is.iter().enumerate().any(|(i, t)| *t && imm >> i & 1 != 0)
    }
    /// vfixupimm: classify `x`, look up the 4-bit response in `table`, and return the value it names.
    fn fixup(self, d: u64, x: u64, table: u64, mx: u32) -> u64 {
        let x = self.daz(x, mx); let (s, one) = (self.sign(), self.one());
        let token = if self.snan(x) { 1 } else if self.nan(x) { 0 } else if self.zero(x) { 2 } else if x == one { 3 } else { match (self.is_inf(x), self.neg(x)) { (true, true) => 4, (true, false) => 5, (false, true) => 6, _ => 7 } };
        let max = self.inf() - 1; let is64 = self.m == 52;
        match table >> (token * 4) & 15 {
            0 => d, 1 => x, 2 => x | self.inf() | self.quiet(), 3 => self.indef(), 4 => s | self.inf(), 5 => self.inf(), 6 => x & s | self.inf(), 7 => s, 8 => 0, 9 => s | one, 10 => one, 11 => one - (1 << self.m),
            12 => if is64 { 0x4056_8000_0000_0000 } else { 0x42b4_0000 }, 13 => if is64 { 0x3ff9_21fb_5444_2d18 } else { 0x3fc9_0fdb }, 14 => max, _ => s | max,
        }
    }
}
/// Rounding mode chosen by the immediate of vrndscale, vreduce and vcvtps2ph.
fn imm_rc(imm: u8, mx: u32) -> u32 { if imm & 4 != 0 { rc(mx) } else { imm as u32 & 3 } }

fn get(v: &[u8; 64], es: usize, j: usize) -> u64 { let mut b = [0; 8]; b[..es].copy_from_slice(&v[j * es..][..es]); u64::from_le_bytes(b) }
/// Build a vector of `n` elements of `es` bytes.
fn gen(n: usize, es: usize, f: impl Fn(usize) -> u64) -> [u8; 64] { let mut o = [0; 64]; for j in 0..n { o[j * es..][..es].copy_from_slice(&f(j).to_le_bytes()[..es]) } o }

/// Single to bfloat16: nearest even, denormal inputs count as zero, MXCSR is not consulted.
fn bf16(x: u32) -> u64 { (match x >> 23 & 255 { 0 => x >> 16 & 0x8000, 255 => x >> 16 | if x & 0x7f_ffff != 0 { 0x40 } else { 0 }, _ => (x + 0x7fff + (x >> 16 & 1)) >> 16 }) as u64 }

/// Write a result: all elements, or for scalar forms element 0 with the rest of the low 128 bits taken from register operand `upper`.
fn put(x: &mut Ctx, r: &[u8; 64], es: usize, scalar: bool, upper: u32) -> R {
    if !scalar { return x.put(r, x.vl, es) }
    let mut v = [0; 64]; v[..16].copy_from_slice(&x.c.z[x.i.op_register(upper).number()][..16]);
    let old = x.old_dst(); v[..es].copy_from_slice(if x.mask & 1 != 0 { &r[..es] } else if x.i.zeroing_masking() { &[0; 8][..es] } else { &old[..es] });
    x.c.z[x.i.op0_register().number()] = v; Ok(true)
}

type Twin = fn(u32, &[u8; 64], &[u8; 64], &[u8; 64]) -> [u8; 64];
/// Element-wise instructions with a VEX twin. The function takes MXCSR, the old destination and two sources (a lone source is the
/// second); the number is the register operand that supplies the upper part of a scalar result.
fn arith(m: iced_x86::Mnemonic) -> Option<(Twin, u32)> {
    macro_rules! table { ($($($n:ident)|+ $op:literal);* $(;)?) => { match m { $($($n)|+ => (|mx, d, a, b| host!(mx, $op, *d, *a, *b, 32, 32), !$op.starts_with("vf") as u32),)* _ => return None } } }
    Some(table! {
        Vaddps|Vaddss "vaddps {d}, {p}, {q}"; Vaddpd|Vaddsd "vaddpd {d}, {p}, {q}"; Vsubps|Vsubss "vsubps {d}, {p}, {q}";
        Vsubpd|Vsubsd "vsubpd {d}, {p}, {q}"; Vmulps|Vmulss "vmulps {d}, {p}, {q}"; Vmulpd|Vmulsd "vmulpd {d}, {p}, {q}";
        Vdivps|Vdivss "vdivps {d}, {p}, {q}"; Vdivpd|Vdivsd "vdivpd {d}, {p}, {q}"; Vminps|Vminss "vminps {d}, {p}, {q}";
        Vminpd|Vminsd "vminpd {d}, {p}, {q}"; Vmaxps|Vmaxss "vmaxps {d}, {p}, {q}"; Vmaxpd|Vmaxsd "vmaxpd {d}, {p}, {q}";
        Vsqrtps|Vsqrtss "vsqrtps {d}, {q}"; Vsqrtpd|Vsqrtsd "vsqrtpd {d}, {q}";
        Vfmadd132ps|Vfmadd132ss "vfmadd132ps {d}, {p}, {q}"; Vfmadd213ps|Vfmadd213ss "vfmadd213ps {d}, {p}, {q}"; Vfmadd231ps|Vfmadd231ss "vfmadd231ps {d}, {p}, {q}";
        Vfmadd132pd|Vfmadd132sd "vfmadd132pd {d}, {p}, {q}"; Vfmadd213pd|Vfmadd213sd "vfmadd213pd {d}, {p}, {q}"; Vfmadd231pd|Vfmadd231sd "vfmadd231pd {d}, {p}, {q}";
        Vfmsub132ps|Vfmsub132ss "vfmsub132ps {d}, {p}, {q}"; Vfmsub213ps|Vfmsub213ss "vfmsub213ps {d}, {p}, {q}"; Vfmsub231ps|Vfmsub231ss "vfmsub231ps {d}, {p}, {q}";
        Vfmsub132pd|Vfmsub132sd "vfmsub132pd {d}, {p}, {q}"; Vfmsub213pd|Vfmsub213sd "vfmsub213pd {d}, {p}, {q}"; Vfmsub231pd|Vfmsub231sd "vfmsub231pd {d}, {p}, {q}";
        Vfnmadd132ps|Vfnmadd132ss "vfnmadd132ps {d}, {p}, {q}"; Vfnmadd213ps|Vfnmadd213ss "vfnmadd213ps {d}, {p}, {q}"; Vfnmadd231ps|Vfnmadd231ss "vfnmadd231ps {d}, {p}, {q}";
        Vfnmadd132pd|Vfnmadd132sd "vfnmadd132pd {d}, {p}, {q}"; Vfnmadd213pd|Vfnmadd213sd "vfnmadd213pd {d}, {p}, {q}"; Vfnmadd231pd|Vfnmadd231sd "vfnmadd231pd {d}, {p}, {q}";
        Vfnmsub132ps|Vfnmsub132ss "vfnmsub132ps {d}, {p}, {q}"; Vfnmsub213ps|Vfnmsub213ss "vfnmsub213ps {d}, {p}, {q}"; Vfnmsub231ps|Vfnmsub231ss "vfnmsub231ps {d}, {p}, {q}";
        Vfnmsub132pd|Vfnmsub132sd "vfnmsub132pd {d}, {p}, {q}"; Vfnmsub213pd|Vfnmsub213sd "vfnmsub213pd {d}, {p}, {q}"; Vfnmsub231pd|Vfnmsub231sd "vfnmsub231pd {d}, {p}, {q}";
        Vfmaddsub132ps "vfmaddsub132ps {d}, {p}, {q}"; Vfmaddsub213ps "vfmaddsub213ps {d}, {p}, {q}"; Vfmaddsub231ps "vfmaddsub231ps {d}, {p}, {q}";
        Vfmaddsub132pd "vfmaddsub132pd {d}, {p}, {q}"; Vfmaddsub213pd "vfmaddsub213pd {d}, {p}, {q}"; Vfmaddsub231pd "vfmaddsub231pd {d}, {p}, {q}";
        Vfmsubadd132ps "vfmsubadd132ps {d}, {p}, {q}"; Vfmsubadd213ps "vfmsubadd213ps {d}, {p}, {q}"; Vfmsubadd231ps "vfmsubadd231ps {d}, {p}, {q}";
        Vfmsubadd132pd "vfmsubadd132pd {d}, {p}, {q}"; Vfmsubadd213pd "vfmsubadd213pd {d}, {p}, {q}"; Vfmsubadd231pd "vfmsubadd231pd {d}, {p}, {q}";
    })
}

pub fn step(x: &mut Ctx) -> R {
    if !x.evex() { return Ok(false) }
    let (vl, mx, all, m, oc) = (x.vl, x.mxcsr, !0u64, x.i.mnemonic(), x.i.code().op_code());
    // Shape shared by the families whose source and destination have the same element type.
    let f = if matches!(oc.memory_size().element_type(), MemorySize::Float64) { D } else { S }; let es = f.es(); let scalar = oc.is_lig(); let (len, n) = if scalar { (es, 1) } else { (vl, vl / es) };
    let imm = if x.i.op_kind(x.i.op_count() - 1) == OpKind::Immediate8 { x.imm() } else { 0 }; let last = x.i.op_count() - 1 - (x.i.op_kind(x.i.op_count() - 1) == OpKind::Immediate8) as u32;
    match m {
        // float to integer: source format, integer width, signed, truncating
        Vcvtps2dq | Vcvttps2dq | Vcvtps2udq | Vcvttps2udq | Vcvtpd2dq | Vcvttpd2dq | Vcvtpd2udq | Vcvttpd2udq | Vcvtps2qq | Vcvttps2qq | Vcvtps2uqq | Vcvttps2uqq | Vcvtpd2qq | Vcvttpd2qq | Vcvtpd2uqq | Vcvttpd2uqq
        | Vcvtss2si | Vcvttss2si | Vcvtss2usi | Vcvttss2usi | Vcvtsd2si | Vcvttsd2si | Vcvtsd2usi | Vcvttsd2usi => {
            let f = if matches!(m, Vcvtps2dq | Vcvttps2dq | Vcvtps2udq | Vcvttps2udq | Vcvtps2qq | Vcvttps2qq | Vcvtps2uqq | Vcvttps2uqq | Vcvtss2si | Vcvttss2si | Vcvtss2usi | Vcvttss2usi) { S } else { D };
            let signed = matches!(m, Vcvtps2dq | Vcvttps2dq | Vcvtpd2dq | Vcvttpd2dq | Vcvtps2qq | Vcvttps2qq | Vcvtpd2qq | Vcvttpd2qq | Vcvtss2si | Vcvttss2si | Vcvtsd2si | Vcvttsd2si);
            let trunc = matches!(m, Vcvttps2dq | Vcvttps2udq | Vcvttpd2dq | Vcvttpd2udq | Vcvttps2qq | Vcvttps2uqq | Vcvttpd2qq | Vcvttpd2uqq | Vcvttss2si | Vcvttss2usi | Vcvttsd2si | Vcvttsd2usi); let mode = if trunc { 3 } else { rc(mx) };
            let (es, to) = (f.es(), x.i.op0_register());
            if to.is_gpr() { let v = x.src(1, es, es, all)?; x.c.gpr[to.number()] = f.to_int(get(&v, es, 0), to.size() as u32 * 8, signed, mode, mx); return Ok(true) }
            let ws = if matches!(m, Vcvtps2qq | Vcvttps2qq | Vcvtps2uqq | Vcvttps2uqq | Vcvtpd2qq | Vcvttpd2qq | Vcvtpd2uqq | Vcvttpd2uqq) { 8 } else { 4 }; let n = vl / es.max(ws);
            let v = x.src(1, n * es, es, x.mask)?; x.put(&gen(n, ws, |j| f.to_int(get(&v, es, j), ws as u32 * 8, signed, mode, mx)), n * ws, ws)
        }
        Vcvtdq2ps | Vcvtudq2ps | Vcvtqq2ps | Vcvtuqq2ps | Vcvtdq2pd | Vcvtudq2pd | Vcvtqq2pd | Vcvtuqq2pd => {
            let f = if matches!(m, Vcvtdq2ps | Vcvtudq2ps | Vcvtqq2ps | Vcvtuqq2ps) { S } else { D }; let ws = if matches!(m, Vcvtdq2ps | Vcvtudq2ps | Vcvtdq2pd | Vcvtudq2pd) { 4 } else { 8 };
            let signed = matches!(m, Vcvtdq2ps | Vcvtqq2ps | Vcvtdq2pd | Vcvtqq2pd); let n = vl / ws.max(f.es());
            let v = x.src(1, n * ws, ws, x.mask)?; x.put(&gen(n, f.es(), |j| f.from_int(int(get(&v, ws, j), ws, signed), signed, mx)), n * f.es(), f.es())
        }
        Vcvtsi2ss | Vcvtusi2ss | Vcvtsi2sd | Vcvtusi2sd => {
            let f = if matches!(m, Vcvtsi2ss | Vcvtusi2ss) { S } else { D }; let signed = matches!(m, Vcvtsi2ss | Vcvtsi2sd);
            let (v, ws) = if x.i.op2_kind() == OpKind::Register { let r = x.i.op2_register(); (x.c.gpr[r.number()], r.size()) } else { let ws = x.i.memory_size().size(); (get(&x.src(2, ws, ws, all)?, ws, 0), ws) };
            put(x, &gen(1, 8, |_| f.from_int(int(v, ws, signed), signed, mx)), f.es(), true, 1)
        }
        // float to float
        Vcvtps2pd => { let v = x.src(1, vl / 2, 4, x.mask)?; x.put(&host!(mx, "vcvtps2pd {d}, {p:x}", v, v, v, 16, 32), vl, 8) }
        Vcvtss2sd => { let v = x.src(2, 4, 4, x.mask)?; put(x, &host!(mx, "vcvtps2pd {d}, {p:x}", v, v, v, 16, 32), 8, true, 1) }
        Vcvtpd2ps => { let v = x.src(1, vl, 8, x.mask)?; x.put(&host!(mx, "vcvtpd2ps {d:x}, {p}", v, v, v, 32, 16), vl / 2, 4) }
        Vcvtsd2ss => { let v = x.src(2, 8, 8, x.mask)?; put(x, &host!(mx, "vcvtpd2ps {d:x}, {p}", v, v, v, 32, 16), 4, true, 1) }
        Vcvtph2ps => { let v = x.src(1, vl / 2, 2, x.mask)?; x.put(&host!(mx, "vcvtph2ps {d}, {p:x}", v, v, v, 16, 32), vl, 4) }
        Vcvtps2ph => { let v = x.src(1, vl, 4, all)?; let mx = mx & !0x6000 | imm_rc(imm, mx) << 13; x.put(&host!(mx, "vcvtps2ph {d:x}, {p}, 4", v, v, v, 32, 16), vl / 2, 2) }
        Vcvtneps2bf16 => { let v = u32s(&x.src(1, vl, 4, x.mask)?); x.put(&gen(vl / 4, 2, |j| bf16(v[j])), vl / 2, 2) }
        Vcvtne2ps2bf16 => { let (a, b) = (u32s(&x.src(1, vl, 4, all)?), u32s(&x.src(2, vl, 4, all)?)); let n = vl / 4; x.put(&gen(vl / 2, 2, |j| bf16(if j < n { b[j] } else { a[j - n] })), vl, 2) }
        Vdpbf16ps => {
            // Two separately rounded steps per element, odd pair first; denormals are zeros and rounding is to nearest whatever MXCSR says.
            let (d, a, b) = (x.old_dst(), u32s(&x.src(1, vl, 4, all)?), u32s(&x.src(2, vl, 4, x.mask)?)); let hi = |v: [u32; 16]| of32(v.map(|x| x & 0xffff_0000)); let lo = |v: [u32; 16]| of32(v.map(|x| x << 16)); const MX: u32 = 0x9fc0;
            let odd = host!(MX, "vmulps {d}, {p}, {q}", d, hi(a), hi(b), 32, 32); let even = host!(MX, "vmulps {d}, {p}, {q}", d, lo(a), lo(b), 32, 32);
            x.put(&host!(MX, "vaddps {d}, {d}, {p}\nvaddps {d}, {d}, {q}", d, odd, even, 32, 32), vl, 4)
        }
        Vcmpps | Vcmppd | Vcmpss | Vcmpsd => {
            // Relations (less, equal, greater, unordered) for which predicate 0..15 is true; 16..31 differ only in signalling.
            const TRUE_FOR: [u8; 16] = [2, 1, 3, 8, 13, 14, 12, 7, 10, 9, 11, 0, 5, 6, 4, 15];
            let (a, b) = (x.src(1, vl, es, all)?, x.src(2, len, es, x.mask)?); let want = TRUE_FOR[imm as usize & 15];
            x.putk((0..n).fold(0, |k, j| k | ((f.rel(get(&a, es, j), get(&b, es, j), mx) & want != 0) as u64) << j), n)
        }
        Vcomiss | Vcomisd | Vucomiss | Vucomisd => {
            let (a, b) = (x.src(0, 16, es, all)?, x.src(1, es, es, all)?);
            x.c.rflags = x.c.rflags & !0x8d5 | match f.rel(get(&a, es, 0), get(&b, es, 0), mx) { 8 => 0x45, 4 => 0, 1 => 1, _ => 0x40 }; Ok(true)
        }
        Vfpclassps | Vfpclasspd | Vfpclassss | Vfpclasssd => { let v = x.src(1, len, es, x.mask)?; x.putk((0..n).fold(0, |k, j| k | (f.class(get(&v, es, j), imm, mx) as u64) << j), n) }
        Vblendmps | Vblendmpd => {
            let (a, b) = (x.src(1, vl, es, all)?, x.src(2, vl, es, x.mask)?); let (k, z) = (x.mask, x.i.zeroing_masking()); x.mask = all;
            x.put(&gen(n, es, |j| if k >> j & 1 != 0 { get(&b, es, j) } else if z { 0 } else { get(&a, es, j) }), vl, es)
        }
        Vrndscaleps | Vrndscalepd | Vrndscaless | Vrndscalesd => { let v = x.src(last, len, es, x.mask)?; put(x, &gen(n, es, |j| f.rndscale(get(&v, es, j), imm, mx)), es, scalar, 1) }
        Vreduceps | Vreducepd | Vreducess | Vreducesd => {
            let v = x.src(last, len, es, x.mask)?; let mx2 = mx & !0x6000 | imm_rc(imm, mx) << 13; let whole = gen(n, es, |j| f.rndscale(get(&v, es, j), imm, mx));
            let r = if es == 4 { host!(mx2, "vsubps {d}, {p}, {q}", v, v, whole, 32, 32) } else { host!(mx2, "vsubpd {d}, {p}, {q}", v, v, whole, 32, 32) };
            put(x, &gen(n, es, |j| if f.is_inf(get(&v, es, j)) { 0 } else { get(&r, es, j) }), es, scalar, 1)
        }
        Vgetexpps | Vgetexppd | Vgetexpss | Vgetexpsd => { let v = x.src(last, len, es, x.mask)?; put(x, &gen(n, es, |j| f.getexp(get(&v, es, j), mx)), es, scalar, 1) }
        Vgetmantps | Vgetmantpd | Vgetmantss | Vgetmantsd => { let v = x.src(last, len, es, x.mask)?; put(x, &gen(n, es, |j| f.getmant(get(&v, es, j), imm, mx)), es, scalar, 1) }
        Vscalefps | Vscalefpd | Vscalefss | Vscalefsd => { let (a, b) = (x.src(1, vl, es, all)?, x.src(2, len, es, x.mask)?); put(x, &gen(n, es, |j| f.scalef(get(&a, es, j), get(&b, es, j), mx)), es, scalar, 1) }
        Vrangeps | Vrangepd | Vrangess | Vrangesd => { let (a, b) = (x.src(1, vl, es, all)?, x.src(2, len, es, x.mask)?); put(x, &gen(n, es, |j| f.range(get(&a, es, j), get(&b, es, j), imm, mx)), es, scalar, 1) }
        Vfixupimmps | Vfixupimmpd | Vfixupimmss | Vfixupimmsd => {
            let (d, a, t) = (x.old_dst(), x.src(1, vl, es, all)?, x.src(2, len, es, x.mask)?); put(x, &gen(n, es, |j| f.fixup(get(&d, es, j), get(&a, es, j), get(&t, es, j), mx)), es, scalar, 1)
        }
        _ => {
            let Some((twin, upper)) = arith(m) else { return Ok(false) };
            let (d, a, b) = (x.old_dst(), if last == 2 { x.src(1, vl, es, all)? } else { [0; 64] }, x.src(last, len, es, x.mask)?); put(x, &twin(mx, &d, &a, &b), es, scalar, upper)
        }
    }
}
/// Extend a `ws`-byte integer to 64 bits.
fn int(v: u64, ws: usize, signed: bool) -> u64 { match (ws, signed) { (4, true) => v as i32 as i64 as u64, (4, false) => v as u32 as u64, _ => v } }
