# transplant

**Status: research prototype. It works on real programs and is tested hard, but do not trust it with anything you cannot lose.**

Freeze a running program on a server with AVX-512 and restore it on a CPU without: it dies within milliseconds, because its libraries chose
their code paths once, at start-up. Today's tools detect the mismatch and refuse, or pin snapshots to one kind of machine. `transplant` wakes the
program anyway. It goes on where it stopped, with the same output, at about the speed of code compiled for the new CPU.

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
   collectors work. Signals, page faults in the middle of an instruction, threads and `fork` are handled.
5. **Remember.** Translations are kept next to the snapshot. The next wake has them in place before the program runs.

The hard part is one rule: on a CPU with AVX-512, an ordinary AVX instruction also *clears* the upper half of its register. On the new CPU it cannot,
and does not trap. `src/xlate.rs` explains how the translation finds out.

## Same features, other numbers

`rcpps` and `rsqrtps` return approximations, and AMD and Intel use different tables. A program moved between them goes on with other numbers, without any
error, even if both CPUs have AVX-512. We measured it on PyTorch training a small transformer: moved from AMD to Intel with plain CRIU, 0 of 20 wakes
printed what the original went on to print; every other direction was right, 52 of 52. The cause is one kernel that Intel MKL picks on AMD CPUs
([how we know](https://github.com/yafi-s/transplant/blob/dev/eval/eval/vendor/README.md)).

`transplant wake` therefore replaces these instructions by the exact table of the CPU the snapshot comes from. With it, 16 of 16 such moves of
two PyTorch programs went on exactly as on the source machine; with plain CRIU, 0 of 16 of the same snapshots did. The tables agree with the hardware on all
2<sup>32</sup> inputs of both instructions, on every Intel and AMD CPU we could test. The idea is not new: Robert O'Callahan described the difference and this
remedy for recorded programs in [2021](https://robert.ocallahan.org/2021/09/emulating-amd-rsqrtss-etc-on-intel.html). Here it is applied to live ones.
The x87 functions (`fsin`, `fpatan`, ...) differ too, in the last of 64 bits; there is no table for those, so the tool says when a program uses one.

## Measured

All runs are on GitHub's free machines and can be repeated from the workflows. The full evaluation (27 programs, 162 snapshots,
[registered beforehand](https://github.com/yafi-s/transplant/blob/dev/eval/eval/PLAN.md)) is still to come; these are the results on the way there.

| | |
|---|---|
| Plain CRIU on CPUs without AVX-512 | 0 of 79 snapshots survive, 181 of 181 on CPUs with it ([details](gate/results.md)); 0 of 72 in the pilot |
| `transplant`, pilot (12 programs, among them bash, Python, NumPy, PyTorch; 72 snapshots; truth from the original machine) | 69 correct, none wrong, 3 crashed. The crash is fixed; the full run will show |
| Language model (SmolLM2-360M, llama.cpp), frozen mid-sentence on an EPYC 9V45, woken on an EPYC 7763 | 12 of 12 wakes that started wrote the rest of the text, 2,000 to 2,900 bytes, exactly as the original did. (4 did not start: a fault in the freezing script) |
| Speed on a Ryzen 7 5800X: 15 loops, the same C compiled for AVX2 and run natively, or compiled for AVX-512 and translated | 1.15 times the native time on average; from 0.5 (faster than native) to 1.6, and 6.7 for gathers ([`bench`](bench)) |
| Second wake of the same NumPy snapshot | first new line of output after 0.13 s instead of 0.46 s, no traps |

## Tested

- The software model against real hardware: 1,532 instruction forms, at least 2,000 random cases each, on six server CPUs from AMD and Intel. Values are
  identical. Exception flags were wrong for 358 forms when we first compared them; they are now part of the test.
- Each translation against the model: 1,191 forms, on any CPU.
- Random programs (`seqtest`): several functions with loops, calls, jumps into the middle and page faults, compared state by state with the model. The
  last complete runs were 1.1 million programs each, without a failure. Every failure it ever found is replayed first.
- Deliberate bugs (`tools/mutants.py`): does `seqtest` notice them?
- What random programs cannot see has tests of its own (`tests/c`): C++ exceptions, signal handlers, first calls into libraries.

It has been wrong before. A woken model once wrote "able" where the original wrote "unable"; a program that threw a C++ exception was aborted; and for
some hours the tool silently used the wrong vendor's table. Each of these is now a test.

## Limits

- Not handled: AVX512-FP16, AMX, programs that use the `gs` register, what a signal handler reads from the saved AVX-512 state, libraries loaded after
  waking (for the vendor tables only), Node.js with `io_uring` (CRIU cannot freeze it).
- Code without unwind information or symbols is followed from where it is entered. `rcpps` in such code is not found; the tool counts the places it left alone.
- It needs root, because CRIU does, and it stays attached to the program.

## Related work

[Dr.avx](https://github.com/solecnugit/Dr.avx) (CGO 2026) translates AVX-512 to AVX2 for programs it starts, on DynamoRIO. A patent of Montage Technology
(US 12817653) emulates missing instructions after moving a whole virtual machine. Chimera (EuroSys 2026) rewrites RISC-V extensions between unequal cores.
`rr` replays recordings across vendors. A longer, checked list with what we read of each: [paper/related.md](paper/related.md).
