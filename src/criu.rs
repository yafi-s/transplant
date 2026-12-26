//! Read the register state that CRIU saved, including the AVX-512 parts it drops when the target CPU cannot hold them.
use crate::state::Cpu;
use std::path::Path;

/// A minimal protobuf reader: yields (field number, wire value).
enum Val<'a> { Int(u64), Bytes(&'a [u8]) }
fn varint(b: &[u8], p: &mut usize) -> Option<u64> { let mut v = 0; for s in (0..70).step_by(7) { let x = *b.get(*p)?; *p += 1; v |= ((x & 0x7f) as u64) << s; if x < 0x80 { return Some(v) } } None }
fn fields(b: &[u8]) -> Option<Vec<(u32, Val<'_>)>> {
    let (mut p, mut o) = (0, vec![]);
    while p < b.len() {
        let t = varint(b, &mut p)?;
        let v = match t & 7 {
            0 => Val::Int(varint(b, &mut p)?),
            1 => { let x = b.get(p..p + 8)?; p += 8; Val::Int(u64::from_le_bytes(x.try_into().ok()?)) }
            2 => { let n = varint(b, &mut p)? as usize; let x = b.get(p..p.checked_add(n)?)?; p += n; Val::Bytes(x) }
            5 => { let x = b.get(p..p + 4)?; p += 4; Val::Int(u32::from_le_bytes(x.try_into().ok()?) as u64) }
            _ => return None,
        };
        o.push(((t >> 3) as u32, v));
    }
    Some(o)
}
fn msg<'a>(f: &[(u32, Val<'a>)], n: u32) -> Option<&'a [u8]> { f.iter().find_map(|(k, v)| match v { Val::Bytes(b) if *k == n => Some(*b), _ => None }) }
fn int(f: &[(u32, Val)], n: u32) -> Option<u64> { f.iter().find_map(|(k, v)| match v { Val::Int(x) if *k == n => Some(*x), _ => None }) }
/// A repeated integer field, packed or not.
fn ints(f: &[(u32, Val)], n: u32) -> Vec<u64> {
    let mut o = vec![];
    for (k, v) in f { if *k == n { match v { Val::Int(x) => o.push(*x), Val::Bytes(b) => { let mut p = 0; while let Some(x) = varint(b, &mut p) { o.push(x) } } } } }
    o
}
/// The payloads of a CRIU image file: two magics, then length-prefixed messages.
fn entries(path: &Path) -> std::io::Result<Vec<Vec<u8>>> {
    let b = std::fs::read(path)?; let u = |p: usize| b.get(p..p + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap())); let (mut p, mut o) = (8, vec![]);
    while let Some(n) = u(p) { let n = n as usize; match b.get(p + 4..p + 4 + n) { Some(x) => o.push(x.to_vec()), None => break } p += 4 + n }
    Ok(o)
}

#[derive(Clone, Debug)]
pub struct Task { pub pid: i32, pub threads: Vec<i32> }

pub fn pstree(dir: &Path) -> std::io::Result<Vec<Task>> {
    Ok(entries(&dir.join("pstree.img"))?.iter().filter_map(|e| { let f = fields(e)?; Some(Task { pid: int(&f, 1)? as i32, threads: ints(&f, 5).into_iter().map(|x| x as i32).collect() }) }).collect())
}

/// Was it stopped when it was frozen, as by `kill -STOP`?
pub fn stopped(dir: &Path, pid: i32) -> bool { (|| { let e = entries(&dir.join(format!("core-{pid}.img"))).ok()?; int(&fields(msg(&fields(e.first()?)?, 3)?)?, 1) })() == Some(3) }
/// Where the signal handlers of a process return to (`sa_restorer`).
pub fn restorers(dir: &Path, pid: i32) -> Vec<u64> {
    (|| { let e = entries(&dir.join(format!("core-{pid}.img"))).ok()?; let f = fields(e.first()?)?; let t = fields(msg(&f, 3)?)?; let mut v: Vec<u64> = t.iter().filter_map(|(k, v)| match v { Val::Bytes(b) if *k == 15 => { let s = fields(b)?; (int(&s, 1)? > 1).then(|| int(&s, 3)).flatten() } _ => None }).filter(|a| *a != 0).collect(); v.sort(); v.dedup(); Some(v) })().unwrap_or_default()
}
/// Vendor of the CPU the program was frozen on, as `approx` numbers them. 0 if the images do not tell.
pub fn vendor(dir: &Path) -> u8 { (|| { let e = entries(&dir.join("cpuinfo.img")).ok()?; let f = fields(e.first()?)?; Some(match int(&fields(msg(&f, 1)?)?, 1)? { 1 => crate::approx::INTEL, 2 => crate::approx::AMD, _ => 0 }) })().unwrap_or(0) }

/// Where one thread stood when it was frozen.
pub fn position(dir: &Path, tid: i32) -> Option<u64> { let e = entries(&dir.join(format!("core-{tid}.img"))).ok()?; int(&fields(msg(&fields(msg(&fields(e.first()?)?, 2)?)?, 2)?)?, 17) }
/// Vector state of one thread as the source CPU held it. `xstate_bv` tells which parts were in use.
pub fn vector_state(dir: &Path, tid: i32) -> std::io::Result<Option<(Cpu, u64)>> {
    let e = entries(&dir.join(format!("core-{tid}.img")))?; let Some(core) = e.first() else { return Ok(None) };
    Ok((|| {
        let info = fields(msg(&fields(core)?, 2)?)?; let fp = fields(msg(&info, 3)?)?; let mut c = Cpu { mxcsr: int(&fp, 7)? as u32, ..Default::default() };
        for (i, w) in ints(&fp, 10).iter().take(64).enumerate() { c.z[i / 4][i % 4 * 4..][..4].copy_from_slice(&(*w as u32).to_le_bytes()) }
        let xs = fields(msg(&fp, 13)?)?; let bv = int(&xs, 1)?;
        if bv & 4 != 0 { for (i, w) in ints(&xs, 2).iter().take(64).enumerate() { c.z[i / 4][16 + i % 4 * 4..][..4].copy_from_slice(&(*w as u32).to_le_bytes()) } }
        if bv & 0x20 != 0 { for (i, w) in ints(&xs, 5).iter().take(8).enumerate() { c.k[i] = *w } }
        if bv & 0x40 != 0 { for (i, w) in ints(&xs, 6).iter().take(64).enumerate() { c.z[i / 4][32 + i % 4 * 8..][..8].copy_from_slice(&w.to_le_bytes()) } }
        if bv & 0x80 != 0 { for (i, w) in ints(&xs, 7).iter().take(128).enumerate() { c.z[16 + i / 8][i % 8 * 8..][..8].copy_from_slice(&w.to_le_bytes()) } }
        Some((c, bv))
    })())
}
