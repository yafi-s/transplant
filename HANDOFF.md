# Where this stands (2026-12-25, 00:30)

Stopped by a usage limit, in good order. `main` builds, passes all local checks, and holds everything finished.

**Measured tonight** (run numbers are GitHub Actions runs; records on branch dev/eval under `eval/records`)
- AMD to Intel, both with AVX-512, two PyTorch programs: 16 of 16 wakes go on exactly, plain CRIU 0 of 16 on the same snapshots (51735874323).
- Pilot, 12 programs, 72 snapshots, build of 22:30: 69 right, none wrong, 3 crashes with one cause, since fixed; CRIU alone 0 of 72 (51726200319).
- Second pilot, 16 more programs, build ba9832f: 10 had finished, no wrong line. Node.js died; fixed after that (checked with one local wake:
  16,211 lines, all right). llama fails when frozen on a CPU with AMX: CRIU does not carry AMX over (51735888117).
- Random programs: 1.2 million, no failure (51736586045), before the last instructions and jump rules were merged.
- Benchmark loops: 1.15 times native AVX2 on average, on a busy Ryzen 5800X.

**Not proven yet**
1. The random test on the current translator: run 51738718659 on dev/opt (commit a344c11; src/xlate.rs, src/opt.rs and src/interp are unchanged since). 2 of 20
   jobs were done, both green. Look at it first.
2. The full table (`eval/PLAN.md`): not started. Do not start it before 1 is green and the merges below are in.
3. Real snapshots taken inside a signal handler: only a hand-built frame was tested (`tests/oldframe.sh`).
4. The language model demo on the current build: run 51738515903. Earlier builds: 12 of 12 wakes that started were identical.

**Next, in this order**
1. Merge origin/dev/forms (0e34f75: last group of instructions; its author had uncommitted work in `../transplant-forms`: src/xlate.rs, src/bin/hwx.rs) and
   dev/lower (`../transplant-int`, 63a4ec1, local, tests only). Then a million random programs again.
2. Evaluation, branch dev/eval (`../transplant-fp`, with uncommitted changes to eval/table.py and table.md files): add the constructed program `in_handler`
   (a handler that is active 80 percent of the time over a loop with all registers live), register 30 programs and 180 snapshots, run it.
3. Put the results into README.md and paper/ (numbers live in paper/numbers.tex; red ones are preliminary).
4. Loops with masks cost 1.4 to 1.6 times native; gathers 6.7.

**Waiting for the owner's decision:** Intel SDE as a rival. Its licence has an indemnity clause. It ran once in a cloud trial (51639932555) before anyone noticed;
its results are not used.

Dr.avx could not attach to any process on Ubuntu 24.04 (0 of 20); a test on 22.04 was queued before writing that down.
