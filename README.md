# transplant

**Status: research prototype. It works on real programs and is tested hard, but do not trust it with anything you cannot lose.**

Freeze a running program on a server with AVX-512 and restore it on a CPU without: it dies within milliseconds, because its libraries chose
their code paths once, at start-up. Today's tools detect the mismatch and refuse, or pin snapshots to one kind of machine. `transplant` wakes the
program anyway. It goes on where it stopped, with the same output.

![A language model is frozen in mid-sentence on a server with AVX-512. On a CPU without it, CRIU alone cannot wake it; transplant finishes the story exactly as the original did.](demo/demo.svg)

<sub>Drawn from [the record of a real wake](demo/recorded.txt); only the pace is not the real one.</sub>

In [evaluations registered beforehand](eval/RESULTS.md), 26 real programs (among them Redis, Node.js, Java, SQLite, ffmpeg, PyTorch training and a language model) were
frozen 310 times on servers with AVX-512 and woken on machines without:

| Went on with exactly the output of the original | first run | second run | third run, same snapshots | fourth run, same snapshots: today's version |
|---|---:|---:|---:|---:|
| `transplant` | **156 of 156** | **153 of 154** | **153 of 154** | **153 of 154** |
| CRIU alone | 0 of 156 | 0 of 154 | 0 of 154 | 0 of 154 |

The one failure is a snapshot that CRIU had already damaged: it does not save the state of Intel's matrix unit (AMX). The price of a wake is speed: 0.71 times that of the same program
started fresh on the new CPU, on average; many run at full speed, the slowest at a quarter. A program that has been woken before is back in 0.02 to 0.3 seconds: PyTorch training
in 0.25 s instead of 4.2 s from scratch.

```
criu dump -t PID -D SNAPSHOT --cpu-cap=cpu ...       # on the old machine: plain CRIU
transplant wake SNAPSHOT -- --shell-job              # on the new one, as root
transplant run -- PROGRAM ARGS                       # start a program that contains AVX-512 code
transplant inspect SNAPSHOT                          # the AVX-512 state a snapshot holds
```

Signals sent to `transplant` go to the program, and its exit code comes back, so it can stand where the program stood. A program that was stopped when it was frozen stays stopped until somebody continues it.

Build: `rustup target add x86_64-unknown-linux-musl && cargo build --release --target x86_64-unknown-linux-musl`. The static build matters: the
tool maps itself into the program it helps. The CPU needs AVX2, FMA and BMI2.

How and why, in eight pages and a list of sources: [the paper](paper/paper.pdf) (a draft).

## How it works

1. **Trap.** Every AVX-512 instruction raises an exception on a CPU without it, so nothing has to be found in advance. A supervisor (`ptrace`)
   catches the first one in each function.
2. **Translate.** The function around it is translated to AVX2 and the original is patched to jump there. The registers this CPU does not have
   (upper halves of `zmm0-15`, `zmm16-31`, `k0-7`) live in memory, one area per thread. Loops keep the busiest of them in spare registers.
3. **Model.** What has no translation is executed by a software model that is mapped into the program itself.
4. **Stay out of the way.** Calls run in the original code, so return addresses are genuine and exceptions, stack traces and garbage
   collectors work. A signal handler sees the program's own address and registers, wherever the program was interrupted. Page faults in the middle of
   an instruction, threads, `fork`, `execve` and libraries that come and go are handled.
5. **Ask again.** The C library still has the versions of `strlen` and forty others for this CPU, and the functions that choose. They are called once more after the wake.
6. **Remember.** Translations are kept next to the snapshot. The next wake has them in place before the program runs.

The hard part is one rule: on a CPU with AVX-512, an ordinary AVX instruction also *clears* the upper half of its register. On the new CPU it cannot,
and does not trap. `src/xlate.rs` explains how the translation finds out.

## Same features, other numbers

`rcpps` and `rsqrtps` return approximations, and AMD and Intel use different tables. A program moved between them goes on with other numbers, without any
error, even if both CPUs have AVX-512. We measured it on PyTorch training a small transformer: moved from AMD to Intel with plain CRIU, 0 of 66 wakes
printed what the original went on to print; every other direction was right, 198 of 198. The cause is one kernel that Intel MKL picks on AMD CPUs
([how we know](eval/vendor/README.md)).

`transplant wake` therefore replaces these instructions by the exact table of the CPU the snapshot comes from. With it, 66 of 66 wakes
of the same snapshots went on exactly as on the source machine. The tables agree with the hardware on all
2<sup>32</sup> inputs of both instructions, on every Intel and AMD CPU we could test. The idea is not new: Robert O'Callahan described the difference and this
remedy for recorded programs in [2021](https://robert.ocallahan.org/2021/09/emulating-amd-rsqrtss-etc-on-intel.html). Here it is applied to live ones.
The x87 functions (`fsin`, `fpatan`, ...) differ too, in the last of 64 bits; there is no table for those, so the tool says when a program uses one.

A program that is frozen inside a signal handler has a second problem between such machines: the registers on its stack are in a format that differs between CPUs. This is known as well; Andrei Vagin describes it
and is [working on it in the Linux kernel](https://lwn.net/Articles/1096704/), for CPUs of one vendor. `transplant` handles it from outside, between vendors too.

## Measured

Everything ran on GitHub's free machines and can be repeated from the workflows. Programs, numbers of snapshots, times and what counts as a success were
[registered](eval/PLAN.md) before each run. [`eval/RESULTS.md`](eval/RESULTS.md) has the result for each program, and `eval/records` the raw records. A wake passes if the program is
alive after 30 seconds (15 for the moves between machines with AVX-512) and every line it has printed equals what the original went on to print.

| Snapshots woken | first run (18f6a0c) | second run (de3feb8) | third run (e36101c), snapshots of the second | fourth run (7be7fd4), the same snapshots | CRIU alone |
|---|---:|---:|---:|---:|---:|
| 26 real programs, on CPUs without AVX-512 | 156 of 156 | 153 of 154 | 153 of 154 | 153 of 154 | 0 |
| 4 programs built to be difficult | 24 of 24 | 24 of 24 | 24 of 24 | 24 of 24 | 0 |
| the same a second time, with the translations kept from the first | 180 of 180 | 177 of 178 | 177 of 178 | 177 of 178 | |
| PyTorch training, moved from AMD to Intel, both with AVX-512 | 30 of 30 | 15 of 15 | | 21 of 21 | 0 of 66 |
| frozen inside a signal handler, moved between AMD and Intel, both with AVX-512 | 30 of 30 | 32 of 32 | | 26 of 26 | 0 of 88 |

**Speed** against a fresh start of the same program on the same machine, which then uses its own AVX2 code: 0.71 on average (geometric mean) in the fourth run, 0.72 in the third, 0.71 in the second, 0.50 in the first. By program, second run:

| | |
|---|---|
| 0.95 to 1.0 | bash, Perl, Redis, SQLite, gzip, zstd, Go hashing, JSON in Python |
| 0.7 to 0.9 | ffmpeg (AV1), Java, NumPy matrix products, xz, Node.js, PyTorch transformer, llama.cpp |
| 0.45 to 0.7 | SQLite in Python, PyTorch MLP (0.96 if frozen on AMD, 0.34 on Intel), x264, OpenSSL, PyTorch convolutions, x265, NumPy products with several threads |
| 0.25 to 0.35 | NumPy functions, NumPy sorting |

**Start-up**, third run: time from starting the wake, CRIU's restore included, to the first new line of output, beside the version of the second run on the same snapshots and machines. Files were in memory.

| Median over 26 programs | second run's version | third run's |
|---|---:|---:|
| first wake of a snapshot | 0.18 s | 0.13 s |
| later wakes | 0.15 s | **0.065 s** |

Today's version, beside the third run's in the same way, starts as fast: 0.13 and 0.067 s.

A snapshot pays off for programs that start slowly: PyTorch training a transformer needs 4.2 s from scratch, 0.54 s for its first wake and 0.25 s for later ones. Later wakes are ahead of a fresh start
in 13 of the 26 programs, first wakes in 5; most of these programs start in less than 0.1 s, which a wake can hardly beat.

**Other tools**, attached to the restored programs, on the 156 snapshots of the first run. Neither was made for this.
- Intel's emulator [SDE](https://www.intel.com/content/www/us/en/developer/articles/tool/software-development-emulator.html) got 132 through; in those wakes it printed an eighth as many lines per second as `transplant` (first version). If no thread
  had been frozen at or near AVX-512 code, that was 120 of 124. If one had, it was 12 of 32, and most of the others went on with wrong output, probably because CRIU cannot bring back registers the CPU does not have.
- [Dr.avx](https://github.com/solecnugit/Dr.avx), which translates AVX-512 to AVX2 for programs it accompanies from their start, got 5 through. In 58 of all 180 wakes it could not attach to every process, and 106 left a report of a crash inside DynamoRIO, whose attaching is experimental.

**Language model.** SmolLM2-360M in llama.cpp, frozen while it was writing on two CPU models: 12 of 12 wakes finished the text exactly. Its AVX-512 build writes 56 tokens a second under `transplant`, a build for AVX2 70
([run](https://github.com/yafi-s/transplant/actions/runs/51824521210)).

**Loops.** 16 numerical loops, compiled for AVX-512 and translated, take as long as the same loops compiled for AVX2 (1.00 times on average, 0.53 to 1.71 for single loops); 1.14 times if the AVX2 build
unrolls its loops, which compilers do not do by default ([`bench`](bench), [run](https://github.com/yafi-s/transplant/actions/runs/51837697999)).

**What this does not show.** We developed `transplant` with the same 26 programs, most of them running short loops that we wrote, so other programs may still show faults. We did not compare it with the simplest alternatives, one snapshot
for each type of CPU or a start with AVX-512 masked; if you can choose those beforehand, do. Nearly all wakes on CPUs without AVX-512 were on one model, the AMD EPYC 7763; none was on an Intel CPU. The snapshots come from 60 starts of 30 programs in each of the first two runs. Thirty correct seconds
are thirty correct seconds. Earlier versions did fail, with wrong results as well; [`eval/RESULTS.md`](eval/RESULTS.md) lists those runs too.

## Tested

- The software model against real hardware: 1,526 instruction forms, at least 2,000 random cases each, on six server CPUs from AMD and Intel. Values are
  identical. (Six more forms exist only on Knights Mill, which we could not get.) Exception flags were wrong for 358 forms when we first compared them; they are now part of the test.
- Each translation against the model, on any CPU.
- Random programs (`seqtest`): several functions with loops, calls, jumps into the middle and page faults, compared state by state with the model. More than a million
  without a difference in each of the last two complete runs ([51831370173](https://github.com/yafi-s/transplant/actions/runs/51831370173), and [51837574255](https://github.com/yafi-s/transplant/actions/runs/51837574255) with today's translator; only the supervisor has changed since). In one of six the
  test stops before every single instruction, six million times in all, rebuilds the program's state as for a signal handler, and compares that too. In another sixth it changes the
  program's code while it runs; all 35,693 changes were noticed.
- 185 deliberate bugs in the translator (`tools/mutants.py`): 167 were caught, the other 18 have no visible effect, each for a reason that is written down
  ([tests/MUTANTS.md](tests/MUTANTS.md)).
- What random programs cannot see has 98 tests of its own (`tests/arrive.sh`, `vendor.sh`, `wakes.sh`, `frozen.sh`): C++ exceptions, signals at bad moments, `fork` and `execve` during a
  translation, threads that end, code that changes, libraries that replace each other, later wakes in which a program does something else than in the first. 92 of them were seen to fail on a version before their fix.
- 13 checks from outside (`outside.sh`): signals sent to the tool reach the program, its exit code comes back, and it inherits what it would inherit without the tool.

It has been wrong before. A woken model once wrote "able" where the original wrote "unable"; a program that threw a C++ exception was aborted; for
some hours the tool silently used the wrong vendor's table; and four races, which had survived everything else, showed when each of these tests ran dozens of times with ten at a time (one had shown before, as a single hang).
After the third run, reviewers who had to show each fault with a program found 26 more in the supervisor, nearly all of them old. The worst: a program that a woken shell starts, in a later wake of the same snapshot, could go on with wrong numbers and no message.
All but two are corrected (those are under Limits), and that is why there is a fourth run.
Each of these is now a test. The 71 programs of `arrive.sh` run 24 times under load, on each of four machines; with the other tests that made [7,244 runs without a failure](https://github.com/yafi-s/transplant/actions/runs/51877998004).

## Limits

- This CPU does not clear the upper half of a 512-bit register when an ordinary instruction writes the lower one. Inside translated functions the tool keeps
  track of that exactly. In other code it sees it only if the lower half has changed; if not, the program goes on with a wrong upper half and no message.
- Instructions outside AVX-512 that the new CPU lacks end the program, except `serialize`. So does AMX.
- Not handled: AVX512-FP16, AMX, programs that use the `gs` register, what a signal handler reads from the saved AVX-512 state, Node.js with `io_uring` (CRIU cannot
  freeze it), a program that may not map any more memory. A signal with a handler costs about 0.3 ms
  ([`bench/signals.c`](bench/signals.c), Ryzen 7 5800X in a virtual machine), so a timer faster than about 3 kHz leaves no time for the program.
- Code without unwind information or symbols is followed from where it is entered. `rcpps` in such code is not found; the tool counts the places it left alone.
- System calls that the tool has to interrupt are continued so that the program does not notice. Two exceptions: a wait with a time limit may last up to twice as long, and calls with a list of buffers (`writev`, `sendmsg`) or for
  `io_uring` may return early, as they would after a signal.
- It needs root, because CRIU does. It stays attached to the program, which cannot be debugged at the same time. Without root, programs that gain privileges (`sudo`, `ping`) or hide their memory (`ssh-agent`) do not run under `transplant run`.

## Related work

[Dr.avx](https://github.com/solecnugit/Dr.avx) (CGO 2026) translates AVX-512 to AVX2 for programs it starts, on DynamoRIO. A patent of Montage Technology
(US 12817653) emulates missing instructions after moving a whole virtual machine. Chimera (EuroSys 2026) rewrites RISC-V extensions between unequal cores.
`rr` replays recordings across vendors. A longer, checked list with what we read of each: [paper/related.md](paper/related.md).

## Licence

The code is under the [MIT licence](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE), whichever you prefer. The paper in `paper/` is not covered by them.

Unless you say otherwise, anything you contribute to the code is under both, as the Apache licence describes, without further conditions.
