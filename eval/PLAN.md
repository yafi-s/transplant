# Plan for the end-to-end evaluation

Registered before the full run. Runs made before it, and every later change, are listed at the bottom with their reason.

**Question.** A process is frozen with CRIU on a machine with AVX-512 and restored on one without. How often does it go on to print exactly
what the original printed?

## Programs

All 30 are run and all are reported. None was chosen or will be dropped because of how a tool behaves on it. The last four are constructed and
never enter the totals of the others. Exact commands: [`programs.py`](programs.py).

| | Program | What it is | Warm-up |
|---:|---|---|---:|
| 1 | `bash_loop` | bash string handling | 4 s |
| 2 | `perl_text` | perl regular expressions | 4 s |
| 3 | `py_idle` | Python, mostly asleep | 4 s |
| 4 | `py_json` | Python json and re | 4 s |
| 5 | `py_sqlite` | Python with SQLite | 4 s |
| 6 | `np_blas` | NumPy matrix products, OpenBLAS, 2 threads | 4 s |
| 7 | `np_blas_mt` | NumPy linear solve and products, OpenBLAS, 4 threads | 4 s |
| 8 | `np_sort` | NumPy sorting (AVX-512 sort kernels) | 4 s |
| 9 | `np_ufunc` | NumPy exp, tanh, sin, masks, reductions | 4 s |
| 10 | `torch_mlp` | PyTorch small network, 2 threads | 8 s |
| 11 | `torch_tf` | PyTorch transformer training, 4 threads | 10 s |
| 12 | `torch_conv` | PyTorch convolutions, code generated at run time by oneDNN | 8 s |
| 13 | `node_json` | Node.js JSON, UTF-8, base64, hashing | 4 s |
| 14 | `java` | Java, vector loops compiled at run time by HotSpot | 8 s |
| 15 | `redis` | redis-server and a client, two processes | 4 s |
| 16 | `sqlite_cli` | sqlite3 shell fed through a pipe | 4 s |
| 17 | `gzip` | gzip in a pipeline | 4 s |
| 18 | `zstd` | zstd, 2 workers, in a pipeline | 4 s |
| 19 | `xz` | xz, 2 workers, in a pipeline | 4 s |
| 20 | `openssl` | OpenSSL AES-GCM, ChaCha20-Poly1305, SHA-2, SHA-3, RSA | 4 s |
| 21 | `x264` | x264, hand-written AVX-512 | 5 s |
| 22 | `x265` | x265 with its AVX-512 code switched on | 6 s |
| 23 | `ffmpeg_av1` | ffmpeg decoding AV1 with dav1d, hand-written AVX-512 | 5 s |
| 24 | `llama` | llama.cpp, SmolLM2-135M, greedy, 2 threads | 6 s |
| 25 | `llama_avx512` | the same without llama.cpp's AMX library, so that it uses AVX-512 on every machine | 6 s |
| 26 | `go_hash` | static Go program without libc | 4 s |
| 27 | `regs` | constructed: every AVX-512 register live across a loop | 2 s |
| 28 | `regs_vex` | constructed: also clears upper halves without changing lower halves | 2 s |
| 29 | `in_handler` | constructed: a timer signal's handler runs most of the time, on top of a loop with every AVX-512 register live | 2 s |
| 30 | `throw` | constructed: C++ exceptions thrown through AVX-512 functions, 2 threads | 2 s |

`go_hash` and `py_idle` are there because they may well survive without help. `regs` keeps all 32 zmm registers and 7 masks live across a loop.
`regs_vex` also rewrites registers with a VEX instruction that clears the upper half without changing the lower half, a case we expect to be hard
to follow from outside. `in_handler` is there because a kernel on a CPU without AVX-512 drops the AVX-512 part of a signal frame when the handler returns: only programs frozen
inside a handler on real AVX-512 machines can show whether that state is kept. Its loop and its handler print lines of their own (`m` and `h`), which are compared separately,
and both have to go on; for each snapshot we record whether it was taken inside the handler.

All programs run without end and print numbered lines. Most lines are a hash chained over all earlier work, so a wrong bit in any step changes
every later line. `/opt/t` holds the same bytes on both machines.

## Numbers fixed in advance

| | |
|---|---|
| Snapshots | 3 per run of a program, each program on 2 machines: 6 per program, **180 in all** (156 of real programs, 24 constructed) |
| Moment of a snapshot | after warm-up and 3 printed lines, then a random pause of 0.3 to 4 s before each |
| The original runs on | for 40 s after its last snapshot; its complete output is **the truth** |
| A wake is watched for | **30 s** after the restore, or until the first process is gone |
| Wakes | every snapshot once with each method; once more with plain CRIU on a machine with AVX-512 (the control) |
| Fresh starts | after every wake by transplant, on the same machine: wake, fresh start, wake, fresh start, ... at least 3 of each per program; watched for as long as the wake |
| Speed | lines per second in the last third of the time watched, wake divided by the fresh start that follows it; median, lowest and highest |
| Cold start | time from starting the wake (CRIU's restore included) to the first whole new line, and to 90 % of steady speed; the same for the fresh start, from launching the program |
| `transplant+trap`, `transplant+soft` | only the first snapshot of each run, to save time |

If fewer than two machines with AVX-512 turn up, there are fewer snapshots, and the table shows how many.

## Procedure

1. **Freeze** on a machine with AVX-512, leaving the original running. For every thread we record whether the next instruction is AVX-512 ("at") or
   one of the next 16 in a straight line is ("near").
2. **Wake** on a machine without AVX-512, with each method: `criu` (CRIU with its CPU check off), `transplant`, `transplant+trap` (the software
   model stays outside the program), `transplant+soft` (nothing is translated), `transplant+cached` (a second wake, with
   the translations that the first one left beside the snapshot; the first one always starts without them), `dravx` (CRIU leaves the process stopped, Dr.avx is attached to every process of
   the tree). A self-test shows whether Dr.avx can start an AVX-512 program and attach to an ordinary process on that machine.
3. **Control:** machines of the second stage that have AVX-512 wake the same snapshots with plain CRIU. If a control is not a pass, the cause lies in
   our procedure, in CRIU, or in a difference between the two AVX-512 CPUs, not in missing instructions.
4. **Fresh starts** show the speed to compare with, and whether the program computes the same on both CPUs at all.

GitHub decides which CPUs we get. Machines register what they are and share the work by a fixed rule ([`plan.py`](plan.py)).

## What counts as what

Exactly one of these for each wake:

| Outcome | In the records | Meaning |
|---|---|---|
| **pass** | `identical` | the first process is alive at the end of the 30 s, at least 3 whole new lines were printed, and every one equals the truth |
| **wrong** | `different` | some line differs from the truth, whether or not the process died later |
| **hang** | `stalled` | alive, nothing wrong, fewer than 3 new lines. The state of every thread is recorded |
| **dead** | `dead` | every printed line was right, but the first process is gone |
| **restore failed** | `restore_failed` | CRIU or the tool gave up before the program ran |

**Success is "pass" and nothing else.** A *snapshot* is one freezing, a *wake* is one attempt to go on from it. For each method we count the first wake of every snapshot that CRIU
could take and we tried to wake; second wakes with the cache, and repeats, are counted apart. A repeat of a wake never replaces the
first result.

- Main number: the share of passes over all real programs, per method.
- Fixed further rows: only snapshots whose control passed; only snapshots with a thread at or near AVX-512; constructed programs.
- Every wake is listed with **the number of lines checked**. A pass with few lines is a pass, but the table shows how little it proves: per program we give
  the fewest and the median.
- If a woken program gets further than the truth, the lines beyond it are not checked (`beyond_truth` in the records).
- transplant counts "ambiguous" events, where it cannot tell whether an upper half was cleared behind its back. A run with such events and right output
  is a pass, and the table says how many runs had any.
- Programs that do not start or that CRIU cannot dump are listed with the error. Snapshots not reached before the time limit are listed as not woken: neither
  a success nor a failure.
- A later version of the tool gets its own run and its own table, with its commit. Earlier results stay.

## The registered run

Written down before it started, on 2026-12-25.

- The tool: commit `18f6a0c63a13b1a51c386769293409568a2e7782`, `main` at that time. Every step uses it, and it does not change, whatever comes out.
- The steps, in this order, are those of [`full.py`](full.py): freezing and the first half of the wakes; the second half; Dr.avx; the moves between machines with AVX-512; Intel SDE, if the owner starts it.
- The version before it that was measured here is 3a82c9e. It failed `in_handler` frozen outside its handler (0 of 18 wakes, 6 snapshots). What has changed since has not been run on these machines, except by its own tests.
- No repeat replaces a first wake. If a job is lost or runs out of time, the wakes it did not make are made by another run with the same commit, and that is said.
- `llama` is expected to fail when frozen on a CPU with AMX.

## Second registered run

Written before it started, and after the results of the first run were known. A faster version of the tool gets an evaluation of its own. Its results are never added to those of the first run. Both are reported whatever
comes out: if the newer version fails where the older one passed, that stands in the same place as a better result would.

- **The tool:** commit `de3feb8e49615056e01f90d5ee86f59b4bc60e4d`, on `dev/next`. Named on 2026-12-25, before anything of this run started. Every step uses it, and it does not change.
- **Its tests.** They ran on commits whose `src/` is the same as that of de3feb8 except for the test program `src/bin/seqtest.rs`. Passed: seqtest 51816269048 (1,056,485 generated programs, 0 failures), hwtest 51816272041, approx
  51816432877, native 51816429926. **Failed:** `arrive` 51816427405, on all three EPYC 7763 it drew: in two test programs that compare the C library's functions with those a fresh program would use, 41 of 42 agreed and `strstr` did
  not. No result of these programs was wrong. The programs only choose another version of the function than a fresh program would. This was accepted. Another run on
  such a commit, 51816947499, drew two EPYC 7763; `arrive` and `vendor` had no failure there. `arrive` passed on de3feb8 itself on four machines, one of them an EPYC 7763 (51817196060). The developers also report that both passed on a Ryzen 7 5800X.
- **Rehearsal:** the changed capture is tried first on three programs, with the tool of the first run. It counts for nothing.
- **The same as in the first run:** the 30 programs, the outcomes and the definition of success, 30 s per wake, snapshots at random moments, two captures of three snapshots for every program (180 snapshots), first and second
  wakes, one fresh start after every first wake on the same machine, plain CRIU on machines with AVX-512 as the control, and the rule that no repeat replaces a first wake.
- **The steps:** freezing and the first half of the wakes; the second half; the moves of `torch_tf` and `in_handler` between machines with AVX-512, plain CRIU beside transplant. `full.py --second` writes their requests.
- **What is new:**
  1. *Snapshots.* All 180 are new. Every program is frozen on one AMD and on one Intel machine if both turn up; in the first run chance decided. If one vendor is missing, there are two machines of the other, and the results
     say so.
  2. *`in_handler`.* In the first run all six snapshots were, by chance, frozen inside the signal handler and on Intel. Now the capture looks at each snapshot: whether SIGALRM is blocked shows whether the handler was
     running. Of the three snapshots on each machine the first has to be inside the handler, the second outside, and the third is taken as it comes. A snapshot in the wrong state is thrown away and another one taken 0.05 to
     0.4 s later, up to 80 times; the records hold the number of tries. The choice depends only on this state, before anything is woken. For the other 29 programs nothing is chosen.
  3. *Controls.* `transplant+trap` and `transplant+soft` wake only the first snapshots of `bash_loop`, `perl_text`, `redis`, `np_ufunc`, `regs` and `regs_vex`. The software-only control gave wrong numbers in `np_ufunc` and
     `regs_vex` in the first run and is expected to do so again.
  4. *Records.* The tool's account of where the time of a wake goes is kept for every wake, not only for failures.
- **Not repeated:** Dr.avx and Intel SDE. They do not depend on the version of transplant; their results stand beside the first run, on its snapshots.
- **Compared with the first run:** the speed of each program, which is the median over its snapshots of woken against fresh, and the geometric mean over the 26 real programs. All 26 are listed, the slower ones too. The two
  runs differ in more than the tool: other snapshots, other machines, and the vendor each program was frozen on. A small difference in one program therefore proves little.
- **Also reported:** per program the median time to the first new line for a fresh start, a first and a second wake. Medians over snapshots from both vendors can hide two different cases, as with `torch_tf` in the first run,
  where 0.5 s from AMD and 1.6 s from Intel gave 1.0 s; where the two differ much, both are given.
- **Expected failure:** `llama` frozen on a CPU with AMX.

## Third registered run

Written before it started, and after the results of the first two were known. The version after de3feb8 is meant to wake programs faster. The question is how long a wake takes to the first new line. Its results are not added to those of
the other runs, and they are reported whatever comes out.

- **The tool:** commit `e36101c4bd8b1a982876c2c6a39d69847a3f3ca6`, on `dev/start`. Named on 2026-12-25, before the run started. Every step uses it, and it does not change.
- **Its tests** ran on ca8d3c8, whose `src/` is the same except for the test program `src/bin/seqtest.rs`. We read the logs. `arrive` and `vendor` 51846802459: on three EPYC 7763 each of the 60 tests passed once and 24 times more with ten at a
  time. `memory_outlives_exec` 51846818947: 0 of 144 runs hung on two EPYC 7763; the version before, 8 of 144. `arrive` with frozen programs 51846834622: no failure on five EPYC 7763. `native` 51846849985 passed. Seqtest 51837574255
  (1,058,495 programs, 0 failures) ran on an earlier version; of the tool's own code only `src/trace.rs`, the supervisor, has changed since.
- **Why not ae8b0bb.** That commit was named first, on 2026-12-25, and nothing was run with it here. One of its tests, `thread_execs_while_translating`, hung on a machine without AVX-512 (run 51840975406, an EPYC 9V74 that hides
  AVX-512), and the start was put on hold. The developers found an old race: when a thread that is not the first one calls `execve`, the kernel may still answer under that thread's old number, and the supervisor waited for it. They
  report that de3feb8 hangs in the same way, in 5 % or more of the runs of that test under load. Looking further under load they found three more old races: a wait that has to be repeated and is stopped twice, an event that was
  dropped because another process had just ended, and a timer that rang only once. All four are corrected in e36101c. **The version of the second run, which is also the older version here, has all four.** The programs of this evaluation start other programs only before they are frozen, if at all, so we do not expect it to show.
- **The translator.** For ae8b0bb, since which only the supervisor has changed, the developers let it and de3feb8 translate the same frozen programs (`x265`, `openssl`, `ffmpeg_av1`, `torch_tf`: 92, 27, 205 and 41 functions, 465,990 generated instructions) and report that all of them
  are identical.
- **Snapshots:** the 178 of the second run (51818996226). Nothing is frozen. One of them, `llama` from a CPU with AMX, is known to be broken, fails with plain CRIU too, and is expected to fail again; it counts.
- **Wakes,** all on machines without AVX-512, 30 s each, with the definition of success of the other runs: `criu`, `transplant` (first wake: everything the tool keeps beside the snapshot is deleted before), one fresh start on the same
  machine after it, `transplant+cached` (second wake), and for the first of the three snapshots of each start `transplant+third`, a third wake. No repeat replaces a first wake.
- **The older version in the same jobs.** The version of the second run, de3feb8, wakes the same snapshots on the same machines, first and second wake. These wakes are watched for 10 s, serve only to compare the start, and are in no total.
  For half of the six snapshots of a program the older version goes first, and for the other half the newer one: from AMD the snapshots 0 and 2, from Intel the snapshot 1.
- **Rehearsal** (51836392284; `torch_tf`, `gzip`, `bash_loop`, 18 snapshots, de3feb8 in both places, not a result): the two copies came out equal within 2 %: older / newer 1.00 to 1.02 in the median of each program, first and second
  wakes. Single pairs differed by up to 13 %. Where the newer copy went first it seemed 1.8 % faster on average, where the older one did 0.0 %, and the newer one went first for 12 of the 18 snapshots. The order was balanced after that. Differences of a few percent in
  the third run mean nothing.
- **Why that is needed: our clock was too coarse.** In the first two runs the script looked every 50 ms whether the tool had woken the program, and watched the output only from then on. A line printed earlier was dated too late, by up to
  50 ms. Now it looks every 2 ms and watches the output from the start. A fresh start is now timed from before the program is launched, 1 to 3 ms more. So the times of the second run and of the third must not be compared
  directly; both are shown, and the comparison that counts is the one within the jobs of the third run.
- **Main numbers:** for each program the median time from the start of a wake to its first whole new line, first and second wakes, for both versions; the median of older / newer over the pairs from the same snapshot; and the geometric
  mean of that over the 26 real programs. All programs are listed, slower ones too.
- **As always:** passes of first and second wakes, every failure, speed against a fresh start.
- **Also recorded:** the tool's own account of a wake (`ms after the start: restored by CRIU, attached, cache read, approximations, running`).
- **Not repeated:** freezing, `transplant+trap`, `transplant+soft`, moves between machines with AVX-512, Dr.avx, Intel SDE.
- **The steps:** two halves of the wakes. `full.py --third` writes their requests.

## Fourth registered run

Written before it started, and after the results of the first three were known. After the third run, reviewers looked for faults of the supervisor three times. A fault counted only if a program showed it. They found eight in e36101c, ten when the corrections of those
were reviewed in their turn, and eight more with real programs; one came up in the tests in between. Nearly all were old. 25 are corrected (commits b15c835, 34cd368, 97a4289 and 7be7fd4 list them), two are limits that the README names. This changed how the supervisor reaches a
program's memory, what it does when a system call is interrupted, what a wake keeps for the next one, when it puts that in place, and how restored processes are made to go on. So the results of the third run do not hold for the corrected version, which is the one we publish. The
question is whether it does as well. Its results are not added to those of the other runs, and they are reported whatever comes out.

- **Started once and stopped.** This run was first named with 34cd368 and started (51869003143, step 1). While it ran, the second review ended, and showed that 34cd368 was not the version to publish. We stopped the run with 16 of 21 jobs done and have not looked at
  what those had recorded. The plan is otherwise the same.
- **The tool:** commit `7be7fd45ffcffb41a6da21b974838eac797e29c2`, on `dev/start`. Named on 2026-12-25, before the run started. Every step uses it, and it does not change.
- **Its tests:** we read the logs. `arrive`, `vendor` and the new `outside.sh`, 51877998004: all 71, 23 and 13 tests passed on four EPYC 7763, those of `arrive` 24 times more with ten at a time; 7,244 runs, no failure. 51878009641, on four more: 444 runs of 36 tests, no failure, where
  e36101c failed in 376. `arrive` with frozen programs 51880981255: no failure on four EPYC 7763 (51878021117 before it hung: that test stops its program before freezing it, which now stays stopped, as with CRIU alone, until somebody continues it; the test does that now). `native` 51878032736 passed. The translator is that of the third run; what has changed is the supervisor and what surrounds it (`src/trace.rs`, `main.rs`, `cache.rs`, `criu.rs`).
- **What the faults mean for the earlier runs.** They concern programs that call `execve` from a thread, share memory between processes, wait with a time limit, transfer much at once to a slow reader, load other libraries in a later wake, or start processes after a wake that has
  the numbers of processes in an earlier one. The last kind could go on with wrong numbers and no message. The programs of this evaluation start processes only before they are frozen, if at all, and their output does not depend on the rest. We do not expect the other results to change.
- **Snapshots, wakes, machines and the definition of success** are those of the third run, `criu`, `transplant`, a fresh start, `transplant+cached`, and `transplant+third` for one snapshot in three. The older version in the same jobs is now e36101c.
- **Moves between two CPUs that both have AVX-512** (`torch_tf`, `in_handler`) are repeated as in the second run, because the way signals are delivered has changed.
- **Main numbers:** passes of first and second wakes, every failure, speed against a fresh start, and the time to the first line beside the older version. Differences of a few percent in that time mean nothing (see the rehearsal above).
- **What would count as worse:** any snapshot that passed in the third run and does not here. We will say so and look for the reason, also if a repetition passes.
- **The steps:** two halves of the wakes and the moves. `full.py --fourth` writes their requests.

## Known limits

- 30 s shows that a program goes on correctly for 30 s, not for ever.
- Several snapshots come from one run of a program, so they are not independent.
- Virtual machines on shared hosts: speeds are noisy, and we report medians.
- "At" and "near" describe where a thread stopped, not whether its AVX-512 state is still needed.
- **Every machine without AVX-512 that we have been given is an AMD EPYC 7763.** The full run will most likely show nothing about other models.
- Our programs are small and start quickly. Their cold start times show what a wake costs, not what a snapshot of a large service would save.

## Runs before the full run

None of them counts towards the registered run. "main at" is the commit of `main` with the same `src/`.

| Run | main at | What |
|---|---|---|
| 51639932555 | 5e780b2 | trial with 4 programs, to get the machinery to work; results not used |
| 51722178407 | 7a430af | 12 numerical and interpreter programs, 72 snapshots, watched for 15 s |
| 51724751815 | 5a9129d on `dev/eval`, and 4ab3543 | the one snapshot that hung in 51722178407, 50 wakes with each of two versions |
| 51724877483 | 4ab3543 | `torch_tf` between machines with AVX-512, plain CRIU and fresh starts; `torch_ops` to find the cause |
| 51726200319 | 7f13458 | first pilot: the same 12 programs, 72 new snapshots, watched for 30 s |
| 51733020734, 51735874323 | fd0ec33, ba9832f | `torch_tf` and `torch_ops` between machines with AVX-512, with transplant; in the second it was told the vendor by hand |
| 51735888117 | ba9832f | second pilot: 16 other programs, 31 snapshots, every method |
| 51738930868 | a344c11 | the snapshots of the second pilot with a newer version |
| 51744362233 | 20c38aa | `java` with its crash report, on every kind of machine |
| 51745540040 | 20c38aa | third pilot: `llama_avx512`, `in_handler`, `throw`, 36 snapshots |
| 51748540480 | 679d187 | Dr.avx on Ubuntu 22.04, the snapshots of the first pilot |
| 51749962414, 51752251449 | f622d90 | `torch_tf`, `torch_ops`, `in_handler` between vendors |
| 51766654791, 51767913151 | 3a82c9e (`dev/rc`) | `in_handler`, `regs_vex`, `java`; then the snapshots of 51749962414 again |
| 51786725099, 51788521052 | 3a82c9e | rehearsals on three programs of the first pilot, mostly for Dr.avx |

Their results are in [`RESULTS.md`](RESULTS.md).

## Changes

- Intel SDE: its licence has an indemnity clause, which the project's owner has to decide on. The method `sde` is prepared: CRIU leaves the process stopped, `sde64 -future -attach-pid`
  is run on every process of the tree, and then they go on, on the same machines and snapshots as `criu` and `transplant`. Besides, every program is started from scratch under
  `sde64 -future`, which makes it take its AVX-512 path, and its speed is compared with that of the woken program under transplant. It runs only if the owner starts it by hand with
  the switch `sde`; it is then a run of its own, on the snapshots of the full run, and counts as registered. Its files never enter an artifact, a cache or the repository, and we publish
  numbers only, not its messages. Without that decision there is no column for it. The trial run 51639932555 did use it, on two machines; those results are not used.
- Dr.avx is started with `-verbose`, to learn why it cannot attach.
- The number of lines checked is reported because slow programs printed as few as 12 in 15 s. For the same reason a wake is now watched for 30 s instead of 15.
- `torch_ops` exists to find out why `torch_tf` snapshots from an AMD machine print something else on an Intel machine that has AVX-512. It is a tool for finding
  a cause and is in no total.
- Speeds were first taken from a single fresh start per program. They now come from alternating pairs in one job, because machines are noisy.
- transplant is built as a static musl program. Other builds silently use a much slower path, so results at 5a9129d (glibc build) are not comparable in speed.
- `transplant+trap` and `transplant+soft` were added as controls, to show what translation and running the model inside the program contribute.
- Cold start times were added before the full run. "At 90 %" means that over the next second (or the next ten lines, if they take longer) the program is at least 90 % as fast
  as in the last third of the time watched. Snapshots and programs are in the page cache in both cases.
- Freezing: the program's output is copied by CRIU's `post-dump` hook while all its processes are still stopped, so the copy always fits the snapshot. In the 734 wakes before
  this entry CRIU never refused a restore.
- Two programs were repaired before they had ever been frozen: `node_json` stopped with an error in its first step, and `llama` did not find its own libraries.
- `throw` was added as a constructed program after exceptions through translated functions were found to abort a program.
- Freezing now writes `cpuinfo.img` (`--cpu-cap=cpu`), from which transplant learns the vendor of the first CPU. Without it, and without a word, it kept the new CPU's
  `rsqrtps`: 72 wakes from AMD to Intel were wrong in run 51733020734.
- In that run 15 wakes of `torch_tf` on machines without AVX-512 were refused because our script did not wait for the crashed process of the wake before to disappear.
  They are listed as refused there, and say nothing about the tool. The script now waits.
- `llama` uses AMX on Intel CPUs that have it, and such a process does not survive CRIU even between two of those machines (51735888117). `llama` stays as it is.
  `llama_avx512`, the same program without the AMX library, was added so that the comparison does not depend only on which CPU we were given.
- First wakes are made after deleting every `transplant-*.cache` beside the snapshot. Second wakes use the one the first left and have a table of their own.
- `in_handler` was added for the reason given above.
- `throw` converted negative numbers to an unsigned type, which C++ leaves undefined; a fresh start with AVX2 differed from line 62 on. Repaired before the full run.
- `java` stays as it is. Frozen on a Xeon 6975P-C it dies on EPYC CPUs, with AVX-512 or without, because the virtual machine chose the instruction `serialize` at its start
  (`SafepointMechanism::update_poll_values` in `libjvm.so`), and these CPUs do not have it. The lines before that are right. Its crash report goes to standard output, so by our
  definitions such a wake is "wrong", not "dead"; we do not change the definition, and say so next to the result.
- Dr.avx is built on Ubuntu 20.04 with GCC 9.4. Built with newer compilers it crashes when it starts `/bin/true`. On the kernel of the `ubuntu-24.04` machines neither it nor the
  official DynamoRIO 11.3 can attach to any process; on `ubuntu-22.04` both can attach to simple ones. Its wakes are therefore made in a run of their own on `ubuntu-22.04`, with
  `criu` and `transplant` beside it on the same snapshots.
- To find enough machines without AVX-512, the wakes are split into two runs that share the work (`part`). Both together are the registered run. The second half starts when the first has only its long jobs left,
  because at most 20 jobs run at a time and machines that register late get no work. [`full.py`](full.py) writes the request of every step, all with the same commit of the tool.
- Dr.avx and Intel SDE run beside repeated wakes with `criu` and `transplant`. These repeats are shown next to the rival and are not added to the main numbers. [`generate.py`](generate.py) enforces that.
- Dr.avx cannot attach to a process stopped with SIGSTOP, as our script left it (run 51748540480). The restored processes are now held in a frozen control group while it attaches.
  The self-test includes a control: bash frozen, restored and attached in the same way on a machine without AVX-512, where nothing it needs is missing.
- `in_handler` is expected to fail under plain CRIU from AMD to Intel, both with AVX-512: in the third pilot 5 of 5 controls did, when frozen inside the handler. Controls of this program
  are therefore reported by direction.
- `torch_tf`, `in_handler` and, as a diagnostic, `torch_ops` get a run of their own between machines with AVX-512: snapshots with `cpuinfo.img`, transplant without any hint, plain CRIU beside it.
  `torch_ops` is not counted.
- While the registered run was going on: our script had lost the function that writes down what a program without output is doing (deleted by mistake in 8618a75). A wake that printed fewer than three lines was
  therefore recorded as "harness error" instead of "stalled". In the first half this hit 9 controls with `transplant+soft` and no other wake. The function is back from the Dr.avx step on; the second half still
  ran without it. A harness error counts as a failure. The controls hit by it are repeated in a run of their own, reported next to the first ones.
- The steps for Dr.avx, Intel SDE and moves between machines with AVX-512 make no fresh starts, to save time: speeds against a fresh start come only from the two halves.
- Written before the results were known: chance froze all six `in_handler` snapshots of the registered run inside the signal handler, and all on Xeon 8573C. So the registered run says nothing about freezing it outside
  the handler, which 3a82c9e failed, nor about its frames going from AMD to Intel. Two extra runs with the same commit of the tool wake older snapshots for that: 8 of run 51766654791 and 18 of run 51749962414.
  6 of these 26 were frozen outside the handler. They are not part of the registered run and are reported separately.
- Intel SDE was run by hand on 2026-12-25 (51812932929), with the owner's agreement to its licence as reported to us, and counts as part of the first registered run.
- The moves between machines with AVX-512 are watched for 15 s after each wake, in both registered runs, not for 30 s. `full.py` had it so from the start; this plan did not say it.
- Second registered run, written down afterwards: it has 178 snapshots instead of 180, because `llama` died on a CPU with AMX while it was being frozen. The moves were made on 17 machines instead of 18: one hung while it
  downloaded the snapshots, never woke anything and was cancelled. The comparison of speeds by the vendor a program was frozen on was added after the first half had been seen; the registered comparison is reported beside it.
