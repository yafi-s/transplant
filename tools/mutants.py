#!/usr/bin/env python3
"""Does seqtest have teeth? Put one deliberate bug at a time into a copy of the translator and count the random programs until it is caught.
usage: mutants.py REPO WORKDIR [NAME-PART] [MAX-PROGRAMS]      (WORKDIR gets a copy of the sources and its own target directory)"""
import os, re, shutil, subprocess, sys, time
X, S = "src/xlate.rs", "src/soft.rs"
M = [
 # name, file, text, replacement, occurrences
 ("pack: validity byte only for non-zero upper halves (2f869dd)", X, "b[V as usize..][..32].fill(1); for n in 0..8 {", "for n in 0..32 { b[V as usize + n] = (z[n][32..] != [0; 32]) as u8 } for n in 0..8 {", 1),
 ("pack: LOW not written", X, "b[LOW as usize + n * 32..][..32].copy_from_slice(&z[n][..32]); b[SPILL", "b[SPILL", 1),
 ("unpack: validity ignored for zmm16-31", X, "if b[V as usize + n] == 0 { z[n][32..].fill(0) } } for n in 0..8 { k[n]", "} for n in 0..8 { k[n]", 1),
 ("side entry: bytes assumed valid are not set", X, "g.valid(valid, 1)?; g.a.jmp(target)", "g.a.jmp(target)", 1),
 ("side entry: assumed-valid registers not guarded", X, "g.guard(live | valid, None)?; g.valid", "g.guard(live, None)?; g.valid", 1),
 ("side entry: settled registers not guarded", X, "(i.ip(), live[j] | exact[j])", "(i.ip(), live[j])", 1),
 ("known-zero survives a place where code is entered", X, "if needs_avx512(ins[j].code()) { b = 0 }", "", 1),
 ("known-one survives a call", X, "{ (x1, x0) = (0, 0) }", "{ x0 = 0 }", 1),
 ("known-zero survives a call", X, "{ (x1, x0) = (0, 0) }", "{ x1 = 0 }", 1),
 ("an SSE write counts as settling the upper half", X, "fx[j].sse |= m; fx[j].rd |= m }", "fx[j].sse |= m }", 1, ("a &= exact[*p] | f.wr | f.clr;", "a &= exact[*p] | f.wr | f.clr | f.sse;"), ("& !(exact[j] | f.wr | f.clr) }", "& !(exact[j] | f.wr | f.clr | f.sse) }")),
 ("leaving right after a call: LOW taken anew", X, "let after = if is_call(j) { 0 } else {", "let after = if false { 0 } else {", 1),
 ("SSE write does not dirty LOW", X, "d |= dirty[*p] | f.wr | f.clr | f.sse }", "d |= dirty[*p] | f.wr | f.clr }", 1),
 ("supervisor told that everything is settled", X, "exact: exact[j] });", "exact: 0xffff });", 1),
 ("supervisor told that nothing is settled", X, "exact: exact[j] });", "exact: 0 });", 1),
 ("registers written on some paths not settled at entry", X, "g.guard(live[ei] | both, None)?", "g.guard(live[ei], None)?", 1),
 ("registers written on some paths not settled after a call", X, "let lv = live_out[j] | both;", "let lv = live_out[j];", 1),
 ("no guard at function entry", X, "g.guard(live[ei] | both, None)?", "", 1),
 ("no guard after a call", X, "g.guard(lv, Some(()))?;", "let _ = lv;", 1),
 ("LOW not taken before return", X, "FlowControl::Return => { g.restore_free()?; g.lows(maybe)?;", "FlowControl::Return => { g.restore_free()?;", 1),
 ("LOW not taken before a call", X, "FlowControl::Call | FlowControl::IndirectCall => { g.restore_free()?; g.lows(maybe)?;", "FlowControl::Call | FlowControl::IndirectCall => { g.restore_free()?;", 1),
 ("LOW not taken before an indirect jump", X, "FlowControl::IndirectBranch => { g.restore_free()?; g.lows(maybe)?;", "FlowControl::IndirectBranch => { g.restore_free()?;", 1),
 ("LOW not taken at a conditional jump out", X, "g.restore_free()?; g.lows(m)?; g.a.jmp(t)?", "let _ = m; g.restore_free()?; g.a.jmp(t)?", 1),
 ("LOW taken before scratch registers are restored", X, "FlowControl::Return => { g.restore_free()?; g.lows(maybe)?;", "FlowControl::Return => { g.lows(maybe)?; g.restore_free()?;", 1),
 ("LOW taken for every register written anywhere", X, "let maybe = dirty[j] & !k0[j];", "let maybe = fx.iter().fold(0, |a, f| a | f.wr | f.sse) & 0xffff & !k0[j];", 1),
 ("cleared upper half: slot not zeroed", X, "g.zero_slots(f.clr & live_out[j])?;", "", 1),
 ("cleared upper half: byte not cleared", X, "g.valid(f.clr & !k0[j], 0)?;", "", 1),
 ("written upper half: byte not set", X, "g.valid(f.wr & !k1[j], 1)?;", "", 1),
 ("vzeroupper forgets the scratch registers", X, "if i.mnemonic() == Mnemonic::Vzeroupper { // the scratch", "if false { // the scratch", 1),
 ("original address kept on copied instructions", X, "let mut i = *i; i.set_ip(0); self.a.add_instruction(i)", "self.a.add_instruction(*i)", 1),
 ("guard compares the scratch register with itself", X, "if n == t { gs(SPILL", "if n == t && own.is_none() { gs(SPILL", 1),
 ("guard compares only 128 bits", X, "Code::VEX_Vpmovmskb_r32_ymm, Register::EAX, y(t)))?; self.a.cmp(eax, -1)?", "Code::VEX_Vpmovmskb_r32_xmm, Register::EAX, x(t)))?; self.a.cmp(eax, 0xffff)?", 1),
 ("guard does not restore the flags", X, "self.a.popfq()?; self.a.lea(rsp, rsp + 128)?; self.i(Instruction::with2(Code::Mov_r64_rm64, Register::RAX, gs(GPR)))", "self.a.lea(rsp, rsp + 136)?; self.i(Instruction::with2(Code::Mov_r64_rm64, Register::RAX, gs(GPR)))", 1),
 ("resume after a rewind skips the way out", X, "match leave.get(&j) { Some(l) => r.label_ip(l)?, None => end }", "end", 1),
 ("resume after a rewind repeats the instruction", X, "match leave.get(&j) { Some(l) => r.label_ip(l)?, None => end }", "addrs[j]", 1),
 ("rewind: flags not recovered", X, "if self.flags { c.rflags", "if false { c.rflags", 1),
 ("rewind: general registers not recovered", X, "for (n, g) in self.gpr.iter().enumerate() { c.gpr", "for (n, g) in self.gpr.iter().enumerate().skip(9) { c.gpr", 1),
 ("rewind: borrowed vector registers not recovered", X, "for v in self.free.iter().chain(&self.vec) {", "for v in self.free.iter() {", 1),
 ("rewind: scratch registers not recovered", X, "for v in self.free.iter().chain(&self.vec) {", "for v in self.vec.iter() {", 1),
 ("rsp moved while a lowering stores to memory", X, "self.i(Instruction::with1(Code::Pop_rm64, gs(FLAGS)))?; self.a.lea(rsp, rsp + 128) }", "self.i(Instruction::with1(Code::Pop_rm64, gs(FLAGS)))?; Ok(()) } // ", 1, ("fn restore_flags(&mut self) -> E { self.a.lea(rsp, rsp - 128)?;", "fn restore_flags(&mut self) -> E {")),
 ("red zone overwritten when flags are saved", X, "self.log.2 = true; self.a.lea(rsp, rsp - 128)?; self.a.pushfq()?; self.i(Instruction::with1(Code::Pop_rm64, gs(FLAGS)))?; self.a.lea(rsp, rsp + 128)", "self.log.2 = true; self.a.pushfq()?; self.i(Instruction::with1(Code::Pop_rm64, gs(FLAGS)))", 1),
 ("red zone overwritten by the guard", X, "Register::RAX))?; self.a.lea(rsp, rsp - 128)?; self.a.pushfq()?;\n", "Register::RAX))?; self.a.lea(rsp, rsp)?; self.a.pushfq()?;\n", 1, ("self.a.popfq()?; self.a.lea(rsp, rsp + 128)?; self.i(Instruction::with2(Code::Mov_r64_rm64, Register::RAX, gs(GPR)))", "self.a.popfq()?; self.i(Instruction::with2(Code::Mov_r64_rm64, Register::RAX, gs(GPR)))")),
 ("half of the result written before the operand is loaded", X, "if !wide { return Ok(t) }", "if true { return Ok(t) }", 1),
 ("borrowed general registers not given back", X, "for (s, r) in std::mem::take(&mut self.gp).into_iter().enumerate() {", "for (s, r) in std::mem::take(&mut self.gp).into_iter().enumerate().skip(1) {", 1),
 ("borrowed vector registers not given back", X, "for r in std::mem::take(&mut self.spilled) {", "for r in std::mem::take(&mut self.spilled).into_iter().skip(1) {", 1),
 ("scratch registers not restored before a software instruction", X, "or_default() += 1; g.restore_free()?; if dispatch", "or_default() += 1; if dispatch", 1),
 ("scratch registers not saved after a software instruction", X, "else { g.same(i)? } g.save_free()?; if ins.get", "else { g.same(i)? } if ins.get", 1),
 ("scratch registers not saved after a call", X, "g.same(i)?; g.save_free()?; let lv", "g.same(i)?; let lv", 1),
 ("128-bit result keeps bits 128..255", X, "let narrow = i.op0_register().is_xmm();", "let narrow = false;", 1),
 ("masked 128-bit merge keeps bits 128..255", X, "return if narrow {", "return if false {", 1),
 ("gather leaves its mask set", X, "self.i(Instruction::with2(Mov_rm64_imm32, gs(K + 8 * k as i64), 0)).map(|_| true)", "Ok(true)", 1),
 ("slow path of a lowering forgets what it borrowed", X, "self.save_free()?; self.reborrow(&keep)?;", "let _ = &keep; self.save_free()?;", 1),
 ("model: slots not marked valid", S, "b[V as usize..][..32].fill(1);", "", 1),
 ("model: masks not written back", S, "for n in 0..8 { w(K + 8 * n as i64, c.k[n]) }", "", 1),
 ("model: flags not written back", S, " w(S_FLAGS, c.rflags);", "", 1),
 ("model: validity ignored for zmm0-15", S, "if b[V as usize + n] != 0 { c.z[n][32..].copy_from_slice(&b[UP as usize + 32 * n..][..32]) } else { c.z[n][32..].fill(0) }", "c.z[n][32..].copy_from_slice(&b[UP as usize + 32 * n..][..32]);", 1),
 ("model: rax not taken from its slot", S, '"mov gs:[{REC}], rax", "mov rax, gs:[{RAX}]",', '"mov gs:[{REC}], rax",', 1),
 ("model: MXCSR not restored", S, '"vldmxcsr dword ptr gs:[{MX}]; mov rax', '"mov rax', 1),
]
def main():
    repo, work = sys.argv[1], sys.argv[2]; part = sys.argv[3] if len(sys.argv) > 3 else ""; most = sys.argv[4] if len(sys.argv) > 4 else "40000"; src = work + "/src-copy"; os.makedirs(work, exist_ok=True)
    env = dict(os.environ, CARGO_TARGET_DIR=work + "/target", PATH=os.path.expanduser("~/.cargo/bin:") + os.environ["PATH"], SEQ_FIRST="1", SEQ_STOP="0"); exe = work + "/target/x86_64-unknown-linux-musl/release/seqtest"; alive = 0
    for name, file, old, new, count, *more in M:
        if part not in name: continue
        shutil.copytree(repo, src, dirs_exist_ok=True, ignore=shutil.ignore_patterns(".git", "target")); p = src + "/" + file; t = open(p).read(); subs = [(old, new)] + list(more)
        for a, b in subs:
            if t.count(a) != count: print(f"STALE  {name}: text occurs {t.count(a)} times"); break
            t = t.replace(a, b)
        else:
            open(p, "w").write(t); r = subprocess.run(["nice", "-n", "15", "cargo", "build", "--release", "-j3", "--target", "x86_64-unknown-linux-musl", "--bin", "seqtest"], cwd=src, env=env, capture_output=True, text=True)
            if r.returncode: print(f"NOBUILD {name}: " + "".join(re.findall(r"^error.*\n(?:.*\n){4}", r.stderr, re.M)[:1])); continue
            t0 = time.time(); r = subprocess.run(["nice", "-n", "15", exe, "77", most], cwd=src, env=env, capture_output=True, text=True); m = re.search(r"caught after (\d+) programs: (.*)", r.stdout)
            if m: print(f"{int(m[1]):7}  {name}  [{m[2][:110]}]", flush=True)
            elif r.returncode: print(f"  crash  {name}  [exit {r.returncode}: {(r.stderr or r.stdout)[-120:].strip()}]", flush=True)
            else: alive += 1; print(f"SURVIVED {name} after {most} programs", flush=True)
    print(f"{alive} survived")
main()
