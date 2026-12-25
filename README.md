# transplant

**Status: research prototype. It works on real programs and is tested hard, but do not trust it with anything you cannot lose.**

Freeze a running program on a server with AVX-512 and restore it on a CPU without: it dies within milliseconds, because its libraries chose
their code paths once, at start-up. Today's tools detect the mismatch and refuse, or pin snapshots to one kind of machine. `transplant` wakes the
program anyway. It goes on where it stopped, with the same output. How fast depends on the program: numerical loops run about as fast as
code compiled for the new CPU, whole programs measured so far between 7 and 99 percent of that, and one (cryptography) at 0.3 percent.

```
criu dump -t PID -D SNAPSHOT --cpu-cap=cpu ...       # on the old machine: plain CRIU
transplant wake SNAPSHOT -- --shell-job              # on the new one, as root
transplant run -- PROGRAM ARGS                       # start a program that contains AVX-512 code
transplant inspect SNAPSHOT                          # the AVX-512 state a snapshot holds
```

Build: `rustup target add x86_64-unknown-linux-musl && cargo build --release --target x86_64-unknown-linux-musl`. The static build matters: the
tool maps itself into the program it helps. The CPU needs AVX2, FMA and BMI2.

## How it works

1. **Trap.** Every AVX-512 instruction raises an exception on a CPU without it, so nothing has to be found in advance. A supervisor (`ptrace`)
   catches the first one in each function.
2. **Translate.** The function around it is translated to AVX2 and the original is patched to jump there. The registers this CPU does not have
   (upper halves of `zmm0-15`, `zmm16-31`, `k0-7`) live in memory, one area per thread. Loops keep the busiest of them in spare registers.
3. **Model.** What has no translation is executed by a software model that is mapped into the program itself.
4. **Stay out of the way.** Calls run in the original code, so return addresses are genuine and exceptions, stack traces and garbage
   collectors work. A signal handler sees the program's own address and registers, wherever the program was interrupted. Page faults in the middle of
   an instruction, threads, `fork`, `execve` and libraries that come and go are handled.
5. **Remember.** Translations are kept next to the snapshot. The next wake has them in place before the program runs.

The hard part is one rule: on a CPU with AVX-512, an ordinary AVX instruction also *clears* the upper half of its register. On the new CPU it cannot,
and does not trap. `src/xlate.rs` explains how the translation finds out.

## Same features, other numbers

`rcpps` and `rsqrtps` return approximations, and AMD and Intel use different tables. A program moved between them goes on with other numbers, without any
error, even if both CPUs have AVX-512. We measured it on PyTorch training a small transformer: moved from AMD to Intel with plain CRIU, 0 of 20 wakes
printed what the original went on to print; every other direction was right, 52 of 52. The cause is one kernel that Intel MKL picks on AMD CPUs
([how we know](https://github.com/yafi-s/transplant/blob/dev/eval/eval/vendor/README.md)).

`transplant wake` therefore replaces these instructions by the exact table of the CPU the snapshot comes from. With it, 16 of 16 wakes (8 snapshots of two
PyTorch programs, the old CPU's vendor set by hand) went on exactly as on the source machine; with plain CRIU, 0 of 16 of the same snapshots did. The tables agree with the hardware on all
2<sup>32</sup> inputs of both instructions, on every Intel and AMD CPU we could test. The idea is not new: Robert O'Callahan described the difference and this
remedy for recorded programs in [2021](https://robert.ocallahan.org/2021/09/emulating-amd-rsqrtss-etc-on-intel.html). Here it is applied to live ones.
The x87 functions (`fsin`, `fpatan`, ...) differ too, in the last of 64 bits; there is no table for those, so the tool says when a program uses one.

## Measured

All runs are on GitHub's free machines and can be repeated from the workflows. The full evaluation (30 programs, 180 snapshots,
[registered beforehand](https://github.com/yafi-s/transplant/blob/dev/eval/eval/PLAN.md)) is still to come. Until then each result below belongs to the version named with it.

| | |
|---|---|
| Plain CRIU on CPUs without AVX-512 | 0 of 79 wakes survive, 181 of 181 on CPUs with it ([details](gate/results.md)) |
| First pilot, 7f13458: 12 programs, among them bash, Python, NumPy, PyTorch; 72 snapshots | 69 correct, none wrong, 3 crashed (fixed). Plain CRIU: 0 of 72 |
| Second pilot, a344c11: 13 other programs, 25 snapshots, among them Redis, SQLite, x264, x265, ffmpeg, OpenSSL, Go | 20 correct. Node.js crashed (2, fixed); Java crashed on `serialize`, an instruction outside AVX-512 (2, also with plain CRIU; now handled, not measured again); llama.cpp died because CRIU does not carry AMX over (1) |
| The same run: a program built to have upper halves cleared unseen | wrong in 2 of 2. Threads now go on in translated code right after the restore, which should close this; not measured again |
| Speed of those programs against a fresh start on the new CPU | gzip and zstd 0.99, xz 0.80, Redis and SQLite 0.68, x264 0.48, x265 0.40, ffmpeg (AV1) 0.24, Go hashing 0.07, OpenSSL 0.003 |
| Language model (SmolLM2-360M, llama.cpp), frozen mid-sentence on two CPUs, woken on an EPYC 7763, 66a7b31 | 16 of 16 wakes wrote the rest of the text exactly as the original did, at about half the speed of a build for AVX2 (34 against 69 tokens a second) |
| Loops, 18f6a0c, on an EPYC 7763: compiled for AVX2 and run natively, or compiled for AVX-512 and translated | geometric mean 1.02 times the native time over 16 loops, from 0.53 to 1.70; 1.16 times if the AVX2 build unrolls its loops, which compilers do not do by default. One loop is written differently in the two builds ([`bench`](bench)) |

## Tested

- The software model against real hardware: 1,526 instruction forms, at least 2,000 random cases each, on six server CPUs from AMD and Intel. Values are
  identical. (Six more forms exist only on Knights Mill, which we could not get.) Exception flags were wrong for 358 forms when we first compared them; they are now part of the test.
- Each translation against the model, on any CPU.
- Random programs (`seqtest`): several functions with loops, calls, jumps into the middle and page faults, compared state by state with the model. More than a million
  without a difference in the last complete run ([51794401830](https://github.com/yafi-s/transplant/actions/runs/51794401830), 18f6a0c). In one of six the
  test stops before every single instruction, six million times in all, rebuilds the program's state as for a signal handler, and compares that too.
- 157 deliberate bugs in the translator (`tools/mutants.py`): 141 were caught, the other 16 have no visible effect, each for a reason that is written down
  ([tests/MUTANTS.md](tests/MUTANTS.md)).
- What random programs cannot see has 72 tests of its own (`tests/arrive.sh`, `vendor.sh`, `frozen.sh`): C++ exceptions, signals at bad moments, `fork` and `execve` during a
  translation, threads that end, code that changes, libraries that replace each other. 68 of them were seen to fail on a version before their fix.

It has been wrong before. A woken model once wrote "able" where the original wrote "unable"; a program that threw a C++ exception was aborted; and for
some hours the tool silently used the wrong vendor's table. Each of these is now a test.

## Limits

- This CPU does not clear the upper half of a 512-bit register when an ordinary instruction writes the lower one. Inside translated functions the tool keeps
  track of that exactly. In other code it sees it only if the lower half has changed; if not, the program goes on with a wrong upper half and no message.
- Instructions outside AVX-512 that the new CPU lacks end the program, except `serialize`. So does AMX.
- Not handled: AVX512-FP16, AMX, programs that use the `gs` register, what a signal handler reads from the saved AVX-512 state, Node.js with `io_uring` (CRIU cannot
  freeze it), a program that may not map any more memory. A signal with a handler costs about 130 µs, so a timer much faster than 3 kHz leaves no time for the program.
- Code without unwind information or symbols is followed from where it is entered. `rcpps` in such code is not found; the tool counts the places it left alone.
- It needs root, because CRIU does, and it stays attached to the program.

## Related work

[Dr.avx](https://github.com/solecnugit/Dr.avx) (CGO 2026) translates AVX-512 to AVX2 for programs it starts, on DynamoRIO. A patent of Montage Technology
(US 12817653) emulates missing instructions after moving a whole virtual machine. Chimera (EuroSys 2026) rewrites RISC-V extensions between unequal cores.
`rr` replays recordings across vendors. A longer, checked list with what we read of each: [paper/related.md](paper/related.md).
