//! Floating-point arithmetic, conversions and compares.
//!
//! Results must match hardware bit for bit, including NaN payloads and denormals. Instructions with a VEX twin are run by the
//! host itself through inline assembly (which keeps operand order), under the MXCSR value in `Ctx::mxcsr`. The rest is integer
//! arithmetic on the encodings, element by element, so it does not depend on the host.
//!
//! Exception flags: only active elements may raise them, so the host is given harmless values for the others; integer arithmetic returns
//! its flags next to the result. `Ctx::flags` collects them, and `step_shaped` drops them for instructions that suppress exceptions.
use super::*;
use iced_x86::{Mnemonic::*};
use std::arch::asm;

/// Run one VEX instruction on both 256-bit halves under MXCSR `$mx`. In the template `{d}` starts as the old destination and
/// also takes the result, `{p}` and `{q}` hold the sources. `$si` and `$so` are the bytes consumed and produced per half.
macro_rules! host { ($mx:expr, $op:expr, $d:expr, $p:expr, $q:expr, $si:literal, $so:literal) => {{
    let (d, p, q, new, mut old, mut raised, mut all) = (&$d, &$p, &$q, $mx, 0u32, 0u32, 0u32); let mut o = [0u8; 96];
    for h in 0..2 { unsafe { asm!("stmxcsr [{o}]", "ldmxcsr [{n}]", "vmovups {d}, [{a}]", "vmovups {p}, [{b}]", "vmovups {q}, [{c}]", $op, "stmxcsr [{f}]", "vmovups [{t}], {d}", "ldmxcsr [{o}]", f = in(reg) &mut raised,
        n = in(reg) &new, o = in(reg) &mut old, a = in(reg) d.as_ptr().add(h * $si), b = in(reg) p.as_ptr().add(h * $si), c = in(reg) q.as_ptr().add(h * $si), t = in(reg) o.as_mut_ptr().add(h * $so),
        d = out(ymm_reg) _, p = out(ymm_reg) _, q = out(ymm_reg) _, options(nostack)) } all |= raised & 63; }
    let mut r = [0u8; 64]; r.copy_from_slice(&o[..64]); (r, all)
}}}

// Exception flags, as in MXCSR.
const IE: u32 = 1; const DE: u32 = 2; const ZE: u32 = 4; const OE: u32 = 8; const UE: u32 = 16; const PE: u32 = 32;
/// A value and the exceptions raised in computing it.
type V = (u64, u32);
fn when(c: bool, f: u32) -> u32 { if c { f } else { 0 } }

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
/// Does `shr` have to round?
fn lossy(v: u64, d: i64) -> bool { d > 0 && (d > 63 && v != 0 || d <= 63 && v & ((1 << d) - 1) != 0) }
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
    fn denormal(self, x: u64) -> bool { x & self.inf() == 0 && !self.zero(x) }
    /// Flags for looking at `x`: signalling NaN, or a denormal that is not taken for zero.
    fn look(self, x: u64, mx: u32) -> u32 { when(self.snan(x), IE) | when(self.denormal(self.daz(x, mx)), DE) }
    /// The same for two operands: a NaN hides that the other one is denormal.
    fn look2(self, a: u64, b: u64, mx: u32) -> u32 { let f = self.look(a, mx) | self.look(b, mx); if self.nan(a) || self.nan(b) { f & !DE } else { f } }
    /// Exponent and significand of a finite non-zero number: `sig / 2^63 * 2^exp` with bit 63 of `sig` set.
    fn unpack(self, x: u64) -> (i64, u64) {
        let (e, f) = ((x & self.inf()) >> self.m, x & ((1 << self.m) - 1));
        if e != 0 { return (e as i64 - self.bias(), (f | 1 << self.m) << (63 - self.m)) }
        let lz = f.leading_zeros(); (1 - self.bias() - self.m as i64 + 63 - lz as i64, f << lz)
    }
    /// The inverse of `unpack`, rounded and range-checked as MXCSR says. Tininess is detected after rounding.
    fn pack(self, neg: bool, exp: i64, sig: u64, mx: u32) -> V {
        let (s, rc, drop) = (if neg { self.sign() } else { 0 }, rc(mx), 63 - self.m as i64); let r = shr(sig, drop, neg, rc); let top = exp + (r >> (self.m + 1)) as i64;
        if top > self.bias() { return (s | self.inf() - (rc == 3 || rc == 1 && !neg || rc == 2 && neg) as u64, OE | PE) }
        if top < 1 - self.bias() { if mx & 0x8000 != 0 { return (s, UE | PE) } let d = drop + 1 - self.bias() - exp; return (s | shr(sig, d, neg, rc), when(lossy(sig, d), UE | PE)) }
        (s | (((exp + self.bias() - 1) << self.m) as u64).wrapping_add(r), when(lossy(sig, drop), PE))
    }
    fn from_int(self, v: u64, signed: bool, mx: u32) -> V {
        let neg = signed && (v as i64) < 0; let a = if neg { v.wrapping_neg() } else { v }; if a == 0 { return (0, 0) }
        let lz = a.leading_zeros(); self.pack(neg, 63 - lz as i64, a << lz, mx)
    }
    /// Convert to a `w`-bit integer; NaN and out-of-range values give the integer indefinite.
    fn to_int(self, x: u64, w: u32, signed: bool, rc: u32, mx: u32) -> V {
        let (x, max) = (self.daz(x, mx), ones(w as usize)); let bad = (if signed { 1 << (w - 1) } else { max }, IE);
        if self.zero(x) { return (0, 0) } if x & self.inf() == self.inf() { return bad }
        let (exp, sig) = self.unpack(x); if exp > 63 { return bad } let neg = self.neg(x); let q = shr(sig, 63 - exp, neg, rc); let f = when(lossy(sig, 63 - exp), PE);
        match (signed, neg) { (true, true) if q <= bad.0 => (q.wrapping_neg() & max, f), (true, false) if q < bad.0 => (q, f), (false, false) if q <= max => (q, f), (false, true) if q == 0 => (0, f), _ => bad }
    }
    /// How `a` compares with `b`: 1 less, 2 equal, 4 greater, 8 unordered.
    fn rel(self, a: u64, b: u64, mx: u32) -> u8 {
        if self.nan(a) || self.nan(b) { return 8 }
        let key = |x: u64| { let x = self.daz(x, mx); let a = (x & !self.sign()) as i64; if self.neg(x) { -a } else { a } };
        match key(a).cmp(&key(b)) { std::cmp::Ordering::Less => 1, std::cmp::Ordering::Equal => 2, _ => 4 }
    }
    /// Round to a multiple of `2^-M`, where the immediate holds M and the rounding mode, and says whether being inexact counts.
    fn rndscale(self, x: u64, imm: u8, mx: u32) -> V {
        if self.nan(x) { return (x | self.quiet(), when(self.snan(x), IE)) }
        let x = self.daz(x, mx); if self.is_inf(x) || self.zero(x) { return (x, 0) }
        let ((exp, sig), m, neg) = (self.unpack(x), (imm >> 4) as i64, self.neg(x)); if exp + m >= self.m as i64 { return (x, 0) }
        let f = when(imm & 8 == 0 && lossy(sig, 63 - exp - m), PE); let q = shr(sig, 63 - exp - m, neg, imm_rc(imm, mx)); if q == 0 { return (x & self.sign(), f) }
        let lz = q.leading_zeros(); (self.pack(neg, 63 - lz as i64 - m, q << lz, mx).0, f)
    }
    fn scalef(self, a: u64, b: u64, mx: u32) -> V {
        // a denormal `b` goes unnoticed on real CPUs
        let f = self.look2(a, if self.nan(b) { b } else { 0 }, mx); let (a, b, q) = (self.daz(a, mx), self.daz(b, mx), self.quiet()); let s = a & self.sign();
        if self.nan(a) { return (if self.nan(b) || self.snan(a) || !self.is_inf(b) { a | q } else if self.neg(b) { 0 } else { self.inf() }, f) }
        if self.nan(b) { return (b | q, f) }
        if self.is_inf(b) { return match (self.neg(b), self.is_inf(a), self.zero(a)) { (true, true, _) | (false, _, true) => (self.indef(), IE), (true, ..) => (s, f), _ => (s | self.inf(), f) } }
        if self.is_inf(a) || self.zero(a) { return (a, f) }
        let by = if self.zero(b) { 0 } else if self.unpack(b).0 > 15 { if self.neg(b) { -40000 } else { 40000 } } else { self.to_int(b, 64, true, 1, 0).0 as i64 };
        let (e, sig) = self.unpack(a); let r = self.pack(s != 0, e + by, sig, mx); (r.0, r.1 | f)
    }
    fn getexp(self, x: u64, mx: u32) -> V {
        let f = self.look(x, mx); let x = self.daz(x, mx);
        (if self.nan(x) { x | self.quiet() } else if self.is_inf(x) { self.inf() } else if self.zero(x) { self.sign() | self.inf() } else { self.from_int(self.unpack(x).0 as u64, true, 0).0 }, f)
    }
    fn getmant(self, x: u64, imm: u8, mx: u32) -> V {
        let f = self.look(x, mx); if self.nan(x) { return (x | self.quiet(), f) }
        let x = self.daz(x, mx); let s = if imm & 4 != 0 { 0 } else { x & self.sign() }; if self.zero(x) { return (s | self.one(), f) }
        if self.neg(x) && imm & 8 != 0 { return (self.indef(), IE) } if self.is_inf(x) { return (s | self.one(), f) }
        let (exp, sig) = self.unpack(x); let half = match imm & 3 { 0 => false, 1 => exp & 1 != 0, 2 => true, _ => sig >> 62 & 1 != 0 };
        (s | self.one() - ((half as u64) << self.m) | sig << 1 >> (64 - self.m), f)
    }
    /// vrange: immediate bits 1:0 choose min, max, min or max by magnitude; bits 3:2 choose the sign.
    fn range(self, a: u64, b: u64, imm: u8, mx: u32) -> V {
        let (q, m) = (self.quiet(), !self.sign()); let f = self.look2(a, b, mx);
        if self.snan(a) { return (a | q, f) } if self.snan(b) { return (b | q, f) }
        let (a, b) = (self.daz(a, mx), self.daz(b, mx));
        let v = if self.nan(b) { a } else if self.nan(a) { b } else {
            let key = |x: u64| { let k = (x & m) as i64; if self.neg(x) { -k - 1 } else { k } }; let abs = |x: u64| ((x & m) as i64, key(x));
            let less = if imm & 2 != 0 { abs(a) < abs(b) } else { key(a) < key(b) }; if less == (imm & 1 == 0) { a } else { b }
        };
        (match imm >> 2 & 3 { 0 => v & m | a & self.sign(), 1 => v, 2 => v & m, _ => v | self.sign() }, f)
    }
    fn class(self, x: u64, imm: u8, mx: u32) -> bool {
        let (x, neg) = (self.daz(x, mx), self.neg(x)); let (zero, fin, den) = (self.zero(x), x & self.inf() != self.inf(), x & self.inf() == 0);
        let is = [self.nan(x) && !self.snan(x), zero && !neg, zero && neg, self.is_inf(x) && !neg, self.is_inf(x) && neg, den && !zero, neg && fin && !zero, self.snan(x)];
        is.iter().enumerate().any(|(i, t)| *t && imm >> i & 1 != 0)
    }
    /// vrcp14: the reciprocal to 16 fraction bits, always rounded the same way. Powers of two are exact.
    fn rcp14(self, x: u64, mx: u32) -> u64 {
        if self.nan(x) { return x | self.quiet() }
        let x = self.daz(x, mx); let s = x & self.sign(); if self.is_inf(x) { return s } if self.zero(x) { return s | self.inf() }
        let (exp, sig) = self.unpack(x); let (e, r) = if sig == 1 << 63 { (-exp, sig) } else { (-exp - 1, approx(&RCP14, sig << 1 >> 48)) }; self.pack(s != 0, e, r, mx & !0x6000).0
    }
    fn rsqrt14(self, x: u64, mx: u32) -> u64 {
        if self.nan(x) { return x | self.quiet() }
        let x = self.daz(x, mx); if self.zero(x) { return x | self.inf() } if self.neg(x) { return self.indef() } if self.is_inf(x) { return 0 }
        let (exp, sig) = self.unpack(x); let half = -(exp >> 1); let odd = exp as u64 & 1;
        if sig == 1 << 63 && odd == 0 { self.pack(false, half, sig, 0).0 } else { self.pack(false, half - 1, approx(&RSQRT14, odd << 15 | sig << 1 >> 49), 0).0 }
    }
    /// vfixupimm: classify `x`, look up the 4-bit response in `table`, and return the value it names.
    /// The immediate names the classes that count as invalid or as a division by zero.
    fn fixup(self, d: u64, x: u64, table: u64, imm: u8, mx: u32) -> V {
        let x = self.daz(x, mx); let (s, one) = (self.sign(), self.one());
        let token = if self.snan(x) { 1 } else if self.nan(x) { 0 } else if self.zero(x) { 2 } else if x == one { 3 } else { match (self.is_inf(x), self.neg(x)) { (true, true) => 4, (true, false) => 5, (false, true) => 6, _ => 7 } };
        let max = self.inf() - 1; let is64 = self.m == 52; let b = |n: u32| imm >> n & 1 != 0;
        let f = match token { 1 => when(b(4), IE), 2 => when(b(0), ZE) | when(b(1), IE), 3 => when(b(2), ZE) | when(b(3), IE), 4 => when(b(5), IE), 5 => when(b(7), IE), 6 => when(b(6), IE), _ => 0 };
        (match table >> (token * 4) & 15 {
            0 => d, 1 => x, 2 => x | self.inf() | self.quiet(), 3 => self.indef(), 4 => s | self.inf(), 5 => self.inf(), 6 => x & s | self.inf(), 7 => s, 8 => 0, 9 => s | one, 10 => one, 11 => one - (1 << self.m),
            12 => if is64 { 0x4056_8000_0000_0000 } else { 0x42b4_0000 }, 13 => if is64 { 0x3ff9_21fb_5444_2d18 } else { 0x3fc9_0fdb }, 14 => max, _ => s | max,
        }, f)
    }
}
/// Significand of vrcp14 and vrsqrt14: the top 6 bits of the 16-bit argument choose a line `(a - b * low 10 bits) / 512`.
fn approx(t: &[(u32, u32); 64], i: u64) -> u64 { let (a, b) = t[(i >> 10) as usize]; 1 << 63 | (((a - b * (i as u32 & 1023)) >> 9) as u64) << 47 }
// Fitted to the outputs of real CPUs for every single-precision significand; the test below holds the hash of those outputs. AMD Zen 4
// and Zen 5 and Intel Emerald Rapids and Granite Rapids agree on all of them. The argument is 16 fraction bits (vrcp14), or the
// exponent's low bit and 15 fraction bits (vrsqrt14).
pub(crate) const RCP14: [(u32, u32); 64] = [
    (33552640, 1009), (32519680, 977), (31519232, 949), (30547968, 921), (29604608, 893), (28690176, 869), (27800320, 843), (26936832, 821),
    (26096128, 797), (25279488, 777), (24483840, 755), (23710208, 735), (22957056, 717), (22223616, 699), (21508352, 681), (20810752, 663),
    (20131584, 647), (19468544, 631), (18822656, 617), (18191104, 601), (17575168, 587), (16973568, 573), (16386560, 561), (15811840, 547),
    (15250944, 535), (14702592, 523), (14167296, 513), (13642240, 501), (13129472, 491), (12627200, 479), (12135936, 469), (11654912, 459),
    (11184640, 451), (10723072, 441), (10271744, 433), (9828352, 423), (9394688, 415), (8969472, 407), (8552448, 399), (8143616, 391),
    (7743488, 385), (7349504, 377), (6963456, 369), (6585088, 363), (6213888, 357), (5848320, 349), (5490176, 343), (5138432, 337),
    (4793088, 331), (4453632, 325), (4120064, 319), (3793408, 315), (3470848, 309), (3154176, 303), (2843648, 299), (2537216, 293),
    (2236928, 289), (1941248, 285), (1649920, 279), (1364736, 275), (1083648, 271), (806656, 267), (533760, 263), (264960, 259),
];
pub(crate) const RSQRT14: [(u32, u32); 64] = [
    (33551488, 1001), (32526464, 955), (31548032, 915), (30611712, 877), (29714176, 841), (28853120, 807), (28026496, 775), (27232384, 747),
    (26467584, 719), (25731200, 693), (25021312, 669), (24336896, 647), (23675136, 625), (23035136, 603), (22417280, 585), (21818752, 567),
    (21238656, 549), (20676992, 533), (20131712, 517), (19602432, 501), (19089024, 487), (18590080, 473), (18105344, 461), (17633664, 449),
    (17174400, 437), (16727424, 425), (16292608, 415), (15867648, 403), (15454080, 393), (15051520, 385), (14657408, 375), (14273792, 367),
    (13896320, 707), (13171840, 675), (12480000, 647), (11817472, 619), (11183616, 595), (10574720, 571), (9990272, 549), (9428096, 527),
    (8887936, 509), (8367488, 491), (7864960, 473), (7380608, 457), (6912640, 441), (6460672, 427), (6023296, 413), (5600640, 401),
    (5190528, 389), (4792704, 377), (4407168, 365), (4033664, 355), (3670400, 345), (3317504, 335), (2974208, 325), (2640896, 317),
    (2316544, 309), (2000512, 301), (1692544, 293), (1392384, 285), (1100416, 279), (814720, 271), (536576, 265), (264960, 259),
];
/// Rounding mode chosen by the immediate of vrndscale, vreduce and vcvtps2ph.
fn imm_rc(imm: u8, mx: u32) -> u32 { if imm & 4 != 0 { rc(mx) } else { imm as u32 & 3 } }

fn get(v: &[u8; 64], es: usize, j: usize) -> u64 { let mut b = [0; 8]; b[..es].copy_from_slice(&v[j * es..][..es]); u64::from_le_bytes(b) }
/// Build a vector of `n` elements of `es` bytes.
fn gen(n: usize, es: usize, f: impl Fn(usize) -> u64) -> [u8; 64] { let mut o = [0; 64]; for j in 0..n { o[j * es..][..es].copy_from_slice(&f(j).to_le_bytes()[..es]) } o }

/// The same for elements with flags; those of active elements are added to `x.flags`.
fn each(x: &mut Ctx, n: usize, es: usize, f: impl Fn(usize) -> V) -> [u8; 64] { let mut o = [0; 64]; for j in 0..n { if x.mask >> j & 1 == 0 { continue } let v = f(j); o[j * es..][..es].copy_from_slice(&v.0.to_le_bytes()[..es]); x.flags |= v.1 } o }
/// `v` with `fill` in place of every element that takes no part.
fn quiet(v: [u8; 64], es: usize, n: usize, mask: u64, fill: u64) -> [u8; 64] { gen(64 / es, es, |j| if j < n && mask >> j & 1 != 0 { get(&v, es, j) } else { fill }) }

/// Single to bfloat16: nearest even, denormal inputs count as zero, MXCSR is not consulted.
fn bf16(x: u32) -> u64 { (match x >> 23 & 255 { 0 => x >> 16 & 0x8000, 255 => x >> 16 | if x & 0x7f_ffff != 0 { 0x40 } else { 0 }, _ => (x + 0x7fff + (x >> 16 & 1)) >> 16 }) as u64 }

/// Write a result: all elements, or for scalar forms element 0 with the rest of the low 128 bits taken from register operand `upper`.
fn put(x: &mut Ctx, r: &[u8; 64], es: usize, scalar: bool, upper: u32) -> R {
    if !scalar { return x.put(r, x.vl, es) }
    let mut v = [0; 64]; v[..16].copy_from_slice(&x.c.z[x.i.op_register(upper).number()][..16]);
    let old = x.old_dst(); v[..es].copy_from_slice(if x.mask & 1 != 0 { &r[..es] } else if x.i.zeroing_masking() { &[0; 8][..es] } else { &old[..es] });
    x.c.z[x.i.op0_register().number()] = v; Ok(true)
}

type Twin = fn(u32, &[u8; 64], &[u8; 64], &[u8; 64]) -> ([u8; 64], u32);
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
    let (vl, mx, all, m) = (x.vl, x.mxcsr, !0u64, x.i.mnemonic());
    // Shape shared by the families whose source and destination have the same element type.
    let f = if x.shape.double { D } else { S }; let es = f.es(); let scalar = x.shape.scalar; let (len, n) = if scalar { (es, 1) } else { (vl, vl / es) };
    let imm = if x.i.op_kind(x.i.op_count() - 1) == OpKind::Immediate8 { x.imm() } else { 0 }; let last = x.i.op_count() - 1 - (x.i.op_kind(x.i.op_count() - 1) == OpKind::Immediate8) as u32;
    match m {
        // float to integer: source format, integer width, signed, truncating
        Vcvtps2dq | Vcvttps2dq | Vcvtps2udq | Vcvttps2udq | Vcvtpd2dq | Vcvttpd2dq | Vcvtpd2udq | Vcvttpd2udq | Vcvtps2qq | Vcvttps2qq | Vcvtps2uqq | Vcvttps2uqq | Vcvtpd2qq | Vcvttpd2qq | Vcvtpd2uqq | Vcvttpd2uqq
        | Vcvtss2si | Vcvttss2si | Vcvtss2usi | Vcvttss2usi | Vcvtsd2si | Vcvttsd2si | Vcvtsd2usi | Vcvttsd2usi => {
            let f = if matches!(m, Vcvtps2dq | Vcvttps2dq | Vcvtps2udq | Vcvttps2udq | Vcvtps2qq | Vcvttps2qq | Vcvtps2uqq | Vcvttps2uqq | Vcvtss2si | Vcvttss2si | Vcvtss2usi | Vcvttss2usi) { S } else { D };
            let signed = matches!(m, Vcvtps2dq | Vcvttps2dq | Vcvtpd2dq | Vcvttpd2dq | Vcvtps2qq | Vcvttps2qq | Vcvtpd2qq | Vcvttpd2qq | Vcvtss2si | Vcvttss2si | Vcvtsd2si | Vcvttsd2si);
            let trunc = matches!(m, Vcvttps2dq | Vcvttps2udq | Vcvttpd2dq | Vcvttpd2udq | Vcvttps2qq | Vcvttps2uqq | Vcvttpd2qq | Vcvttpd2uqq | Vcvttss2si | Vcvttss2usi | Vcvttsd2si | Vcvttsd2usi); let mode = if trunc { 3 } else { rc(mx) };
            let (es, to) = (f.es(), x.i.op0_register());
            if to.is_gpr() { let v = x.src(1, es, es, all)?; let r = f.to_int(get(&v, es, 0), to.size() as u32 * 8, signed, mode, mx); x.c.gpr[to.number()] = r.0; x.flags |= r.1; return Ok(true) }
            let ws = if matches!(m, Vcvtps2qq | Vcvttps2qq | Vcvtps2uqq | Vcvttps2uqq | Vcvtpd2qq | Vcvttpd2qq | Vcvtpd2uqq | Vcvttpd2uqq) { 8 } else { 4 }; let n = vl / es.max(ws);
            let v = x.src(1, n * es, es, x.mask)?; let r = each(x, n, ws, |j| f.to_int(get(&v, es, j), ws as u32 * 8, signed, mode, mx)); x.put(&r, n * ws, ws)
        }
        Vcvtdq2ps | Vcvtudq2ps | Vcvtqq2ps | Vcvtuqq2ps | Vcvtdq2pd | Vcvtudq2pd | Vcvtqq2pd | Vcvtuqq2pd => {
            let f = if matches!(m, Vcvtdq2ps | Vcvtudq2ps | Vcvtqq2ps | Vcvtuqq2ps) { S } else { D }; let ws = if matches!(m, Vcvtdq2ps | Vcvtudq2ps | Vcvtdq2pd | Vcvtudq2pd) { 4 } else { 8 };
            let signed = matches!(m, Vcvtdq2ps | Vcvtqq2ps | Vcvtdq2pd | Vcvtqq2pd); let n = vl / ws.max(f.es());
            let v = x.src(1, n * ws, ws, x.mask)?; let r = each(x, n, f.es(), |j| f.from_int(int(get(&v, ws, j), ws, signed), signed, mx)); x.put(&r, n * f.es(), f.es())
        }
        Vcvtsi2ss | Vcvtusi2ss | Vcvtsi2sd | Vcvtusi2sd => {
            let f = if matches!(m, Vcvtsi2ss | Vcvtusi2ss) { S } else { D }; let signed = matches!(m, Vcvtsi2ss | Vcvtsi2sd);
            let (v, ws) = if x.i.op2_kind() == OpKind::Register { let r = x.i.op2_register(); (x.c.gpr[r.number()], r.size()) } else { let ws = x.i.memory_size().size(); (get(&x.src(2, ws, ws, all)?, ws, 0), ws) };
            let r = each(x, 1, 8, |_| f.from_int(int(v, ws, signed), signed, mx)); put(x, &r, f.es(), true, 1)
        }
        // float to float
        Vcvtps2pd => { let v = quiet(x.src(1, vl / 2, 4, x.mask)?, 4, vl / 8, x.mask, 0); let r = host!(mx, "vcvtps2pd {d}, {p:x}", v, v, v, 16, 32); x.flags |= r.1; x.put(&r.0, vl, 8) }
        Vcvtss2sd => { let v = quiet(x.src(2, 4, 4, x.mask)?, 4, 1, x.mask, 0); let r = host!(mx, "vcvtps2pd {d}, {p:x}", v, v, v, 16, 32); x.flags |= r.1; put(x, &r.0, 8, true, 1) }
        Vcvtpd2ps => { let v = quiet(x.src(1, vl, 8, x.mask)?, 8, vl / 8, x.mask, 0); let r = host!(mx, "vcvtpd2ps {d:x}, {p}", v, v, v, 32, 16); x.flags |= r.1; x.put(&r.0, vl / 2, 4) }
        Vcvtsd2ss => { let v = quiet(x.src(2, 8, 8, x.mask)?, 8, 1, x.mask, 0); let r = host!(mx, "vcvtpd2ps {d:x}, {p}", v, v, v, 32, 16); x.flags |= r.1; put(x, &r.0, 4, true, 1) }
        Vcvtph2ps => { let v = quiet(x.src(1, vl / 2, 2, x.mask)?, 2, vl / 4, x.mask, 0); let r = host!(mx, "vcvtph2ps {d}, {p:x}", v, v, v, 16, 32); x.flags |= r.1; x.put(&r.0, vl, 4) }
        Vcvtps2ph => { let v = quiet(x.src(1, vl, 4, all)?, 4, vl / 4, x.mask, 0); let mx = mx & !0x6000 | imm_rc(imm, mx) << 13; let r = host!(mx, "vcvtps2ph {d:x}, {p}, 4", v, v, v, 32, 16); x.flags |= r.1; x.put(&r.0, vl / 2, 2) }
        Vcvtneps2bf16 => { let v = u32s(&x.src(1, vl, 4, x.mask)?); x.put(&gen(vl / 4, 2, |j| bf16(v[j])), vl / 2, 2) }
        Vcvtne2ps2bf16 => { let (a, b) = (u32s(&x.src(1, vl, 4, all)?), u32s(&x.src(2, vl, 4, all)?)); let n = vl / 4; x.put(&gen(vl / 2, 2, |j| bf16(if j < n { b[j] } else { a[j - n] })), vl, 2) }
        Vdpbf16ps => {
            // Two fused steps, odd pair first; denormals are zeros and rounding is to nearest whatever MXCSR says.
            let (d, a, b) = (x.old_dst(), u32s(&x.src(1, vl, 4, all)?), u32s(&x.src(2, vl, 4, x.mask)?)); let hi = |v: [u32; 16]| of32(v.map(|x| x & 0xffff_0000)); let lo = |v: [u32; 16]| of32(v.map(|x| x << 16));
            let t = host!(0x9fc0u32, "vfmadd231ps {d}, {p}, {q}", d, hi(a), hi(b), 32, 32).0; x.put(&host!(0x9fc0u32, "vfmadd231ps {d}, {p}, {q}", t, lo(a), lo(b), 32, 32).0, vl, 4)
        }
        Vcmpps | Vcmppd | Vcmpss | Vcmpsd => {
            // Relations (less, equal, greater, unordered) for which predicate 0..15 is true; 16..31 differ only in signalling.
            const TRUE_FOR: [u8; 16] = [2, 1, 3, 8, 13, 14, 12, 7, 10, 9, 11, 0, 5, 6, 4, 15];
            let (a, b) = (x.src(1, vl, es, all)?, x.src(2, len, es, x.mask)?); let want = TRUE_FOR[imm as usize & 15]; let loud = matches!(imm & 3, 1 | 2) != (imm & 16 != 0);
            for j in (0..n).filter(|j| x.mask >> j & 1 != 0) { let (a, b) = (get(&a, es, j), get(&b, es, j)); x.flags |= f.look2(a, b, mx) | when(loud && (f.nan(a) || f.nan(b)), IE) }
            x.putk((0..n).fold(0, |k, j| k | ((f.rel(get(&a, es, j), get(&b, es, j), mx) & want != 0) as u64) << j), n)
        }
        Vcomiss | Vcomisd | Vucomiss | Vucomisd => {
            let (a, b) = (x.src(0, 16, es, all)?, x.src(1, es, es, all)?);
            let (p, q) = (get(&a, es, 0), get(&b, es, 0)); x.flags |= f.look2(p, q, mx) | when(matches!(m, Vcomiss | Vcomisd) && (f.nan(p) || f.nan(q)), IE);
            x.c.rflags = x.c.rflags & !0x8d5 | match f.rel(get(&a, es, 0), get(&b, es, 0), mx) { 8 => 0x45, 4 => 0, 1 => 1, _ => 0x40 }; Ok(true)
        }
        Vfpclassps | Vfpclasspd | Vfpclassss | Vfpclasssd => { let v = x.src(1, len, es, x.mask)?; x.putk((0..n).fold(0, |k, j| k | (f.class(get(&v, es, j), imm, mx) as u64) << j), n) }
        Vblendmps | Vblendmpd => {
            let (a, b) = (x.src(1, vl, es, all)?, x.src(2, vl, es, x.mask)?); let (k, z) = (x.mask, x.i.zeroing_masking()); x.mask = all;
            x.put(&gen(n, es, |j| if k >> j & 1 != 0 { get(&b, es, j) } else if z { 0 } else { get(&a, es, j) }), vl, es)
        }
        Vrndscaleps | Vrndscalepd | Vrndscaless | Vrndscalesd => { let v = x.src(last, len, es, x.mask)?; let r = each(x, n, es, |j| f.rndscale(get(&v, es, j), imm, mx)); put(x, &r, es, scalar, 1) }
        Vreduceps | Vreducepd | Vreducess | Vreducesd => {
            let v = quiet(x.src(last, len, es, x.mask)?, es, n, x.mask, 0); let mx2 = mx & !0x6000 | imm_rc(imm, mx) << 13; let whole = gen(n, es, |j| f.rndscale(get(&v, es, j), imm, mx).0);
            // Being inexact counts for the subtraction, not for the rounding before it.
            let (r, raised) = if es == 4 { host!(mx2, "vsubps {d}, {p}, {q}", v, v, whole, 32, 32) } else { host!(mx2, "vsubpd {d}, {p}, {q}", v, v, whole, 32, 32) }; if imm & 8 == 0 { x.flags |= raised & PE }
            let r = each(x, n, es, |j| { let e = get(&v, es, j); (if f.is_inf(e) { 0 } else { get(&r, es, j) }, when(f.snan(e), IE)) }); put(x, &r, es, scalar, 1)
        }
        Vgetexpps | Vgetexppd | Vgetexpss | Vgetexpsd => { let v = x.src(last, len, es, x.mask)?; let r = each(x, n, es, |j| f.getexp(get(&v, es, j), mx)); put(x, &r, es, scalar, 1) }
        Vgetmantps | Vgetmantpd | Vgetmantss | Vgetmantsd => { let v = x.src(last, len, es, x.mask)?; let r = each(x, n, es, |j| f.getmant(get(&v, es, j), imm, mx)); put(x, &r, es, scalar, 1) }
        Vrcp14ps | Vrcp14pd | Vrcp14ss | Vrcp14sd => { let v = x.src(last, len, es, x.mask)?; put(x, &gen(n, es, |j| f.rcp14(get(&v, es, j), mx)), es, scalar, 1) }
        Vrsqrt14ps | Vrsqrt14pd | Vrsqrt14ss | Vrsqrt14sd => { let v = x.src(last, len, es, x.mask)?; put(x, &gen(n, es, |j| f.rsqrt14(get(&v, es, j), mx)), es, scalar, 1) }
        Vscalefps | Vscalefpd | Vscalefss | Vscalefsd => { let (a, b) = (x.src(1, vl, es, all)?, x.src(2, len, es, x.mask)?); let r = each(x, n, es, |j| f.scalef(get(&a, es, j), get(&b, es, j), mx)); put(x, &r, es, scalar, 1) }
        Vrangeps | Vrangepd | Vrangess | Vrangesd => { let (a, b) = (x.src(1, vl, es, all)?, x.src(2, len, es, x.mask)?); let r = each(x, n, es, |j| f.range(get(&a, es, j), get(&b, es, j), imm, mx)); put(x, &r, es, scalar, 1) }
        Vfixupimmps | Vfixupimmpd | Vfixupimmss | Vfixupimmsd => {
            let (d, a, t) = (x.old_dst(), x.src(1, vl, es, all)?, x.src(2, len, es, x.mask)?); let r = each(x, n, es, |j| f.fixup(get(&d, es, j), get(&a, es, j), get(&t, es, j), imm, mx)); put(x, &r, es, scalar, 1)
        }
        _ => {
            let Some((twin, upper)) = arith(m) else { return Ok(false) };
            let (d, a, b) = (x.old_dst(), if last == 2 { x.src(1, vl, es, all)? } else { [0; 64] }, x.src(last, len, es, x.mask)?);
            let div = matches!(m, Vdivps | Vdivpd | Vdivss | Vdivsd); let k = x.mask; let r = twin(mx, &quiet(d, es, n, k, 0), &quiet(a, es, n, k, 0), &quiet(b, es, n, k, if div { f.one() } else { 0 })); x.flags |= r.1; put(x, &r.0, es, scalar, upper)
        }
    }
}
/// Extend a `ws`-byte integer to 64 bits.
fn int(v: u64, ws: usize, signed: bool) -> u64 { match (ws, signed) { (4, true) => v as i32 as i64 as u64, (4, false) => v as u32 as u64, _ => v } }

#[cfg(test)]
mod tests {
    use super::*;
    /// Hashes of vrcp14ps/pd on [1, 2) and vrsqrt14ps/pd on [1, 4), at every multiple of 2^-23 (of the binade), recorded on the CPUs named above.
    #[test]
    fn approximations_match_the_hardware_sweep() {
        let sweep = |n: u64, g: &dyn Fn(u64) -> u64| (0..n << 23).fold(!0u64, |h, i| (h ^ g(i)).wrapping_mul(0x100000001b3));
        assert_eq!(sweep(1, &|i| S.rcp14(S.one() + i, 0)), 0xf779c66f8d0079ff); assert_eq!(sweep(1, &|i| D.rcp14(D.one() + (i << 29), 0)), 0xd8cf21e77dffffff);
        assert_eq!(sweep(2, &|i| S.rsqrt14(S.one() + i, 0)), 0x8c89668576fb22ff); assert_eq!(sweep(2, &|i| D.rsqrt14(D.one() + (i << 29), 0)), 0xd081084efbffffff);
    }
}
