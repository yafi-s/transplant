# Where this stands (2026-12-25, 13:40 CST)

**`main`:** tool code of de3feb8, with both registered evaluations (`eval/RESULTS.md`), README, paper (`paper/paper.tex`, 7 pages) and the picture of a recorded wake (`demo/`).
- First run, 18f6a0c: 156 of 156 snapshots of 26 real programs right, 0.50 of the speed of a fresh start. Beside it Intel SDE 132 of 156, Dr.avx 5 of 156, CRIU alone 0.
- Second run, de3feb8: 153 of 154, 0.71. The failure is a snapshot that CRIU had damaged (AMX).
- Tests: 1,058,437 random programs without a difference, 185 deliberate bugs (167 caught, 18 without effect), 76 programs for the supervisor (71 seen to fail before a fix).

**`dev/start` (53e9028):** wakes start faster, translation unchanged. Repeated wake of PyTorch training a transformer 667 -> about 310 ms on a Ryzen 7 5800X (144 of them CRIU), bash 74 -> 40.
Its suites run on `dev/lower` (aee7666 and later). When they are green: a third registered run, prepared in `eval/PLAN.md` on `dev/eval`, on the snapshots of the second, with de3feb8 beside it in the same jobs.
Then merge into `main`, start-up numbers into README and paper (`eval/generate.py second` writes \EvalThird... and \EvalStartTable).

**Careful**
- A green arrive or frozen run shows nothing if every machine it got had AVX-512. Look for one without.
- None of Intel SDE's files or text may get into the repository or the artifacts. The owner has agreed to its use (2026-12-25).
- `memcmp` is left out of the library exchange on purpose (its AVX2 version returns other numbers near the end of a page); `strstr` may differ from a fresh program's choice.

**Ideas not done:** exact `memcmp` for this CPU (costs xz 13 percent, node 8); translating the functions of a first wake on several CPUs (34 functions, 16 ms each, for PyTorch); AVX512-FP16; a CPU without
AVX-512 from Intel, which GitHub has not given us once. Tried without gain: aligning small loops; FMA for vpmadd52.

**Known limits:** see README. Upper halves changed by code outside translated functions are followed by evidence only; programs that use `gs`, AMX.
