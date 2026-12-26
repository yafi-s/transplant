# Where this stands (2026-12-25, night)

**`main` is the final state of the day:** tool code 7be7fd4 (one constant is spelled as a number since, because the test programs did not compile without musl any more; the executable code is the same, byte for byte), four registered evaluations (`eval/PLAN.md`, `eval/RESULTS.md`, raw records in `eval/records`), README, paper (`paper/paper.tex` and `paper/paper.pdf`,
compiles with tectonic), the picture of a recorded wake (`demo/`).

| | first run, 18f6a0c | second, de3feb8 | third, e36101c, snapshots of the second | fourth, 7be7fd4, the same |
|---|---|---|---|---|
| real programs right | 156 of 156 | 153 of 154 | 153 of 154 | 153 of 154 |
| speed against a fresh start | 0.50 | 0.71 | 0.72 | 0.71 |
| median time to the first line, first / later wakes | 0.20 / 0.11 s | 0.17 / 0.15 s | 0.13 / 0.065 s (de3feb8 beside it: 0.18 / 0.15) | 0.13 / 0.067 s (e36101c beside it: 0.13 / 0.066) |

The clock of the first two runs looked every 50 ms; compare versions only within the third and the fourth. The one failure is a snapshot that CRIU had damaged (AMX). Beside the first run: Intel SDE 132 of 156, Dr.avx 5, CRIU alone 0.

**After the third run** three reviews found 26 faults of the supervisor, each with a program, and the tests between them one more; 25 are corrected (commits b15c835, 34cd368, 97a4289, 7be7fd4). The evaluations had shown none of them. The third review, with real programs, found no wrong
number any more. If there is time for one thing, let another one look at what the reviews did not reach: snapshots with real AVX-512 state whose later wakes do something else; wakes as root in another container or mount namespace; processes that share memory without `execve`; seccomp.

**Tests:** 1,058,495 random programs (run 51837574255; the translator has not changed since), 185 deliberate bugs with none surviving unexplained (`tests/MUTANTS.md`), 98 programs for the supervisor (`arrive.sh` 71, `vendor.sh` with `wakes.sh` 23, `frozen.sh` 4) and 13 checks from
outside (`outside.sh`). Run 51877998004: 7,244 runs under load on four machines, no failure. `hwtest` fails now if a form differs; before, it was green with wrong ones.

**Branches:** `dev/start` = main; `dev/lower` tests; `dev/eval` evaluation; `dev/speed`, `dev/next`, `dev/forms` are older. Nothing is running.

**Careful**
- `arrive` is only worth something if a machine without AVX-512 took part (job `enough`) and with `commit=here`. For `frozen` read the logs.
- None of Intel SDE's files or text may get into the repository or the artifacts. The owner has agreed to its use (2026-12-25).
- `memcmp` is left out of the library exchange on purpose (its AVX2 version returns other numbers near the end of a page); `strstr` may differ from a fresh program's choice.

**Ideas not done:** exact `memcmp` for this CPU (costs xz 13 percent, node 8); translating the functions of a first wake on several CPUs (34 functions, 16 ms each, for PyTorch); PyTorch MLP from Intel (0.34);
AVX512-FP16; a CPU without AVX-512 from Intel, which GitHub has not given us once; a signal 4, 5, 7, 8 or 11 that another process sends in the moment of `once_more` is lost;
`writev`, `sendmsg` and `io_uring_enter` that we interrupt return early (`write`, `sendto` and `recvfrom` are continued, see `cut_short`); a wait with a time limit may last twice as long, because nobody tells us when it began;
files are looked up by the path in `/proc/PID/maps` from the tool's own root, which may be another file for a program in a container; code rewritten at run time leaves entries in `Space.back`.
Tried without gain: aligning small loops; FMA for vpmadd52.

**Known limits:** see README. Upper halves changed by code outside translated functions are followed by evidence only; programs that use `gs`, AMX.
