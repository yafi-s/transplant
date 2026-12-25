#!/usr/bin/env python3
"""Does seqtest have teeth? Put one deliberate bug at a time into a copy of the translator and count the random programs until it is caught.
usage: mutants.py REPO WORKDIR [NAME-PART] [MAX-PROGRAMS] [SHARD/SHARDS]      (WORKDIR gets a copy of the sources and its own target directory)"""
import os, re, shutil, subprocess, sys, time
X, S, O, A = "src/xlate.rs", "src/soft.rs", "src/opt.rs", "src/xlate/approx.rs"
M = [
 # name, file, text, replacement, occurrences
 ("pack: validity byte only for non-zero upper halves (2f869dd)", X, "b[V as usize..][..32].fill(1); for n in 0..8 {", "for n in 0..32 { b[V as usize + n] = (z[n][32..] != [0; 32]) as u8 } for n in 0..8 {", 1),
 ("pack: LOW not written", X, "b[LOW as usize + n * 32..][..32].copy_from_slice(&z[n][..32]); b[SPILL", "b[SPILL", 1),
 ("unpack: validity ignored for zmm16-31", X, "if b[V as usize + n] == 0 { z[n][32..].fill(0) } } for n in 0..8 { k[n]", "} for n in 0..8 { k[n]", 1),
 ("guard does not mark what it has settled", X, "self.valid(set, 1)?; // the slots", "// the slots", 1),
 ("side entry: assumed-valid registers not guarded", X, "g.guard(live | valid, Some(free))?", "g.guard(live, Some(free))?", 1),
 ("side entry: settled registers not guarded", X, "(i.ip(), live[j] | exact[j])", "(i.ip(), live[j])", 1),
 ("known-zero survives a place where code is entered", X, "if foreign(ins[j].code()) { (b, c) = (0, 0) }", "", 1),
 ("known-one survives a call", X, "if is_call(*p) { (live_out[*p] | both, 0, 0) }", "if is_call(*p) { (k1[*p] | live_out[*p] | both, 0, 0) }", 1),
 ("known-zero survives a call", X, "if is_call(*p) { (live_out[*p] | both, 0, 0) }", "if is_call(*p) { (live_out[*p] | both, k0[*p], m0[*p]) }", 1),
 ("an SSE write counts as settling the upper half", X, "fx[j].sse |= m; fx[j].rd |= m }", "fx[j].sse |= m }", 1, ("a &= exact[*p] | f.wr | f.clr;", "a &= exact[*p] | f.wr | f.clr | f.sse;"), ("& !(exact[j] | f.wr | f.clr) }", "& !(exact[j] | f.wr | f.clr | f.sse) }")),
 ("leaving right after a call: LOW taken anew", X, "let after = if is_call(j) { 0 } else {", "let after = if false { 0 } else {", 1),
 ("SSE write does not dirty LOW", X, "d |= dirty[*p] | f.wr | f.clr | f.sse }", "d |= dirty[*p] | f.wr | f.clr }", 1),
 ("supervisor told that everything is settled", X, "next, exact: exact[j], ", "next, exact: 0xffff, ", 2),
 ("supervisor told that nothing is settled", X, "next, exact: exact[j], ", "next, exact: 0, ", 2),
 ("registers written on some paths not settled at entry", X, "g.guard(live[ei] | both, None)?", "g.guard(live[ei], None)?", 1),
 ("registers written on some paths not settled after a call", X, "let lv = live_out[j] | both;", "let lv = live_out[j];", 1),
 ("no guard at function entry", X, "g.guard(live[ei] | both, None)?", "", 1),
 ("no guard after a call", X, "g.guard(lv, None)?;", "let _ = lv;", 1),
 ("LOW not taken before return", X, "FlowControl::Return => { g.restore_free()?; g.lows(maybe)?;", "FlowControl::Return => { g.restore_free()?;", 1),
 ("LOW not taken before a call", X, "FlowControl::Call | FlowControl::IndirectCall => { g.restore_free()?; g.lows(maybe)?;", "FlowControl::Call | FlowControl::IndirectCall => { g.restore_free()?;", 1),
 ("LOW not taken before an indirect jump", X, "FlowControl::IndirectBranch => { g.restore_free()?; g.lows(maybe)?;", "FlowControl::IndirectBranch => { g.restore_free()?;", 1),
 ("LOW not taken at a conditional jump out", X, "g.restore_free()?; g.lows(m)?; g.a.jmp(t)?", "let _ = m; g.restore_free()?; g.a.jmp(t)?", 1),
 ("LOW taken before scratch registers are restored", X, "FlowControl::Return => { g.restore_free()?; g.lows(maybe)?;", "FlowControl::Return => { g.lows(maybe)?; g.restore_free()?;", 1),
 ("LOW taken for every register written anywhere", X, "let maybe = dirty[j] & !k0[j];", "let maybe = fx.iter().fold(0, |a, f| a | f.wr | f.sse) & 0xffff & !k0[j];", 1),
 ("cleared upper half: slot not zeroed", X, "g.clear(f.clr & live_out[j])?;", "", 1),
 ("cleared upper half: byte not cleared", X, "g.valid(f.clr & !m0[j] & note[j], 0)?;", "", 1),
 ("written upper half: byte not set", X, "g.valid(f.wr & !k1[j] & note[j], 1)?;", "", 1),
 ("byte not written although a memory access may fault first", X, "| FlowControl::UnconditionalBranch) || reach[j];", "| FlowControl::UnconditionalBranch) || reach[j] && false;", 1),
 ("byte not written although the model looks at it", X, "let watches = |j: usize| slow.contains_key(&j) ||", "let watches = |j: usize|", 1),
 ("LOW not taken right after a change", X, "g.clear(f.clr & live_out[j])?; g.lows(now)?;", "g.clear(f.clr & live_out[j])?; let _ = now;", 1),
 ("LOW not taken right after the model changed a register", X, "g.mark(mark::LOAD)?; g.lows(now)?; if ins.get", "g.mark(mark::LOAD)?; if ins.get", 1),
 ("vzeroupper forgets the registers in use here", O, "for r in &free { out.push(Instruction::with2(Code::VEX_Vmovdqu_xmmm128_xmm", "for r in &free[..0] { out.push(Instruction::with2(Code::VEX_Vmovdqu_xmmm128_xmm", 1),
 ("original address kept on copied instructions", X, "let mut i = *i; i.set_ip(0); self.a.add_instruction(i)", "self.a.add_instruction(*i)", 1),
 ("guard compares its scratch register with itself", O, "if i.code() == Code::VEX_Vpcmpeqb_ymm_ymm_ymmm256 && i.op2_kind()", "if false && i.op2_kind()", 1),
 ("side entry: guard reads registers that were saved before", X, "if n == t || saved.contains(&n) {", "if n == t && own.is_none() {", 1),
 ("guard compares only 128 bits", X, "Code::VEX_Vpmovmskb_r32_ymm, Register::EAX, y(t)))?; self.a.cmp(eax, -1)?", "Code::VEX_Vpmovmskb_r32_xmm, Register::EAX, x(t)))?; self.a.cmp(eax, 0xffff)?", 1),
 ("guard does not restore the flags", X, "self.a.popfq()?; self.a.lea(rsp, rsp + 128)?; self.i(Instruction::with2(Code::Mov_r64_rm64, Register::RAX, gs(GPR)))", "self.a.lea(rsp, rsp + 136)?; self.i(Instruction::with2(Code::Mov_r64_rm64, Register::RAX, gs(GPR)))", 1),
 ("resume after a rewind skips the way out", X, "match leave.get(&j) { Some(l) => find(l), None =>", "match leave.get(&j) { Some(_) if false => 0, _ =>", 1),
 ("resume after a rewind repeats the instruction", X, "marks.get(j + 1).map_or(end, |m| find(&m.1))", "find(&marks[j].1)", 1),
 ("rewind: flags not recovered", X, "if self.flags { c.rflags", "if false { c.rflags", 1),
 ("rewind: general registers not recovered", X, "for (n, g) in self.gpr.iter().enumerate() { c.gpr", "for (n, g) in self.gpr.iter().enumerate().skip(9) { c.gpr", 1),
 ("rewind: borrowed vector registers not recovered", X, "for v in self.free.iter().chain(&self.vec) {", "for v in self.free.iter() {", 1),
 ("rewind: scratch registers not recovered", X, "for v in self.free.iter().chain(&self.vec) {", "for v in self.vec.iter() {", 1),
 ("rsp moved while a lowering stores to memory", X, "self.i(Instruction::with1(Code::Pop_rm64, gs(FLAGS)))?; self.a.lea(rsp, rsp + 128) }", "self.i(Instruction::with1(Code::Pop_rm64, gs(FLAGS)))?; Ok(()) } // ", 1, ("fn restore_flags(&mut self) -> E { self.a.lea(rsp, rsp - 128)?;", "fn restore_flags(&mut self) -> E {")),
 ("red zone overwritten when flags are saved", X, "self.log.1 = true; self.a.lea(rsp, rsp - 128)?; self.a.pushfq()?; self.i(Instruction::with1(Code::Pop_rm64, gs(FLAGS)))?; self.a.lea(rsp, rsp + 128)", "self.log.1 = true; self.a.pushfq()?; self.i(Instruction::with1(Code::Pop_rm64, gs(FLAGS)))", 1),
 ("red zone overwritten by the guard", X, "Register::RAX))?; self.a.lea(rsp, rsp - 128)?; self.a.pushfq()?;\n", "Register::RAX))?; self.a.pushfq()?;\n", 1, ("self.a.popfq()?; self.a.lea(rsp, rsp + 128)?; self.i(Instruction::with2(Code::Mov_r64_rm64, Register::RAX, gs(GPR)))", "self.a.popfq()?; self.i(Instruction::with2(Code::Mov_r64_rm64, Register::RAX, gs(GPR)))")),
 ("half of the result written before the operand is loaded", X, "if !wide { return Ok(t) }", "if true { return Ok(t) }", 1),
 ("borrowed general registers not given back", X, "for (s, r) in std::mem::take(&mut self.gp).into_iter().enumerate() {", "for (s, r) in std::mem::take(&mut self.gp).into_iter().enumerate().skip(1) {", 1),
 ("borrowed vector registers not given back", O, "if !vec.is_empty() { for r in &vec { out.push(fill(*r)) } }", "if !vec.is_empty() { for r in &vec[1..] { out.push(fill(*r)) } }", 1),
 ("scratch registers not restored before a software instruction", X, "or_default() += 1; g.restore_free()?; if dispatch", "or_default() += 1; if dispatch", 1),
 ("registers in use not saved after a software instruction", X, "else { g.same(i)? } g.save_free()?; g.mark(mark::LOAD)?;", "else { g.same(i)? } g.mark(mark::LOAD)?;", 1),
 ("landing: registers in use not saved", X, "landing.push((i.next_ip(), l)); g.save_free()?;", "landing.push((i.next_ip(), l));", 1),
 ("landing: homes not loaded", X, "g.guard(lv, None)?; g.mark(mark::LOAD)? } }", "g.guard(lv, None)?; } }", 1),
 ("landing: leads to the call instead of behind it", X, "out.returns = landing.iter().map(|(a, l)| (*a, find(l))).collect();", "out.returns = landing.iter().map(|(a, _)| (*a, out.entry)).collect();", 1),
 ("call made by the translation: its return address is on the stack", X, "g.a.jmp(i.ip())?; if back_in", "g.same(i)?; if back_in", 1),
 # where jumps may stand
 ("room: branch targets", X, "if t != 0 { targets.insert(t); }", "let _ = t;", 1),
 ("room: endbr64", X, "if i.mnemonic() == Mnemonic::Endbr64 { targets.insert(i.ip()); }", "", 1),
 ("room: places calls return to", X, "targets.extend([i.ip(), i.next_ip()]);", "targets.insert(i.ip());", 1),
 ("room: calls themselves, behind the start", X, "targets.extend([i.ip(), i.next_ip()]);", "targets.insert(i.next_ip());", 1),
 ("room: calls themselves, at the start", X, "calls.insert(i.ip()); }", "}", 1),
 ("room: addresses taken in the code", X, "targets.insert(i.ip_rel_memory_address());", "", 1),
 ("room: jump tables", X, "if self.table || !plain {", "if !plain {", 1),
 ("room: code behind an instruction that does not fall through", X, "if self.table || !plain {", "if self.table {", 1),
 ("room: targets of code elsewhere", X, "others.iter().copied().collect();", "others.iter().copied().take(0).collect();", 1),
 ("room: branches of code elsewhere are not collected", X, "if t != 0 { v.push(t) }", "let _ = t;", 1),
 ("room: the rest of a function that is translated in pieces", X, "for i in ins.iter().chain(rest) {", "let _ = rest; for i in ins {", 1),
 ("room: the last overwritten byte", X, "self.targets.range(at + 1..at + 5)", "self.targets.range(at + 1..at + 4)", 1),
 ("jumps may overlap each other", X, "jumps.range(at.saturating_sub(4)..at + 5).any(|j| *j.0 != at)", "{ let _ = (jumps, at); false }", 1),
 ("uncover: nothing taken out", X, "jumps.range(ip.saturating_sub(4)..ip).map(|x| *x.0).collect()", "{ let _ = (jumps, ip); vec![] }", 1),
 ("uncover: jumps four bytes before are missed", X, "jumps.range(ip.saturating_sub(4)..ip)", "jumps.range(ip.saturating_sub(3)..ip)", 1),
 ("128-bit result keeps bits 128..255", X, "let narrow = i.op0_register().is_xmm();", "let narrow = false;", 1),
 ("masked 128-bit merge keeps bits 128..255", X, "return if narrow {", "return if false {", 1),
 ("gather leaves its mask set", X, "self.i(Instruction::with2(Mov_rm64_imm32, gs(K + 8 * k as i64), 0)).map(|_| true)", "Ok(true)", 1),
 ("slow path of a lowering forgets the general registers it borrowed", X, "self.reborrow(&keep)?;", "let _ = &keep;", 1),
 ("model: slots not marked valid", S, "b[V as usize..][..32].fill(1);", "", 1),
 ("model: masks not written back", S, "for n in 0..8 { w(K + 8 * n as i64, c.k[n]) }", "", 1),
 ("model: flags not written back", S, " w(S_FLAGS, c.rflags);", "", 1),
 ("model: validity ignored for zmm0-15", S, "if b[V as usize + n] != 0 { c.z[n][32..].copy_from_slice(&b[UP as usize + 32 * n..][..32]) } else { c.z[n][32..].fill(0) }", "c.z[n][32..].copy_from_slice(&b[UP as usize + 32 * n..][..32]);", 1),
 ("model: rax not taken from its slot", S, '"transplant_soft_entry:",\n    "mov gs:[{REC}], rax", "mov rax, gs:[{RAX}]",', '"transplant_soft_entry:",\n    "mov gs:[{REC}], rax", "mov rax, gs:[{RAX}]; mov rax, gs:[{REC}]",', 1),
 # the second pass, opt.rs
 ("home not stored when leaving", O, "for h in homes.iter().filter(|h| h.written) { out.push(st(h.slot, h.reg as usize)) }", "for h in homes.iter().filter(|h| h.written).skip(1) { out.push(st(h.slot, h.reg as usize)) }", 1),
 ("home not loaded when entering", O, "{ for h in &homes { out.push(ld(h.reg as usize, h.slot)) }", "{ for h in homes.iter().skip(1) { out.push(ld(h.reg as usize, h.slot)) }", 1),
 ("home not loaded by a side entry", X, "for h in homes { g.ld(y(h.reg as usize), gs(h.slot))? }", "for h in homes.iter().skip(1) { g.ld(y(h.reg as usize), gs(h.slot))? }", 1),
 ("home not marked written", O, "written: written.contains(s) }", "written: written.contains(s) && k > 0 }", 1),
 ("partial write of a slot does not reach its home", O, "if write { o.push(ld(r, s)) }", "", 1),
 ("partial read of a slot sees the old slot", O, "o.push(a); o.push(b);", "o.push(b); let _ = a;", 1),
 ("home written while a lowering is outside", O, "Some(mark::LEAVE | mark::OUT | mark::CLEARING) => inside = false, _ => {} }\n        let h", "Some(mark::LEAVE | mark::CLEARING) => inside = false, _ => {} }\n        let h", 1),
 ("copy removed although its source changes later", O, "if u.w >> s & 1 != 0 { dead = true }", "", 1),
 ("copy removed although the copy is written in place", O, "if dead || t == Some((v, true)) {", "if dead {", 1),
 ("result written early across an access that may fault", O, "if (c + 1..k).any(|l| ops[l].faults) { k += 1; continue }", "let _ = c;", 1),
 ("destination read between result and copy", O, "if u.w >> d & 1 != 0 || (u.r >> d & 1 != 0 && !begins) {", "if u.w >> d & 1 != 0 {", 1),
 ("destination written between result and copy", O, "if u.w >> d & 1 != 0 || (u.r >> d & 1 != 0 && !begins) {", "if u.r >> d & 1 != 0 && !begins {", 1),
 ("result still wanted after the copy", O, "if wanted(&ops[k + 1..], v) { k += 1; continue }\n", "\n", 1),
 ("scratch registers share a number while both are needed", O, "if over == Some(v) || !wanted(&ops[l + 1..], v) {", "if over == Some(v) || !wanted(&ops[(l + 2).min(ops.len())..], v) {", 1),
 ("gather: destination and index share a number", O, "if spread { after |= 1 << k }", "if false { after |= 1 << k }", 1),
 ("fewer registers saved than used", O, "let mut free: Vec<usize> = temps[..most].to_vec();", "let mut free: Vec<usize> = temps[..most.saturating_sub(1)].to_vec();", 1),
 ("registers with homes not saved", O, "free.extend(homes.iter().map(|h| h.reg as usize));", "free.extend(homes.iter().skip(1).map(|h| h.reg as usize));", 1),
 ("borrowed register saved in the wrong place", O, "if k == 1 && !vec.is_empty() { for r in &vec { out.push(spill(*r)) } }", "if k == 1 && !vec.is_empty() { for r in &vec { out.push(st(SPILL + 32 * (*r as i64 ^ 1), *r as usize)) } }", 1),
 ("borrowed registers not noted for the rewind", O, "segments.push(Segment { first: out.len(), ins, clean: false, vec: v8.clone() })", "segments.push(Segment { first: out.len(), ins, clean: false, vec: vec![] })", 1),
 ("lowering that goes outside does not return borrowed registers", O, "for r in free.iter().chain(if m == mark::OUT { &vec[..] } else { &[] })", "for r in free.iter()", 1),
 ("outside begins before the registers are restored", O, "out.push(fill(*r)) } turn(&out, &mut segments, true); clean = true }", "out.push(fill(*r)) } let n = out.len() - 1; turn(&out, &mut segments, true); if let Some(s) = segments.last_mut().filter(|_| real) { s.first = n } clean = true }", 1),
 ("outside noted as inside", O, "turn(&out, &mut segments, true); clean = true }", "clean = true }", 1),
 ("inside noted as outside", O, "if clean { turn(&out, &mut segments, false); clean = false }", "if false { turn(&out, &mut segments, false); clean = false }", 1),
 ("rewind: homes not taken from the registers", X, "for h in self.homes.iter() { let v: [u8; 32]", "for h in self.homes.iter().skip(1) { let v: [u8; 32]", 1),
 ("rewind: home taken although the upper half is marked zero", X, "if k == 0 || b[V as usize + n] != 0 {", "if true {", 1),
 ("continuing inside: registers with homes not filled", X, "let old = c.z.clone(); for h in self.homes.iter() {", "let old = c.z.clone(); for h in self.homes.iter().skip(1) {", 1),
 ("vzeroupper: homes not stored before", O, "if matches!(m, mark::LEAVE | mark::OUT | mark::CLEARING) { for h", "if matches!(m, mark::LEAVE | mark::OUT) { for h", 1),
 ("vzeroupper: homes not loaded after", O, "if matches!(m, mark::LOAD | mark::BACK | mark::CLEARED) { for h", "if matches!(m, mark::LOAD | mark::BACK) { for h", 1),
 ("constants taken for memory that never faults, and everything else too", O, "if i.segment_prefix() == Register::GS { return false } !(", "return false; #[allow(unreachable_code)] !(", 1),
 # exception flags
 ("masked arithmetic computes on masked-off elements", X, "let calm = masked && raises(m);", "let calm = false;", 1),
 ("masked division divides by zero in masked-off elements", X, "let one = matches!(m, Vdivps | Vdivpd).then_some(es);", "let one: Option<usize> = None;", 1),
 ("masked comparison looks at masked-off elements", X, "self.calm(t[0], t[4], a, None)?; self.calm(t[1], t[4], b, None)?; (t[0], t[1])", "(a, b)", 1),
 ("{sae} leaves flags behind", X, "if r && quiet { self.i(Instruction::with1(Code::VEX_Vldmxcsr_m32, gs(BUF + 168)))? }", "", 1),
 ("rewind: flags of the abandoned attempt stay", X, "if self.mx { c.mxcsr", "if false { c.mxcsr", 1),
 ("general register borrowed after a load that may fault", X, "let join = halves == 2 && es < 8; let g0 = self.gpr(i)?; let g1 = if halves == 2 && !join { self.gpr(i)? } else { g0 }; let bits_in = x(self.take(i, 1)?[0].number()); let t = if fp { self.take_early(i, 5, None)? } else { self.take(i, 4)? };", "let t = if fp { self.take_early(i, 5, None)? } else { self.take(i, 4)? }; let join = halves == 2 && es < 8; let g0 = self.gpr(i)?; let g1 = if halves == 2 && !join { self.gpr(i)? } else { g0 }; let bits_in = x(self.take(i, 1)?[0].number());", 1),
 ("widening: first half computed before the second is loaded", X, "if i.op1_kind() == OpKind::Memory && halves == 2 && raises(m) {", "if false {", 1),
 ("model: flags raised in the program are lost", S, "b[S_MXCSR as usize..][..4].copy_from_slice(&c.mxcsr.to_le_bytes());", "", 1),
 ("model: MXCSR not restored", S, '"vldmxcsr dword ptr gs:[{MX}]; mov rax', '"mov rax', 1),
 # the approximations of another vendor
 ("approx: this CPU's own instruction is left in place", X, "if !foreign(i.code()) { let z", "if !crate::needs_avx512(i.code()) { let z", 1),
 ("approx: table of the other kind", A, "crate::approx::table(root)", "crate::approx::table(!root)", 1),
 ("approx: tiny results computed", A, "0x7e7f_ffff", "0x7f7f_ffff", 1),
 ("approx: infinities and NaNs computed", A, "if root { 0x7f7f_ffff }", "if root { 0x7fff_ffff }", 1),
 ("approx: zeros and denormals computed", A, "self.i3(or, bad, bad, all)?;", "", 1),
 ("approx: parity of the exponent wrong way round", A, "self.i3(add, idx, src, m)?; 24 }", "let _ = m; self.i(Instruction::with2(pick(VEX_Vmovdqa_xmm_xmmm128, VEX_Vmovdqa_ymm_ymmm256), idx, src))?; 24 }", 1),
 ("approx: sign of a reciprocal lost", A, "self.i3(or, val, val, src)? }", "}", 1),
 ("approx: old scalar form clears the rest", A, "self.i(Instruction::with3(Code::Insertps_xmm_xmmm32_imm8, x(d), gs(BUF), 0u32))? }", "self.a.add_instruction(m)? }", 1),
 ("approx: scalar takes the rest from the destination", A, "dx, x(i.op1_register().number()), vx)", "dx, dx, vx)", 1),
 ("approx: scalar loads sixteen bytes", A, "(true, Some(m)) => Instruction::with2(VEX_Vbroadcastss_xmm_m32, src, m)", "(true, Some(m)) => Instruction::with2(VEX_Vmovdqu_xmm_xmmm128, src, m)", 1),
 ("approx: borrowed registers not returned for the model", A, "self.asked = true; self.unborrow()?;", "self.asked = true;", 1),
]
# These change the text but nothing a program can observe. A survivor that is not listed here means that the test has a hole.
HARMLESS = {
 "(unmodified)": "this is the translator as it is",
 "destination read between result and copy": "no lowering reads the destination there, except fma, which reads it before it writes",
 "destination written between result and copy": "no lowering writes the destination twice",
 "partial write of a slot does not reach its home": "slots are only written whole between LOAD and LEAVE",
 "registers in use not saved after a software instruction": "their own values are still in the area from before it",
 "inside noted as outside": "nothing behind LOAD in the same piece accesses the program's memory",
 "copy removed although the copy is written in place": "the next test in the same loop refuses that too",
 "home written while a lowering is outside": "between OUT and BACK no slot is touched",
 "outside begins before the registers are restored": "one instruction early: a load from the area, which cannot fault. It would matter if the supervisor recovered a thread stopped at an arbitrary place",
 "room: places calls return to": "whatever covers such a place covers the end of the call before it, which is refused already",
 "slow path of a lowering forgets the general registers it borrowed": "the saved values are still in the area",
 "gather: destination and index share a number": "a gather also reads its destination, so that has its number before the index is given up",
}
def main():
    repo, work = sys.argv[1], sys.argv[2]; part = sys.argv[3] if len(sys.argv) > 3 else ""; most = sys.argv[4] if len(sys.argv) > 4 else "40000"; src = work + "/src-copy"; os.makedirs(work, exist_ok=True)
    env = dict(os.environ, CARGO_TARGET_DIR=work + "/target", PATH=os.path.expanduser("~/.cargo/bin:") + os.environ["PATH"], SEQ_FIRST="1", SEQ_STOP="0"); exe = work + "/target/x86_64-unknown-linux-musl/release/seqtest"; alive = 0; k, n = map(int, (sys.argv[5] if len(sys.argv) > 5 else "0/1").split("/"))
    # The first one changes nothing. If that is "caught", so is everything after it, for the wrong reason.
    for at, (name, file, old, new, count, *more) in enumerate([("(unmodified)", X, "use area::*;\n", "use area::*;\n", 1)] + M):
        if part not in name or at % n != k: continue
        shutil.copytree(repo, src, dirs_exist_ok=True, ignore=shutil.ignore_patterns(".git", "target")); [os.utime(src + "/" + q) for q in (X, S, O, A)]; p = src + "/" + file; t = open(p).read(); subs = [(old, new)] + list(more)
        for a, b in subs:
            if t.count(a) != count: print(f"STALE  {name}: text occurs {t.count(a)} times"); break
            t = t.replace(a, b)
        else:
            open(p, "w").write(t); r = subprocess.run(["nice", "-n", "15", "cargo", "build", "--release", "-j3", "--target", "x86_64-unknown-linux-musl", "--bin", "seqtest"], cwd=src, env=env, capture_output=True, text=True)
            if r.returncode: print(f"NOBUILD {name}: " + "".join(re.findall(r"^error.*\n(?:.*\n){4}", r.stderr, re.M)[:1])); continue
            t0 = time.time(); r = subprocess.run(["nice", "-n", "15", exe, "77", most], cwd=src, env=env, capture_output=True, text=True); m = re.search(r"caught after (\d+) programs: (.*)", r.stdout)
            if m: print(f"{int(m[1]):7}  {name}  [{m[2][:110]}]", flush=True)
            elif r.returncode: print(f"  crash  {name}  [exit {r.returncode}: {(r.stderr or r.stdout)[-120:].strip()}]", flush=True)
            elif name in HARMLESS: print(f"  equal  {name}  [{HARMLESS[name]}]", flush=True)
            else: alive += 1; print(f"SURVIVED {name} after {most} programs", flush=True)
    print(f"{alive} survived")
main()
