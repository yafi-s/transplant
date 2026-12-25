Tool: 18f6a0c, src/ as in main at 18f6a0c. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|
| bash_loop | 6 | 1 / 1 of 6 | - | - | - |
| perl_text | 6 | 0 / 0 of 6 | - | - | - |
| py_idle | 6 | 0 / 0 of 6 | - | - | - |
| py_json | 6 | 0 / 0 of 6 | - | - | - |
| py_sqlite | 6 | 0 / 0 of 6 | - | - | - |
| np_blas | 6 | 0 / 0 of 12 | - | - | - |
| np_blas_mt | 6 | 5 / 1 of 24 | - | - | - |
| np_sort | 6 | 2 / 2 of 12 | - | - | - |
| np_ufunc | 6 | 0 / 1 of 12 | - | - | - |
| torch_mlp | 6 | 0 / 0 of 24 | - | - | - |
| torch_tf | 6 | 2 / 0 of 48 | **0**/18, 18 dead | **18**/18 | **60**/90, 30 different |
| torch_conv | 6 | 1 / 0 of 24 | - | - | - |
| node_json | 6 | 0 / 1 of 42 | - | - | - |
| java | 6 | 1 / 0 of 78 | - | - | - |
| redis | 6 | 0 / 0 of 36 | - | - | - |
| sqlite_cli | 6 | 0 / 0 of 18 | - | - | - |
| gzip | 6 | 0 / 0 of 24 | - | - | - |
| zstd | 6 | 0 / 0 of 36 | - | - | - |
| xz | 6 | 0 / 0 of 36 | - | - | - |
| openssl | 6 | 3 / 1 of 6 | - | - | - |
| x264 | 6 | 2 / 2 of 54 | - | - | - |
| x265 | 6 | 5 / 0 of 72 | - | - | - |
| ffmpeg_av1 | 6 | 1 / 0 of 84 | - | - | - |
| llama | 6 | 3 / 0 of 12 | - | - | - |
| llama_avx512 | 6 | 0 / 2 of 12 | - | - | - |
| go_hash | 6 | 0 / 0 of 39 | - | - | - |
| regs (constructed) | 6 | 0 / 6 of 6 | - | - | - |
| regs_vex (constructed) | 6 | 0 / 6 of 6 | - | - | - |
| in_handler (constructed) | 6 | 0 / 6 of 6 | **0**/18, 18 dead | **18**/18 | **51**/90, 39 different |
| throw (constructed) | 6 | 0 / 2 of 10 | - | - | - |

## Totals

| | criu | transplant | control |
|---|---|---|---|
| All real programs | 0/18 (0-18 %) | 18/18 (82-100 %) | 60/90 (56-76 %) |
| Only snapshots whose control was identical | 0/18 (0-18 %) | 18/18 (82-100 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/3 (0-56 %) | 3/3 (44-100 %) | |
| Constructed programs | 0/18 (0-18 %) | 18/18 (82-100 %) | 51/90 (46-66 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| torch_tf | 152, 358 | - | 0 | - | - | 125 | 0 | 18/18 | 0 | - |
| in_handler | 18663, 18864 | - | 0 | - | - | 3 | 0 | 18/18 | 0 | - |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|

## Between machines that both have AVX-512

| Program | From | To | criu | transplant |
|---|---|---|---|---|
| in_handler | Intel | AMD | **0**/30, 30 different | **30**/30 |
| in_handler | Intel | Intel | **51**/60, 9 different | **60**/60 |
| torch_tf | AMD | AMD | **15**/15 | **15**/15 |
| torch_tf | AMD | Intel | **0**/30, 30 different | **30**/30 |
| torch_tf | Intel | AMD | **15**/15 | **15**/15 |
| torch_tf | Intel | Intel | **30**/30 | **30**/30 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| in_handler | Intel | AMD | 30 | **0** (0 to 0) | **0** (0 to 0) | **6** (5 to 6) | **0.97** (0.958 to 0.994) | 0 |
| in_handler | Intel | AMD, no AVX-512 | 18 | **0** (0 to 0) | **0** (0 to 0) | **8** (8 to 9) | - | 0 |
| torch_tf | AMD | Intel | 30 | **946** (946 to 946) | **0** (0 to 0) | **435** (416 to 585) | **0.767** (0.712 to 1.03) | 0 |
| torch_tf | Intel | AMD | 15 | **946** (946 to 946) | **0** (0 to 0) | **456** (435 to 511) | **1** (0.927 to 1.12) | 0 |
| torch_tf | Intel | AMD, no AVX-512 | 9 | **946** (946 to 946) | **0** (0 to 0) | **641** (629 to 656) | - | 0 |

## Failures of transplant (first and second wakes): none



## Failures of the control with the software model outside the program (`transplant+trap`): none



## Failures of the software-only control (`transplant+soft`), which is not the normal mode: none



## Failures of plain CRIU between machines that both have AVX-512: 69

- `criu`: **in_handler** `snap-6/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-10`): wrong line, 8835 good lines; first bad: {"line": 0, "got": "m 2863 984db1ce46ee5a9e", "want": "m 2863 20c92a781eb44a4e", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-10`): wrong line, 8843 good lines; first bad: {"line": 0, "got": "m 6317 6a3a0deffbec69d3", "want": "m 6317 b591161a4da2e7d9", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-10`): wrong line, 8864 good lines; first bad: {"line": 0, "got": "m 7439 9ebec83a8a98f341", "want": "m 7439 b52e0663e6efbc3e", "stream": "m"}
- `criu`: **in_handler** `snap-7/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-10`): wrong line, 8855 good lines; first bad: {"line": 0, "got": "m 2882 cfc94707511411bb", "want": "m 2882 f67d0da201435cf9", "stream": "m"}
- `criu`: **in_handler** `snap-7/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-10`): wrong line, 8848 good lines; first bad: {"line": 0, "got": "m 3953 d237fdff96ccd40d", "want": "m 3953 58a6219fd5ee93a6", "stream": "m"}
- `criu`: **in_handler** `snap-7/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-10`): wrong line, 8849 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-11`): wrong line, 8203 good lines; first bad: {"line": 0, "got": "m 2863 984db1ce46ee5a9e", "want": "m 2863 20c92a781eb44a4e", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-11`): wrong line, 8187 good lines; first bad: {"line": 0, "got": "m 6317 6a3a0deffbec69d3", "want": "m 6317 b591161a4da2e7d9", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-11`): wrong line, 8211 good lines; first bad: {"line": 0, "got": "m 7439 9ebec83a8a98f341", "want": "m 7439 b52e0663e6efbc3e", "stream": "m"}
- `criu`: **torch_tf** `snap-11/torch_tf/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-11`): wrong line, 0 good lines; first bad: {"line": 0, "got": "556 a130311de55ae46d", "want": "556 0b67272caafa5d31"}
- `criu`: **torch_tf** `snap-11/torch_tf/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-11`): wrong line, 0 good lines; first bad: {"line": 0, "got": "602 d865973d5e1ff8c2", "want": "602 746b7bad9eb7eedf"}
- `criu`: **torch_tf** `snap-11/torch_tf/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-11`): wrong line, 0 good lines; first bad: {"line": 0, "got": "669 642b6b448d249363", "want": "669 701b99d31ef37a2c"}
- `criu`: **torch_tf** `snap-11/torch_tf/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-12`): wrong line, 0 good lines; first bad: {"line": 0, "got": "556 a130311de55ae46d", "want": "556 0b67272caafa5d31"}
- `criu`: **torch_tf** `snap-11/torch_tf/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-12`): wrong line, 0 good lines; first bad: {"line": 0, "got": "602 d865973d5e1ff8c2", "want": "602 746b7bad9eb7eedf"}
- `criu`: **torch_tf** `snap-11/torch_tf/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-12`): wrong line, 0 good lines; first bad: {"line": 0, "got": "669 642b6b448d249363", "want": "669 701b99d31ef37a2c"}
- `criu`: **torch_tf** `snap-11/torch_tf/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-13`): wrong line, 0 good lines; first bad: {"line": 0, "got": "556 a130311de55ae46d", "want": "556 0b67272caafa5d31"}
- `criu`: **torch_tf** `snap-11/torch_tf/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-13`): wrong line, 0 good lines; first bad: {"line": 0, "got": "602 d865973d5e1ff8c2", "want": "602 746b7bad9eb7eedf"}
- `criu`: **torch_tf** `snap-11/torch_tf/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-13`): wrong line, 0 good lines; first bad: {"line": 0, "got": "669 642b6b448d249363", "want": "669 701b99d31ef37a2c"}
- `criu`: **torch_tf** `snap-11/torch_tf/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-14`): wrong line, 0 good lines; first bad: {"line": 0, "got": "556 a130311de55ae46d", "want": "556 0b67272caafa5d31"}
- `criu`: **torch_tf** `snap-11/torch_tf/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-14`): wrong line, 0 good lines; first bad: {"line": 0, "got": "602 d865973d5e1ff8c2", "want": "602 746b7bad9eb7eedf"}
- `criu`: **torch_tf** `snap-11/torch_tf/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-14`): wrong line, 0 good lines; first bad: {"line": 0, "got": "669 642b6b448d249363", "want": "669 701b99d31ef37a2c"}
- `criu`: **in_handler** `snap-6/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-15`): wrong line, 10453 good lines; first bad: {"line": 0, "got": "m 2863 984db1ce46ee5a9e", "want": "m 2863 20c92a781eb44a4e", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-15`): wrong line, 10519 good lines; first bad: {"line": 0, "got": "m 6317 6a3a0deffbec69d3", "want": "m 6317 b591161a4da2e7d9", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-15`): wrong line, 10577 good lines; first bad: {"line": 0, "got": "m 7439 9ebec83a8a98f341", "want": "m 7439 b52e0663e6efbc3e", "stream": "m"}
- `criu`: **in_handler** `snap-7/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-15`): wrong line, 10608 good lines; first bad: {"line": 0, "got": "m 2882 cfc94707511411bb", "want": "m 2882 f67d0da201435cf9", "stream": "m"}
- `criu`: **in_handler** `snap-7/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-15`): wrong line, 10561 good lines; first bad: {"line": 0, "got": "m 3953 d237fdff96ccd40d", "want": "m 3953 58a6219fd5ee93a6", "stream": "m"}
- `criu`: **in_handler** `snap-7/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-15`): wrong line, 10589 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}
- `criu`: **torch_tf** `snap-11/torch_tf/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-16`): wrong line, 0 good lines; first bad: {"line": 0, "got": "556 a130311de55ae46d", "want": "556 0b67272caafa5d31"}
- `criu`: **torch_tf** `snap-11/torch_tf/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-16`): wrong line, 0 good lines; first bad: {"line": 0, "got": "602 d865973d5e1ff8c2", "want": "602 746b7bad9eb7eedf"}
- `criu`: **torch_tf** `snap-11/torch_tf/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-16`): wrong line, 0 good lines; first bad: {"line": 0, "got": "669 642b6b448d249363", "want": "669 701b99d31ef37a2c"}
- `criu`: **torch_tf** `snap-11/torch_tf/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-17`): wrong line, 0 good lines; first bad: {"line": 0, "got": "556 a130311de55ae46d", "want": "556 0b67272caafa5d31"}
- `criu`: **torch_tf** `snap-11/torch_tf/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-17`): wrong line, 0 good lines; first bad: {"line": 0, "got": "602 d865973d5e1ff8c2", "want": "602 746b7bad9eb7eedf"}
- `criu`: **torch_tf** `snap-11/torch_tf/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-17`): wrong line, 0 good lines; first bad: {"line": 0, "got": "669 642b6b448d249363", "want": "669 701b99d31ef37a2c"}
- `criu`: **in_handler** `snap-6/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): wrong line, 6880 good lines; first bad: {"line": 0, "got": "m 2863 984db1ce46ee5a9e", "want": "m 2863 20c92a781eb44a4e", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): wrong line, 6862 good lines; first bad: {"line": 0, "got": "m 6317 6a3a0deffbec69d3", "want": "m 6317 b591161a4da2e7d9", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): wrong line, 6849 good lines; first bad: {"line": 0, "got": "m 7439 9ebec83a8a98f341", "want": "m 7439 b52e0663e6efbc3e", "stream": "m"}
- `criu`: **torch_tf** `snap-11/torch_tf/0`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): wrong line, 0 good lines; first bad: {"line": 0, "got": "556 a130311de55ae46d", "want": "556 0b67272caafa5d31"}
- `criu`: **torch_tf** `snap-11/torch_tf/1`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): wrong line, 0 good lines; first bad: {"line": 0, "got": "602 d865973d5e1ff8c2", "want": "602 746b7bad9eb7eedf"}
- `criu`: **torch_tf** `snap-11/torch_tf/2`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): wrong line, 0 good lines; first bad: {"line": 0, "got": "669 642b6b448d249363", "want": "669 701b99d31ef37a2c"}
- `criu`: **torch_tf** `snap-11/torch_tf/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-1`): wrong line, 0 good lines; first bad: {"line": 0, "got": "556 a130311de55ae46d", "want": "556 0b67272caafa5d31"}
- `criu`: **torch_tf** `snap-11/torch_tf/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-1`): wrong line, 0 good lines; first bad: {"line": 0, "got": "602 d865973d5e1ff8c2", "want": "602 746b7bad9eb7eedf"}
- `criu`: **torch_tf** `snap-11/torch_tf/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-1`): wrong line, 0 good lines; first bad: {"line": 0, "got": "669 642b6b448d249363", "want": "669 701b99d31ef37a2c"}
- `criu`: **torch_tf** `snap-11/torch_tf/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-2`): wrong line, 0 good lines; first bad: {"line": 0, "got": "556 a130311de55ae46d", "want": "556 0b67272caafa5d31"}
- `criu`: **torch_tf** `snap-11/torch_tf/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-2`): wrong line, 0 good lines; first bad: {"line": 0, "got": "602 d865973d5e1ff8c2", "want": "602 746b7bad9eb7eedf"}
- `criu`: **torch_tf** `snap-11/torch_tf/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-2`): wrong line, 0 good lines; first bad: {"line": 0, "got": "669 642b6b448d249363", "want": "669 701b99d31ef37a2c"}
- `criu`: **in_handler** `snap-6/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-3`): wrong line, 10447 good lines; first bad: {"line": 0, "got": "m 2863 984db1ce46ee5a9e", "want": "m 2863 20c92a781eb44a4e", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-3`): wrong line, 10517 good lines; first bad: {"line": 0, "got": "m 6317 6a3a0deffbec69d3", "want": "m 6317 b591161a4da2e7d9", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-3`): wrong line, 10492 good lines; first bad: {"line": 0, "got": "m 7439 9ebec83a8a98f341", "want": "m 7439 b52e0663e6efbc3e", "stream": "m"}
- `criu`: **in_handler** `snap-7/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-3`): wrong line, 10644 good lines; first bad: {"line": 0, "got": "m 2882 cfc94707511411bb", "want": "m 2882 f67d0da201435cf9", "stream": "m"}
- `criu`: **in_handler** `snap-7/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-3`): wrong line, 10605 good lines; first bad: {"line": 0, "got": "m 3953 d237fdff96ccd40d", "want": "m 3953 58a6219fd5ee93a6", "stream": "m"}
- `criu`: **in_handler** `snap-7/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-3`): wrong line, 10609 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-4`): wrong line, 6964 good lines; first bad: {"line": 0, "got": "m 2863 984db1ce46ee5a9e", "want": "m 2863 20c92a781eb44a4e", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-4`): wrong line, 6946 good lines; first bad: {"line": 0, "got": "m 6317 6a3a0deffbec69d3", "want": "m 6317 b591161a4da2e7d9", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-4`): wrong line, 6974 good lines; first bad: {"line": 0, "got": "m 7439 9ebec83a8a98f341", "want": "m 7439 b52e0663e6efbc3e", "stream": "m"}
- `criu`: **torch_tf** `snap-11/torch_tf/0`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-4`): wrong line, 0 good lines; first bad: {"line": 0, "got": "556 a130311de55ae46d", "want": "556 0b67272caafa5d31"}
- `criu`: **torch_tf** `snap-11/torch_tf/1`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-4`): wrong line, 0 good lines; first bad: {"line": 0, "got": "602 d865973d5e1ff8c2", "want": "602 746b7bad9eb7eedf"}
- `criu`: **torch_tf** `snap-11/torch_tf/2`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-4`): wrong line, 0 good lines; first bad: {"line": 0, "got": "669 642b6b448d249363", "want": "669 701b99d31ef37a2c"}
- `criu`: **in_handler** `snap-6/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-6`): wrong line, 10805 good lines; first bad: {"line": 0, "got": "m 2863 984db1ce46ee5a9e", "want": "m 2863 20c92a781eb44a4e", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-6`): wrong line, 10827 good lines; first bad: {"line": 0, "got": "m 6317 6a3a0deffbec69d3", "want": "m 6317 b591161a4da2e7d9", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-6`): wrong line, 10875 good lines; first bad: {"line": 0, "got": "m 7439 9ebec83a8a98f341", "want": "m 7439 b52e0663e6efbc3e", "stream": "m"}
- `criu`: **in_handler** `snap-7/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-6`): wrong line, 10791 good lines; first bad: {"line": 0, "got": "m 2882 cfc94707511411bb", "want": "m 2882 f67d0da201435cf9", "stream": "m"}
- `criu`: **in_handler** `snap-7/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-6`): wrong line, 10780 good lines; first bad: {"line": 0, "got": "m 3953 d237fdff96ccd40d", "want": "m 3953 58a6219fd5ee93a6", "stream": "m"}
- `criu`: **in_handler** `snap-7/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-6`): wrong line, 10700 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-8`): wrong line, 8862 good lines; first bad: {"line": 0, "got": "m 2863 984db1ce46ee5a9e", "want": "m 2863 20c92a781eb44a4e", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-8`): wrong line, 8847 good lines; first bad: {"line": 0, "got": "m 6317 6a3a0deffbec69d3", "want": "m 6317 b591161a4da2e7d9", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-8`): wrong line, 8880 good lines; first bad: {"line": 0, "got": "m 7439 9ebec83a8a98f341", "want": "m 7439 b52e0663e6efbc3e", "stream": "m"}
- `criu`: **in_handler** `snap-7/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-8`): wrong line, 8852 good lines; first bad: {"line": 0, "got": "m 2882 cfc94707511411bb", "want": "m 2882 f67d0da201435cf9", "stream": "m"}
- `criu`: **in_handler** `snap-7/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-8`): wrong line, 8866 good lines; first bad: {"line": 0, "got": "m 3953 d237fdff96ccd40d", "want": "m 3953 58a6219fd5ee93a6", "stream": "m"}
- `criu`: **in_handler** `snap-7/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-8`): wrong line, 8863 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}

## How the other tools failed (most common last words)

- criu: 9 x ('dead', ('traps: in_handler[1564406] trap invalid opcode ip:55b846f7a5e9 sp:7ffe5bd57228 error:0 in in_handler[15e9,55b8',), 'None', '')
- criu: 9 x ('dead', ('traps: in_handler[1565585] trap invalid opcode ip:55b3716eb5e9 sp:7ffd947d0a68 error:0 in in_handler[15e9,55b3',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1205732] trap invalid opcode ip:7fcd501a1e84 sp:7ffcd32d2188 error:0 in libc.so.6[1a1e84,7fc',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1205732] trap invalid opcode ip:7fcd501a1e84 sp:7ffcd32d2478 error:0 in libc.so.6[1a1e84,7fc',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1205732] trap invalid opcode ip:7fcd501a1e84 sp:7ffcd32d29d8 error:0 in libc.so.6[1a1e84,7fc',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1208769] trap invalid opcode ip:7f8bfef996c4 sp:7ffc36abebb8 error:0 in libc.so.6[1996c4,7f8',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18929 | 15.01 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18953 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18876 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18859 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18953 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18817 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18818 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18942 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18831 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18760 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18940 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18808 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18699 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18990 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18955 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18663 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18870 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18823 | 15.01 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 545 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 606 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 564 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 610 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 643 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 621 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 588 | 15.01 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 650 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 607 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 152 | 15.01 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 155 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 155 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 163 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 168 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 163 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 164 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 170 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 163 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8835 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8203 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27981 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 28031 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27973 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10453 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27821 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27702 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6880 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27952 | 15.01 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 28005 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10447 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6964 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10805 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8862 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25286 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23462 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26943 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 24926 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 24986 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30446 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26738 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25777 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 18749 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26416 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27273 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30501 | 15.01 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19497 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31243 | 15.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25235 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8843 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8187 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27957 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27986 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27918 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10519 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27809 | 15.01 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27735 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6862 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27867 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27931 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10517 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6946 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10827 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8847 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25215 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23494 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26213 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25809 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26033 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30321 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26281 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26094 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 18924 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26721 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25838 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30471 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19621 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31704 | 15.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25226 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8864 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8211 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27958 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27852 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27881 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10577 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27875 | 15.01 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27839 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6849 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27896 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27897 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10492 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6974 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10875 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8880 | 15.01 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25343 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23443 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26519 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26000 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25431 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30704 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26809 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 24871 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 18834 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26270 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26029 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30395 | 15.01 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19695 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31728 | 15.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25282 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8855 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24217 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27920 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27926 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27740 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10608 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27759 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27893 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 19332 | 15.01 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27879 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27907 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10644 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 20074 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10791 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8852 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25165 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23462 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25753 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26157 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25587 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30939 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26326 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25642 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19095 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25978 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26151 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30797 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19740 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31525 | 15.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25123 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8848 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24273 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27910 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 28000 | 15.01 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27961 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10561 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27866 | 15.01 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27806 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 19326 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27902 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 28010 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10605 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 19944 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10780 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8866 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25205 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23469 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27094 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25369 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25381 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30440 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25497 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 24877 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 18960 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26453 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26165 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30218 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19000 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31223 | 15.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25356 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8849 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24266 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27969 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27914 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27870 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10589 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27899 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27857 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 19238 | 15.01 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27882 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 28004 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10609 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 19668 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10700 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8863 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25372 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23534 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26432 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26563 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26194 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30735 | 15.01 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25330 | 15.01 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 24882 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 18579 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26110 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26706 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31055 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19655 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31376 | 15.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25270 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 804 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 920 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 899 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 963 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 822 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 823 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 604 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 652 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 633 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 633 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1041 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 602 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 575 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 457 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 640 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 635 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 972 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 473 | 15.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 936 | 15.01 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 815 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 829 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.01 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1000 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 920 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 982 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 817 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 805 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 616 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 665 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 614 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 602 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1076 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 602 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 595 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 470 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 637 | 15.01 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 621 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1023 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 475 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 960 | 15.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 889 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 838 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1020 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1037 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1047 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 864 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 817 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 609 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 666 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 590 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 632 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1030 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 640 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 556 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 471 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 635 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 652 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 983 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 483 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1106 | 15.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 888 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1071 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 958 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1351 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1252 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1304 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1665 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1287 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1190 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1054 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1337 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1284 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1657 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1045 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1584 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1075 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1039 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 949 | 15.01 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1340 | 15.01 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1279 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1326 | 15.01 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1635 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1295 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1186 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1044 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1319 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1306 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1591 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1044 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1539 | 15.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1029 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1064 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 944 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1343 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1294 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1310 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1775 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1320 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1201 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1026 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1328 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1295 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1646 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1029 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1651 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1050 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1013 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 933 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1355 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1313 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1322 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1625 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1301 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1204 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1049 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1329 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1312 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1573 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1038 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1608 | 15.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 999 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1079 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 949 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1349 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1267 | 15.01 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1330 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1582 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1308 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1231 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1047 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1327 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1343 | 15.01 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1670 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1026 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1630 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1023 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1034 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 932 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1353 | 15.01 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1255 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1308 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1555 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1307 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1228 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1058 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1314 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1323 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1610 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1036 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1565 | 15.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1007 | 15.0 |  |

</details>

## Not captured, not woken


Machines: AMD EPYC 9V74 80-Core Processor (AVX-512) x2; Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz (AVX-512) x1; Intel(R) Xeon(R) 6975P-C (AVX-512) x7; AMD EPYC 9V45 96-Core Processor (AVX-512) x3; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x2; AMD EPYC 7763 64-Core Processor (no AVX-512) x3
