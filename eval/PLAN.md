# Plan for the end-to-end evaluation

Written before the first full run; later changes are listed at the bottom with their reason. Trial runs with a few programs came first, to
get the machinery working. They are not part of the results.

**Question.** A process is frozen with CRIU on a machine with AVX-512 and restored on one without. How often does it go on to print exactly
what the original printed?

## Programs

27 programs, listed with their exact commands in [`programs.py`](programs.py): 25 real ones and 2 constructed ones (`regs`, `regs_vex`), which
are always reported apart. The real ones cover shells and interpreters, NumPy, PyTorch (including run-time generated code), Node.js, Java,
redis, SQLite, compressors, OpenSSL, x264, x265, dav1d through ffmpeg, llama.cpp and a static Go program. `go_hash` and `py_idle` are there
because they may well survive without help.

All run without end and print numbered lines. Most lines are a hash chained over all earlier work, so a wrong bit in any step changes every
later line. Programs in `/opt/t` are byte-identical on both machines. No program was chosen or dropped because of how a tool behaves on it.

`regs` keeps all 32 zmm registers and 7 masks live across a loop. `regs_vex` also rewrites registers with a VEX instruction that clears the
upper half without changing the lower half: a case we expect to be hard to follow from outside.

## Procedure

1. **Freeze**, on a machine with AVX-512. Start the program, wait until it has printed 3 lines and its warm-up time is over, then take 3
   snapshots after random pauses of 0.3 to 4 s each, leaving the original running. Each program is captured on two machines if there are two:
   up to 6 snapshots per program, about 160 in all. The original then runs for another 25 s; its complete output is **the truth**.
   For every thread we record whether the next instruction is AVX-512 ("at") or one of the next 16 in a straight line is ("near").
2. **Wake**, on a machine without AVX-512, for 15 s, each snapshot with each method:
   `criu` (CRIU with its CPU check off), `transplant`, `sde` (CRIU leaving the process stopped, then Intel SDE attached to every process of
   the tree), `dravx` (the same with Dr.avx). A separate test shows whether the last two can attach to an ordinary process on that machine.
3. **Control**: machines in the second stage that do have AVX-512 wake the same snapshots with plain CRIU. If a control fails, the fault is
   in our procedure or in CRIU, not in the CPU.
4. **Speed**: the same program is started from scratch on the waking machine and measured for 10 s after its warm-up.

GitHub decides which CPUs we get. Machines register what they are and share the work by a fixed rule ([`plan.py`](plan.py)).

## Outcomes

One of these for each snapshot and method:

| Outcome | Meaning |
|---|---|
| identical | the first process is alive after 15 s, printed at least 3 whole lines, and every line equals the truth |
| different | some line differs from the truth, whether or not the process died later |
| dead | all lines printed were right, but the first process is gone |
| stalled | alive, nothing wrong, fewer than 3 new lines |
| restore failed | CRIU or the tool gave up before the program ran |

**Success is "identical" and nothing else**; the denominator is every snapshot CRIU could take. If a woken program gets further than the
truth, the lines beyond it are not checked (`beyond_truth` in the records).

- The main number is the share of identical wakes over all real programs, per method.
- Two further rows are fixed in advance: only snapshots whose control was identical, and only snapshots with a thread at or near AVX-512.
- transplant counts "ambiguous" events, where it cannot tell whether an upper half was cleared behind its back. A run with such events and
  right output counts as identical, and the table says how many runs had any.
- Programs that do not start or that CRIU cannot dump are listed with the error. Snapshots not reached before the time limit are listed as
  not woken; they are not failures, and not successes.
- A repeat with a newer version of the tool is a new row of results with its own commit. Earlier results stay.

## Known limits

- 15 s shows that a program goes on correctly for 15 s, not for ever.
- Several snapshots come from one run of a program, so they are not independent.
- Virtual machines on shared hosts: speeds are noisy, and we report medians.
- "At" and "near" describe where a thread stopped, not whether its AVX-512 state is still needed.

## Changes

- 2026-12-24, before the full run: SDE is started with `-future`. In the trial it refused the first AVX-512 instruction because by default it
  checks against the host's CPU, which would have been an unfair test. Dr.avx is started with `-verbose`, to learn why it cannot attach.
- 2026-12-24: the numerical and interpreter programs ran first, by themselves (run 51722178407, criu and transplant only). That run is reported
  separately; the full run takes new snapshots of every program.
- 2026-12-24: the table also gives the number of lines checked, because slow programs print few in 15 s.
- 2026-12-24: `torch_ops` was added to find out why `torch_tf` snapshots from an AMD machine print something else on an Intel machine that
  has AVX-512. It is a tool for finding a cause and does not appear in any total.
