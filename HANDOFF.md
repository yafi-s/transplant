# Where this stands (2026-12-25, evening)

**`main` is the final state of the day:** tool code e36101c, three registered evaluations (`eval/PLAN.md`, `eval/RESULTS.md`, raw records in `eval/records`), README, paper (`paper/paper.tex`, 8 pages,
compiles with tectonic), the picture of a recorded wake (`demo/`).

| | first run, 18f6a0c | second, de3feb8 | third, e36101c, snapshots of the second |
|---|---|---|---|
| real programs right | 156 of 156 | 153 of 154 | 153 of 154 |
| speed against a fresh start | 0.50 | 0.71 | 0.72 |
| median time to the first line, first / later wakes | 0.20 / 0.11 s | 0.17 / 0.15 s | 0.13 / 0.065 s (de3feb8 beside it: 0.18 / 0.15) |

The clock of the first two runs looked every 50 ms; compare versions only within the third. The one failure is a snapshot that CRIU had damaged (AMX). Beside the first run: Intel SDE 132 of 156, Dr.avx 5, CRIU alone 0.

**Tests:** 1,058,495 random programs (run 51837574255), 185 deliberate bugs with none surviving unexplained (`tests/MUTANTS.md`), 76 programs for the supervisor, all 60 of `arrive.sh` 24 times under load
(4,320 of 4,320, run 51846802459). de3feb8 has four races in the supervisor that only show under heavy load; they are fixed in e36101c.

**Branches:** `dev/start` = main; `dev/lower` tests; `dev/eval` evaluation; `dev/speed`, `dev/next`, `dev/forms` are older. Nothing is running.

**Careful**
- `arrive` is only worth something if a machine without AVX-512 took part (job `enough`) and with `commit=here`. For `frozen` read the logs.
- None of Intel SDE's files or text may get into the repository or the artifacts. The owner has agreed to its use (2026-12-25).
- `memcmp` is left out of the library exchange on purpose (its AVX2 version returns other numbers near the end of a page); `strstr` may differ from a fresh program's choice.

**Ideas not done:** exact `memcmp` for this CPU (costs xz 13 percent, node 8); translating the functions of a first wake on several CPUs (34 functions, 16 ms each, for PyTorch); PyTorch MLP from Intel (0.34);
AVX512-FP16; a CPU without AVX-512 from Intel, which GitHub has not given us once; a signal 4, 5, 7, 8 or 11 that another process sends in the moment of `once_more` is lost.
Tried without gain: aligning small loops; FMA for vpmadd52.

**Known limits:** see README. Upper halves changed by code outside translated functions are followed by evidence only; programs that use `gs`, AMX.
