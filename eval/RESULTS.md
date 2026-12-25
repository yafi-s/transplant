# Results

## The registered run

<!-- registered run: begin -->
Not made yet. `generate.py` fills in this section from the records.
<!-- registered run: end -->

# The runs before it

These runs came before the one registered in [`PLAN.md`](PLAN.md), each with another version of the tool, so they must not be added up.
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
| [51748540480](records/51748540480/table.md) | 679d187 | the first 12 | the same 72 as in 51726200319 | 0 | 72 | none |
| [51749962414](records/51749962414/table.md) | f622d90 | `torch_tf` | 18 new ones | 0 | 17 | 1 death |
| 51749962414 | f622d90 | `in_handler` | 18 new ones | 0 | 16 | `in_handler` 2 |

Run [51752251449](records/51752251449/table.md) (f622d90) woke the last two rows' snapshots again, each on two machines, with the same outcome for every snapshot.

The 12 programs of the first two runs are bash, perl, three of Python, four of NumPy and three of PyTorch.

**Wrong results**, where a program went on with wrong numbers and nothing warned of it:

- `regs_vex`, 2 of 2 snapshots with both versions. A VEX instruction clears the upper half of a register between the wake and the first trap, without changing the lower half.
  Nothing outside the program can see that. The tool keeps the old upper half.
- `in_handler`: all 3 snapshots that were *not* frozen inside the signal handler (1 of 12 in run 51745540040, 2 of 18 in run 51749962414). The interrupted loop is wrong from its first line.
  Probably the signal arrives between the wake and the first trap; not confirmed. The 27 frozen inside the handler passed.
- No real program has gone on with wrong numbers on a CPU without AVX-512 so far. That is an observation about these runs, not a guarantee.

**Hangs and deaths**

- The hang (`torch_tf`): the same snapshot hung in 30 of 50 wakes with that version and in 0 of 50 with main at 4ab3543, which fixed a race in the supervisor
  (run [51724751815](records/51724751815/table.md)).
- The three deaths: a panic of the supervisor at the first trap, in `torch_conv` twice and `torch_mlp` once. With main at 679d187 the same three
  snapshots pass (run 51748540480).
- A death with main at f622d90: one of 18 `torch_tf` snapshots, frozen on an EPYC 9V45, crashes with a segmentation fault 0.3 s after the wake, before its first line, each of the 3 times it was woken, on three machines.
  Two of 18 snapshots of the diagnostic `torch_ops`, from an EPYC 9V45 and a 9V74, die in the same way, after the same 6 traps in the C library. All three come from AMD machines (3 of 15 snapshots; from
  Intel 0 of 21). The cause is not known.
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

Nothing is missing here, nothing crashes, and the numbers change. Two causes were found.

**1. `rsqrtps` gives other results.** `torch_tf`, PyTorch training a small transformer. The cause is proven in [`vendor/README.md`](vendor/README.md).

| Run | main at | Method | Snapshots | AMD to Intel, wakes that pass | Other directions |
|---|---|---|---:|---:|---:|
| [51724877483](records/51724877483/table.md) | - | plain CRIU | 4 from AMD, 2 from Intel | **0 of 20** | 52 of 52 |
| [51733020734](records/51733020734/table.md) | fd0ec33 | transplant, not told where the snapshot came from | the same | **0 of 36** | 36 of 36 |
| [51735874323](records/51735874323/table.md) | ba9832f | transplant, told by hand (`TRANSPLANT_SOURCE`) | the same | **8 of 8** | 16 of 16 |
| [51752251449](records/51752251449/table.md) | f622d90 | transplant, told nothing | 6 from AMD, 12 from Intel | **30 of 30** | 96 of 96 |

In the second run the snapshots lacked `cpuinfo.img`, which CRIU writes only with `--cpu-cap=cpu`, and the tool said nothing. It warns now. The fourth run is the normal case: the snapshots have that file and
the tool is told nothing. The same wakes with plain CRIU: 0 of 30 from AMD to Intel, 96 of 96 in the other directions.

The price from AMD to Intel, in the fourth run: `torch_tf` ran at 0.78 (0.71 to 0.86) of its speed under plain CRIU, and each start took 0.47 s longer to find and replace 946 instructions. 1,293 more places could not be
judged and were left alone; if the program executes one of them, its results can still differ. In the third run it was 0.76, 1.4 s and 7,026 places. `torch_ops`, a diagnostic that hashes one PyTorch operation after
another, showed the same picture (AMD to Intel: plain CRIU 0 of 3, transplant 3 of 3, run 51749962414) and is not counted.

**2. Signal frames differ, between vendors and between Intel models.** The kernel stores the registers of an interrupted program on its stack, in the layout of the CPU it runs on. `in_handler` is a program frozen
inside a signal handler; when the handler returns on another CPU, the kernel reads the frame there. Run [51752251449](records/51752251449/table.md), main at f622d90, 16 snapshots frozen inside the handler. Plain CRIU and
transplant gave the same outcome in every wake:

| From | To | Wakes that pass | The others |
|---|---|---:|---|
| EPYC 9V45, 9V74 | EPYC 9V45, 9V74 | 16 of 16 | |
| Xeon 6975P-C | Xeon 6975P-C | 16 of 16 | |
| EPYC 9V45, 9V74 | Xeon 6973P-C, 6975P-C, 8573C | **0 of 40** | go on with wrong registers |
| Xeon 6975P-C | EPYC 9V45, 9V74 | **0 of 16** | go on with wrong registers |
| Xeon 6975P-C | Xeon 8573C | **0 of 8** | go on with wrong registers |
| Xeon 6975P-C | Xeon 6973P-C | **0 of 16** | die |

The two snapshots frozen outside the handler passed in every pairing. The layouts of the EPYC 9V45 and the Xeon 6975P-C are measured: the AVX-512 parts lie 256 bytes further on for the Xeon, and the whole area has
11,008 bytes instead of 2,432 ([`vendor/README.md`](vendor/README.md)). The three Xeons report different features: the 6975P-C has AMX and protection keys, the 6973P-C AMX only, the 8573C neither.
That these differences are the reason for the last two rows is likely but not traced.

## Beyond AVX-512

Which other CPU features differ between our machines, and which programs contain instructions of theirs: [`records/features/51747911264/table.md`](records/features/51747911264/table.md). Two programs of 26 were
stopped by one: `java` (`serialize`) and `llama` (AMX). Which libraries contain `rcpps` or `rsqrtps`: [`records/scan/51732947206/table.md`](records/scan/51732947206/table.md).

## Other tools

- **Plain CRIU** on the EPYC 7763: no wake has passed in any run.
- **Dr.avx**: no fair result yet. **Neither number below may be quoted as its success rate.**
  - Run 51735888117, 0 of 31 wakes: built with a compiler with which it cannot start `/bin/true`, on a system where even the official DynamoRIO cannot attach to a process.
  - Run [51748540480](records/51748540480/table.md), 0 of 72: built on Ubuntu 20.04 with GCC 9.4, as its authors describe, and run on Ubuntu 22.04. Every attempt ended with "unable to attach". Our script was the
    reason, at least in part: it attached to processes stopped with SIGSTOP. On the same machines Dr.avx attaches to a running bash and not to a stopped one. The script now holds the processes in a frozen
    control group instead; that has not been run yet.
  - Started from scratch in the same run, bash printed about 108,000 lines in 12 s under Dr.avx, 271,000 to 276,000 under `transplant run`, and 275,000 to 277,000 without a tool. `regs`, and NumPy with OpenBLAS' AVX-512
    kernels, crash under Dr.avx and run under `transplant run`.
- **Intel SDE** was used once, in the trial run 51639932555, before its licence had been considered. Those results are not used. It stays off unless a person starts the run by hand with the switch `sde`.
