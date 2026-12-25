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

**Then**
1. dev/next: `arrive`, `vendor`, `native`, seqtest with the walk green. Merge dev/lower (tests) and dev/forms if it is ready.
2. Name a commit. Full registered run: `eval/full.py` on dev/eval, about 3 hours, nothing else in the queue. It needs .github/workflows/eval.yml on main for the SDE step.
3. Intel SDE: the owner has agreed (2026-12-25). Start it by hand: `gh workflow run eval.yml --ref dev/eval -f sde=true -f request=sde`, after the number of the full run is in eval/requests/sde.json.
4. `eval/generate.py` writes RESULTS.md and paper/eval-numbers.tex. The paper's text is corrected; red values are missing or old. Then README.
5. Mutants (workflow `mutants`, by hand) when the queue is free; tests/MUTANTS.md.

**Not proven, or known to be weak:** upper halves changed by code outside translated functions are followed by evidence only; every machine without AVX-512 so far was an EPYC 7763; whole programs
run between 0.3 and 99 percent of native speed; do not quote Dr.avx runs before the one with the freezer.
