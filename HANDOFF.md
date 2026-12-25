# Where this stands (2026-12-25, 01:50)

Stopped by a usage limit. `main` (code: 3597184) builds; the 32 recorded programs, `tests/arrive.sh` (9 programs) and two real snapshots pass locally.

**New since 00:30**
- Second version of functions for calls that find all upper halves empty, and a short vpdpbusd (`Quick`, `bounded` in src/xlate.rs). Loops: 1.01 times native.
- Eight ways of arriving in translated code that went wrong, four of them with silently wrong numbers, are fixed (`tests/arrive.sh`), and so are more than 64 threads.
- Right after the restore, threads go on in the translation of the function they stand in (`Tracer::ahead`). Meant to fix the program `regs_vex`; not measured yet.
- `serialize` is handled: it killed the Java VM when moved from a Xeon 6975P-C to an EPYC. Not measured yet.
- AES, carry-less multiplication, vpmadd52, scatters and more are translated: 1,460 forms, 66 left to the model. OpenSSL was at 0.3 percent before; not measured again.

**Look at first**
1. Random test of 3597184: run 51748949764 (dev/opt). It must be green before anything else. Runs of earlier commits tonight are red for known reasons.
2. `arrive`, `native`, `approx` on main.

**Then**
1. The review of the supervisor, the translator and the model was cut off. Its script: transplant-adversarial-review (run wf_24258568-d42). Only the review of the claims is
   finished: `paper/review-claims.md`. README is corrected; **the paper still contains the wrong statements listed there.**
2. Name a commit, then the full run on dev/eval (30 programs, 180 snapshots, registered; 60 to 90 minutes; no other long workflow meanwhile). It must include AMD to Intel
   with `--cpu-cap=cpu` and without TRANSPLANT_SOURCE, and java, node_json and regs_vex.
3. dev/lower: `tests/MUTANTS.md` with the results of the mutant runs. Open points in trace.rs: another thread may take the address `gap` has chosen; a page of `pun` may
   land behind the heap; signals that arrive during the single step in `old_frame` lose their siginfo; a reused process number in the cache; `rcpps` in libraries loaded after the wake.
4. `../transplant-forms` has uncommitted work of the instructions helper (src/xlate.rs, src/xlate/more.rs, src/bin/hwx.rs, src/bin/seqx.rs).
5. Dr.avx: only a build with GCC 9.4 on ubuntu-22.04 is a fair rival (run 51748540480). Do not quote the earlier 0 of 20 and 0 of 31.
6. Loops with masks: 1.4 to 2.1 times native.

**Waiting for the owner's decision:** Intel SDE as a rival. Its licence has an indemnity clause. It ran once in a cloud trial (51639932555) before anyone noticed; its results
are not used, and it stays off.
