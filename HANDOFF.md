# Where this stands (2026-12-24, 23:05)

Done since noon: the sequence test (`seqtest`, branch dev/lower) found and fixed about a dozen real bugs, most of them stale upper halves;
the software model runs inside the woken program (`src/soft.rs`), so an instruction without a translation no longer stops it; a second pass
(`src/opt.rs`) keeps hot values in registers. Truth against the original machine: 71 of 72 wakes of the first 12 programs correct, the one
hang since explained and fixed (0 of 50 against 30 of 50). The language model demo: 12 of 12 wakes that started were identical to the end.

Next, in this order:
1. Random programs: a million on the current translator with zero failures (workflow `seqtest`, branches dev/opt and dev/lower), and the
   table of deliberate bugs (workflow `mutants`). `seqtest` needs loops so that values live in registers often enough.
2. The full table (plan in `eval/PLAN.md`, branch dev/eval): 27 programs, 162 snapshots, static musl build. Name the commit first.
3. Instructions still left to the model: branch dev/forms (worktree `../transplant-forms`).
4. Speed: masks (compare, then masked operation) still travel through general registers and memory; small functions pay for the entry
   check; translating a function takes about 9 ms.
5. Intel SDE as a rival needs the user's yes: its licence has an indemnity clause. It ran once, in a trial (run 51639932555), before that was
   noticed; its results are not used.
6. README and paper draft with the numbers of the final commit only.

Finding to write up: moving PyTorch from AMD to Intel with plain CRIU changes its numbers even when both machines have AVX-512 (0 of 20
identical). Cause under investigation (branch dev/eval).

Worktrees: `../transplant-int` (dev/lower), `../transplant-fp` (dev/eval), `../transplant-forms` (dev/forms).
