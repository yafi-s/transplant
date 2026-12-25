# Where this stands (2026-12-25, about 11:15 CST)

**Published on `main`:** version 18f6a0c and its registered evaluation (runs 51795011144, 51797554668, 51800569157, 51806956217): 156 of 156 snapshots of 26 real programs right,
24 of 24 of constructed ones, second wakes the same, CRIU alone 0; 0.50 of the speed of a fresh start. Details: `eval/RESULTS.md`.

**Frozen for a second registered evaluation:** de3feb8 (`dev/next`). About 0.75 to 0.8 of a fresh start on a Ryzen 7 5800X. New in it:
- `src/redispatch.rs`: glibc's choosers are asked again with the CPU features of this machine. `memcmp` is left out on purpose, `strstr` may be another version than a fresh start uses.
- Generated code is compared only as far as it can run before the next comparison (`comparisons` in src/xlate.rs); entry and comparison no longer touch the flags.
- Borrowed registers stay borrowed over neighbouring instructions (src/opt.rs); translations for vgf2p8affineqb, vpshufbitqmb, vrcp14, vrsqrt14, vpcompress and others.
- The search for approximate instructions works in blocks on several threads (4 to 5 times faster); short waits do not sleep.

Its suites. Green: seqtest 51816269048 (1,056,485 programs), hwtest 51816272041, approx 51816432877, native 51816429926, arrive and vendor 51816947499 (really run on two machines
without AVX-512; the job is called `older` but tested the branch itself). Red: frozen 51816427405, only because `strstr` is not the version a fresh start uses; every result was right.
All ran on `dev/lower`, whose src/ differs from de3feb8 only in src/bin/seqtest.rs. Careful: a green arrive or frozen run shows nothing if every machine it got had AVX-512.

**Running**
- The second registered evaluation, plan in `eval/PLAN.md` on `dev/eval`. `eval/generate.py second` writes the tables; the paper then uses its numbers and names the first run beside them.
- Intel SDE beside CRIU and transplant: run 51812932929 (owner agreed; none of SDE's files or text may get into the repository or the artifacts).
- Mutants on the frozen code, 185 in three parts, for `tests/MUTANTS.md`.

**Then**
1. `dev/speed` (documents newer than the code) and `dev/lower` (tests) into `main`; README and paper with the second run; `bench` on de3feb8 for the loop numbers.
2. Ideas not done: `memcmp` with exact values for the new CPU (costs xz 13 percent, node 8); AVX512-FP16; a machine without AVX-512 from Intel, which GitHub has not given us once.

**Known limits:** upper halves changed by code outside translated functions are followed by evidence only; a signal with a handler costs about 0.3 to 0.5 ms in a virtual machine; programs that use
`gs`, AMX; see README.
