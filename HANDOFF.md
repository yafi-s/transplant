# Where this stands (2026-12-25, about 04:15)

`main` on GitHub is f622d90, the last version whose results are in README. Newer work, newest first: `dev/next` (the candidate), `dev/rc` (3a82c9e, pinned for an evaluation run),
`dev/lower` (tests), `dev/forms` (more instructions), `dev/eval` (evaluation).

**New since f622d90, all on dev/next**
- Two reviews (13 and 14 confirmed faults, nearly all in the supervisor) are fixed: hangs when a process ends or calls execve during a translation, two threads on one breakpoint, dying
  children, stale cache, libraries that replace each other, extensions of AVX-512 a CPU lacks, zombies in a snapshot, division errors and `ud2`, frames left by longjmp, ...
- Signal handlers see the program's own address and registers: `come_out`, `go_in`, `boundary` in src/trace.rs, the records `ones`, `zeros`, `vague` in src/xlate.rs.
- Signal frames written on another CPU (even two Intel models differ), and signals that CRIU lets through before we are attached: `old_frame`, `own_frame`, `interrupted`.
- A crash of real PyTorch snapshots: the thread through which work was done after the restore had an area but gs = 0 (`equip`).

**Proof so far**
- Random test with the walk through all instruction boundaries: run 51767142646, 1,055,274 programs, 6.3 million boundaries, 0 failures (code of 3a82c9e without its last two fixes).
- torch_tf from AMD to Intel, told nothing: 30 of 30, plain CRIU 0 of 30 (run 51752251449, f622d90).
- Locally: 3 torch_tf and 3 in_handler snapshots of run 51749962414 go on like the original.

- dev/next (7fe8fa6 and older) on GitHub: `arrive` 51767985558, `vendor` 51767985688 green. `bench` 51768067536 on two EPYC 7763: 1.02 times the AVX2 build, 1.16 to 1.17 times an unrolled one.

**Stopped by the usage limit at this point.** The local branch dev/rc (pushed as `dev/merged`) is dev/next plus the tests of dev/lower. Look at first, in this order:
- eval runs 51766654791 (in_handler, regs_vex, java) and 51767913151 (all snapshots of 51749962414), both with 3a82c9e: counts per direction.
- dev/lower: seqtest 51768256547 (walk with the new rule for `vague`; was 14.1 percent), arrive 51768490452 (red: find out which test and which commit it built), arrive 51768314914
  (`pending_signal`, frozen with AVX-512 and woken without), mutants 51768378258 (five mutants for `begin` and `dress`).
- dev/forms: 51768500078. Merge it only if green.
- The review of the new signal, record and wake code was cut off before any report: run wf_3fc56e09-b41, script transplant-rc-review. Nothing it found is known yet.
- Helpers can go on where they were: tests a19763d5733389f3f, evaluation abf450cd934256e12, instructions a8bd100cd5bfb6e70.

**Then**
1. dev/next: `arrive`, `vendor`, `native`, seqtest with the walk green. Merge dev/lower (tests) and dev/forms if it is ready.
2. Name a commit. Full registered run: `eval/full.py` on dev/eval, about 3 hours, nothing else in the queue. It needs .github/workflows/eval.yml on main for the SDE step.
3. Intel SDE: the owner has agreed (2026-12-25). Start it by hand: `gh workflow run eval.yml --ref dev/eval -f sde=true -f request=sde`, after the number of the full run is in eval/requests/sde.json.
4. `eval/generate.py` writes RESULTS.md and paper/eval-numbers.tex. The paper's text is corrected; red values are missing or old. Then README.
5. Mutants (workflow `mutants`, by hand) when the queue is free; tests/MUTANTS.md.

**Not proven, or known to be weak:** upper halves changed by code outside translated functions are followed by evidence only; every machine without AVX-512 so far was an EPYC 7763; whole programs
run between 0.3 and 99 percent of native speed; do not quote Dr.avx runs before the one with the freezer.
