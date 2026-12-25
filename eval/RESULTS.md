# Results so far

The full run registered in [`PLAN.md`](PLAN.md) has not been made yet. These are the runs before it, each with another version of the tool, so they must not be added up.
No version has been tried on all 30 programs.

**Words.** A *snapshot* is one freezing of a program. A *wake* is one attempt to go on from it; one snapshot can be woken several times, on several machines, with several
methods. A wake *passes* if every new line equals what the original went on to print and the program is still alive at the end.

**Where.** Every wake on a CPU without AVX-512 took place on an AMD EPYC 7763, the only such model we have been given. Other models are untested.

**Records.** [`records/`](records) holds the raw results and a complete table for each run. `python3 eval/table.py eval/records/RUN` makes the table again.

## Do woken programs print what the original printed?

First wakes with transplant, one per snapshot. "main at" is the commit of `main` with the same `src/`.

| Run | main at | Programs | Snapshots | Plain CRIU | transplant | Failures of transplant |
|---|---|---:|---:|---:|---:|---|
| [51722178407](records/51722178407/table.md) | 7a430af | 12 real | 72 | 0 | 71 | 1 hang |
| [51726200319](records/51726200319/table.md) | 7f13458 | the same 12 | 72 new ones | 0 | 69 | 3 deaths |
| [51735888117](records/51735888117/table.md) | ba9832f | 13 other real ones | 25 | 0 | 20 | `node_json` 2, `java` 2, `llama` 1 |
| [51738930868](records/51738930868/table.md) | a344c11 | the same 13 | the same 25 | 0 | 20 | the same 5 |
| [51745540040](records/51745540040/table.md) | 20c38aa | `llama_avx512` | 12 | 0 | 12 | none |
| 51735888117 | ba9832f | 3 constructed | 6 | 0 | 4 | `regs_vex` 2 |
| 51738930868 | a344c11 | the same 3 | the same 6 | 0 | 4 | `regs_vex` 2 |
| 51745540040 | 20c38aa | 2 constructed | 24 | 0 | 23 | `in_handler` 1 |

The 12 programs of the first two runs are bash, perl, three of Python, four of NumPy and three of PyTorch. They have not been run with a version later than 7f13458.

**Wrong results**, where a program went on with wrong numbers and nothing warned of it:

- `regs_vex`, 2 of 2 snapshots with both versions. A VEX instruction clears the upper half of a register between the wake and the first trap, without changing the lower half.
  Nothing outside the program can see that. The tool keeps the old upper half.
- `in_handler`, 1 of 12 snapshots, the only one that was not frozen inside the signal handler. Probably the signal arrived between the wake and the first trap; not confirmed.
- No real program has gone on with wrong numbers on a CPU without AVX-512 so far. That is an observation about these runs, not a guarantee.

**Hangs and deaths**

- The hang (`torch_tf`): the same snapshot hung in 30 of 50 wakes with that version and in 0 of 50 with main at 4ab3543, which fixed a race in the supervisor
  (run [51724751815](records/51724751815/table.md)).
- The three deaths: a panic of the supervisor at the first trap, in `torch_conv` twice and `torch_mlp` once. The code was changed since; these three snapshots have not been woken again.
- `node_json`: translations were placed too far away from the program. Changed in 26cd2fa, not repeated here yet.
- `java`: 1,357 and 468 correct lines, then the virtual machine reports a crash. It executes `serialize`, which Xeon 6975P-C has and the EPYC models do not. Plain CRIU from that Xeon to an
  EPYC 9V74 *with* AVX-512 dies at the same instruction, after 1,357 and 863 correct lines (run [51744362233](records/51744362233/table.md), main at 20c38aa). The report goes to standard output,
  so by our definitions these wakes are "wrong", not "dead".
- `llama`: used AMX, and does not survive CRIU between two machines with AMX either.

**How much was checked.** Fast programs were compared over hundreds of thousands of lines, slow ones over few: `openssl` 48, `llama_avx512` 30, `torch_tf` 12 in the first run. The tables give the number for
every wake.

## Speed

A woken program divided by the same program started from scratch on the same EPYC 7763, which then uses its own AVX2 code. Wakes and fresh starts alternate. Median, and lowest to highest.
Three versions of the tool, so rows of different runs are not comparable.

| Program | Speed | Range | Run, main at |
|---|---:|---|---|
| py_idle (sleeps most of the time) | 1.00 | 1.00 to 1.00 | 51726200319, 7f13458 |
| torch_mlp | 0.87 | 0.14 to 0.88 | 〃 |
| bash_loop | 0.64 | 0.64 to 0.66 | 〃 |
| perl_text | 0.64 | 0.63 to 0.65 | 〃 |
| py_json | 0.53 | 0.52 to 0.53 | 〃 |
| py_sqlite | 0.46 | 0.43 to 0.48 | 〃 |
| np_blas | 0.39 | 0.38 to 0.39 | 〃 |
| torch_tf | 0.25 | 0.15 to 0.36 | 〃 |
| np_blas_mt | 0.20 | 0.20 to 0.20 | 〃 |
| torch_conv | 0.15 | 0.14 to 0.16 | 〃 |
| np_ufunc | 0.12 | 0.12 to 0.12 | 〃 |
| np_sort | 0.10 | 0.03 to 0.11 | 〃 |
| gzip | 1.00 | 0.99 to 1.00 | 51738930868, a344c11 |
| zstd | 0.99 | 0.97 to 1.01 | 〃 |
| xz | 0.80 | 0.79 to 0.80 | 〃 |
| redis | 0.68 | 0.67 to 0.68 | 〃 |
| sqlite_cli | 0.68 | 0.65 to 0.70 | 〃 |
| x264 | 0.48 | 0.48 to 0.48 | 〃 |
| x265 | 0.40 | 0.40 to 0.41 | 〃 |
| ffmpeg_av1 | 0.24 | 0.24 to 0.24 | 〃 |
| go_hash | 0.071 | 0.071 to 0.071 | 〃 |
| openssl | 0.0033 | 0.0032 to 0.0033 | 〃 |
| llama_avx512 | 0.38 | 0.38 to 0.41 | 51745540040, 20c38aa |

`gzip`, `zstd` and `xz` contain little or no AVX-512 of their own; what is replaced there is mostly the C library. `node_json`, `java` and `llama` have no speed because no wake passed.

**Cold start.** In run 51738930868 (a344c11) the first new line came 0.05 to 0.74 s after the start of a wake, CRIU's restore included. The programs of that run start quickly by themselves (0.005 to 0.22 s), so
they show what a wake costs, not what a snapshot saves. A second wake, with the translations of the first beside the snapshot, was earlier for 5 programs (`x264` 0.19 s
instead of 0.74, `x265`, `gzip`, `xz`, `sqlite_cli`) and later for the other 6.

## Moves between two CPUs that both have AVX-512

Nothing is missing here, nothing crashes, and the numbers change. Two causes were found, both only from AMD to Intel.

**1. `rsqrtps` gives other results.** `torch_tf`, PyTorch training a small transformer. The cause is proven in [`vendor/README.md`](vendor/README.md).

| Run | main at | Method | Snapshots | AMD to Intel, wakes that pass | Other directions |
|---|---|---|---:|---:|---:|
| [51724877483](records/51724877483/table.md) | - | plain CRIU | 4 from AMD, 2 from Intel | **0 of 20** | 52 of 52 |
| [51733020734](records/51733020734/table.md) | fd0ec33 | transplant, not told where the snapshot came from | the same | **0 of 36** | 36 of 36 |
| [51735874323](records/51735874323/table.md) | ba9832f | transplant, told by hand (`TRANSPLANT_SOURCE`) | the same | **8 of 8** | 16 of 16 |

In the second run the snapshots lacked `cpuinfo.img`, which CRIU writes only with `--cpu-cap=cpu`, and the tool said nothing. It warns now. The normal case, a snapshot with that file and a tool that is told nothing,
has not been measured yet. `torch_tf` ran at 0.76 (0.74 to 0.81) of its speed under plain CRIU in the third run, and each start took 1.4 s longer to find and replace 946 instructions; 7,026 more places could not
be judged and were left alone. `torch_ops`, a diagnostic that hashes one PyTorch operation after another, showed the same picture and is not counted.

**2. Signal frames differ.** `in_handler` frozen inside its handler: plain CRIU from EPYC 9V45 to Xeon 6975P-C, 0 of 5 snapshots pass; frozen outside the handler, 1 of 1; AMD to AMD 3 of 3, Intel to Intel 3 of 3
(run 51745540040). The interrupted loop goes on with wrong registers. The frame on the stack holds the registers in the layout of the first CPU, and
the two layouts differ: the AVX-512 parts lie 256 bytes further on for Intel ([`vendor/README.md`](vendor/README.md)). Intel to AMD was not drawn, and transplant has not been
tried between two machines with AVX-512 here.

## Beyond AVX-512

Which other CPU features differ between our machines, and which programs contain instructions of theirs: [`records/features/51747911264/table.md`](records/features/51747911264/table.md). Two programs of 26 were
stopped by one: `java` (`serialize`) and `llama` (AMX). Which libraries contain `rcpps` or `rsqrtps`: [`records/scan/51732947206/table.md`](records/scan/51732947206/table.md).

## Other tools

- **Plain CRIU** on the EPYC 7763: no wake has passed in any run.
- **Dr.avx**: the records of run 51735888117 show 0 of 31 wakes. **They are not a fair result and must not be quoted**: it was built with a compiler with which it cannot start `/bin/true`, on a system where even the official
  DynamoRIO cannot attach to a process. Built on Ubuntu 20.04 with GCC 9.4, as its authors describe, it starts simple programs and can attach to them on Ubuntu 22.04. A run in that setting is under way.
- **Intel SDE** was used once, in the trial run 51639932555, before its licence had been considered. Those results are not used. It is switched off.
