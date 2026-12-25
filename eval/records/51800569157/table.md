Tool: 18f6a0c, src/ as in main at 18f6a0c. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | dravx | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|---|
| bash_loop | 6 | 1 / 1 of 6 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| perl_text | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **5**/6, 1 different | **6**/6 |
| py_idle | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| py_json | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **0**/6, 1 different, 5 dead | **6**/6 |
| py_sqlite | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| np_blas | 6 | 0 / 0 of 12 | **0**/6, 6 dead | **6**/6 | **0**/6, 2 different, 4 dead | **6**/6 |
| np_blas_mt | 6 | 5 / 1 of 24 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| np_sort | 6 | 2 / 2 of 12 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| np_ufunc | 6 | 0 / 1 of 12 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| torch_mlp | 6 | 0 / 0 of 24 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| torch_tf | 6 | 2 / 0 of 48 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **3**/6, 3 different |
| torch_conv | 6 | 1 / 0 of 24 | **0**/6, 6 dead | **6**/6 | **0**/6, 5 dead, 1 stalled | **6**/6 |
| node_json | 6 | 0 / 1 of 42 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| java | 6 | 1 / 0 of 78 | **0**/6, 6 different | **6**/6 | **0**/6, 6 different | **6**/6 |
| redis | 6 | 0 / 0 of 36 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| sqlite_cli | 6 | 0 / 0 of 18 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| gzip | 6 | 0 / 0 of 24 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| zstd | 6 | 0 / 0 of 36 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| xz | 6 | 0 / 0 of 36 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| openssl | 6 | 3 / 1 of 6 | **0**/6, 6 dead | **6**/6 | **0**/6, 5 dead, 1 stalled | **6**/6 |
| x264 | 6 | 2 / 2 of 54 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| x265 | 6 | 5 / 0 of 72 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| ffmpeg_av1 | 6 | 1 / 0 of 84 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| llama | 6 | 3 / 0 of 12 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| llama_avx512 | 6 | 0 / 2 of 12 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| go_hash | 6 | 0 / 0 of 39 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| regs (constructed) | 6 | 0 / 6 of 6 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| regs_vex (constructed) | 6 | 0 / 6 of 6 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| in_handler (constructed) | 6 | 0 / 6 of 6 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **3**/6, 3 different |
| throw (constructed) | 6 | 0 / 2 of 10 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |

## Totals

| | criu | transplant | dravx | control |
|---|---|---|---|---|
| All real programs | 0/156 (0-2 %) | 156/156 (98-100 %) | 5/156 (1-7 %) | 153/156 (94-99 %) |
| Only snapshots whose control was identical | 0/153 (0-2 %) | 153/153 (98-100 %) | 5/153 (1-7 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/32 (0-11 %) | 32/32 (89-100 %) | 0/32 (0-11 %) | |
| Constructed programs | 0/24 (0-14 %) | 24/24 (86-100 %) | 0/24 (0-14 %) | 21/24 (69-96 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| bash_loop | 429756, 429984 | - | 0 | - | - | 10 | 0 | 0/6 | 0 | - |
| perl_text | 167089, 168226 | - | 0 | - | - | 1 | 0 | 0/6 | 0 | - |
| py_idle | 598, 598 | - | 0 | - | - | 1 | 0 | 0/6 | 0 | - |
| py_json | 33098, 33709 | - | 0 | - | - | 7 | 0 | 0/6 | 0 | - |
| py_sqlite | 52385, 53572 | - | 0 | - | - | 4 | 0 | 0/6 | 0 | - |
| np_blas | 15134, 15242 | - | 0 | - | - | 11 | 0 | 0/6 | 0 | - |
| np_blas_mt | 430, 434 | - | 0 | - | - | 16 | 0 | 0/6 | 0 | - |
| np_sort | 4486, 4573 | - | 0 | - | - | 64 | 0 | 6/6 | 0 | - |
| np_ufunc | 7423, 7512 | - | 0 | - | - | 23 | 0 | 6/6 | 0 | - |
| torch_mlp | 83233, 83637 | - | 0 | - | - | 8 | 0 | 0/6 | 0 | - |
| torch_tf | 341, 764 | - | 0 | - | - | 132 | 0 | 6/6 | 0 | - |
| torch_conv | 880, 894 | - | 0 | - | - | 18 | 0 | 0/6 | 0 | - |
| node_json | 98260, 99760 | - | 0 | - | - | 8 | 0 | 0/6 | 0 | - |
| java | 49163, 59622 | - | 0 | - | - | 61 | 0 | 1/6 | 0 | - |
| redis | 166852, 173288 | - | 0 | - | - | 16 | 0 | 0/6 | 0 | - |
| sqlite_cli | 65315, 65570 | - | 0 | - | - | 12 | 0 | 0/6 | 0 | - |
| gzip | 6842, 6850 | - | 0 | - | - | 7 | 0 | 0/6 | 0 | - |
| zstd | 9557, 9794 | - | 0 | - | - | 15 | 0 | 0/6 | 0 | - |
| xz | 10061, 10292 | - | 0 | - | - | 10 | 0 | 0/6 | 0 | - |
| openssl | 13788, 13822 | - | 0 | - | - | 49 | 0 | 6/6 | 0 | - |
| x264 | 3178, 3226 | - | 0 | - | - | 86 | 0 | 0/6 | 0 | - |
| x265 | 1364, 1374 | - | 0 | - | - | 115 | 0 | 3/6 | 0 | - |
| ffmpeg_av1 | 2912, 3002 | - | 0 | - | - | 292 | 0 | 6/6 | 0 | - |
| llama | 62, 66 | - | 0 | - | - | 56 | 0 | 0/6 | 0 | - |
| llama_avx512 | 66, 66 | - | 0 | - | - | 58 | 0 | 0/6 | 0 | - |
| go_hash | 131322, 132360 | - | 0 | - | - | 14 | 0 | 6/6 | 0 | - |
| regs | 30293, 30356 | - | 0 | - | - | 2 | 0 | 0/6 | 0 | - |
| regs_vex | 30186, 30352 | - | 0 | - | - | 2 | 0 | 0/6 | 0 | - |
| in_handler | 37329, 37475 | - | 0 | - | - | 3 | 0 | 6/6 | 0 | - |
| throw | 67483, 71588 | - | 0 | - | - | 12 | 0 | 0/6 | 0 | - |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| bash_loop | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | 1/1 | 429453 |
| bash_loop | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 489690 |
| ffmpeg_av1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 10678 |
| ffmpeg_av1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 1/1 | 8622 |
| go_hash | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 74388 |
| go_hash | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | 1/1 | 62667 |
| gzip | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 3145 |
| gzip | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 3135 |
| java | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 127947 |
| java | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 1/1 | 100934 |
| llama | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 0/1, first difference at line 0 | 0 |
| llama | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | 0/1, first difference at line 0 | 0 |
| llama_avx512 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 61 |
| llama_avx512 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | 1/1 | 67 |
| node_json | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 2/2 | 120088 |
| np_blas | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 36326 |
| np_blas | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | 1/1 | 17368 |
| np_blas_mt | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 840 |
| np_blas_mt | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 1117 |
| np_sort | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 23523 |
| np_sort | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 23241 |
| np_ufunc | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 35325 |
| np_ufunc | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 33518 |
| openssl | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 39488 |
| openssl | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 28135 |
| perl_text | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | 2/2 | 227613 |
| py_idle | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | 1/1 | 320 |
| py_idle | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 1/1 | 320 |
| py_json | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 65157 |
| py_json | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 1/1 | 44770 |
| py_sqlite | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 93746 |
| py_sqlite | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | 1/1 | 77988 |
| redis | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 164615 |
| redis | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 164712 |
| sqlite_cli | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 85216 |
| sqlite_cli | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 86750 |
| throw | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 102408 |
| throw | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | 1/1 | 72240 |
| torch_conv | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 2/2 | 2644 |
| torch_mlp | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 129931 |
| torch_mlp | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | 0/1, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 0/1, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 1208 |
| x264 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 2/2 | 3210 |
| x265 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 0/1, first difference at line 0 | 0 |
| x265 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 0/1, first difference at line 0 | 0 |
| xz | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 12071 |
| xz | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 9013 |
| zstd | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | 2/2 | 6246 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| ffmpeg_av1 | Intel | AMD, no AVX-512 | 3 | **75** (75 to 75) | **0** (0 to 0) | **550** (550 to 571) | - | 0 |
| in_handler | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **0** (0 to 0) | **9** (8 to 9) | - | 0 |
| java | Intel | AMD, no AVX-512 | 6 | **161** (161 to 161) | **0** (0 to 0) | **62** (62 to 63) | - | 0 |
| node_json | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **102** (101 to 103) | - | 0 |
| np_blas | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **151** (145 to 154) | - | 0 |
| np_blas_mt | Intel | AMD, no AVX-512 | 3 | **39** (39 to 39) | **0** (0 to 0) | **146** (145 to 146) | - | 0 |
| openssl | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **0** (0 to 0) | **23** (22 to 24) | - | 0 |
| py_idle | Intel | AMD, no AVX-512 | 3 | **39** (39 to 39) | **0** (0 to 0) | **54** (53 to 56) | - | 0 |
| py_json | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **51.5** (50 to 54) | - | 0 |
| py_sqlite | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **60** (59 to 63) | - | 0 |
| redis | Intel | AMD, no AVX-512 | 3 | **78** (78 to 78) | **0** (0 to 0) | **102** (102 to 103) | - | 0 |
| regs | Intel | AMD, no AVX-512 | 3 | **0** (0 to 0) | **0** (0 to 0) | **8** (8 to 9) | - | 0 |
| regs_vex | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **0** (0 to 0) | **9** (8 to 10) | - | 0 |
| throw | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **22** (21 to 23) | - | 0 |
| torch_conv | Intel | AMD, no AVX-512 | 6 | **946** (946 to 946) | **0** (0 to 0) | **628** (620 to 721) | - | 0 |
| torch_tf | Intel | AMD, no AVX-512 | 3 | **946** (946 to 946) | **0** (0 to 0) | **639** (633 to 643) | - | 0 |
| x264 | Intel | AMD, no AVX-512 | 6 | **151** (151 to 151) | **0** (0 to 0) | **543** (538 to 558) | - | 0 |
| x265 | Intel | AMD, no AVX-512 | 6 | **117** (117 to 117) | **0** (0 to 0) | **250** (246 to 260) | - | 0 |
| xz | Intel | AMD, no AVX-512 | 3 | **78** (78 to 78) | **0** (0 to 0) | **124** (121 to 124) | - | 0 |

## Failures of transplant (first and second wakes): none



## Failures of the control with the software model outside the program (`transplant+trap`): none



## Failures of the software-only control (`transplant+soft`), which is not the normal mode: none



## Failures of plain CRIU between machines that both have AVX-512: 6

- `criu`: **torch_tf** `snap-11/torch_tf/0`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-14`): wrong line, 0 good lines; first bad: {"line": 0, "got": "556 a130311de55ae46d", "want": "556 0b67272caafa5d31"}
- `criu`: **torch_tf** `snap-11/torch_tf/1`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-14`): wrong line, 0 good lines; first bad: {"line": 0, "got": "602 d865973d5e1ff8c2", "want": "602 746b7bad9eb7eedf"}
- `criu`: **torch_tf** `snap-11/torch_tf/2`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-14`): wrong line, 0 good lines; first bad: {"line": 0, "got": "669 642b6b448d249363", "want": "669 701b99d31ef37a2c"}
- `criu`: **in_handler** `snap-6/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): wrong line, 13676 good lines; first bad: {"line": 0, "got": "m 2863 984db1ce46ee5a9e", "want": "m 2863 20c92a781eb44a4e", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): wrong line, 13604 good lines; first bad: {"line": 0, "got": "m 6317 6a3a0deffbec69d3", "want": "m 6317 b591161a4da2e7d9", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): wrong line, 13607 good lines; first bad: {"line": 0, "got": "m 7439 9ebec83a8a98f341", "want": "m 7439 b52e0663e6efbc3e", "stream": "m"}

## How the other tools failed (most common last words)

- criu: 6 x ('dead', (), 'None', '')
- criu: 6 x ('different', (), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1326097] trap invalid opcode ip:7f3ac6ba164d sp:7ffd083069a8 error:0 in libc.so.6[7f3ac6a280',), 'None', '')
- criu: 3 x ('dead', ('traps: in_handler[1565585] trap invalid opcode ip:55b3716eb5e9 sp:7ffd947d0a68 error:0 in in_handler[55b3716eb',), 'None', '')
- criu: 3 x ('dead', ('traps: llm[1464845] trap invalid opcode ip:7fc311f4df96 sp:7ffdfe5a50b8 error:0 in libggml-cpu-icelake.so[7fc3',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1101227] trap invalid opcode ip:7f592419b436 sp:7ffeb346b218 error:0 in libc.so.6[7f59240280',), 'None', '')
- dravx: 93 x ('dead', (), '[0]', 'allation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nINFO: waiting forever for app to exit...')
- dravx: 6 x ('dead', (), '[0, 0, 0, 0]', 'O: waiting forever for app to exit...\nINFO: waiting forever for app to exit...\nINFO: waiting forever for app to exit...\nINFO: waiting forever for app to exit...')
- dravx: 6 x ('dead', (), '[0, 0, 0]', 'RIO root\nINFO: using ptrace to inject\nINFO: waiting forever for app to exit...\nINFO: waiting forever for app to exit...\nINFO: waiting forever for app to exit...')
- dravx: 5 x ('dead', (), '[0]', '/.. does not appear to be a valid DynamoRIO root\nWARNING: overriding existing registration\nINFO: using ptrace to inject\nINFO: waiting forever for app to exit...')
- dravx: 4 x ('dead', (), '[1]', 'rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions')
- dravx: 3 x ('different', (), '[1]', ' existing registration\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions\ninjectee_prot(0x7124a000, 0xa8000, 3) -> -3')

## Programs started from scratch by the other tools

Speed: steady lines per second divided by those of the same program woken by transplant on the same machine.

| Program | Tool | Runs | Alive | Prints what the original printed | Lines compared | Lines/s | Speed against transplant |
|---|---|---:|---:|---:|---:|---:|---:|
| bash_loop | dravx | 2 | 2 | 2 | 263215 | **9,092** (8,795 to 9,389) | **0.635** (0.612 to 0.657) |
| ffmpeg_av1 | dravx | 2 | 0 | 0 | 0 | **0** (0 to 0) | - |
| go_hash | dravx | 2 | 2 | 2 | 120036 | **4,054** (4,041 to 4,068) | **0.92** (0.911 to 0.929) |
| gzip | dravx | 2 | 2 | 2 | 5567 | **191** (191 to 191) | **0.835** (0.833 to 0.837) |
| in_handler | dravx | 2 | 0 | 0 | 0 | **0** (0 to 0) | - |
| java | dravx | 2 | 1 | 0 | 0 | **393** (16.5 to 769) | **0.169** (0.00999 to 0.327) |
| llama | dravx | 2 | 0 | 0 | 0 | **0** (0 to 0) | - |
| llama_avx512 | dravx | 2 | 0 | 0 | 0 | **0** (0 to 0) | - |
| node_json | dravx | 2 | 2 | 2 | 105776 | **3,831** (3,807 to 3,856) | **1.14** (1.12 to 1.16) |
| np_blas | dravx | 2 | 2 | 0 | 0 | **1,101** (1,098 to 1,103) | **2.15** (2.14 to 2.16) |
| np_blas_mt | dravx | 2 | 2 | 0 | 0 | **45.9** (45.5 to 46.2) | **3.15** (3.14 to 3.16) |
| np_sort | dravx | 2 | 2 | 2 | 27986 | **992** (989 to 996) | **6.39** (6.29 to 6.48) |
| np_ufunc | dravx | 2 | 2 | 0 | 0 | **1,201** (1,199 to 1,202) | **4.77** (4.75 to 4.78) |
| openssl | dravx | 2 | 2 | 2 | 27685 | **940** (930 to 950) | **2.02** (2.01 to 2.04) |
| perl_text | dravx | 2 | 2 | 2 | 163157 | **5,217** (5,207 to 5,228) | **0.932** (0.931 to 0.932) |
| py_idle | dravx | 2 | 2 | 2 | 587 | **19.9** (19.9 to 19.9) | **0.995** (0.995 to 0.995) |
| py_json | dravx | 2 | 2 | 2 | 31579 | **1,090** (1,079 to 1,101) | **0.969** (0.944 to 0.994) |
| py_sqlite | dravx | 2 | 2 | 2 | 59543 | **2,082** (2,022 to 2,142) | **1.2** (1.09 to 1.32) |
| redis | dravx | 2 | 2 | 2 | 125889 | **4,415** (4,414 to 4,416) | **0.763** (0.741 to 0.785) |
| regs | dravx | 2 | 0 | 0 | 0 | **0** (0 to 0) | - |
| regs_vex | dravx | 2 | 0 | 0 | 0 | **0** (0 to 0) | - |
| sqlite_cli | dravx | 2 | 2 | 2 | 39758 | **1,357** (1,350 to 1,363) | **0.621** (0.619 to 0.623) |
| throw | dravx | 2 | 2 | 2 | 52396 | **1,771** (1,750 to 1,792) | **0.738** (0.733 to 0.744) |
| torch_conv | dravx | 2 | 2 | 0 | 0 | **153** (152 to 155) | **5** (4.99 to 5.01) |
| torch_mlp | dravx | 2 | 2 | 0 | 0 | **1,876** (1,872 to 1,881) | **0.67** (0.669 to 0.671) |
| torch_tf | dravx | 2 | 2 | 0 | 0 | **30** (29.8 to 30.1) | **1.6** (0.762 to 2.45) |
| x264 | dravx | 2 | 2 | 2 | 2866 | **104** (104 to 104) | **0.948** (0.947 to 0.949) |
| x265 | dravx | 2 | 2 | 0 | 0 | **57.5** (57.2 to 57.8) | **1.23** (1.22 to 1.23) |
| xz | dravx | 2 | 2 | 2 | 9789 | **343** (337 to 349) | **1** (0.977 to 1.03) |
| zstd | dravx | 2 | 2 | 2 | 10388 | **361** (358 to 364) | **1.11** (1.09 to 1.12) |

## Self-test of the other tools on these machines

- 1 x {"method": "dravx", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": " 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007fe360890080 0x00007fe5a07fc0c0\n0x00007fe5a07fc0c0 0x2a337357ae2cc59b>\n"}
- 3 x {"method": "transplant", "test": "starts regs", "alive": true, "first_line": "0 d472fc4504171c1b", "line_100": "100 bd2b9202d33f9f49", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 3 x {"method": "no tool", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": ""}
- 1 x {"method": "dravx", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": "nopnop", "line_100": null, "attach_exit": null, "tool_mapped": null, "output": true, "said": "api -stack_size 56K -signal_stack_size 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007efb19098080 0x0000000000000000>\n"}
- 3 x {"method": "transplant", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": true, "first_line": "0 a2642ab9a8131c17", "line_100": "100 b909884215d8c5c6", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 3 x {"method": "no tool", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": ""}
- 3 x {"method": "dravx", "test": "starts bash", "alive": true, "first_line": "0 bseed0x", "line_100": "100 bbbbbbabbbbbbbbbbbbbbbbabbbbbbbbbbbbbbbbb58797x", "attach_exit": null, "tool_mapped": null, "output": true, "said": "se/libdynamorio.so: is this an incomplete installation?\nWARNING: cannot find /opt/rivals/dravx/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\n"}
- 3 x {"method": "transplant", "test": "starts bash", "alive": true, "first_line": "0 bseed0x", "line_100": "100 bbbbbbabbbbbbbbbbbbbbbbabbbbbbbbbbbbbbbbb58797x", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 3 x {"method": "no tool", "test": "starts bash", "alive": true, "first_line": "0 bseed0x", "line_100": "100 bbbbbbabbbbbbbbbbbbbbbbabbbbbbbbbbbbbbbbb58797x", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 3 x {"method": "dravx", "test": "attaches to bash, running", "alive": true, "first_line": null, "line_100": null, "attach_exit": [null], "tool_mapped": ["/opt/rivals/dravx/lib64/release/libdynamorio.so"], "output": true, "said": "t find /opt/rivals/dravx/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nINFO: waiting forever for app to exit...\n"}
- 3 x {"method": "dravx", "test": "attaches to bash, stopped", "alive": false, "first_line": null, "line_100": null, "attach_exit": [1], "tool_mapped": [], "output": false, "said": "/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions\n"}
- 3 x {"method": "dravx", "test": "attaches to bash, frozen", "alive": true, "first_line": null, "line_100": null, "attach_exit": [null], "tool_mapped": ["/opt/rivals/dravx/lib64/release/libdynamorio.so"], "output": true, "said": "t find /opt/rivals/dravx/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nINFO: waiting forever for app to exit...\n"}
- 3 x {"method": "dravx", "test": "attaches to bash, restored here, frozen", "alive": true, "first_line": null, "line_100": null, "attach_exit": [null], "tool_mapped": ["/opt/rivals/dravx/lib64/release/libdynamorio.so"], "output": true, "said": "t find /opt/rivals/dravx/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nINFO: waiting forever for app to exit...\n"}
- 1 x {"method": "dravx", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": " 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007fe1af690080 0x00007fe3ef5fc0c0\n0x00007fe3ef5fc0c0 0x2a337357ae2cc59b>\n"}
- 1 x {"method": "dravx", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": "nopnop", "line_100": null, "attach_exit": null, "tool_mapped": null, "output": true, "said": "api -stack_size 56K -signal_stack_size 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007f511fa98080 0x0000000000000000>\n"}
- 1 x {"method": "dravx", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": " 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007f5486e90080 0x00007f56c6dfc0c0\n0x00007f56c6dfc0c0 0x2a337357ae2cc59b>\n"}
- 1 x {"method": "dravx", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": "nopnop", "line_100": null, "attach_exit": null, "tool_mapped": null, "output": true, "said": "api -stack_size 56K -signal_stack_size 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007f3947a98080 0x0000000000000000>\n"}

## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 429756 | 30.02 |  |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 430032 | 30.03 |  |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.01 |  |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 433418 | 30.03 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 429830 | 30.03 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 429935 | 30.03 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 430163 | 30.03 |  |
| ffmpeg_av1 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2937 | 30.0 |  |
| ffmpeg_av1 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2916 | 30.0 |  |
| ffmpeg_av1 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2912 | 30.0 |  |
| ffmpeg_av1 | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3067 | 30.0 |  |
| ffmpeg_av1 | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3089 | 30.0 |  |
| ffmpeg_av1 | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3086 | 30.0 |  |
| go_hash | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.01 | 0.01 |
| go_hash | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 1 | 0.0 |  |
| go_hash | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 131438 | 30.0 |  |
| go_hash | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| go_hash | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| go_hash | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 131322 | 30.0 |  |
| go_hash | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| go_hash | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| go_hash | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 131890 | 30.0 |  |
| go_hash | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| go_hash | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 1 | 0.0 |  |
| go_hash | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 133476 | 30.0 |  |
| go_hash | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| go_hash | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 1 | 0.0 |  |
| go_hash | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 133455 | 30.01 |  |
| go_hash | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| go_hash | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 1 | 0.0 |  |
| go_hash | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 132831 | 30.0 |  |
| gzip | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| gzip | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6858 | 30.0 |  |
| gzip | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| gzip | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6879 | 30.0 |  |
| gzip | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| gzip | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6852 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6842 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6847 | 30.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6847 | 30.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 37329 | 30.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 37401 | 30.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 37425 | 30.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 37609 | 30.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 37596 | 30.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 37525 | 30.0 |  |
| java | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | different | 0 | 0.0 |  |
| java | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 49164 | 30.0 |  |
| java | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | different | 0 | 0.0 |  |
| java | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 49291 | 30.0 |  |
| java | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | different | 0 | 0.0 |  |
| java | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 49163 | 30.0 |  |
| java | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | different | 0 | 0.0 |  |
| java | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 69953 | 30.0 |  |
| java | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | different | 0 | 0.0 |  |
| java | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 70200 | 30.01 |  |
| java | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | different | 0 | 0.0 |  |
| java | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 70028 | 30.0 |  |
| llama | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| llama | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 67 | 30.0 |  |
| llama | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| llama | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 66 | 30.0 |  |
| llama | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| llama | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 66 | 30.0 |  |
| llama | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| llama | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 66 | 30.0 |  |
| llama | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| llama | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 65 | 30.0 |  |
| llama | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| llama | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 62 | 30.0 |  |
| llama_avx512 | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| llama_avx512 | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 67 | 30.0 |  |
| llama_avx512 | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| llama_avx512 | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 68 | 30.0 |  |
| llama_avx512 | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| llama_avx512 | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 66 | 30.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 66 | 30.01 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 66 | 30.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 66 | 30.0 |  |
| node_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| node_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 98260 | 30.01 |  |
| node_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| node_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 98801 | 30.0 |  |
| node_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| node_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 98971 | 30.0 |  |
| node_json | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| node_json | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 100548 | 30.0 |  |
| node_json | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| node_json | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 101309 | 30.01 |  |
| node_json | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| node_json | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 101414 | 30.0 |  |
| np_blas | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15311 | 30.0 |  |
| np_blas | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15376 | 30.0 |  |
| np_blas | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15344 | 30.0 |  |
| np_blas | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15138 | 30.0 |  |
| np_blas | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | different | 0 | 0.0 |  |
| np_blas | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15134 | 30.0 |  |
| np_blas | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | different | 0 | 0.0 |  |
| np_blas | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15173 | 30.0 |  |
| np_blas_mt | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas_mt | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 430 | 30.0 |  |
| np_blas_mt | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas_mt | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 431 | 30.0 |  |
| np_blas_mt | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas_mt | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 433 | 30.0 |  |
| np_blas_mt | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas_mt | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 435 | 30.0 |  |
| np_blas_mt | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas_mt | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 434 | 30.0 |  |
| np_blas_mt | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas_mt | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 437 | 30.0 |  |
| np_sort | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_sort | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4540 | 30.0 |  |
| np_sort | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_sort | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4537 | 30.0 |  |
| np_sort | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_sort | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4486 | 30.01 |  |
| np_sort | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_sort | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4606 | 30.0 |  |
| np_sort | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_sort | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4618 | 30.0 |  |
| np_sort | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_sort | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4658 | 30.0 |  |
| np_ufunc | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_ufunc | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7485 | 30.0 |  |
| np_ufunc | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_ufunc | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7536 | 30.0 |  |
| np_ufunc | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_ufunc | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7496 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7528 | 30.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7555 | 30.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7423 | 30.0 |  |
| openssl | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| openssl | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13833 | 30.0 |  |
| openssl | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | stalled | 0 | 30.0 |  |
| openssl | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13839 | 30.0 |  |
| openssl | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| openssl | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13870 | 30.0 |  |
| openssl | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| openssl | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13811 | 30.0 |  |
| openssl | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| openssl | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13801 | 30.0 |  |
| openssl | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| openssl | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13788 | 30.0 |  |
| perl_text | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | identical | 169607 | 30.01 |  |
| perl_text | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 168444 | 30.01 |  |
| perl_text | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| perl_text | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | different | 0 | 30.0 |  |
| perl_text | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 168345 | 30.01 |  |
| perl_text | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | identical | 172635 | 30.01 |  |
| perl_text | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 168305 | 30.01 |  |
| perl_text | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| perl_text | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | identical | 162098 | 30.0 |  |
| perl_text | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 167089 | 30.0 |  |
| perl_text | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | identical | 171791 | 30.0 |  |
| perl_text | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 167190 | 30.0 |  |
| perl_text | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| perl_text | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | identical | 166934 | 30.0 |  |
| perl_text | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 168147 | 30.01 |  |
| py_idle | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| py_idle | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 30.0 |  |
| py_idle | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.02 | 0.02 |
| py_idle | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 30.01 |  |
| py_idle | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.02 | 0.02 |
| py_idle | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 30.0 |  |
| py_idle | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| py_idle | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 4 | 0.0 |  |
| py_idle | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_json | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_json | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 34311 | 30.0 |  |
| py_json | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | different | 0 | 0.0 |  |
| py_json | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 34223 | 30.0 |  |
| py_json | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_json | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 34151 | 30.0 |  |
| py_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 33267 | 30.0 |  |
| py_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 33205 | 30.0 |  |
| py_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 33098 | 30.0 |  |
| py_sqlite | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_sqlite | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 52445 | 30.0 |  |
| py_sqlite | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_sqlite | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 53014 | 30.0 |  |
| py_sqlite | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_sqlite | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 52385 | 30.0 |  |
| py_sqlite | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_sqlite | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 54130 | 30.0 |  |
| py_sqlite | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_sqlite | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 54542 | 30.0 |  |
| py_sqlite | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_sqlite | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 54322 | 30.0 |  |
| redis | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| redis | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 177293 | 30.0 |  |
| redis | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| redis | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 178121 | 30.0 |  |
| redis | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| redis | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 176671 | 30.0 |  |
| redis | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| redis | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 166852 | 30.0 |  |
| redis | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| redis | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 169904 | 30.0 |  |
| redis | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| redis | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 167297 | 30.0 |  |
| regs | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| regs | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30406 | 30.0 |  |
| regs | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| regs | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30391 | 30.0 |  |
| regs | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| regs | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30303 | 30.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30293 | 30.01 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30321 | 30.0 |  |
| regs | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| regs | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30405 | 30.0 |  |
| regs_vex | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| regs_vex | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30186 | 30.0 |  |
| regs_vex | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| regs_vex | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30368 | 30.0 |  |
| regs_vex | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| regs_vex | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30400 | 30.0 |  |
| regs_vex | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| regs_vex | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30337 | 30.0 |  |
| regs_vex | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| regs_vex | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30428 | 30.0 |  |
| regs_vex | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| regs_vex | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30242 | 30.0 |  |
| sqlite_cli | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| sqlite_cli | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 65615 | 30.03 |  |
| sqlite_cli | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| sqlite_cli | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 66744 | 30.02 |  |
| sqlite_cli | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| sqlite_cli | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 65526 | 30.04 |  |
| sqlite_cli | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| sqlite_cli | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 65315 | 30.03 |  |
| sqlite_cli | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| sqlite_cli | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 65640 | 30.03 |  |
| sqlite_cli | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| sqlite_cli | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 65385 | 30.03 |  |
| throw | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| throw | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 71621 | 30.0 |  |
| throw | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| throw | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 71556 | 30.0 |  |
| throw | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| throw | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 71126 | 30.0 |  |
| throw | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| throw | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 72496 | 30.0 |  |
| throw | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| throw | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 72296 | 30.0 |  |
| throw | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| throw | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 67483 | 30.0 |  |
| torch_conv | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_conv | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 888 | 30.0 |  |
| torch_conv | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_conv | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 880 | 30.0 |  |
| torch_conv | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_conv | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 883 | 30.0 |  |
| torch_conv | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | stalled | 0 | 30.0 |  |
| torch_conv | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 906 | 30.0 |  |
| torch_conv | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_conv | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 903 | 30.0 |  |
| torch_conv | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_conv | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 899 | 30.0 |  |
| torch_mlp | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_mlp | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 83805 | 30.0 |  |
| torch_mlp | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_mlp | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 83868 | 30.0 |  |
| torch_mlp | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_mlp | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 83840 | 30.0 |  |
| torch_mlp | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_mlp | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 83233 | 30.0 |  |
| torch_mlp | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_mlp | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 83469 | 30.0 |  |
| torch_mlp | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_mlp | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 83328 | 30.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1242 | 30.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1191 | 30.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1173 | 30.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 341 | 30.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 352 | 30.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 355 | 30.0 |  |
| x264 | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| x264 | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3201 | 30.0 |  |
| x264 | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| x264 | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3232 | 30.0 |  |
| x264 | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| x264 | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3219 | 30.0 |  |
| x264 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| x264 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3178 | 30.01 |  |
| x264 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| x264 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3239 | 30.0 |  |
| x264 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| x264 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3249 | 30.0 |  |
| x265 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| x265 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1386 | 30.0 |  |
| x265 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| x265 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1376 | 30.0 |  |
| x265 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| x265 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1384 | 30.0 |  |
| x265 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| x265 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1364 | 30.0 |  |
| x265 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| x265 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1372 | 30.0 |  |
| x265 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| x265 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| x265 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1366 | 30.0 |  |
| xz | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| xz | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 10318 | 30.0 |  |
| xz | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| xz | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 10107 | 30.0 |  |
| xz | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| xz | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 10061 | 30.0 |  |
| xz | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| xz | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10358 | 30.0 |  |
| xz | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| xz | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10267 | 30.0 |  |
| xz | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| xz | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10328 | 30.0 |  |
| zstd | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| zstd | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9813 | 30.0 |  |
| zstd | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| zstd | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9557 | 30.0 |  |
| zstd | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| zstd | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9759 | 30.0 |  |
| zstd | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| zstd | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9775 | 30.0 |  |
| zstd | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| zstd | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9825 | 30.0 |  |
| zstd | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| zstd | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9896 | 30.0 |  |
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 769871 | 30.03 |  |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 766383 | 30.03 |  |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 767691 | 30.03 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 918209 | 30.03 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 908879 | 30.03 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 913608 | 30.04 |  |
| ffmpeg_av1 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 15226 | 30.0 |  |
| ffmpeg_av1 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 15236 | 30.0 |  |
| ffmpeg_av1 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 15236 | 30.0 |  |
| ffmpeg_av1 | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 18821 | 30.0 |  |
| ffmpeg_av1 | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 18856 | 30.0 |  |
| ffmpeg_av1 | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 18865 | 30.0 |  |
| go_hash | snap-10 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 117789 | 30.0 |  |
| go_hash | snap-10 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 117861 | 30.0 |  |
| go_hash | snap-10 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 117356 | 30.0 |  |
| go_hash | snap-11 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 139152 | 30.0 |  |
| go_hash | snap-11 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 139009 | 30.0 |  |
| go_hash | snap-11 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 139151 | 30.01 |  |
| gzip | snap-1 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5899 | 30.0 |  |
| gzip | snap-1 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5888 | 30.0 |  |
| gzip | snap-1 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5877 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5893 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5909 | 30.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5908 | 30.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 13676 | 30.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 13604 | 30.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 13607 | 30.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 37402 | 30.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 38488 | 30.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 38569 | 30.0 |  |
| java | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 153574 | 30.0 |  |
| java | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 153511 | 30.0 |  |
| java | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 153503 | 30.01 |  |
| java | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 165940 | 30.0 |  |
| java | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 163279 | 30.0 |  |
| java | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 158590 | 30.0 |  |
| llama | snap-1 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 201 | 30.0 |  |
| llama | snap-1 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 184 | 30.0 |  |
| llama | snap-1 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 141 | 30.0 |  |
| llama | snap-9 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 97 | 30.0 |  |
| llama | snap-9 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 99 | 30.0 |  |
| llama | snap-9 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 100 | 30.0 |  |
| llama_avx512 | snap-1 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 101 | 30.0 |  |
| llama_avx512 | snap-1 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 104 | 30.0 |  |
| llama_avx512 | snap-1 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 104 | 30.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 113 | 30.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 115 | 30.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 114 | 30.0 |  |
| node_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 226457 | 30.01 |  |
| node_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 226879 | 30.01 |  |
| node_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 224388 | 30.0 |  |
| node_json | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 223824 | 30.01 |  |
| node_json | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 224085 | 30.0 |  |
| node_json | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 222945 | 30.01 |  |
| np_blas | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 61017 | 30.0 |  |
| np_blas | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 57329 | 30.0 |  |
| np_blas | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 54135 | 30.0 |  |
| np_blas | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 32862 | 30.01 |  |
| np_blas | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 32980 | 30.0 |  |
| np_blas | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 33081 | 30.0 |  |
| np_blas_mt | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 2183 | 30.0 |  |
| np_blas_mt | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 2172 | 30.0 |  |
| np_blas_mt | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 2218 | 30.0 |  |
| np_blas_mt | snap-9 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1688 | 30.0 |  |
| np_blas_mt | snap-9 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1698 | 30.0 |  |
| np_blas_mt | snap-9 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1721 | 30.0 |  |
| np_sort | snap-1 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 43943 | 30.0 |  |
| np_sort | snap-1 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 43971 | 30.0 |  |
| np_sort | snap-1 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 44263 | 30.0 |  |
| np_sort | snap-9 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 25019 | 30.0 |  |
| np_sort | snap-9 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 22834 | 30.0 |  |
| np_sort | snap-9 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 21500 | 30.0 |  |
| np_ufunc | snap-1 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 65760 | 30.0 |  |
| np_ufunc | snap-1 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 66580 | 30.0 |  |
| np_ufunc | snap-1 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 66130 | 30.01 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 63503 | 30.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 63476 | 30.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 63891 | 30.0 |  |
| openssl | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 67879 | 30.0 |  |
| openssl | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 66346 | 30.0 |  |
| openssl | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 60738 | 30.0 |  |
| openssl | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 52999 | 30.01 |  |
| openssl | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 53296 | 30.0 |  |
| openssl | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 53345 | 30.0 |  |
| perl_text | snap-10 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 421704 | 30.01 |  |
| perl_text | snap-10 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 420271 | 30.0 |  |
| perl_text | snap-10 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 419755 | 30.0 |  |
| perl_text | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 419529 | 30.01 |  |
| perl_text | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 420739 | 30.01 |  |
| perl_text | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 417714 | 30.0 |  |
| py_idle | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 599 | 30.0 |  |
| py_idle | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 598 | 30.0 |  |
| py_idle | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 599 | 30.0 |  |
| py_idle | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 599 | 30.0 |  |
| py_idle | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 599 | 30.0 |  |
| py_idle | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 599 | 30.0 |  |
| py_json | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 85093 | 30.0 |  |
| py_json | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 86035 | 30.0 |  |
| py_json | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 85877 | 30.0 |  |
| py_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 101665 | 30.0 |  |
| py_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 96970 | 30.0 |  |
| py_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 95650 | 30.0 |  |
| py_sqlite | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 143500 | 30.0 |  |
| py_sqlite | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 141061 | 30.0 |  |
| py_sqlite | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 139930 | 30.01 |  |
| py_sqlite | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 173977 | 30.0 |  |
| py_sqlite | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 175310 | 30.0 |  |
| py_sqlite | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 174354 | 30.0 |  |
| redis | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 317748 | 30.01 |  |
| redis | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 321272 | 30.0 |  |
| redis | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 321123 | 30.02 |  |
| redis | snap-9 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 314628 | 30.01 |  |
| redis | snap-9 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 318647 | 30.01 |  |
| redis | snap-9 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 317910 | 30.01 |  |
| regs | snap-11 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 27160 | 30.0 |  |
| regs | snap-11 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 26350 | 30.0 |  |
| regs | snap-11 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 27290 | 30.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 29194 | 30.0 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 29084 | 30.0 |  |
| regs | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 29169 | 30.0 |  |
| regs_vex | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 33791 | 30.0 |  |
| regs_vex | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 33377 | 30.0 |  |
| regs_vex | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 32159 | 30.0 |  |
| regs_vex | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 38877 | 30.0 |  |
| regs_vex | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 36233 | 30.0 |  |
| regs_vex | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 35538 | 30.0 |  |
| sqlite_cli | snap-1 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 158142 | 30.04 |  |
| sqlite_cli | snap-1 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 157084 | 30.04 |  |
| sqlite_cli | snap-1 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 157137 | 30.04 |  |
| sqlite_cli | snap-9 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 162860 | 30.04 |  |
| sqlite_cli | snap-9 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 161559 | 30.04 |  |
| sqlite_cli | snap-9 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 162442 | 30.04 |  |
| throw | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 205996 | 30.0 |  |
| throw | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 205791 | 30.0 |  |
| throw | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 205649 | 30.0 |  |
| throw | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 144840 | 30.0 |  |
| throw | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 146078 | 30.0 |  |
| throw | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 145487 | 30.0 |  |
| torch_conv | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 3920 | 30.0 |  |
| torch_conv | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 3998 | 30.0 |  |
| torch_conv | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 3951 | 30.01 |  |
| torch_conv | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 4296 | 30.0 |  |
| torch_conv | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 4344 | 30.0 |  |
| torch_conv | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 4302 | 30.0 |  |
| torch_mlp | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 181104 | 30.01 |  |
| torch_mlp | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 169506 | 30.0 |  |
| torch_mlp | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 156002 | 30.0 |  |
| torch_mlp | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 85138 | 30.0 |  |
| torch_mlp | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 80985 | 30.0 |  |
| torch_mlp | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 77349 | 30.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 30.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 30.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 30.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 2060 | 30.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 2039 | 30.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 2037 | 30.0 |  |
| x264 | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5741 | 30.0 |  |
| x264 | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5757 | 30.0 |  |
| x264 | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5741 | 30.0 |  |
| x264 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5767 | 30.0 |  |
| x264 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5760 | 30.0 |  |
| x264 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5770 | 30.0 |  |
| x265 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 3684 | 30.0 |  |
| x265 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 3674 | 30.0 |  |
| x265 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 3678 | 30.0 |  |
| x265 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 4489 | 30.0 |  |
| x265 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 4508 | 30.0 |  |
| x265 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 4504 | 30.0 |  |
| xz | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 22703 | 30.0 |  |
| xz | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 22586 | 30.0 |  |
| xz | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 22468 | 30.0 |  |
| xz | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 16948 | 30.0 |  |
| xz | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 16946 | 30.0 |  |
| xz | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 16929 | 30.0 |  |
| zstd | snap-10 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 11845 | 30.0 |  |
| zstd | snap-10 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 12050 | 30.0 |  |
| zstd | snap-10 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 11889 | 30.0 |  |
| zstd | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 12028 | 30.0 |  |
| zstd | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 12090 | 30.0 |  |
| zstd | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 11993 | 30.0 |  |

</details>

## Not captured, not woken


Machines: AMD EPYC 9V74 80-Core Processor (AVX-512) x3; AMD EPYC 9V45 96-Core Processor (AVX-512) x2; Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz (AVX-512) x2; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x6; Intel(R) Xeon(R) 6973P-C (AVX-512) x2; AMD EPYC 7763 64-Core Processor (no AVX-512) x3
