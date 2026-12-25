# Results

## The registered run

<!-- registered run: begin -->
Tool: 18f6a0c, src/ as in main at 18f6a0c. Written by `generate.py` from the records of [51795011144](records/51795011144/table.md), [51797554668](records/51797554668/table.md); the plan is [`PLAN.md`](PLAN.md).

156 snapshots of 26 real programs and 24 of 4 constructed ones, frozen on AMD EPYC 9V45, AMD EPYC 9V74, Intel Xeon Platinum 8573C, woken on AMD EPYC 7763, AMD EPYC 9V74 with AVX-512 hidden (7 machines), watched for 30 s.

| First wakes that pass | criu | transplant | transplant+cached | transplant+trap | transplant+soft | control |
|---|---:|---:|---:|---:|---:|---:|
| real programs | 0 of 156 | 156 of 156 | 156 of 156 | 52 of 52 | 32 of 52 | 153 of 156 |
| constructed programs | 0 of 24 | 24 of 24 | 24 of 24 | 8 of 8 | 4 of 8 | 24 of 24 |

`transplant+cached` are second wakes. Failures of transplant among real programs: 0 with a wrong line, 0 dead, 0 hung, 0 not restored.

Speed against a fresh start on the same machine: geometric mean of the medians of 26 real programs **0.50**, from 0.16 to 1.00. Programs without a passing wake have none.

The last three columns: seconds from starting the program, or the wake with CRIU's restore included, to its first whole new line. Medians.

| Program | Snapshots | Plain CRIU | transplant | Other outcomes | Second wakes | Lines checked, fewest | Speed (lowest to highest) | Start: fresh | first wake | second wake |
|---|---:|---:|---:|---|---:|---:|---:|---:|---:|---:|
| bash_loop | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 430,330 | 0.64 (0.61 to 0.73) | 0.01 | 0.08 | 0.06 |
| perl_text | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 167,727 | 0.62 (0.62 to 0.63) | 0.01 | 0.06 | 0.05 |
| py_idle | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 598 | 1.00 (1.00 to 1.01) | 0.01 | 0.10 | 0.07 |
| py_json | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 32,350 | 0.53 (0.51 to 0.54) | 0.02 | 0.13 | 0.07 |
| py_sqlite | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 52,913 | 0.42 (0.38 to 0.45) | 0.02 | 0.14 | 0.07 |
| np_blas | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 15,189 | 0.40 (0.40 to 0.40) | 0.08 | 0.26 | 0.10 |
| np_blas_mt | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 369 | 0.23 (0.22 to 0.24) | 0.13 | 0.26 | 0.13 |
| np_sort | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 4,478 | 0.16 (0.16 to 0.16) | 0.08 | 0.36 | 0.15 |
| np_ufunc | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 7,485 | 0.19 (0.19 to 0.20) | 0.08 | 0.11 | 0.10 |
| torch_mlp | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 81,977 | 0.88 (0.87 to 0.89) | 1.12 | 0.33 | 0.17 |
| torch_tf | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 336 | 0.62 (0.27 to 1.03) | 4.35 | 1.02 | 0.31 |
| torch_conv | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 897 | 0.26 (0.24 to 0.29) | 1.13 | 1.04 | 0.22 |
| node_json | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 101,398 | 0.61 (0.61 to 0.63) | 0.03 | 0.21 | 0.09 |
| java | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 43,705 | 0.47 (0.37 to 0.54) | 0.11 | 0.27 | 0.19 |
| redis | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 166,390 | 0.68 (0.64 to 0.72) | 0.13 | 0.18 | 0.10 |
| sqlite_cli | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 64,949 | 0.66 (0.64 to 0.67) | 0.01 | 0.12 | 0.08 |
| gzip | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 6,790 | 0.99 (0.98 to 1.00) | 0.07 | 0.14 | 0.11 |
| zstd | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 9,527 | 1.00 (0.97 to 1.02) | 0.06 | 0.18 | 0.13 |
| xz | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 10,413 | 0.79 (0.78 to 0.79) | 0.11 | 0.19 | 0.11 |
| openssl | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 13,726 | 0.47 (0.47 to 0.47) | 0.01 | 0.10 | 0.08 |
| x264 | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 3,201 | 0.54 (0.53 to 0.55) | 0.19 | 0.85 | 0.23 |
| x265 | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 1,352 | 0.40 (0.39 to 0.40) | 0.23 | 0.93 | 0.30 |
| ffmpeg_av1 | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 2,929 | 0.23 (0.23 to 0.23) | 0.06 | 0.49 | 0.24 |
| llama | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 68 | 0.43 (0.40 to 0.43) | 0.28 | 0.30 | 0.23 |
| llama_avx512 | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 66 | 0.43 (0.41 to 0.48) | 0.30 | 0.33 | 0.27 |
| go_hash | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 130,421 | 0.98 (0.90 to 0.99) | 0.01 | 0.07 | 0.07 |
| regs (constructed) | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 30,272 | - | - | 0.07 | 0.06 |
| regs_vex (constructed) | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 26,737 | - | - | 0.07 | 0.05 |
| in_handler (constructed) | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 36,863 | - | - | 0.07 | 0.06 |
| throw (constructed) | 6 | 0 of 6 | 6 of 6 |  | 6 of 6 | 69,553 | 0.40 (0.37 to 0.41) | 0.01 | 0.10 | 0.06 |

First wakes start at very different times depending on where the program was frozen (on AMD, on Intel): `py_idle` 0.08 s, 0.13 s; `torch_tf` 0.53 s, 1.67 s; `redis` 0.13 s, 0.23 s; `xz` 0.15 s, 0.27 s; `ffmpeg_av1` 0.24 s, 0.75 s.

### Failures of transplant (first and second wakes): none

### Failures of the software-only control (`transplant+soft`), which is not the normal mode: 24

- `transplant+soft`: **np_blas_mt** `snap-8/np_blas_mt/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor (`51795011144/res-tgt-11`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined")
- `transplant+soft`: **regs_vex** `snap-4/regs_vex/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor (`51795011144/res-tgt-11`): wrong line, 0 good lines; first bad: {"line": 0, "got": "3119 eb6b0fdead3e1496", "want": "3119 865f5ea6d7c4ed2a"}; stats {"traps": 518980, "executed": 3642960, "cleared": 4128, "ambiguous": 8274144, "rewound": 0}
- `transplant+soft`: **torch_tf** `snap-11/torch_tf/0`, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 9V74 80-Core Processor (`51795011144/res-tgt-11`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined")
- `transplant+soft`: **llama** `snap-1/llama/0`, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`51795011144/res-tgt-17`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined")
- `transplant+soft`: **np_sort** `snap-1/np_sort/0`, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`51795011144/res-tgt-17`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined")
- `transplant+soft`: **x264** `snap-6/x264/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`51795011144/res-tgt-17`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined")
- `transplant+soft`: **llama_avx512** `snap-1/llama_avx512/0`, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`51795011144/res-tgt-4`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined")
- `transplant+soft`: **np_ufunc** `snap-1/np_ufunc/0`, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`51795011144/res-tgt-4`): wrong line, 2 good lines; first bad: {"line": 2, "got": "14076 5172ec834930bade", "want": "14076 2eb2613f05123ccc"}; stats {"traps": 431252, "executed": 4188641, "cleared": 141845, "ambiguous": 5143238, "rewound": 0}
- `transplant+soft`: **x265** `snap-7/x265/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`51795011144/res-tgt-4`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined")
- `transplant+soft`: **openssl** `snap-4/openssl/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`51795011144/res-tgt-7`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined")
- `transplant+soft`: **torch_conv** `snap-4/torch_conv/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`51795011144/res-tgt-7`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined")
- `transplant+soft`: **in_handler** `snap-6/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`51795011144/res-tgt-9`): stalled (fewer than 3 lines), 0 good lines; first bad: null; stats {"traps": 522405, "executed": 3741799, "cleared": 24432, "ambiguous": 8175120, "rewound": 0}
- `transplant+soft`: **in_handler** `snap-7/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`51797554668/res-tgt-10`): stalled (fewer than 3 lines), 0 good lines; first bad: null; stats {"traps": 527379, "executed": 3777462, "cleared": 24672, "ambiguous": 8252944, "rewound": 0}
- `transplant+soft`: **llama** `snap-9/llama/0`, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`51797554668/res-tgt-10`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined")
- `transplant+soft`: **np_blas_mt** `snap-9/np_blas_mt/0`, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`51797554668/res-tgt-10`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined")
- `transplant+soft`: **np_ufunc** `snap-10/np_ufunc/0`, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`51797554668/res-tgt-10`): wrong line, 9 good lines; first bad: {"line": 9, "got": "10999 1ebed8976da98afd", "want": "10999 b1c527ef399dd42e"}; stats {"traps": 432297, "executed": 4201245, "cleared": 142345, "ambiguous": 5155247, "rewound": 0}
- `transplant+soft`: **regs_vex** `snap-6/regs_vex/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`51797554668/res-tgt-10`): wrong line, 0 good lines; first bad: {"line": 0, "got": "3635 6836d567f9caa41e", "want": "3635 6f60568827a6b668"}; stats {"traps": 533690, "executed": 3746254, "cleared": 4240, "ambiguous": 8508848, "rewound": 0}
- `transplant+soft`: **x264** `snap-7/x264/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`51797554668/res-tgt-10`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined")
- `transplant+soft`: **llama_avx512** `snap-10/llama_avx512/0`, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`51797554668/res-tgt-18`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined")
- `transplant+soft`: **np_sort** `snap-9/np_sort/0`, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`51797554668/res-tgt-18`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined")
- `transplant+soft`: **openssl** `snap-6/openssl/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`51797554668/res-tgt-18`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined")
- `transplant+soft`: **torch_conv** `snap-6/torch_conv/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`51797554668/res-tgt-18`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined")
- `transplant+soft`: **torch_tf** `snap-4/torch_tf/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`51797554668/res-tgt-18`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined")
- `transplant+soft`: **x265** `snap-8/x265/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`51797554668/res-tgt-18`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined")

### Failures of plain CRIU between machines that both have AVX-512: 3

- `criu`: **torch_tf** `snap-11/torch_tf/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`51795011144/res-ctl-8`): wrong line, 0 good lines; first bad: {"line": 0, "got": "556 a130311de55ae46d", "want": "556 0b67272caafa5d31"}
- `criu`: **torch_tf** `snap-11/torch_tf/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`51795011144/res-ctl-8`): wrong line, 0 good lines; first bad: {"line": 0, "got": "602 d865973d5e1ff8c2", "want": "602 746b7bad9eb7eedf"}
- `criu`: **torch_tf** `snap-11/torch_tf/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`51795011144/res-ctl-8`): wrong line, 0 good lines; first bad: {"line": 0, "got": "669 642b6b448d249363", "want": "669 701b99d31ef37a2c"}

### Other tools, on the same snapshots

| Run | Wakes of real programs that pass |
|---|---|
| [51800569157](records/51800569157/table.md) | criu 0 of 156, transplant 156 of 156, dravx 5 of 156 |
| [51812932929](records/51812932929/table.md) | criu 0 of 156, transplant 156 of 156, sde 132 of 156 |

### Moves between two CPUs that both have AVX-512

| Run | Program | Direction | Plain CRIU | transplant |
|---|---|---|---:|---:|
| [51806956217](records/51806956217/table.md) | in_handler frozen inside | Intel to AMD | 0 of 30 | 30 of 30 |
| [51806956217](records/51806956217/table.md) | in_handler frozen inside | Intel to Intel | 51 of 60 | 60 of 60 |
| [51806956217](records/51806956217/table.md) | torch_tf | AMD to AMD | 15 of 15 | 15 of 15 |
| [51806956217](records/51806956217/table.md) | torch_tf | AMD to Intel | 0 of 30 | 30 of 30 |
| [51806956217](records/51806956217/table.md) | torch_tf | Intel to AMD | 15 of 15 | 15 of 15 |
| [51806956217](records/51806956217/table.md) | torch_tf | Intel to Intel | 30 of 30 | 30 of 30 |
<!-- registered run: end -->

### What these numbers do and do not say

Written by hand; the runs are those named above and here.

- **Where.** Of the 7 machines without AVX-512 in the two halves, 6 were AMD EPYC 7763 and one an EPYC 9V74 whose virtual machine hides AVX-512. No Intel CPU without AVX-512 was among them. The programs were frozen on EPYC
  9V45, 9V74 and Xeon 8573C.
- **The interval** treats 180 snapshots as independent. They come from 60 starts of 30 programs, three snapshots each.
- **Start-up.** Most of these programs start in under 0.1 s, and for them a wake is slower than a fresh start: over all 26, the median time to the first new line is 0.08 s fresh, 0.20 s for a first wake and 0.11 s for a second.
  The programs that take long to start gain: `torch_tf` 4.35 s fresh, 1.02 s first wake, 0.31 s second; `torch_mlp` 1.12, 0.33 and 0.17 s; `torch_conv` 1.13, 1.04 and 0.22 s. The 1.02 s of `torch_tf` stand for two
  cases: 0.52 to 0.55 s for snapshots from an EPYC, 1.49 to 1.70 s for those from a Xeon, where 0.65 s go into searching for instructions whose results differ between the vendors. Files are in the page cache in all cases.
- **`llama`** passes because no CPU with AMX happened to freeze it. On one that has AMX it is expected to fail (run 51735888117).
- **Software only** (`transplant+soft`, a control and not the normal mode): 36 of 60 snapshots pass (32 of 52 real, 4 of 8 constructed). Four go on with wrong numbers, `np_ufunc` and `regs_vex` twice each; probably because VEX instructions between two traps clear upper
  halves unseen, which is not proven. 20 stall, which means fewer than three lines in 30 s. In 18 of these our own script failed and recorded "harness error"; repeated in run
  [51808555735](records/51808555735/table.md), all 18 stalled again. They were still executing, only very slowly.
- **Dr.avx** (run 51800569157): 5 of 156, all `perl_text`; 0 of 24 constructed ones. The sixth `perl_text` went on with a wrong number. 106 of the 180 left a report of an internal crash of DynamoRIO. In 33 it could attach to no process of the
  program and in 25 to only some; those are failures to attach, not to translate. It had one attempt per process, before the program ran on. bash, frozen and restored on the same machines and attached in the same way, went on in 3 of 3
  trials.
- **Intel SDE** (run [51812932929](records/51812932929/table.md), version 10.17, two EPYC 7763): attached to the restored programs before they ran on, it passes 132 of 156 wakes of real programs and 4 of 24 of constructed ones;
  transplant 156 and 24 in the same run. At the end of 178 of the 180 wakes SDE's libraries were in the program; the other two programs had died.
  - 36 wakes go on with wrong lines, and every one of them is a snapshot with a thread at or near AVX-512 code. Without such a thread 124 of 128 pass and the other 4 stall. With one, 12 of 52 pass. The likely reason is not a
    mistake in SDE's arithmetic: plain CRIU does not bring the AVX-512 registers back on a CPU that has none, so SDE cannot know what was in them. We did not trace that.
  - 6 wakes of the two `llama` programs stall, which means fewer than three lines in 30 s; they run, slowly. 2 wakes die.
  - Speed: in the wakes that pass, SDE prints 0.12 times as many lines per second as transplant (18f6a0c) on the same snapshot; geometric mean over the medians of 26 programs, from 0.017 (`go_hash`) to 1.0 (`py_idle`,
    which mostly sleeps).
  - It is meant for developing and testing software, not for this. We publish numbers only, none of its messages.
- **Between machines with AVX-512**, `in_handler` was frozen inside its handler in all six snapshots, by chance, and only on Xeon 8573C. The registered run therefore says nothing about the other cases.

### Extra runs for `in_handler`, not part of the registered run

Decided before their results were known, with the same commit of the tool, on older snapshots: runs [51809543547](records/51809543547/table.md) and [51810587626](records/51810587626/table.md), 26 snapshots, every one on 18 machines.
transplant passed every wake.

| Frozen | From | To | Plain CRIU, wakes | transplant, wakes |
|---|---|---|---:|---:|
| inside the handler | AMD | AMD | 68 of 68 | 68 of 68 |
| inside the handler | AMD | EPYC 7763, no AVX-512 | 0 of 12 | 12 of 12 |
| inside the handler | AMD | Intel | 0 of 100 | 100 of 100 |
| inside the handler | Intel | AMD | 0 of 68 | 68 of 68 |
| inside the handler | Intel | EPYC 7763, no AVX-512 | 0 of 12 | 12 of 12 |
| inside the handler | Intel | Intel | 40 of 100 | 100 of 100 |
| outside the handler | AMD | AMD | 19 of 19 | 19 of 19 |
| outside the handler | AMD | EPYC 7763, no AVX-512 | 0 of 5 | 5 of 5 |
| outside the handler | AMD | Intel | 30 of 30 | 30 of 30 |
| outside the handler | Intel | AMD | 19 of 19 | 19 of 19 |
| outside the handler | Intel | EPYC 7763, no AVX-512 | 0 of 5 | 5 of 5 |
| outside the handler | Intel | Intel | 30 of 30 | 30 of 30 |

The version 3a82c9e had failed all 18 wakes of the six snapshots frozen outside the handler on machines without AVX-512.

## The second registered run

<!-- second registered run: begin -->
Not made yet. Its plan is in [`PLAN.md`](PLAN.md).
<!-- second registered run: end -->

### What these numbers do and do not say

Written by hand.

- **`regs`** (constructed, no speed against a fresh start) prints half as many lines per second as in the first run: 525 to 528 against about 1,010 on the same model of CPU, for all six snapshots. Its results are right. The developers'
  explanation, which they reproduced and we have not checked: 99 % of its time is a waiting loop of its own, `dec ecx; jne`, whose four translated bytes now lie across the border of a cache line, so that a round takes two cycles
  instead of one. In the version of the first run they happened to lie within one line.
- **Second wakes are slower than in the first run**: 0.15 s to the first new line instead of 0.11 s, median over the 26 real programs. By the tool's own account the largest item is finding out where every thread stands, for instance
  0.08 s of the 0.15 s of `gzip`. First wakes are faster at the median (0.17 s instead of 0.20 s), but not everywhere: `np_sort` 0.47 instead of 0.36 s, most of it translation; `torch_mlp` 0.42 instead of 0.33 s, where the
  first run had snapshots from AMD only.
- **`torch_mlp`** runs at 0.65 of a fresh start, below the 0.88 of the first run, because half of its snapshots now come from Intel, where it runs other code: 0.96 from AMD, 0.34 from Intel.
- **`llama`** has 4 snapshots instead of 6. Frozen on a Xeon 6975P-C, which has AMX, the original died while CRIU took its second snapshot. The one snapshot from there fails with transplant and is counted as a failure. The snapshot
  itself is broken: with plain CRIU on an EPYC 9V45 with AVX-512 it dies at the same address (run 51818996226).


# The runs before them

These runs came before the first registered one, each with another version of the tool, so they must not be added up.
None of these versions was tried on all 30 programs.

**Words.** A *snapshot* is one freezing of a program. A *wake* is one attempt to go on from it; one snapshot can be woken several times, on several machines, with several
methods. A wake *passes* if every new line equals what the original went on to print and the program is still alive at the end.

**Where.** Every wake on a CPU without AVX-512 took place on an AMD EPYC 7763, with one kind of exception: in runs 51767913151 and 51786725099 one machine of five each was an EPYC 9V74 whose virtual machine hides AVX-512. Other models are untested.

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

| [51766654791](records/51766654791/table.md) | 3a82c9e of `dev/rc` | `java` | 8 new ones | 0 | 8 | none |
| 51766654791 | 3a82c9e | `regs_vex` | 8 new ones | 0 | 8 | none |
| 51766654791 | 3a82c9e | `in_handler` | 8 new ones | 0 | 4 | `in_handler` 4 |
| [51767913151](records/51767913151/table.md) | 3a82c9e | `torch_tf` | the same 18 as in 51749962414 | 0 | 18 | none |
| 51767913151 | 3a82c9e | `in_handler` | the same 18 | 0 | 16 | `in_handler` 2 |

In the last two runs each snapshot was woken on several machines, 2 and 5 of them without AVX-512, with the same outcome for every snapshot. Run [51752251449](records/51752251449/table.md) (f622d90) woke the snapshots of 51749962414 again, each on two machines, with the same outcome for every snapshot.

The 12 programs of the first two runs are bash, perl, three of Python, four of NumPy and three of PyTorch.

**Wrong results**, where a program went on with wrong numbers and nothing warned of it:

- `regs_vex`, 2 of 2 snapshots with ba9832f and a344c11; 0 of 8 other snapshots with 3a82c9e. A VEX instruction clears the upper half of a register between the wake and the first trap, without changing the lower half.
  Nothing outside the program can see that. The tool kept the old upper half.
- `in_handler`: all 7 snapshots that were *not* frozen inside the signal handler (1 of 12 in run 51745540040, 2 of 18 in run 51749962414 and again in 51767913151, 4 of 8 in run 51766654791), in every wake. The interrupted
  loop is wrong from its first line. The developers' explanation: CRIU lets an expired timer through before the tool is attached, and the frame the new kernel then writes has no upper halves. The fix after
  3a82c9e passed all 6 of these snapshots that were woken again (see the extra runs above). The 31 frozen inside the handler passed.
- No real program has gone on with wrong numbers on a CPU without AVX-512 so far. That is an observation about these runs, not a guarantee.

**Hangs and deaths**

- The hang (`torch_tf`): the same snapshot hung in 30 of 50 wakes with that version and in 0 of 50 with main at 4ab3543, which fixed a race in the supervisor
  (run [51724751815](records/51724751815/table.md)).
- The three deaths: a panic of the supervisor at the first trap, in `torch_conv` twice and `torch_mlp` once. With main at 679d187 the same three
  snapshots pass (run 51748540480).
- A death with main at f622d90: one of 18 `torch_tf` snapshots, frozen on an EPYC 9V45, crashes with a segmentation fault 0.3 s after the wake, before its first line, each of the 3 times it was woken, on three machines.
  Two of 18 snapshots of the diagnostic `torch_ops`, from an EPYC 9V45 and a 9V74, die in the same way, after the same 6 traps in the C library. All three come from AMD machines (3 of 15 snapshots; from
  Intel 0 of 21). The thread that does the work after the wake had no memory area of its own. With 3a82c9e all 36 snapshots passed, on 5 machines each (run 51767913151).
- `node_json`: translations were placed too far away from the program. Changed in 26cd2fa, not repeated here yet.
- `java`: 1,357 and 468 correct lines, then the virtual machine reports a crash. It executes `serialize`, which Xeon 6975P-C has and the EPYC models do not. Plain CRIU from that Xeon to an
  EPYC 9V74 *with* AVX-512 dies at the same instruction, after 1,357 and 863 correct lines (run [51744362233](records/51744362233/table.md), main at 20c38aa). The report goes to standard output,
  so by our definitions these wakes are "wrong", not "dead". With 3a82c9e it passes (run 51766654791): from a Xeon 8573C, where plain CRIU dies at `serialize` on every EPYC with AVX-512 (0 of 8 wakes),
  transplant passed 8 of 8 there and 4 of 4 on the EPYC 7763. That is 2 snapshots; none came from a Xeon 6975P-C this time.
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
| [51767913151](records/51767913151/table.md) | 3a82c9e | transplant, told nothing | the same | **42 of 42** | 192 of 192 |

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

The two snapshots frozen outside the handler passed in every pairing. The layouts are measured: the AVX-512 parts lie 256 bytes further on for the Xeons than for the
EPYCs ([`vendor/README.md`](vendor/README.md)). The Intel machines differ in size and in the parts they know: a frame from a Xeon 6975P-C has 2,816 bytes and names protection keys and AMX, while the 8573C and 8370C we woke on
know 2,688 bytes and neither. The 6973P-C has not been measured. That these differences are the reason for the last two rows is likely but not traced.

The candidate 3a82c9e rewrites every frame whose size or parts differ from those of the new kernel. Frozen inside the handler, 4 snapshots of run [51766654791](records/51766654791/table.md) and the 16 of the table above again, run
[51767913151](records/51767913151/table.md), between machines with AVX-512:

| From | To | Plain CRIU, wakes | transplant, wakes |
|---|---|---:|---:|
| EPYC 9V45, 9V74 | EPYC 9V45, 9V74 | 56 of 56 | 56 of 56 |
| EPYC 9V45, 9V74 | Xeon 6975P-C | 0 of 44 | 44 of 44 |
| EPYC 9V45, 9V74 | Xeon 8370C | 0 of 8 | 8 of 8 |
| EPYC 9V45, 9V74 | Xeon 8573C | 0 of 10 | 10 of 10 |
| Xeon 6975P-C | EPYC 9V45, 9V74 | 0 of 52 | 52 of 52 |
| Xeon 6975P-C | Xeon 6975P-C | 42 of 42 | 42 of 42 |
| Xeon 6975P-C | Xeon 8370C | 0 of 8 | 8 of 8 |
| Xeon 6975P-C | Xeon 8573C | 0 of 9 | 9 of 9 |
| Xeon 8573C | EPYC 9V45, 9V74 | 0 of 4 | 4 of 4 |
| Xeon 8573C | Xeon 6975P-C | 2 of 2 | 2 of 2 |
| Xeon 8573C | another Xeon 8573C | **0 of 1** | 1 of 1 |

The last row is the same model twice: the machine that froze the program had AMX and protection keys in its frames, the other one did not. No Xeon 6973P-C was drawn, so the pairing that dies with plain CRIU has not been tried with
the candidate. AMX tiles and protection keys are not carried over.

## Beyond AVX-512

Which other CPU features differ between our machines, and which programs contain instructions of theirs: [`records/features/51747911264/table.md`](records/features/51747911264/table.md). Two programs of 26 were
stopped by one: `java` (`serialize`) and `llama` (AMX). Which libraries contain `rcpps` or `rsqrtps`: [`records/scan/51732947206/table.md`](records/scan/51732947206/table.md).

## Other tools

- **Plain CRIU** on the EPYC 7763: no wake has passed in any run.
- **Dr.avx**, attached to restored programs. The result to quote is that of the registered run, above. These were two rehearsals.
  - Runs [51786725099](records/51786725099/table.md) and [51788521052](records/51788521052/table.md), the same 18 snapshots of three programs (`bash_loop`, `py_idle`, `np_blas`), Ubuntu 22.04: **0 of 18 in both**. Dr.avx attached to
    17 of 18 programs each time, and all of them ended before printing a line. 15 of the 17 left a report of an internal crash of DynamoRIO, the framework Dr.avx is built on. transplant (3a82c9e) passed 18 of 18 in the first run.
  - The control: bash, started, frozen and restored on a machine without AVX-512 and attached in exactly the same way, went on printing in 4 of 4 trials (run 51788521052). So neither CRIU nor our way of attaching is enough to
    explain the crashes; the snapshots from AVX-512 machines are. Which instruction or state DynamoRIO fails on is not known.
  - The remaining program could not be attached to, in both runs. Its second thread died of an AVX-512 instruction; probably Dr.avx only stops the first thread in time.
  - Version 10.0.20465 of DynamoRIO in Dr.avx at commit 5ad5201. Its launcher has the option `-attach`; whether its authors meant that for a program that already uses AVX-512 we do not know.
- Dr.avx, older runs. **Neither of these two numbers may be quoted as its success rate.**
  - Run 51735888117, 0 of 31 wakes: built with a compiler with which it cannot start `/bin/true`, on a system where even the official DynamoRIO cannot attach to a process.
  - Run [51748540480](records/51748540480/table.md), 0 of 72: built on Ubuntu 20.04 with GCC 9.4, as its authors describe, and run on Ubuntu 22.04. Every attempt ended with "unable to attach". Our script was the
    reason, at least in part: it attached to processes stopped with SIGSTOP. On the same machines Dr.avx attaches to a running bash and not to a stopped one. The script now holds the processes in a frozen
    control group instead.
  - Started from scratch in the same run, bash printed about 108,000 lines in 12 s under Dr.avx, 271,000 to 276,000 under `transplant run`, and 275,000 to 277,000 without a tool. `regs`, and NumPy with OpenBLAS' AVX-512
    kernels, crash under Dr.avx and run under `transplant run`.
- **Intel SDE**: the result is that of the registered run, above. It had been used once before, in the trial run 51639932555, before its licence had been considered; those results are not used. It stays off unless a person starts the run by hand with the switch `sde`.
