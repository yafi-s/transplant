Tool: 18f6a0c, src/ as in main at 18f6a0c. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | sde | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|---|
| bash_loop | 6 | 1 / 1 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 | **6**/6 |
| perl_text | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 | **6**/6 |
| py_idle | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 | **6**/6 |
| py_json | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 | **6**/6 |
| py_sqlite | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 | **6**/6 |
| np_blas | 6 | 0 / 0 of 12 | **0**/6, 6 dead | **6**/6 | **6**/6 | **6**/6 |
| np_blas_mt | 6 | 5 / 1 of 24 | **0**/6, 6 dead | **6**/6 | **3**/6, 3 different | **6**/6 |
| np_sort | 6 | 2 / 2 of 12 | **0**/6, 6 dead | **6**/6 | **2**/6, 4 different | **6**/6 |
| np_ufunc | 6 | 0 / 1 of 12 | **0**/6, 6 dead | **6**/6 | **5**/6, 1 different | **6**/6 |
| torch_mlp | 6 | 0 / 0 of 24 | **0**/6, 6 dead | **6**/6 | **6**/6 | **6**/6 |
| torch_tf | 6 | 2 / 0 of 48 | **0**/6, 6 dead | **6**/6 | **5**/6, 1 different | **3**/6, 3 different |
| torch_conv | 6 | 1 / 0 of 24 | **0**/6, 6 dead | **6**/6 | **5**/6, 1 different | **6**/6 |
| node_json | 6 | 0 / 1 of 42 | **0**/6, 6 dead | **6**/6 | **5**/6, 1 dead | **6**/6 |
| java | 6 | 1 / 0 of 78 | **0**/6, 6 different | **6**/6 | **5**/6, 1 different | **6**/6 |
| redis | 6 | 0 / 0 of 36 | **0**/6, 6 dead | **6**/6 | **6**/6 | **6**/6 |
| sqlite_cli | 6 | 0 / 0 of 18 | **0**/6, 6 dead | **6**/6 | **6**/6 | **6**/6 |
| gzip | 6 | 0 / 0 of 24 | **0**/6, 6 dead | **6**/6 | **6**/6 | **6**/6 |
| zstd | 6 | 0 / 0 of 36 | **0**/6, 6 dead | **6**/6 | **6**/6 | **6**/6 |
| xz | 6 | 0 / 0 of 36 | **0**/6, 6 dead | **6**/6 | **6**/6 | **6**/6 |
| openssl | 6 | 3 / 1 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 | **6**/6 |
| x264 | 6 | 2 / 2 of 54 | **0**/6, 6 dead | **6**/6 | **4**/6, 2 different | **6**/6 |
| x265 | 6 | 5 / 0 of 72 | **0**/6, 6 dead | **6**/6 | **4**/6, 2 different | **6**/6 |
| ffmpeg_av1 | 6 | 1 / 0 of 84 | **0**/6, 6 dead | **6**/6 | **5**/6, 1 different | **6**/6 |
| llama | 6 | 3 / 0 of 12 | **0**/6, 6 dead | **6**/6 | **3**/6, 3 stalled | **6**/6 |
| llama_avx512 | 6 | 0 / 2 of 12 | **0**/6, 6 dead | **6**/6 | **2**/6, 1 dead, 3 stalled | **6**/6 |
| go_hash | 6 | 0 / 0 of 39 | **0**/6, 6 dead | **6**/6 | **6**/6 | **6**/6 |
| regs (constructed) | 6 | 0 / 6 of 6 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 different | **6**/6 |
| regs_vex (constructed) | 6 | 0 / 6 of 6 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 different | **6**/6 |
| in_handler (constructed) | 6 | 0 / 6 of 6 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 different | **6**/6 |
| throw (constructed) | 6 | 0 / 2 of 10 | **0**/6, 6 dead | **6**/6 | **4**/6, 2 different | **6**/6 |

## Totals

| | criu | transplant | sde | control |
|---|---|---|---|---|
| All real programs | 0/156 (0-2 %) | 156/156 (98-100 %) | 132/156 (78-89 %) | 153/156 (94-99 %) |
| Only snapshots whose control was identical | 0/153 (0-2 %) | 153/153 (98-100 %) | 129/153 (78-89 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/32 (0-11 %) | 32/32 (89-100 %) | 12/32 (23-55 %) | |
| Constructed programs | 0/24 (0-14 %) | 24/24 (86-100 %) | 4/24 (7-36 %) | 24/24 (86-100 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| bash_loop | 426500, 430805 | - | 0 | - | - | 10 | 0 | 0/6 | 0 | - |
| perl_text | 167868, 168241 | - | 0 | - | - | 1 | 0 | 0/6 | 0 | - |
| py_idle | 598, 598 | - | 0 | - | - | 1 | 0 | 0/6 | 0 | - |
| py_json | 32840, 33778 | - | 0 | - | - | 7 | 0 | 0/6 | 0 | - |
| py_sqlite | 51848, 53676 | - | 0 | - | - | 4 | 0 | 0/6 | 0 | - |
| np_blas | 15211, 15352 | - | 0 | - | - | 11 | 0 | 0/6 | 0 | - |
| np_blas_mt | 425, 428 | - | 0 | - | - | 16 | 0 | 0/6 | 0 | - |
| np_sort | 4388, 4490 | - | 0 | - | - | 64 | 0 | 6/6 | 0 | - |
| np_ufunc | 7469, 7536 | - | 0 | - | - | 23 | 0 | 6/6 | 0 | - |
| torch_mlp | 82839, 83849 | - | 0 | - | - | 8 | 0 | 0/6 | 0 | - |
| torch_tf | 338, 748 | - | 0 | - | - | 126 | 0 | 6/6 | 0 | - |
| torch_conv | 880, 900 | - | 0 | - | - | 18 | 0 | 0/6 | 0 | - |
| node_json | 99165, 99930 | - | 0 | - | - | 8 | 0 | 0/6 | 0 | - |
| java | 49236, 59618 | - | 0 | - | - | 61 | 0 | 1/6 | 0 | - |
| redis | 167693, 169793 | - | 0 | - | - | 16 | 0 | 0/6 | 0 | - |
| sqlite_cli | 64805, 65493 | - | 0 | - | - | 12 | 0 | 0/6 | 0 | - |
| gzip | 6826, 6855 | - | 0 | - | - | 7 | 0 | 0/6 | 0 | - |
| zstd | 9420, 9696 | - | 0 | - | - | 17 | 0 | 0/6 | 0 | - |
| xz | 9774, 10030 | - | 0 | - | - | 11 | 0 | 0/6 | 0 | - |
| openssl | 13789, 13821 | - | 0 | - | - | 49 | 0 | 6/6 | 0 | - |
| x264 | 3175, 3200 | - | 0 | - | - | 86 | 0 | 0/6 | 0 | - |
| x265 | 1354, 1362 | - | 0 | - | - | 115 | 0 | 3/6 | 0 | - |
| ffmpeg_av1 | 2837, 2974 | - | 0 | - | - | 292 | 0 | 6/6 | 0 | - |
| llama | 66, 67 | - | 0 | - | - | 56 | 0 | 0/6 | 0 | - |
| llama_avx512 | 65, 66 | - | 0 | - | - | 58 | 0 | 0/6 | 0 | - |
| go_hash | 131076, 131830 | - | 0 | - | - | 14 | 0 | 6/6 | 0 | - |
| regs | 30292, 30386 | - | 0 | - | - | 2 | 0 | 0/6 | 0 | - |
| regs_vex | 30340, 30391 | - | 0 | - | - | 2 | 0 | 0/6 | 0 | - |
| in_handler | 37037, 37443 | - | 0 | - | - | 3 | 0 | 6/6 | 0 | - |
| throw | 71622, 72358 | - | 0 | - | - | 12 | 0 | 0/6 | 0 | - |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| bash_loop | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 605620 |
| bash_loop | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 486770 |
| ffmpeg_av1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 8923 |
| ffmpeg_av1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 9101 |
| go_hash | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 94397 |
| go_hash | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 82314 |
| gzip | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 5054 |
| gzip | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 4865 |
| java | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 91342 |
| java | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 104372 |
| llama | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/1, first difference at line 0 | 0 |
| llama | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 99 |
| llama_avx512 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 82 |
| llama_avx512 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 69 |
| node_json | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 1/1 | 117249 |
| node_json | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 144801 |
| np_blas | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 29593 |
| np_blas | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 28849 |
| np_blas_mt | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 1185 |
| np_blas_mt | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 1/1 | 1076 |
| np_sort | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 41903 |
| np_sort | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 27986 |
| np_ufunc | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 47674 |
| np_ufunc | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 49237 |
| openssl | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 27020 |
| openssl | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 30888 |
| perl_text | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 208417 |
| perl_text | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 251406 |
| py_idle | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 319 |
| py_idle | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 320 |
| py_json | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 1/1 | 45381 |
| py_json | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 52098 |
| py_sqlite | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 108908 |
| py_sqlite | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 105021 |
| redis | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 255803 |
| redis | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 1/1 | 205074 |
| sqlite_cli | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 97240 |
| sqlite_cli | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 87114 |
| throw | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 1/1 | 132681 |
| throw | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 115349 |
| torch_conv | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 2742 |
| torch_conv | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 3314 |
| torch_mlp | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 77214 |
| torch_mlp | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | 0/1, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | 0/1, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 1633 |
| x264 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 1/1 | 4281 |
| x264 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 4417 |
| x265 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 0/2, first difference at line 0 | 0 |
| xz | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 10605 |
| xz | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 9911 |
| zstd | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 6114 |
| zstd | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 7773 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| ffmpeg_av1 | Intel | AMD, no AVX-512 | 3 | **75** (75 to 75) | **0** (0 to 0) | **543** (533 to 546) | - | 0 |
| in_handler | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **0** (0 to 0) | **8** (8 to 9) | - | 0 |
| java | Intel | AMD, no AVX-512 | 6 | **161** (161 to 161) | **0** (0 to 0) | **61** (59 to 61) | - | 0 |
| node_json | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **99** (98 to 104) | - | 0 |
| np_blas | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **144** (142 to 148) | - | 0 |
| np_blas_mt | Intel | AMD, no AVX-512 | 3 | **39** (39 to 39) | **0** (0 to 0) | **146** (145 to 146) | - | 0 |
| openssl | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **0** (0 to 0) | **22.5** (21 to 24) | - | 0 |
| py_idle | Intel | AMD, no AVX-512 | 3 | **39** (39 to 39) | **0** (0 to 0) | **51** (51 to 51) | - | 0 |
| py_json | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **52.5** (51 to 53) | - | 0 |
| py_sqlite | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **60.5** (59 to 62) | - | 0 |
| redis | Intel | AMD, no AVX-512 | 3 | **78** (78 to 78) | **0** (0 to 0) | **105** (104 to 105) | - | 0 |
| regs | Intel | AMD, no AVX-512 | 3 | **0** (0 to 0) | **0** (0 to 0) | **8** (8 to 8) | - | 0 |
| regs_vex | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **0** (0 to 0) | **8.5** (8 to 9) | - | 0 |
| throw | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **21.5** (21 to 22) | - | 0 |
| torch_conv | Intel | AMD, no AVX-512 | 6 | **946** (946 to 946) | **0** (0 to 0) | **624** (614 to 632) | - | 0 |
| torch_tf | Intel | AMD, no AVX-512 | 3 | **946** (946 to 946) | **0** (0 to 0) | **648** (644 to 649) | - | 0 |
| x264 | Intel | AMD, no AVX-512 | 6 | **151** (151 to 151) | **0** (0 to 0) | **530** (519 to 542) | - | 0 |
| x265 | Intel | AMD, no AVX-512 | 6 | **117** (117 to 117) | **0** (0 to 0) | **249** (244 to 254) | - | 0 |
| xz | Intel | AMD, no AVX-512 | 3 | **78** (78 to 78) | **0** (0 to 0) | **123** (122 to 124) | - | 0 |

## Failures of transplant (first and second wakes): none



## Failures of the control with the software model outside the program (`transplant+trap`): none



## Failures of the software-only control (`transplant+soft`), which is not the normal mode: none



## Failures of plain CRIU between machines that both have AVX-512: 3

- `criu`: **torch_tf** `snap-11/torch_tf/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C with AVX-512 (`res-ctl-11`): wrong line, 0 good lines; first bad: {"line": 0, "got": "556 a130311de55ae46d", "want": "556 0b67272caafa5d31"}
- `criu`: **torch_tf** `snap-11/torch_tf/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C with AVX-512 (`res-ctl-11`): wrong line, 0 good lines; first bad: {"line": 0, "got": "602 d865973d5e1ff8c2", "want": "602 746b7bad9eb7eedf"}
- `criu`: **torch_tf** `snap-11/torch_tf/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C with AVX-512 (`res-ctl-11`): wrong line, 0 good lines; first bad: {"line": 0, "got": "669 642b6b448d249363", "want": "669 701b99d31ef37a2c"}

## How the other tools failed (most common last words)

- criu: 6 x ('dead', (), 'None', '')
- criu: 6 x ('different', (), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1326097] trap invalid opcode ip:7f3ac6ba164d sp:7ffd083069a8 error:0 in libc.so.6[1a164d,7f3',), 'None', '')
- criu: 3 x ('dead', ('traps: in_handler[1564406] trap invalid opcode ip:55b846f7a5e9 sp:7ffe5bd57228 error:0 in in_handler[15e9,55b8',), 'None', '')
- criu: 3 x ('dead', ('traps: llm[1464845] trap invalid opcode ip:7fc311f4df96 sp:7ffdfe5a50b8 error:0 in libggml-cpu-icelake.so[aef9',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1101227] trap invalid opcode ip:7f592419b436 sp:7ffeb346b218 error:0 in libc.so.6[19b436,7f5',), 'None', '')
- sde: 18 x ('different', (), '[0]', '(output of Intel SDE is not published)')
- sde: 14 x ('different', (), '[None]', '(output of Intel SDE is not published)')
- sde: 6 x ('stalled', (), '[None]', '(output of Intel SDE is not published)')
- sde: 4 x ('different', (), '[0, None, None, 0]', '(output of Intel SDE is not published)')
- sde: 2 x ('dead', (), '[None]', '(output of Intel SDE is not published)')

## Programs started from scratch by the other tools

Speed: steady lines per second divided by those of the same program woken by transplant on the same machine.

| Program | Tool | Runs | Alive | Prints what the original printed | Lines compared | Lines/s | Speed against transplant |
|---|---|---:|---:|---:|---:|---:|---:|
| bash_loop | sde | 2 | 2 | 2 | 45863 | **1,569** (1,565 to 1,574) | **0.109** (0.109 to 0.109) |
| ffmpeg_av1 | sde | 2 | 0 | 0 | 0 | **0** (0 to 0) | - |
| go_hash | sde | 2 | 2 | 2 | 2182 | **76.5** (75.7 to 77.3) | **0.0174** (0.0173 to 0.0176) |
| gzip | sde | 2 | 2 | 2 | 2230 | **88.9** (88.2 to 89.6) | **0.388** (0.385 to 0.39) |
| in_handler | sde | 2 | 2 | 2 | 17406 | **589** (588 to 590) | **0.472** (0.469 to 0.476) |
| java | sde | 2 | 1 | 1 | 0 | **38.2** (0 to 76.5) | **0.0463** (0.0463 to 0.0463) |
| llama | sde | 2 | 2 | 0 | 0 | **0** (0 to 0) | - |
| llama_avx512 | sde | 2 | 2 | 2 | 2 | **0.1** (0.1 to 0.1) | **0.0465** (0.0455 to 0.0476) |
| node_json | sde | 2 | 2 | 2 | 6015 | **311** (300 to 322) | **0.0931** (0.0904 to 0.0957) |
| np_blas | sde | 2 | 2 | 0 | 0 | **27.8** (27.6 to 27.9) | **0.0538** (0.0538 to 0.0539) |
| np_blas_mt | sde | 2 | 2 | 0 | 0 | **2.5** (2.5 to 2.5) | **0.174** (0.172 to 0.175) |
| np_sort | sde | 2 | 2 | 2 | 254 | **14.5** (14 to 15) | **0.0949** (0.0894 to 0.1) |
| np_ufunc | sde | 2 | 2 | 0 | 0 | **14.3** (14.2 to 14.4) | **0.0568** (0.0567 to 0.0568) |
| openssl | sde | 2 | 2 | 2 | 247 | **8.75** (8.7 to 8.8) | **0.0189** (0.0188 to 0.0189) |
| perl_text | sde | 2 | 2 | 2 | 81699 | **2,850** (2,794 to 2,906) | **0.508** (0.498 to 0.518) |
| py_idle | sde | 2 | 2 | 2 | 525 | **19.9** (19.9 to 19.9) | **0.997** (0.995 to 1) |
| py_json | sde | 2 | 2 | 2 | 4177 | **163** (163 to 163) | **0.145** (0.142 to 0.148) |
| py_sqlite | sde | 2 | 2 | 2 | 23468 | **922** (907 to 936) | **0.535** (0.489 to 0.582) |
| redis | sde | 2 | 2 | 2 | 25119 | **1,073** (1,066 to 1,080) | **0.189** (0.188 to 0.19) |
| regs | sde | 2 | 2 | 2 | 14548 | **489** (489 to 489) | **0.483** (0.483 to 0.483) |
| regs_vex | sde | 2 | 2 | 2 | 9944 | **334** (334 to 335) | **0.33** (0.329 to 0.33) |
| sqlite_cli | sde | 2 | 2 | 2 | 13229 | **519** (519 to 520) | **0.238** (0.234 to 0.242) |
| throw | sde | 2 | 2 | 2 | 9004 | **309** (305 to 313) | **0.128** (0.127 to 0.129) |
| torch_conv | sde | 2 | 2 | 0 | 0 | **0** (0 to 0) | - |
| torch_mlp | sde | 2 | 2 | 0 | 0 | **0** (0 to 0) | - |
| torch_tf | sde | 2 | 2 | 0 | 0 | **0** (0 to 0) | - |
| x264 | sde | 2 | 2 | 2 | 137 | **8.4** (8.4 to 8.4) | **0.0761** (0.0757 to 0.0766) |
| x265 | sde | 2 | 2 | 2 | 51 | **2.3** (2.3 to 2.3) | **0.0496** (0.0493 to 0.0499) |
| xz | sde | 2 | 2 | 2 | 2597 | **104** (104 to 105) | **0.311** (0.304 to 0.317) |
| zstd | sde | 2 | 2 | 2 | 565 | **22.8** (22.5 to 23.1) | **0.0704** (0.0693 to 0.0716) |

## Self-test of the other tools on these machines

- 2 x {"method": "sde64", "test": "starts regs", "alive": true, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": true, "said": "(output of Intel SDE is not published)"}
- 2 x {"method": "transplant", "test": "starts regs", "alive": true, "first_line": "0 d472fc4504171c1b", "line_100": "100 bd2b9202d33f9f49", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 2 x {"method": "no tool", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": ""}
- 2 x {"method": "sde64", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": true, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": true, "said": "(output of Intel SDE is not published)"}
- 2 x {"method": "transplant", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": true, "first_line": "0 a2642ab9a8131c17", "line_100": "100 b909884215d8c5c6", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 2 x {"method": "no tool", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": ""}
- 2 x {"method": "sde64", "test": "starts bash", "alive": true, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": true, "said": "(output of Intel SDE is not published)"}
- 2 x {"method": "transplant", "test": "starts bash", "alive": true, "first_line": "0 bseed0x", "line_100": "100 bbbbbbabbbbbbbbbbbbbbbbabbbbbbbbbbbbbbbbb58797x", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 2 x {"method": "no tool", "test": "starts bash", "alive": true, "first_line": "0 bseed0x", "line_100": "100 bbbbbbabbbbbbbbbbbbbbbbabbbbbbbbbbbbbbbbb58797x", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 2 x {"method": "sde", "test": "attaches to bash, running", "alive": true, "first_line": null, "line_100": null, "attach_exit": [0], "tool_mapped": ["/opt/rivals/sde/intel64/pin_lib/libc++.so", "/opt/rivals/sde/intel64/pin_lib/libc++abi.so", "/opt/rivals/sde/intel64/pin_lib/libdwarf.so", "/opt/rivals/sde/intel64/pin_lib/libpincrt.so"], "output": true, "said": ""}
- 2 x {"method": "sde", "test": "attaches to bash, stopped", "alive": true, "first_line": null, "line_100": null, "attach_exit": [0], "tool_mapped": ["/opt/rivals/sde/intel64/pin_lib/libc++.so", "/opt/rivals/sde/intel64/pin_lib/libc++abi.so", "/opt/rivals/sde/intel64/pin_lib/libdwarf.so", "/opt/rivals/sde/intel64/pin_lib/libpincrt.so"], "output": true, "said": ""}
- 2 x {"method": "sde", "test": "attaches to bash, frozen", "alive": true, "first_line": null, "line_100": null, "attach_exit": [0], "tool_mapped": ["/opt/rivals/sde/intel64/pin_lib/libc++.so", "/opt/rivals/sde/intel64/pin_lib/libc++abi.so", "/opt/rivals/sde/intel64/pin_lib/libdwarf.so", "/opt/rivals/sde/intel64/pin_lib/libpincrt.so"], "output": true, "said": ""}
- 2 x {"method": "sde", "test": "attaches to bash, restored here, stopped", "alive": true, "first_line": null, "line_100": null, "attach_exit": [0], "tool_mapped": ["/opt/rivals/sde/intel64/pin_lib/libc++.so", "/opt/rivals/sde/intel64/pin_lib/libc++abi.so", "/opt/rivals/sde/intel64/pin_lib/libdwarf.so", "/opt/rivals/sde/intel64/pin_lib/libpincrt.so"], "output": true, "said": ""}

## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 61998 | 30.0 |  |
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 426500 | 30.02 |  |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 61313 | 30.0 |  |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 431669 | 30.01 |  |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 60661 | 30.03 |  |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 431866 | 30.03 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 61965 | 30.0 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 429262 | 30.03 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 62064 | 30.0 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 433604 | 30.03 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 62163 | 30.02 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 429941 | 30.03 |  |
| ffmpeg_av1 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 828 | 30.0 |  |
| ffmpeg_av1 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2865 | 30.0 |  |
| ffmpeg_av1 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 843 | 30.0 |  |
| ffmpeg_av1 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2837 | 30.0 |  |
| ffmpeg_av1 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 6 | 30.0 |  |
| ffmpeg_av1 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2861 | 30.0 |  |
| ffmpeg_av1 | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 877 | 30.0 |  |
| ffmpeg_av1 | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3084 | 30.0 |  |
| ffmpeg_av1 | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 896 | 30.0 |  |
| ffmpeg_av1 | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3094 | 30.0 |  |
| ffmpeg_av1 | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 907 | 30.0 |  |
| ffmpeg_av1 | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3086 | 30.0 |  |
| go_hash | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| go_hash | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 2212 | 30.0 |  |
| go_hash | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 131322 | 30.0 |  |
| go_hash | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| go_hash | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 2217 | 30.0 |  |
| go_hash | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 131788 | 30.0 |  |
| go_hash | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| go_hash | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 2209 | 30.0 |  |
| go_hash | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 131076 | 30.01 |  |
| go_hash | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| go_hash | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 2259 | 30.0 |  |
| go_hash | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 132103 | 30.0 |  |
| go_hash | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| go_hash | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 2272 | 30.0 |  |
| go_hash | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 131871 | 30.01 |  |
| go_hash | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| go_hash | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 2250 | 30.01 |  |
| go_hash | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 131930 | 30.01 |  |
| gzip | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 2605 | 30.0 |  |
| gzip | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6853 | 30.0 |  |
| gzip | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 2553 | 30.0 |  |
| gzip | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6837 | 30.0 |  |
| gzip | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 2581 | 30.0 |  |
| gzip | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6826 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 2623 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6874 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 2652 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6910 | 30.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 2572 | 30.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6857 | 30.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 37037 | 30.01 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 37249 | 30.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 37064 | 30.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 37637 | 30.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 37714 | 30.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 37751 | 30.0 |  |
| java | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 10474 | 30.0 |  |
| java | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 49287 | 30.0 |  |
| java | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 10436 | 30.0 |  |
| java | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 49236 | 30.0 |  |
| java | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 10420 | 30.0 |  |
| java | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 49331 | 30.0 |  |
| java | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 11355 | 30.0 |  |
| java | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 70259 | 30.0 |  |
| java | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 11433 | 30.0 |  |
| java | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 69953 | 30.0 |  |
| java | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 1 | 30.0 |  |
| java | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 69904 | 30.0 |  |
| llama | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 3 | 30.0 |  |
| llama | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 67 | 30.0 |  |
| llama | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | stalled | 2 | 30.0 |  |
| llama | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 66 | 30.0 |  |
| llama | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | stalled | 2 | 30.0 |  |
| llama | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 66 | 30.0 |  |
| llama | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 3 | 30.0 |  |
| llama | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 68 | 30.0 |  |
| llama | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 3 | 30.01 |  |
| llama | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 67 | 30.01 |  |
| llama | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | stalled | 2 | 30.0 |  |
| llama | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 67 | 30.0 |  |
| llama_avx512 | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | stalled | 2 | 30.0 |  |
| llama_avx512 | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 66 | 30.0 |  |
| llama_avx512 | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | stalled | 2 | 30.0 |  |
| llama_avx512 | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 66 | 30.0 |  |
| llama_avx512 | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | stalled | 2 | 30.0 |  |
| llama_avx512 | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 65 | 30.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | dead | 0 | 0.16 | 0.16 |
| llama_avx512 | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 68 | 30.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 3 | 30.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 67 | 30.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 3 | 30.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 67 | 30.0 |  |
| node_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 10551 | 30.0 |  |
| node_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 99165 | 30.0 |  |
| node_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | dead | 0 | 2.55 | 2.55 |
| node_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 99474 | 30.0 |  |
| node_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 9526 | 30.0 |  |
| node_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 99252 | 30.0 |  |
| node_json | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 10920 | 30.0 |  |
| node_json | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 100712 | 30.0 |  |
| node_json | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 10182 | 30.0 |  |
| node_json | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 100434 | 30.0 |  |
| node_json | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 11099 | 30.0 |  |
| node_json | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 100387 | 30.01 |  |
| np_blas | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 685 | 30.0 |  |
| np_blas | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15313 | 30.0 |  |
| np_blas | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 679 | 30.0 |  |
| np_blas | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15211 | 30.0 |  |
| np_blas | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 686 | 30.0 |  |
| np_blas | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15279 | 30.0 |  |
| np_blas | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 689 | 30.0 |  |
| np_blas | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15390 | 30.0 |  |
| np_blas | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 687 | 30.0 |  |
| np_blas | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15391 | 30.0 |  |
| np_blas | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 687 | 30.0 |  |
| np_blas | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15404 | 30.0 |  |
| np_blas_mt | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 35 | 30.0 |  |
| np_blas_mt | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 425 | 30.0 |  |
| np_blas_mt | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| np_blas_mt | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 425 | 30.0 |  |
| np_blas_mt | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 35 | 30.0 |  |
| np_blas_mt | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 426 | 30.0 |  |
| np_blas_mt | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 35 | 30.0 |  |
| np_blas_mt | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 433 | 30.0 |  |
| np_blas_mt | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| np_blas_mt | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 433 | 30.0 |  |
| np_blas_mt | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.01 |  |
| np_blas_mt | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 431 | 30.0 |  |
| np_sort | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| np_sort | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4389 | 30.0 |  |
| np_sort | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 384 | 30.0 |  |
| np_sort | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4402 | 30.0 |  |
| np_sort | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| np_sort | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4388 | 30.0 |  |
| np_sort | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 401 | 30.0 |  |
| np_sort | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4577 | 30.0 |  |
| np_sort | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| np_sort | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4600 | 30.0 |  |
| np_sort | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| np_sort | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4599 | 30.0 |  |
| np_ufunc | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 418 | 30.0 |  |
| np_ufunc | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7471 | 30.0 |  |
| np_ufunc | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 416 | 30.0 |  |
| np_ufunc | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7469 | 30.0 |  |
| np_ufunc | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| np_ufunc | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7517 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 420 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7559 | 30.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 405 | 30.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7627 | 30.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 418 | 30.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7554 | 30.0 |  |
| openssl | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 255 | 30.0 |  |
| openssl | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13802 | 30.0 |  |
| openssl | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 255 | 30.0 |  |
| openssl | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13789 | 30.0 |  |
| openssl | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 255 | 30.0 |  |
| openssl | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13840 | 30.0 |  |
| openssl | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 256 | 30.0 |  |
| openssl | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13813 | 30.0 |  |
| openssl | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 255 | 30.01 |  |
| openssl | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13829 | 30.0 |  |
| openssl | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 254 | 30.0 |  |
| openssl | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13833 | 30.0 |  |
| perl_text | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 111686 | 30.0 |  |
| perl_text | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 168621 | 30.01 |  |
| perl_text | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| perl_text | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 100240 | 30.0 |  |
| perl_text | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 167868 | 30.0 |  |
| perl_text | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 107508 | 30.0 |  |
| perl_text | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 168533 | 30.0 |  |
| perl_text | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| perl_text | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 118856 | 30.0 |  |
| perl_text | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 168296 | 30.0 |  |
| perl_text | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 117445 | 30.01 |  |
| perl_text | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 168186 | 30.0 |  |
| perl_text | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| perl_text | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 141948 | 30.0 |  |
| perl_text | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 167901 | 30.0 |  |
| py_idle | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| py_idle | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 594 | 30.0 |  |
| py_idle | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.03 | 0.03 |
| py_idle | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 594 | 30.0 |  |
| py_idle | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.02 | 0.02 |
| py_idle | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 594 | 30.0 |  |
| py_idle | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 594 | 30.0 |  |
| py_idle | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 594 | 30.0 |  |
| py_idle | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| py_idle | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 594 | 30.0 |  |
| py_idle | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_json | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 5597 | 30.0 |  |
| py_json | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 34647 | 30.0 |  |
| py_json | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 5301 | 30.0 |  |
| py_json | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 34510 | 30.0 |  |
| py_json | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 5415 | 30.0 |  |
| py_json | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 34416 | 30.0 |  |
| py_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 5230 | 30.0 |  |
| py_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 33140 | 30.0 |  |
| py_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 5178 | 30.0 |  |
| py_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 32840 | 30.0 |  |
| py_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 5315 | 30.0 |  |
| py_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 33062 | 30.0 |  |
| py_sqlite | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 37950 | 30.0 |  |
| py_sqlite | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 53024 | 30.0 |  |
| py_sqlite | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 36536 | 30.0 |  |
| py_sqlite | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 51848 | 30.0 |  |
| py_sqlite | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 31956 | 30.0 |  |
| py_sqlite | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 53160 | 30.0 |  |
| py_sqlite | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 34751 | 30.01 |  |
| py_sqlite | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 54378 | 30.0 |  |
| py_sqlite | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 34096 | 30.01 |  |
| py_sqlite | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 54420 | 30.01 |  |
| py_sqlite | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 27629 | 30.0 |  |
| py_sqlite | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 54191 | 30.0 |  |
| redis | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 34904 | 30.0 |  |
| redis | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 170438 | 30.0 |  |
| redis | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 34202 | 30.0 |  |
| redis | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 174297 | 30.0 |  |
| redis | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 33881 | 30.0 |  |
| redis | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 171858 | 30.0 |  |
| redis | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 33714 | 30.0 |  |
| redis | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 167693 | 30.0 |  |
| redis | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 33956 | 30.0 |  |
| redis | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 168895 | 30.0 |  |
| redis | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 33859 | 30.0 |  |
| redis | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 169148 | 30.0 |  |
| regs | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| regs | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30415 | 30.0 |  |
| regs | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| regs | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30366 | 30.01 |  |
| regs | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| regs | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30293 | 30.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30407 | 30.01 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30406 | 30.0 |  |
| regs | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| regs | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30292 | 30.0 |  |
| regs_vex | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| regs_vex | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30417 | 30.0 |  |
| regs_vex | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| regs_vex | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30340 | 30.0 |  |
| regs_vex | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| regs_vex | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30396 | 30.0 |  |
| regs_vex | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| regs_vex | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30394 | 30.0 |  |
| regs_vex | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| regs_vex | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30363 | 30.01 |  |
| regs_vex | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| regs_vex | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30388 | 30.0 |  |
| sqlite_cli | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 19181 | 30.01 |  |
| sqlite_cli | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 64851 | 30.04 |  |
| sqlite_cli | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 19593 | 30.0 |  |
| sqlite_cli | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 65112 | 30.04 |  |
| sqlite_cli | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 18016 | 30.02 |  |
| sqlite_cli | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 64805 | 30.03 |  |
| sqlite_cli | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 18459 | 30.0 |  |
| sqlite_cli | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 66560 | 30.0 |  |
| sqlite_cli | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| sqlite_cli | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 19889 | 30.0 |  |
| sqlite_cli | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 65959 | 30.02 |  |
| sqlite_cli | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 16758 | 30.01 |  |
| sqlite_cli | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 65874 | 30.03 |  |
| throw | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 9093 | 30.0 |  |
| throw | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 71622 | 30.0 |  |
| throw | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| throw | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 71784 | 30.0 |  |
| throw | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 9062 | 30.0 |  |
| throw | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 71851 | 30.0 |  |
| throw | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 9230 | 30.0 |  |
| throw | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 72933 | 30.0 |  |
| throw | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| throw | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 72865 | 30.0 |  |
| throw | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 9466 | 30.0 |  |
| throw | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 73051 | 30.0 |  |
| torch_conv | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 60 | 30.0 |  |
| torch_conv | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 884 | 30.0 |  |
| torch_conv | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 60 | 30.0 |  |
| torch_conv | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 883 | 30.0 |  |
| torch_conv | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 59 | 30.0 |  |
| torch_conv | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 880 | 30.0 |  |
| torch_conv | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| torch_conv | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 921 | 30.0 |  |
| torch_conv | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 61 | 30.0 |  |
| torch_conv | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 915 | 30.0 |  |
| torch_conv | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 61 | 30.0 |  |
| torch_conv | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 917 | 30.0 |  |
| torch_mlp | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 3301 | 30.0 |  |
| torch_mlp | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 83676 | 30.0 |  |
| torch_mlp | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 3365 | 30.0 |  |
| torch_mlp | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 82839 | 30.0 |  |
| torch_mlp | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 3299 | 30.0 |  |
| torch_mlp | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 83024 | 30.0 |  |
| torch_mlp | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 3424 | 30.0 |  |
| torch_mlp | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 84022 | 30.0 |  |
| torch_mlp | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 3344 | 30.0 |  |
| torch_mlp | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 84545 | 30.0 |  |
| torch_mlp | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 3275 | 30.0 |  |
| torch_mlp | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 84805 | 30.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 125 | 30.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1197 | 30.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 128 | 30.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1177 | 30.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 128 | 30.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1144 | 30.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 0 | 30.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 338 | 30.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 35 | 30.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 351 | 30.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 35 | 30.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 352 | 30.0 |  |
| x264 | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 217 | 30.0 |  |
| x264 | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3175 | 30.0 |  |
| x264 | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 1 | 30.0 |  |
| x264 | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3188 | 30.0 |  |
| x264 | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 239 | 30.0 |  |
| x264 | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3194 | 30.0 |  |
| x264 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 229 | 30.0 |  |
| x264 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3205 | 30.0 |  |
| x264 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 240 | 30.0 |  |
| x264 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3218 | 30.0 |  |
| x264 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 30 | 30.0 |  |
| x264 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3221 | 30.0 |  |
| x265 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 76 | 30.0 |  |
| x265 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1356 | 30.0 |  |
| x265 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| x265 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 61 | 30.0 |  |
| x265 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1354 | 30.0 |  |
| x265 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| x265 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 76 | 30.0 |  |
| x265 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1354 | 30.0 |  |
| x265 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 1 | 30.0 |  |
| x265 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1368 | 30.0 |  |
| x265 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | different | 1 | 30.0 |  |
| x265 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1374 | 30.0 |  |
| x265 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| x265 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 76 | 30.0 |  |
| x265 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1372 | 30.0 |  |
| xz | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 2920 | 30.0 |  |
| xz | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9774 | 30.0 |  |
| xz | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 3172 | 30.0 |  |
| xz | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9902 | 30.0 |  |
| xz | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 3255 | 30.0 |  |
| xz | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9775 | 30.0 |  |
| xz | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 3260 | 30.01 |  |
| xz | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10427 | 30.0 |  |
| xz | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 3113 | 30.01 |  |
| xz | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10157 | 30.0 |  |
| xz | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | sde | identical | 3215 | 30.0 |  |
| xz | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10246 | 30.0 |  |
| zstd | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 683 | 30.0 |  |
| zstd | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9420 | 30.0 |  |
| zstd | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 684 | 30.0 |  |
| zstd | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9722 | 30.01 |  |
| zstd | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 686 | 30.0 |  |
| zstd | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9744 | 30.0 |  |
| zstd | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 682 | 30.01 |  |
| zstd | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9671 | 30.0 |  |
| zstd | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 676 | 30.0 |  |
| zstd | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9815 | 30.0 |  |
| zstd | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | sde | identical | 681 | 30.0 |  |
| zstd | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9548 | 30.0 |  |
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 1160715 | 30.03 |  |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 1147223 | 30.04 |  |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 1162863 | 30.04 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 932500 | 30.03 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 928398 | 30.04 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 925085 | 30.03 |  |
| ffmpeg_av1 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 16554 | 30.0 |  |
| ffmpeg_av1 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 16504 | 30.01 |  |
| ffmpeg_av1 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 16181 | 30.01 |  |
| ffmpeg_av1 | snap-9 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 15762 | 30.0 |  |
| ffmpeg_av1 | snap-9 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 15754 | 30.0 |  |
| ffmpeg_av1 | snap-9 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 15815 | 30.0 |  |
| go_hash | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 176946 | 30.01 |  |
| go_hash | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 176731 | 30.0 |  |
| go_hash | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 176798 | 30.01 |  |
| go_hash | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 154857 | 30.01 |  |
| go_hash | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 154273 | 30.01 |  |
| go_hash | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 154810 | 30.01 |  |
| gzip | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 9396 | 30.0 |  |
| gzip | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 9380 | 30.0 |  |
| gzip | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 9411 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 9149 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 9081 | 30.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 9028 | 30.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 59754 | 30.01 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 58180 | 30.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 56478 | 30.01 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 54524 | 30.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 53403 | 30.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 52045 | 30.0 |  |
| java | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 158821 | 30.01 |  |
| java | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 159042 | 30.0 |  |
| java | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 158664 | 30.01 |  |
| java | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 138627 | 30.01 |  |
| java | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 139076 | 30.0 |  |
| java | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 139028 | 30.01 |  |
| llama | snap-1 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 141 | 30.0 |  |
| llama | snap-1 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 156 | 30.0 |  |
| llama | snap-1 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 154 | 30.0 |  |
| llama | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 166 | 30.0 |  |
| llama | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 166 | 30.0 |  |
| llama | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 166 | 30.0 |  |
| llama_avx512 | snap-1 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 124 | 30.0 |  |
| llama_avx512 | snap-1 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 115 | 30.0 |  |
| llama_avx512 | snap-1 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 114 | 30.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 115 | 30.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 117 | 30.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 116 | 30.0 |  |
| node_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 273990 | 30.0 |  |
| node_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 268996 | 30.0 |  |
| node_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 269556 | 30.0 |  |
| node_json | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 222031 | 30.0 |  |
| node_json | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 219736 | 30.01 |  |
| node_json | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 222741 | 30.0 |  |
| np_blas | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 55274 | 30.0 |  |
| np_blas | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 55992 | 30.0 |  |
| np_blas | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 54121 | 30.0 |  |
| np_blas | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 54408 | 30.0 |  |
| np_blas | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 54593 | 30.01 |  |
| np_blas | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 54345 | 30.0 |  |
| np_blas_mt | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 2102 | 30.0 |  |
| np_blas_mt | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 2107 | 30.0 |  |
| np_blas_mt | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 2109 | 30.0 |  |
| np_blas_mt | snap-9 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 2330 | 30.0 |  |
| np_blas_mt | snap-9 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 2322 | 30.0 |  |
| np_blas_mt | snap-9 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 2326 | 30.0 |  |
| np_sort | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 79110 | 30.01 |  |
| np_sort | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 78130 | 30.0 |  |
| np_sort | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 77250 | 30.0 |  |
| np_sort | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 25019 | 30.0 |  |
| np_sort | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 22834 | 30.0 |  |
| np_sort | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 21500 | 30.0 |  |
| np_ufunc | snap-1 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 88212 | 30.01 |  |
| np_ufunc | snap-1 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 84815 | 30.0 |  |
| np_ufunc | snap-1 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 88137 | 30.01 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 90907 | 30.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 88171 | 30.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 85493 | 30.0 |  |
| openssl | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 57805 | 30.0 |  |
| openssl | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 57914 | 30.01 |  |
| openssl | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 57917 | 30.0 |  |
| openssl | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 50687 | 30.0 |  |
| openssl | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 50528 | 30.0 |  |
| openssl | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 50652 | 30.0 |  |
| perl_text | snap-10 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 461228 | 30.01 |  |
| perl_text | snap-10 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 460327 | 30.01 |  |
| perl_text | snap-10 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 459847 | 30.0 |  |
| perl_text | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 372227 | 30.01 |  |
| perl_text | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 371675 | 30.0 |  |
| perl_text | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 370660 | 30.01 |  |
| py_idle | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 599 | 30.0 |  |
| py_idle | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 598 | 30.0 |  |
| py_idle | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 598 | 30.0 |  |
| py_idle | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 599 | 30.0 |  |
| py_idle | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 600 | 30.0 |  |
| py_idle | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 599 | 30.0 |  |
| py_json | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 100699 | 30.0 |  |
| py_json | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 100235 | 30.0 |  |
| py_json | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 100943 | 30.0 |  |
| py_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 84360 | 30.0 |  |
| py_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 84239 | 30.0 |  |
| py_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 84557 | 30.0 |  |
| py_sqlite | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 201037 | 30.01 |  |
| py_sqlite | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 207707 | 30.0 |  |
| py_sqlite | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 193509 | 30.01 |  |
| py_sqlite | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 196118 | 30.01 |  |
| py_sqlite | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 196475 | 30.0 |  |
| py_sqlite | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 195758 | 30.0 |  |
| redis | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 399989 | 30.01 |  |
| redis | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 403398 | 30.0 |  |
| redis | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 398922 | 30.01 |  |
| redis | snap-9 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 485725 | 30.01 |  |
| redis | snap-9 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 481560 | 30.0 |  |
| redis | snap-9 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 487681 | 30.01 |  |
| regs | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 42643 | 30.0 |  |
| regs | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 42663 | 30.0 |  |
| regs | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 43672 | 30.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 38695 | 30.01 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 35170 | 30.0 |  |
| regs | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 34139 | 30.0 |  |
| regs_vex | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 33791 | 30.0 |  |
| regs_vex | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 33377 | 30.0 |  |
| regs_vex | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 32159 | 30.0 |  |
| regs_vex | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 38420 | 30.0 |  |
| regs_vex | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 36233 | 30.0 |  |
| regs_vex | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 35538 | 30.0 |  |
| sqlite_cli | snap-1 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 184135 | 30.04 |  |
| sqlite_cli | snap-1 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 185294 | 30.04 |  |
| sqlite_cli | snap-1 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 184038 | 30.04 |  |
| sqlite_cli | snap-9 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 162369 | 30.04 |  |
| sqlite_cli | snap-9 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 163091 | 30.04 |  |
| sqlite_cli | snap-9 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 162437 | 30.04 |  |
| throw | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 226939 | 30.0 |  |
| throw | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 226216 | 30.0 |  |
| throw | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 227269 | 30.0 |  |
| throw | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 257710 | 30.0 |  |
| throw | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 254835 | 30.01 |  |
| throw | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 243956 | 30.0 |  |
| torch_conv | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 5187 | 30.0 |  |
| torch_conv | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 5486 | 30.0 |  |
| torch_conv | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 5346 | 30.0 |  |
| torch_conv | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 4619 | 30.0 |  |
| torch_conv | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 4333 | 30.0 |  |
| torch_conv | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 4551 | 30.0 |  |
| torch_mlp | snap-10 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 118401 | 30.0 |  |
| torch_mlp | snap-10 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 117939 | 30.0 |  |
| torch_mlp | snap-10 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 119515 | 30.0 |  |
| torch_mlp | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 114601 | 30.0 |  |
| torch_mlp | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 115872 | 30.0 |  |
| torch_mlp | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 118928 | 30.01 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 30.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 30.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 30.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 2568 | 30.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 2569 | 30.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 2541 | 30.0 |  |
| x264 | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 7603 | 30.0 |  |
| x264 | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 7634 | 30.0 |  |
| x264 | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 7641 | 30.01 |  |
| x264 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 7716 | 30.0 |  |
| x264 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 7759 | 30.0 |  |
| x264 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 7496 | 30.0 |  |
| x265 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 5335 | 30.0 |  |
| x265 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 5208 | 30.0 |  |
| x265 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 4817 | 30.0 |  |
| x265 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 5286 | 30.0 |  |
| x265 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 5151 | 30.0 |  |
| x265 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 4850 | 30.0 |  |
| xz | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 19159 | 30.0 |  |
| xz | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 19705 | 30.0 |  |
| xz | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 19373 | 30.0 |  |
| xz | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 18684 | 30.0 |  |
| xz | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 18726 | 30.0 |  |
| xz | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 18679 | 30.0 |  |
| zstd | snap-10 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 14612 | 30.0 |  |
| zstd | snap-10 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 15084 | 30.0 |  |
| zstd | snap-10 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 14800 | 30.01 |  |
| zstd | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 11387 | 30.0 |  |
| zstd | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 11329 | 30.0 |  |
| zstd | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 11275 | 30.0 |  |

</details>

## Not captured, not woken


Machines: AMD EPYC 9V74 80-Core Processor (AVX-512) x3; Intel(R) Xeon(R) 6973P-C (AVX-512) x4; Intel(R) Xeon(R) 6975P-C (AVX-512) x6; AMD EPYC 9V45 96-Core Processor (AVX-512) x2; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x2
