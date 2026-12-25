//! How long does translating take? usage: xbench ELF SYMBOL-ADDRESS-HEX LENGTH-HEX [ROUNDS]: translate the function in that file over and over.
//! With RAW=1 the file holds just the bytes of the function.
use iced_x86::{Decoder, DecoderOptions, Instruction};
use transplant::xlate::{translate, Pool};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let hex = |s: &str| u64::from_str_radix(s, 16).unwrap(); let b = std::fs::read(&a[1]).unwrap(); let (va, len) = (hex(&a[2]), hex(&a[3]) as usize); let rounds: usize = a.get(4).map_or(20, |x| x.parse().unwrap());
    let q = |o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap()); let ph = q(32) as usize; let n = u16::from_le_bytes(b[56..58].try_into().unwrap()) as usize;
    let off = if std::env::var_os("RAW").is_some() { 0 } else { (0..n).map(|k| ph + 56 * k).find(|p| b[*p] == 1 && (q(p + 16)..q(p + 16) + q(p + 32)).contains(&va)).map(|p| (q(p + 8) + va - q(p + 16)) as usize).expect("address not in the file") };
    let ins: Vec<Instruction> = Decoder::with_ip(64, &b[off..off + len], va, DecoderOptions::NONE).into_iter().collect(); let mut best = f64::MAX; let mut size = 0;
    for r in 0..rounds { let mut p = Pool::new(va + 0x100000 & !0xfff); let t = std::time::Instant::now(); let x = translate(&ins, va, (va + 0x101000) & !0xfff, &mut p, |_| true).unwrap(); let e = t.elapsed().as_secs_f64() * 1e6; if r == 0 { println!("first: {e:.0} us") } best = best.min(e); size = x.code.len() }
    println!("{} instructions, {size} bytes of code, best {best:.0} us", ins.len());
}
