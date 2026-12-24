//! Moves, integer arithmetic, permutes, compares into masks, opmask instructions.
//!
//! One helper per family, one line per instruction. Elements travel as zero-extended `u64`; `w` is the element width in bits.
//! Reads pass the writemask to `src` where the architecture suppresses faults of masked-off elements, and `ALL` where it does not.
use super::*;
use iced_x86::Mnemonic::*;

type V = [u8; 64];
const ALL: u64 = !0;

#[inline(always)]
fn g(v: &V, es: usize, j: usize) -> u64 {
    match es {
        1 => v[j] as u64,
        2 => u16::from_le_bytes([v[j * 2], v[j * 2 + 1]]) as u64,
        4 => u32::from_le_bytes(v[j * 4..][..4].try_into().unwrap()) as u64,
        _ => u64::from_le_bytes(v[j * 8..][..8].try_into().unwrap()),
    }
}
#[inline(always)]
fn s(v: &mut V, es: usize, j: usize, e: u64) { v[j * es..][..es].copy_from_slice(&e.to_le_bytes()[..es]) }
#[inline(always)]
fn gen(len: usize, es: usize, mut f: impl FnMut(usize) -> u64) -> V { let mut o = [0; 64]; for j in 0..len / es { s(&mut o, es, j, f(j)) } o }

// ---- element arithmetic ----
fn sx(a: u64, w: u32) -> i64 { ((a << (64 - w)) as i64) >> (64 - w) }
/// Saturate a signed value to a signed or an unsigned `w`-bit element.
fn sat(v: i64, w: u32) -> u64 { let m = (1i64 << (w - 1)) - 1; v.clamp(-m - 1, m) as u64 }
fn satu(v: i64, w: u32) -> u64 { v.clamp(0, (1i64 << w) - 1) as u64 }
fn add(a: u64, b: u64, _: u32) -> u64 { a.wrapping_add(b) }
fn sub(a: u64, b: u64, _: u32) -> u64 { a.wrapping_sub(b) }
fn adds(a: u64, b: u64, w: u32) -> u64 { sat(sx(a, w) + sx(b, w), w) }
fn subs(a: u64, b: u64, w: u32) -> u64 { sat(sx(a, w) - sx(b, w), w) }
fn addus(a: u64, b: u64, w: u32) -> u64 { satu((a + b) as i64, w) }
fn subus(a: u64, b: u64, _: u32) -> u64 { a.saturating_sub(b) }
fn avg(a: u64, b: u64, _: u32) -> u64 { (a + b + 1) >> 1 }
fn minu(a: u64, b: u64, _: u32) -> u64 { a.min(b) }
fn maxu(a: u64, b: u64, _: u32) -> u64 { a.max(b) }
fn mins(a: u64, b: u64, w: u32) -> u64 { sx(a, w).min(sx(b, w)) as u64 }
fn maxs(a: u64, b: u64, w: u32) -> u64 { sx(a, w).max(sx(b, w)) as u64 }
fn mul(a: u64, b: u64, _: u32) -> u64 { a.wrapping_mul(b) }
fn mulhu(a: u64, b: u64, w: u32) -> u64 { a * b >> w }
fn mulhs(a: u64, b: u64, w: u32) -> u64 { (sx(a, w) * sx(b, w) >> w) as u64 }
fn mulhrs(a: u64, b: u64, w: u32) -> u64 { (((sx(a, w) * sx(b, w)) >> 14) + 1 >> 1) as u64 }
fn muludq(a: u64, b: u64, _: u32) -> u64 { (a & 0xffff_ffff) * (b & 0xffff_ffff) }
fn muldq(a: u64, b: u64, _: u32) -> u64 { (sx(a, 32) * sx(b, 32)) as u64 }
fn and(a: u64, b: u64, _: u32) -> u64 { a & b }
fn andn(a: u64, b: u64, _: u32) -> u64 { !a & b }
fn or(a: u64, b: u64, _: u32) -> u64 { a | b }
fn xor(a: u64, b: u64, _: u32) -> u64 { a ^ b }
fn xnor(a: u64, b: u64, _: u32) -> u64 { !(a ^ b) }
fn abs(a: u64, w: u32) -> u64 { sx(a, w).unsigned_abs() }
fn lzcnt(a: u64, w: u32) -> u64 { (a.leading_zeros() - (64 - w)) as u64 }
fn popcnt(a: u64, _: u32) -> u64 { a.count_ones() as u64 }
fn sll(a: u64, c: u64, w: u32) -> u64 { if c >= w as u64 { 0 } else { a << c } }
fn srl(a: u64, c: u64, w: u32) -> u64 { if c >= w as u64 { 0 } else { a >> c } }
fn sra(a: u64, c: u64, w: u32) -> u64 { (sx(a, w) >> c.min(w as u64 - 1)) as u64 }
/// High `w` bits of `hi:lo` shifted left by `c` modulo the width.
fn shld(hi: u64, lo: u64, c: u64, w: u32) -> u64 { let c = c as u32 % w; ((((hi as u128) << w | lo as u128) << c) >> w) as u64 }
/// Low `w` bits of `hi:lo` shifted right by `c` modulo the width.
fn shrd(hi: u64, lo: u64, c: u64, w: u32) -> u64 { (((hi as u128) << w | lo as u128) >> (c as u32 % w)) as u64 }
fn rol(a: u64, c: u64, w: u32) -> u64 { shld(a, a, c, w) }
fn ror(a: u64, c: u64, w: u32) -> u64 { shrd(a, a, c, w) }
/// Ordering predicate of vpcmp[u]; operands already in comparable form.
fn pred(p: u8, o: std::cmp::Ordering) -> bool { match p & 7 { 0 => o.is_eq(), 1 => o.is_lt(), 2 => o.is_le(), 3 => false, 4 => o.is_ne(), 5 => o.is_ge(), 6 => o.is_gt(), _ => true } }

// ---- GF(2^8) and AES ----
const fn gmul(mut a: u8, mut b: u8) -> u8 { let mut r = 0; while b != 0 { if b & 1 != 0 { r ^= a } a = (a << 1) ^ if a & 0x80 != 0 { 0x1b } else { 0 }; b >>= 1; } r }
const fn ginv(a: u8) -> u8 { let (mut r, mut n) = (1, 0); while n < 254 { r = gmul(r, a); n += 1; } r }
const GINV: [u8; 256] = { let mut t = [0; 256]; let mut i = 0; while i < 256 { t[i] = ginv(i as u8); i += 1; } t };
const SBOX: [u8; 256] = { let mut t = [0; 256]; let mut i = 0; while i < 256 { let b = GINV[i]; t[i] = b ^ b.rotate_left(1) ^ b.rotate_left(2) ^ b.rotate_left(3) ^ b.rotate_left(4) ^ 0x63; i += 1; } t };
const INV_SBOX: [u8; 256] = { let mut t = [0; 256]; let mut i = 0; while i < 256 { t[SBOX[i] as usize] = i as u8; i += 1; } t };
fn affine(a: u64, x: u8, imm: u8) -> u8 { (0..8).fold(imm, |r, i| r ^ ((((a >> (8 * (7 - i))) as u8 & x).count_ones() as u8 & 1) << i)) }
fn clmul(a: u64, b: u64) -> u128 { (0..64).fold(0, |r, i| if b >> i & 1 != 0 { r ^ (a as u128) << i } else { r }) }

impl Ctx<'_> {
    /// Replace the whole destination register, without masking.
    fn set(&mut self, v: V) -> R { self.c.z[self.i.op0_register().number()] = v; Ok(true) }
    /// Read a general register, the low part of a vector register, or `n`-byte memory.
    fn scalar(&mut self, op: u32, n: usize) -> Result<u64, Fault> {
        let mut e = [0u8; 8];
        if self.i.op_kind(op) == OpKind::Memory { let a = self.addr(); self.m.read(a, &mut e[..n])? }
        else { let r = self.i.op_register(op); let v = if r.is_vector_register() { g(&self.c.z[r.number()], 8, 0) } else { self.c.gpr[r.number()] }; e[..n].copy_from_slice(&v.to_le_bytes()[..n]) }
        Ok(u64::from_le_bytes(e))
    }
    /// Store the low `n` bytes of `v` to memory, or zero-extended to a general or vector register.
    fn put_scalar(&mut self, v: u64, n: usize) -> R {
        let v = v & ones(n * 8);
        if self.i.op0_kind() == OpKind::Memory { let a = self.addr(); self.m.write(a, &v.to_le_bytes()[..n])?; return Ok(true) }
        let r = self.i.op0_register();
        if r.is_vector_register() { let mut o = [0; 64]; s(&mut o, 8, 0, v); return self.set(o) }
        self.c.gpr[r.number()] = v; Ok(true)
    }

    fn mov(&mut self, es: usize) -> R { let v = self.src(1, self.vl, es, self.mask)?; self.put(&v, self.vl, es) }
    fn un(&mut self, es: usize, f: impl Fn(u64, u32) -> u64) -> R { let a = self.src(1, self.vl, es, self.mask)?; self.put(&gen(self.vl, es, |j| f(g(&a, es, j), es as u32 * 8)), self.vl, es) }
    fn bin_live(&mut self, es: usize, live: u64, f: impl Fn(u64, u64, u32) -> u64) -> R {
        let vl = self.vl; let a = self.src(1, vl, es, ALL)?; let b = self.src(2, vl, es, live)?;
        self.put(&gen(vl, es, |j| f(g(&a, es, j), g(&b, es, j), es as u32 * 8)), vl, es)
    }
    fn bin(&mut self, es: usize, f: impl Fn(u64, u64, u32) -> u64) -> R { self.bin_live(es, self.mask, f) }
    /// `f(old destination, a, b)` per element.
    fn tri(&mut self, es: usize, f: impl Fn(u64, u64, u64) -> u64) -> R {
        let (vl, d) = (self.vl, self.old_dst()); let a = self.src(1, vl, es, ALL)?; let b = self.src(2, vl, es, self.mask)?;
        self.put(&gen(vl, es, |j| f(g(&d, es, j), g(&a, es, j), g(&b, es, j))), vl, es)
    }
    fn cmp(&mut self, es: usize, f: impl Fn(u64, u64, u32) -> bool) -> R {
        let vl = self.vl; let a = self.src(1, vl, es, ALL)?; let b = self.src(2, vl, es, self.mask)?;
        self.putk((0..vl / es).fold(0, |k, j| k | (f(g(&a, es, j), g(&b, es, j), es as u32 * 8) as u64) << j), vl / es)
    }
    fn cmp_imm(&mut self, es: usize, signed: bool) -> R { let p = self.imm(); self.cmp(es, |a, b, w| pred(p, if signed { sx(a, w).cmp(&sx(b, w)) } else { a.cmp(&b) })) }
    /// Shift by an immediate, or by the low quadword of an xmm register or 128-bit memory operand.
    fn shift(&mut self, es: usize, f: impl Fn(u64, u64, u32) -> u64) -> R {
        if self.i.op_kind(2) == OpKind::Immediate8 { let c = self.imm() as u64; return self.un(es, |a, w| f(a, c, w)) }
        let c = g(&self.src(2, 16, 16, ALL)?, 8, 0); self.un(es, |a, w| f(a, c, w))
    }
    /// Destination element `j` is element `f(j)` of operand `op`.
    fn pick(&mut self, op: u32, es: usize, f: impl Fn(usize) -> usize) -> R { let a = self.src(op, self.vl, es, ALL)?; self.put(&gen(self.vl, es, |j| g(&a, es, f(j))), self.vl, es) }
    /// Destination element `j` is element `f(j).1` of the first source, or of the second if `f(j).0`.
    fn pick2(&mut self, es: usize, f: impl Fn(usize) -> (bool, usize)) -> R {
        let vl = self.vl; let a = self.src(1, vl, es, ALL)?; let b = self.src(2, vl, es, ALL)?;
        self.put(&gen(vl, es, |j| { let (second, i) = f(j); g(if second { &b } else { &a }, es, i) }), vl, es)
    }
    fn unpack(&mut self, es: usize, high: bool) -> R { let n = 16 / es; self.pick2(es, |j| (j & 1 != 0, j / n * n + j % n / 2 + if high { n / 2 } else { 0 })) }
    /// Narrow both sources to half-width elements, lane by lane.
    fn pack(&mut self, es: usize, f: impl Fn(i64, u32) -> u64) -> R {
        let vl = self.vl; let a = self.src(1, vl, es, ALL)?; let b = self.src(2, vl, es, ALL)?; let (h, n) = (es / 2, 16 / es);
        self.put(&gen(vl, h, |j| { let (l, i) = (j / (2 * n), j % (2 * n)); f(sx(g(if i < n { &a } else { &b }, es, l * n + i % n), es as u32 * 8), h as u32 * 8) }), vl, h)
    }
    /// Shuffle by a vector of indices in operand 1.
    fn permute(&mut self, es: usize) -> R { let x = self.src(1, self.vl, es, ALL)?; let n = self.vl / es; self.pick(2, es, |j| g(&x, es, j) as usize & (n - 1)) }
    /// vpermi2 / vpermt2: indices select from the concatenation of table `a` (low) and operand 2 (high).
    fn permute2(&mut self, es: usize, index_in_dst: bool) -> R {
        let (vl, n, d) = (self.vl, self.vl / es, self.old_dst()); let r = self.src(1, vl, es, ALL)?; let b = self.src(2, vl, es, ALL)?; let (x, a) = if index_in_dst { (d, r) } else { (r, d) };
        self.put(&gen(vl, es, |j| { let i = g(&x, es, j) as usize; g(if i & n != 0 { &b } else { &a }, es, i & (n - 1)) }), vl, es)
    }
    fn shuffle_lanes(&mut self, es: usize) -> R {
        let (n, m, i) = (self.vl / 16, 16 / es, self.imm() as usize); let bits = n / 2;
        self.pick2(es, |j| { let l = j / m; (l >= n / 2, (i >> (l * bits) & (n - 1)) * m + j % m) })
    }
    /// Repeat a `size`-byte tuple, masked by `es`-byte elements.
    fn broadcast(&mut self, size: usize, es: usize) -> R {
        let (vl, t) = (self.vl, size / es); let k = self.mask & ones(vl / es);
        let a = if self.i.op1_kind() == OpKind::Register && !self.i.op1_register().is_vector_register() { let v = self.scalar(1, es)?; gen(8, 8, |_| v) }
            else { let live = (0..vl / es).fold(0, |l, j| l | (k >> j & 1) << (j % t)); self.src(1, size, es, live)? };
        self.put(&gen(vl, es, |j| g(&a, es, j % t)), vl, es)
    }
    fn insert(&mut self, size: usize, es: usize) -> R {
        let vl = self.vl; let mut a = self.src(1, vl, es, ALL)?; let b = self.src(2, size, es, ALL)?; let l = self.imm() as usize & (vl / size - 1);
        a[l * size..][..size].copy_from_slice(&b[..size]); self.put(&a, vl, es)
    }
    /// Unlike other masked stores, these fault on an inaccessible destination whatever the mask, hence the read of all of it.
    fn extract(&mut self, size: usize, es: usize) -> R {
        let vl = self.vl; let a = self.src(1, vl, es, ALL)?; let l = self.imm() as usize & (vl / size - 1); let mut o = [0; 64];
        if self.i.op0_kind() == OpKind::Memory { let p = self.addr(); self.m.read(p, &mut o[..size])? }
        o[..size].copy_from_slice(&a[l * size..][..size]); self.put(&o, size, es)
    }
    /// Convert `from`-byte elements to `to`-byte elements; the operand or result shrinks accordingly.
    fn resize(&mut self, from: usize, to: usize, f: impl Fn(u64) -> u64) -> R {
        let n = self.vl / from.max(to); let a = self.src(1, n * from, from, self.mask)?;
        self.put(&gen(n * to, to, |j| f(g(&a, from, j))), n * to, to)
    }
    /// Low 64 bits of a vector register merged from memory or to memory (vmovlps, vmovhps and friends).
    fn half(&mut self, high: usize) -> R {
        if self.i.op0_kind() == OpKind::Memory { let v = g(&self.src(1, 16, 8, ALL)?, 8, high); return self.put_scalar(v, 8) }
        let a = self.src(1, 16, 8, ALL)?; let v = self.scalar(2, 8)?; let mut o = [0; 64]; o[..16].copy_from_slice(&a[..16]); s(&mut o, 8, high, v); self.set(o)
    }
    fn mov_scalar(&mut self, es: usize) -> R {
        let live = self.mask & 1 != 0;
        if self.i.op0_kind() == OpKind::Memory { if live { let v = self.scalar(1, es)?; return self.put_scalar(v, es) } return Ok(true) }
        let last = self.i.op_count() - 1; let mut o = [0; 64]; if last == 2 { o[..16].copy_from_slice(&self.src(1, 16, 8, ALL)?[..16]) }
        let e = if live { self.scalar(last, es)? } else if self.i.zeroing_masking() { 0 } else { g(&self.old_dst(), es, 0) }; s(&mut o, es, 0, e); self.set(o)
    }
    fn blend(&mut self, es: usize) -> R {
        let (vl, k, z) = (self.vl, self.mask, self.i.zeroing_masking()); let a = self.src(1, vl, es, ALL)?; let b = self.src(2, vl, es, k)?;
        self.set(gen(vl, es, |j| if k >> j & 1 != 0 { g(&b, es, j) } else if z { 0 } else { g(&a, es, j) }))
    }
    fn compress(&mut self, es: usize) -> R {
        let vl = self.vl; let a = self.src(1, vl, es, ALL)?; let mem = self.i.op0_kind() == OpKind::Memory;
        let mut o = [0; 64]; if !mem && !self.i.zeroing_masking() { o[..vl].copy_from_slice(&self.old_dst()[..vl]) }
        let mut n = 0; for j in 0..vl / es { if self.mask >> j & 1 != 0 { s(&mut o, es, n, g(&a, es, j)); n += 1 } }
        if mem { if n > 0 { let p = self.addr(); self.m.write(p, &o[..n * es])? } return Ok(true) } self.set(o)
    }
    fn expand(&mut self, es: usize) -> R {
        let (vl, k) = (self.vl, self.mask); let n = (k & ones(vl / es)).count_ones() as usize; let a = self.src(1, vl, es, ones(n))?;
        self.put(&gen(vl, es, |j| if k >> j & 1 != 0 { g(&a, es, (k & ones(j)).count_ones() as usize) } else { 0 }), vl, es)
    }
    /// Address of element `j` of a gather or scatter whose index elements are `is` bytes wide.
    fn element(&self, is: usize, j: usize) -> u64 {
        let i = self.i; let base = i.memory_base(); let b = if base == Register::None { 0 } else { self.c.gpr[base.number()] };
        let x = sx(g(&self.c.z[i.memory_index().number()], is, j), is as u32 * 8) as u64;
        let a = b.wrapping_add(x.wrapping_mul(i.memory_index_scale() as u64)).wrapping_add(i.memory_displacement64());
        let a = if base.is_gpr32() || (base == Register::None && i.memory_displ_size() == 4) { a & 0xffff_ffff } else { a };
        a.wrapping_add(match i.memory_segment() { Register::FS => self.c.fs_base, Register::GS => self.c.gs_base, _ => 0 })
    }
    /// On a fault nothing is committed; real hardware would keep the elements already done and clear their mask bits, which restarts the same.
    fn gather(&mut self, es: usize, is: usize) -> R {
        if self.i.op_mask() == Register::None { return Ok(false) }
        let n = self.vl / es.max(is); let mut o = [0; 64]; o[..n * es].copy_from_slice(&self.old_dst()[..n * es]);
        for j in 0..n { if self.mask >> j & 1 != 0 { let a = self.element(is, j); self.m.read(a, &mut o[j * es..][..es])? } }
        self.c.k[self.i.op_mask().number()] = 0; self.set(o)
    }
    /// Elements are stored in ascending order, so the highest one wins where they overlap.
    fn scatter(&mut self, es: usize, is: usize) -> R {
        if self.i.op_mask() == Register::None { return Ok(false) }
        let v = self.c.z[self.i.op1_register().number()];
        for j in 0..self.vl / es.max(is) { if self.mask >> j & 1 != 0 { let a = self.element(is, j); self.m.write(a, &v[j * es..][..es])? } }
        self.c.k[self.i.op_mask().number()] = 0; Ok(true)
    }
    /// vpdpbusd (four unsigned by signed bytes) and vpdpwssd (two signed words), added to the 32-bit destination.
    fn dot(&mut self, bytes: bool, saturate: bool) -> R {
        self.tri(4, |d, a, b| {
            let p: i64 = if bytes { (0..4).map(|i| (a >> (8 * i) & 255) as i64 * sx(b >> (8 * i), 8)).sum() } else { (0..2).map(|i| sx(a >> (16 * i), 16) * sx(b >> (16 * i), 16)).sum() };
            let r = sx(d, 32) + p; if saturate { sat(r, 32) } else { r as u64 }
        })
    }
    /// Byte operations whose second source is a quadword matrix or bit field, possibly broadcast.
    fn by_qword(&mut self, f: impl Fn(u8, u64) -> u8) -> R {
        let vl = self.vl; let a = self.src(1, vl, 8, ALL)?; let b = self.src(2, vl, 8, ALL)?;
        self.put(&gen(vl, 1, |j| f(a[j], g(&b, 8, j / 8)) as u64), vl, 1)
    }
    fn aes(&mut self, decrypt: bool, last: bool) -> R {
        let vl = self.vl; let a = self.src(1, vl, 8, ALL)?; let key = self.src(2, vl, 8, ALL)?;
        let (sbox, m): (_, [u8; 4]) = if decrypt { (&INV_SBOX, [14, 11, 13, 9]) } else { (&SBOX, [2, 3, 1, 1]) };
        let t = gen(vl, 1, |j| { let (c, r) = (j / 4 % 4, j % 4); let from = (if decrypt { c + 4 - r } else { c + r }) % 4; sbox[a[j / 16 * 16 + from * 4 + r] as usize] as u64 });
        self.set(gen(vl, 1, |j| { let v = if last { t[j] } else { (0..4).fold(0, |x, i| x ^ gmul(t[j / 4 * 4 + i], m[(i + 4 - j % 4) % 4])) }; (v ^ key[j]) as u64 }))
    }
}

/// Opmask instructions. Results narrower than 64 bits clear the rest of the destination.
fn opmask(x: &mut Ctx) -> R {
    macro_rules! widths { ($($b:ident $w:ident $d:ident $q:ident => $e:expr;)*) => { match x.i.mnemonic() { $($b => (8u32, $e), $w => (16, $e), $d => (32, $e), $q => (64, $e),)* Kunpckbw => (16, Op::Unpack), Kunpckwd => (32, Op::Unpack), Kunpckdq => (64, Op::Unpack), _ => return Ok(false) } } }
    enum Op { Mov, Bin(fn(u64, u64, u32) -> u64), Not, Shift(fn(u64, u64, u32) -> u64), Unpack, OrTest, Test }
    let (w, op) = widths! {
        Kmovb Kmovw Kmovd Kmovq => Op::Mov; Knotb Knotw Knotd Knotq => Op::Not;
        Kandb Kandw Kandd Kandq => Op::Bin(and); Kandnb Kandnw Kandnd Kandnq => Op::Bin(andn); Korb Korw Kord Korq => Op::Bin(or);
        Kxorb Kxorw Kxord Kxorq => Op::Bin(xor); Kxnorb Kxnorw Kxnord Kxnorq => Op::Bin(xnor); Kaddb Kaddw Kaddd Kaddq => Op::Bin(add);
        Kshiftlb Kshiftlw Kshiftld Kshiftlq => Op::Shift(sll); Kshiftrb Kshiftrw Kshiftrd Kshiftrq => Op::Shift(srl);
        Kortestb Kortestw Kortestd Kortestq => Op::OrTest; Ktestb Ktestw Ktestd Ktestq => Op::Test;
    };
    let all = ones(w as usize);
    let k = |x: &Ctx, n: u32| x.c.k[x.i.op_register(n).number()] & all;
    let flags = |x: &mut Ctx, zf: bool, cf: bool| { x.c.rflags = x.c.rflags & !0x8d5 | (zf as u64) << 6 | cf as u64; Ok(true) };
    let r = match op {
        Op::Mov => {
            let v = if x.i.op1_kind() == OpKind::Register && x.i.op1_register().is_k() { k(x, 1) } else { x.scalar(1, w as usize / 8)? };
            if x.i.op0_kind() == OpKind::Memory || !x.i.op0_register().is_k() { return x.put_scalar(v, w as usize / 8) } v
        }
        Op::Bin(f) => f(k(x, 1), k(x, 2), w),
        Op::Not => !k(x, 1),
        Op::Shift(f) => f(k(x, 1), x.imm() as u64, w),
        Op::Unpack => (k(x, 1) << (w / 2)) | k(x, 2) & ones(w as usize / 2),
        Op::OrTest => { let v = k(x, 0) | k(x, 1); return flags(x, v == 0, v == all) }
        Op::Test => { let (a, b) = (k(x, 0), k(x, 1)); return flags(x, a & b == 0, !a & b == 0) }
    };
    let d = x.i.op0_register().number(); x.c.k[d] = r & all; Ok(true)
}

pub fn step(x: &mut Ctx) -> R {
    if !x.evex() { return opmask(x) }
    let vl = x.vl;
    match x.i.mnemonic() {
        // whole-vector moves
        Vmovdqu8 => x.mov(1), Vmovdqu16 => x.mov(2),
        Vmovdqu32 | Vmovdqa32 | Vmovups | Vmovaps | Vmovntps => x.mov(4),
        Vmovdqu64 | Vmovdqa64 | Vmovupd | Vmovapd | Vmovntpd | Vmovntdq | Vmovntdqa => x.mov(8),
        Vpblendmb => x.blend(1), Vpblendmw => x.blend(2), Vpblendmd | Vblendmps => x.blend(4), Vpblendmq | Vblendmpd => x.blend(8),
        // partial moves
        Vmovd => { let v = x.scalar(1, 4)?; x.put_scalar(v, 4) }
        Vmovq => { let v = x.scalar(1, 8)?; x.put_scalar(v, 8) }
        Vmovss => x.mov_scalar(4), Vmovsd => x.mov_scalar(8),
        Vmovlps | Vmovlpd => x.half(0), Vmovhps | Vmovhpd | Vmovlhps => x.half(1),
        Vmovhlps => { let a = x.src(1, 16, 8, ALL)?; let b = x.src(2, 16, 8, ALL)?; x.set(gen(16, 8, |j| g(if j == 0 { &b } else { &a }, 8, 1))) }
        Vmovddup if vl == 16 => { let v = x.src(1, 8, 8, ALL)?; x.put(&gen(16, 8, |_| g(&v, 8, 0)), 16, 8) }
        Vmovddup => x.pick(1, 8, |j| j & !1), Vmovsldup => x.pick(1, 4, |j| j & !1), Vmovshdup => x.pick(1, 4, |j| j | 1),
        // broadcasts
        Vpbroadcastb => x.broadcast(1, 1), Vpbroadcastw => x.broadcast(2, 2), Vpbroadcastd | Vbroadcastss => x.broadcast(4, 4), Vpbroadcastq | Vbroadcastsd => x.broadcast(8, 8),
        Vbroadcastf32x2 | Vbroadcasti32x2 => x.broadcast(8, 4), Vbroadcastf32x4 | Vbroadcasti32x4 => x.broadcast(16, 4), Vbroadcastf64x2 | Vbroadcasti64x2 => x.broadcast(16, 8),
        Vbroadcastf32x8 | Vbroadcasti32x8 => x.broadcast(32, 4), Vbroadcastf64x4 | Vbroadcasti64x4 => x.broadcast(32, 8),
        Vpbroadcastmb2q => { let k = x.c.k[x.i.op1_register().number()] & 0xff; x.put(&gen(vl, 8, |_| k), vl, 8) }
        Vpbroadcastmw2d => { let k = x.c.k[x.i.op1_register().number()] & 0xffff; x.put(&gen(vl, 4, |_| k), vl, 4) }
        // masks to and from vectors
        m @ (Vpmovm2b | Vpmovm2w | Vpmovm2d | Vpmovm2q) => { let es = match m { Vpmovm2b => 1, Vpmovm2w => 2, Vpmovm2d => 4, _ => 8 }; let k = x.c.k[x.i.op1_register().number()]; x.put(&gen(vl, es, |j| 0u64.wrapping_sub(k >> j & 1)), vl, es) }
        m @ (Vpmovb2m | Vpmovw2m | Vpmovd2m | Vpmovq2m) => { let es = match m { Vpmovb2m => 1, Vpmovw2m => 2, Vpmovd2m => 4, _ => 8 }; let a = x.src(1, vl, es, ALL)?; x.putk((0..vl / es).fold(0, |k, j| k | (a[j * es + es - 1] as u64 >> 7) << j), vl / es) }
        // integer arithmetic
        Vpaddb => x.bin(1, add), Vpaddw => x.bin(2, add), Vpaddd => x.bin(4, add), Vpaddq => x.bin(8, add),
        Vpsubb => x.bin(1, sub), Vpsubw => x.bin(2, sub), Vpsubd => x.bin(4, sub), Vpsubq => x.bin(8, sub),
        Vpaddsb => x.bin(1, adds), Vpaddsw => x.bin(2, adds), Vpaddusb => x.bin(1, addus), Vpaddusw => x.bin(2, addus),
        Vpsubsb => x.bin(1, subs), Vpsubsw => x.bin(2, subs), Vpsubusb => x.bin(1, subus), Vpsubusw => x.bin(2, subus),
        Vpavgb => x.bin(1, avg), Vpavgw => x.bin(2, avg),
        Vpminub => x.bin(1, minu), Vpminuw => x.bin(2, minu), Vpminud => x.bin(4, minu), Vpminuq => x.bin(8, minu),
        Vpmaxub => x.bin(1, maxu), Vpmaxuw => x.bin(2, maxu), Vpmaxud => x.bin(4, maxu), Vpmaxuq => x.bin(8, maxu),
        Vpminsb => x.bin(1, mins), Vpminsw => x.bin(2, mins), Vpminsd => x.bin(4, mins), Vpminsq => x.bin(8, mins),
        Vpmaxsb => x.bin(1, maxs), Vpmaxsw => x.bin(2, maxs), Vpmaxsd => x.bin(4, maxs), Vpmaxsq => x.bin(8, maxs),
        Vpabsb => x.un(1, abs), Vpabsw => x.un(2, abs), Vpabsd => x.un(4, abs), Vpabsq => x.un(8, abs),
        Vpmullw => x.bin(2, mul), Vpmulld => x.bin(4, mul), Vpmullq => x.bin(8, mul), Vpmulhw => x.bin(2, mulhs), Vpmulhuw => x.bin(2, mulhu), Vpmulhrsw => x.bin(2, mulhrs),
        Vpmuludq => x.bin(8, muludq), Vpmuldq => x.bin(8, muldq),
        Vpmaddwd => x.bin_live(4, ALL, |a, b, _| (sx(a, 16) * sx(b, 16) + sx(a >> 16, 16) * sx(b >> 16, 16)) as u64),
        Vpmaddubsw => x.bin_live(2, ALL, |a, b, _| sat((a & 255) as i64 * sx(b, 8) + (a >> 8) as i64 * sx(b >> 8, 8), 16)),
        Vpsadbw => x.bin_live(8, ALL, |a, b, _| (0..8).map(|i| (a >> (8 * i) & 255).abs_diff(b >> (8 * i) & 255)).sum()),
        Vdbpsadbw => {
            let a = x.src(1, vl, 1, ALL)?; let b = x.src(2, vl, 4, ALL)?; let i = x.imm() as usize; let t = gen(vl, 4, |j| g(&b, 4, j & !3 | i >> (2 * (j & 3)) & 3));
            x.put(&gen(vl, 2, |j| { let (q, n) = (j / 4 * 8, j % 4); (0..4).map(|e| a[q + (n & 2) * 2 + e].abs_diff(t[q + n + e]) as u64).sum() }), vl, 2)
        }
        Vpmadd52luq => x.tri(8, |d, a, b| d.wrapping_add((a & ones(52)).wrapping_mul(b & ones(52)) & ones(52))),
        Vpmadd52huq => x.tri(8, |d, a, b| d.wrapping_add(((a & ones(52)) as u128 * (b & ones(52)) as u128 >> 52) as u64)),
        Vpdpbusd => x.dot(true, false), Vpdpbusds => x.dot(true, true), Vpdpwssd => x.dot(false, false), Vpdpwssds => x.dot(false, true),
        // logic
        Vpandd | Vandps => x.bin(4, and), Vpandq | Vandpd => x.bin(8, and), Vpandnd | Vandnps => x.bin(4, andn), Vpandnq | Vandnpd => x.bin(8, andn),
        Vpord | Vorps => x.bin(4, or), Vporq | Vorpd => x.bin(8, or), Vpxord | Vxorps => x.bin(4, xor), Vpxorq | Vxorpd => x.bin(8, xor),
        m @ (Vpternlogd | Vpternlogq) => { let i = x.imm(); x.tri(if m == Vpternlogd { 4 } else { 8 }, |d, a, b| (0..8).filter(|n| i >> n & 1 != 0).fold(0, |r, n| r | (if n & 4 != 0 { d } else { !d }) & (if n & 2 != 0 { a } else { !a }) & (if n & 1 != 0 { b } else { !b }))) }
        // compares into masks
        Vpcmpeqb => x.cmp(1, |a, b, _| a == b), Vpcmpeqw => x.cmp(2, |a, b, _| a == b), Vpcmpeqd => x.cmp(4, |a, b, _| a == b), Vpcmpeqq => x.cmp(8, |a, b, _| a == b),
        Vpcmpgtb => x.cmp(1, |a, b, w| sx(a, w) > sx(b, w)), Vpcmpgtw => x.cmp(2, |a, b, w| sx(a, w) > sx(b, w)), Vpcmpgtd => x.cmp(4, |a, b, w| sx(a, w) > sx(b, w)), Vpcmpgtq => x.cmp(8, |a, b, w| sx(a, w) > sx(b, w)),
        Vpcmpb => x.cmp_imm(1, true), Vpcmpw => x.cmp_imm(2, true), Vpcmpd => x.cmp_imm(4, true), Vpcmpq => x.cmp_imm(8, true),
        Vpcmpub => x.cmp_imm(1, false), Vpcmpuw => x.cmp_imm(2, false), Vpcmpud => x.cmp_imm(4, false), Vpcmpuq => x.cmp_imm(8, false),
        Vptestmb => x.cmp(1, |a, b, _| a & b != 0), Vptestmw => x.cmp(2, |a, b, _| a & b != 0), Vptestmd => x.cmp(4, |a, b, _| a & b != 0), Vptestmq => x.cmp(8, |a, b, _| a & b != 0),
        Vptestnmb => x.cmp(1, |a, b, _| a & b == 0), Vptestnmw => x.cmp(2, |a, b, _| a & b == 0), Vptestnmd => x.cmp(4, |a, b, _| a & b == 0), Vptestnmq => x.cmp(8, |a, b, _| a & b == 0),
        Vpshufbitqmb => { let a = x.src(1, vl, 8, ALL)?; let b = x.src(2, vl, 1, x.mask)?; x.putk((0..vl).fold(0, |k, j| k | (g(&a, 8, j / 8) >> (b[j] & 63) & 1) << j), vl) }
        m @ (Vp2intersectd | Vp2intersectq) => {
            let es = if m == Vp2intersectd { 4 } else { 8 }; let n = vl / es; let a = x.src(1, vl, es, ALL)?; let b = x.src(2, vl, es, ALL)?; let (mut p, mut q) = (0, 0);
            for i in 0..n { for j in 0..n { if g(&a, es, i) == g(&b, es, j) { p |= 1 << i; q |= 1 << j } } }
            let k = x.i.op0_register().number() & !1; x.c.k[k] = p; x.c.k[k + 1] = q; Ok(true)
        }
        // shifts and rotates
        Vpsllw => x.shift(2, sll), Vpslld => x.shift(4, sll), Vpsllq => x.shift(8, sll), Vpsrlw => x.shift(2, srl), Vpsrld => x.shift(4, srl), Vpsrlq => x.shift(8, srl),
        Vpsraw => x.shift(2, sra), Vpsrad => x.shift(4, sra), Vpsraq => x.shift(8, sra), Vprold => x.shift(4, rol), Vprolq => x.shift(8, rol), Vprord => x.shift(4, ror), Vprorq => x.shift(8, ror),
        Vpsllvw => x.bin(2, sll), Vpsllvd => x.bin(4, sll), Vpsllvq => x.bin(8, sll), Vpsrlvw => x.bin(2, srl), Vpsrlvd => x.bin(4, srl), Vpsrlvq => x.bin(8, srl),
        Vpsravw => x.bin(2, sra), Vpsravd => x.bin(4, sra), Vpsravq => x.bin(8, sra), Vprolvd => x.bin(4, rol), Vprolvq => x.bin(8, rol), Vprorvd => x.bin(4, ror), Vprorvq => x.bin(8, ror),
        m @ (Vpshldw | Vpshldd | Vpshldq) => { let c = x.imm() as u64; x.bin(match m { Vpshldw => 2, Vpshldd => 4, _ => 8 }, |a, b, w| shld(a, b, c, w)) }
        m @ (Vpshrdw | Vpshrdd | Vpshrdq) => { let c = x.imm() as u64; x.bin(match m { Vpshrdw => 2, Vpshrdd => 4, _ => 8 }, |a, b, w| shrd(b, a, c, w)) }
        Vpshldvw => x.tri(2, |d, a, c| shld(d, a, c, 16)), Vpshldvd => x.tri(4, |d, a, c| shld(d, a, c, 32)), Vpshldvq => x.tri(8, |d, a, c| shld(d, a, c, 64)),
        Vpshrdvw => x.tri(2, |d, a, c| shrd(a, d, c, 16)), Vpshrdvd => x.tri(4, |d, a, c| shrd(a, d, c, 32)), Vpshrdvq => x.tri(8, |d, a, c| shrd(a, d, c, 64)),
        m @ (Vpslldq | Vpsrldq) => { let a = x.src(1, vl, 8, ALL)?; let c = x.imm() as usize; x.set(gen(vl, 1, |j| { let i = j % 16; let f = if m == Vpslldq { i.checked_sub(c) } else { Some(i + c).filter(|&i| i < 16) }; f.map_or(0, |f| a[j / 16 * 16 + f] as u64) })) }
        // packs, unpacks, shuffles, permutes
        Vpacksswb => x.pack(2, sat), Vpackuswb => x.pack(2, satu), Vpackssdw => x.pack(4, sat), Vpackusdw => x.pack(4, satu),
        Vpunpcklbw => x.unpack(1, false), Vpunpcklwd => x.unpack(2, false), Vpunpckldq | Vunpcklps => x.unpack(4, false), Vpunpcklqdq | Vunpcklpd => x.unpack(8, false),
        Vpunpckhbw => x.unpack(1, true), Vpunpckhwd => x.unpack(2, true), Vpunpckhdq | Vunpckhps => x.unpack(4, true), Vpunpckhqdq | Vunpckhpd => x.unpack(8, true),
        Vpshufb => { let a = x.src(1, vl, 1, ALL)?; let b = x.src(2, vl, 1, ALL)?; x.put(&gen(vl, 1, |j| if b[j] & 0x80 != 0 { 0 } else { a[j & !15 | b[j] as usize & 15] as u64 }), vl, 1) }
        Vpshufd => { let i = x.imm() as usize; x.pick(1, 4, |j| j & !3 | i >> (2 * (j & 3)) & 3) }
        Vpshuflw => { let i = x.imm() as usize; x.pick(1, 2, |j| if j & 4 == 0 { j & !3 | i >> (2 * (j & 3)) & 3 } else { j }) }
        Vpshufhw => { let i = x.imm() as usize; x.pick(1, 2, |j| if j & 4 != 0 { j & !3 | i >> (2 * (j & 3)) & 3 } else { j }) }
        Vpermilps if x.i.op_kind(2) == OpKind::Immediate8 => { let i = x.imm() as usize; x.pick(1, 4, |j| j & !3 | i >> (2 * (j & 3)) & 3) }
        Vpermilpd if x.i.op_kind(2) == OpKind::Immediate8 => { let i = x.imm() as usize; x.pick(1, 8, |j| j & !1 | i >> j & 1) }
        Vpermilps => { let c = x.src(2, vl, 4, ALL)?; x.pick(1, 4, |j| j & !3 | g(&c, 4, j) as usize & 3) }
        Vpermilpd => { let c = x.src(2, vl, 8, ALL)?; x.pick(1, 8, |j| j & !1 | g(&c, 8, j) as usize >> 1 & 1) }
        Vshufps => { let i = x.imm() as usize; x.pick2(4, |j| (j & 2 != 0, j & !3 | i >> (2 * (j & 3)) & 3)) }
        Vshufpd => { let i = x.imm() as usize; x.pick2(8, |j| (j & 1 != 0, j & !1 | i >> j & 1)) }
        Vshuff32x4 | Vshufi32x4 => x.shuffle_lanes(4), Vshuff64x2 | Vshufi64x2 => x.shuffle_lanes(8),
        m @ (Valignd | Valignq) => { let es = if m == Valignd { 4 } else { 8 }; let n = vl / es; let c = x.imm() as usize & (n - 1); x.pick2(es, |j| (j + c < n, (j + c) & (n - 1))) }
        Vpalignr => { let a = x.src(1, vl, 1, ALL)?; let b = x.src(2, vl, 1, ALL)?; let c = x.imm() as usize; x.put(&gen(vl, 1, |j| { let (l, i) = (j & !15, j % 16 + c); (if i < 16 { b[l + i] } else if i < 32 { a[l + i - 16] } else { 0 }) as u64 }), vl, 1) }
        Vpermq | Vpermpd if x.i.op_kind(2) == OpKind::Immediate8 => { let i = x.imm() as usize; x.pick(1, 8, |j| j & !3 | i >> (2 * (j & 3)) & 3) }
        Vpermb => x.permute(1), Vpermw => x.permute(2), Vpermd | Vpermps => x.permute(4), Vpermq | Vpermpd => x.permute(8),
        Vpermi2b => x.permute2(1, true), Vpermi2w => x.permute2(2, true), Vpermi2d | Vpermi2ps => x.permute2(4, true), Vpermi2q | Vpermi2pd => x.permute2(8, true),
        Vpermt2b => x.permute2(1, false), Vpermt2w => x.permute2(2, false), Vpermt2d | Vpermt2ps => x.permute2(4, false), Vpermt2q | Vpermt2pd => x.permute2(8, false),
        Vpmultishiftqb => { let a = x.src(1, vl, 8, ALL)?; let b = x.src(2, vl, 8, ALL)?; x.put(&gen(vl, 1, |j| g(&b, 8, j / 8).rotate_right(a[j] as u32 & 63)), vl, 1) }
        // insert and extract
        Vextractf32x4 | Vextracti32x4 => x.extract(16, 4), Vextractf64x2 | Vextracti64x2 => x.extract(16, 8), Vextractf32x8 | Vextracti32x8 => x.extract(32, 4), Vextractf64x4 | Vextracti64x4 => x.extract(32, 8),
        Vinsertf32x4 | Vinserti32x4 => x.insert(16, 4), Vinsertf64x2 | Vinserti64x2 => x.insert(16, 8), Vinsertf32x8 | Vinserti32x8 => x.insert(32, 4), Vinsertf64x4 | Vinserti64x4 => x.insert(32, 8),
        m @ (Vpextrb | Vpextrw | Vpextrd | Vpextrq | Vextractps) => { let es = match m { Vpextrb => 1, Vpextrw => 2, Vpextrq => 8, _ => 4 }; let a = x.src(1, 16, es, ALL)?; let i = x.imm() as usize & (16 / es - 1); x.put_scalar(g(&a, es, i), es) }
        m @ (Vpinsrb | Vpinsrw | Vpinsrd | Vpinsrq) => { let es = match m { Vpinsrb => 1, Vpinsrw => 2, Vpinsrd => 4, _ => 8 }; let mut a = x.src(1, 16, es, ALL)?; let v = x.scalar(2, es)?; let i = x.imm() as usize & (16 / es - 1); s(&mut a, es, i, v); x.set(a) }
        Vinsertps => {
            let i = x.imm() as usize; let mut a = x.src(1, 16, 4, ALL)?; let v = if x.i.op_kind(2) == OpKind::Memory { x.scalar(2, 4)? } else { g(&x.src(2, 16, 4, ALL)?, 4, i >> 6) };
            s(&mut a, 4, i >> 4 & 3, v); x.set(gen(16, 4, |j| if i >> j & 1 != 0 { 0 } else { g(&a, 4, j) }))
        }
        // narrowing and widening moves
        Vpmovwb => x.resize(2, 1, |a| a), Vpmovdb => x.resize(4, 1, |a| a), Vpmovqb => x.resize(8, 1, |a| a), Vpmovdw => x.resize(4, 2, |a| a), Vpmovqw => x.resize(8, 2, |a| a), Vpmovqd => x.resize(8, 4, |a| a),
        Vpmovswb => x.resize(2, 1, |a| sat(sx(a, 16), 8)), Vpmovsdb => x.resize(4, 1, |a| sat(sx(a, 32), 8)), Vpmovsqb => x.resize(8, 1, |a| sat(a as i64, 8)),
        Vpmovsdw => x.resize(4, 2, |a| sat(sx(a, 32), 16)), Vpmovsqw => x.resize(8, 2, |a| sat(a as i64, 16)), Vpmovsqd => x.resize(8, 4, |a| sat(a as i64, 32)),
        Vpmovuswb => x.resize(2, 1, |a| a.min(0xff)), Vpmovusdb => x.resize(4, 1, |a| a.min(0xff)), Vpmovusqb => x.resize(8, 1, |a| a.min(0xff)),
        Vpmovusdw => x.resize(4, 2, |a| a.min(0xffff)), Vpmovusqw => x.resize(8, 2, |a| a.min(0xffff)), Vpmovusqd => x.resize(8, 4, |a| a.min(0xffff_ffff)),
        Vpmovzxbw => x.resize(1, 2, |a| a), Vpmovzxbd => x.resize(1, 4, |a| a), Vpmovzxbq => x.resize(1, 8, |a| a), Vpmovzxwd => x.resize(2, 4, |a| a), Vpmovzxwq => x.resize(2, 8, |a| a), Vpmovzxdq => x.resize(4, 8, |a| a),
        Vpmovsxbw => x.resize(1, 2, |a| sx(a, 8) as u64), Vpmovsxbd => x.resize(1, 4, |a| sx(a, 8) as u64), Vpmovsxbq => x.resize(1, 8, |a| sx(a, 8) as u64),
        Vpmovsxwd => x.resize(2, 4, |a| sx(a, 16) as u64), Vpmovsxwq => x.resize(2, 8, |a| sx(a, 16) as u64), Vpmovsxdq => x.resize(4, 8, |a| sx(a, 32) as u64),
        Vpcompressb => x.compress(1), Vpcompressw => x.compress(2), Vpcompressd | Vcompressps => x.compress(4), Vpcompressq | Vcompresspd => x.compress(8),
        Vpexpandb => x.expand(1), Vpexpandw => x.expand(2), Vpexpandd | Vexpandps => x.expand(4), Vpexpandq | Vexpandpd => x.expand(8),
        // bit counting
        Vplzcntd => x.un(4, lzcnt), Vplzcntq => x.un(8, lzcnt), Vpopcntb => x.un(1, popcnt), Vpopcntw => x.un(2, popcnt), Vpopcntd => x.un(4, popcnt), Vpopcntq => x.un(8, popcnt),
        m @ (Vpconflictd | Vpconflictq) => { let es = if m == Vpconflictd { 4 } else { 8 }; let a = x.src(1, vl, es, ALL)?; x.put(&gen(vl, es, |j| (0..j).fold(0, |k, i| k | ((g(&a, es, i) == g(&a, es, j)) as u64) << i)), vl, es) }
        // GF(2^8), AES, carry-less multiply
        Vgf2p8mulb => x.bin(1, |a, b, _| gmul(a as u8, b as u8) as u64),
        Vgf2p8affineqb => { let i = x.imm(); x.by_qword(|a, m| affine(m, a, i)) }
        Vgf2p8affineinvqb => { let i = x.imm(); x.by_qword(|a, m| affine(m, GINV[a as usize], i)) }
        Vaesenc => x.aes(false, false), Vaesenclast => x.aes(false, true), Vaesdec => x.aes(true, false), Vaesdeclast => x.aes(true, true),
        Vpclmulqdq => { let a = x.src(1, vl, 8, ALL)?; let b = x.src(2, vl, 8, ALL)?; let i = x.imm() as usize; x.set(gen(vl, 8, |j| (clmul(g(&a, 8, j & !1 | i & 1), g(&b, 8, j & !1 | i >> 4 & 1)) >> (64 * (j & 1))) as u64)) }
        // gathers and scatters: (element bytes, index bytes)
        Vpgatherdd | Vgatherdps => x.gather(4, 4), Vpgatherdq | Vgatherdpd => x.gather(8, 4), Vpgatherqd | Vgatherqps => x.gather(4, 8), Vpgatherqq | Vgatherqpd => x.gather(8, 8),
        Vpscatterdd | Vscatterdps => x.scatter(4, 4), Vpscatterdq | Vscatterdpd => x.scatter(8, 4), Vpscatterqd | Vscatterqps => x.scatter(4, 8), Vpscatterqq | Vscatterqpd => x.scatter(8, 8),
        _ => Ok(false),
    }
}
