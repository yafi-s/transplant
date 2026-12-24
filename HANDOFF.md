# Where this stopped (2026-12-24, about 12:10)

Next, in this order:
1. **Correctness before speed.** Finish the sequence test (random programs, entered in the middle, through side entries, and resumed after a
   software instruction). The one wrong-result bug so far (`2f869dd`) was invisible to single-instruction tests.
2. **Truth for NumPy and PyTorch.** Compare woken runs with the output of the original machine (branch `dev/eval`).
3. **Speed of the language model.** Remaining hot software forms: `vscalefps zmm {er}`, `vcvttsd2usi`, `vcvtusi2sd`, `vcvtusi2ss`, `vrndscalesd`; then `vpermt2w`.
4. **Rivals:** CRIU + Intel SDE attached, and Dr.avx, on the same snapshots. If one already rescues most of them, rethink the claim.
5. Rerun the five native comparisons in the README on the current build: they were made before `2f869dd`.

Branch `dev/eval` holds an unfinished, unreviewed evaluation: a plan, 27 programs, and capture and wake scripts, trial-run with four programs.
Whether Intel SDE can be downloaded without accepting a licence dialog was still being checked. Branch `dev/lower` has no work beyond `main`:
the sequence test, the remaining translations and the benchmarks have not been started.
Local worktrees: `../transplant-fp` (dev/eval) and `../transplant-int` (dev/lower).
