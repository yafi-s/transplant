Tool: de3feb8. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|
| bash_loop | 6 | 1 / 1 of 6 | - | - | - |
| perl_text | 6 | 0 / 0 of 6 | - | - | - |
| py_idle | 6 | 0 / 0 of 6 | - | - | - |
| py_json | 6 | 0 / 0 of 6 | - | - | - |
| py_sqlite | 6 | 0 / 0 of 6 | - | - | - |
| np_blas | 6 | 3 / 0 of 12 | - | - | - |
| np_blas_mt | 6 | 4 / 1 of 24 | - | - | - |
| np_sort | 6 | 2 / 1 of 12 | - | - | - |
| np_ufunc | 6 | 1 / 1 of 12 | - | - | - |
| torch_mlp | 6 | 0 / 1 of 24 | - | - | - |
| torch_tf | 6 | 0 / 0 of 48 | **0**/6, 6 dead | **6**/6 | **81**/96, 15 different |
| torch_conv | 6 | 3 / 0 of 24 | - | - | - |
| node_json | 6 | 1 / 0 of 42 | - | - | - |
| java | 6 | 0 / 0 of 78 | - | - | - |
| redis | 6 | 0 / 0 of 36 | - | - | - |
| sqlite_cli | 6 | 0 / 0 of 18 | - | - | - |
| gzip | 6 | 0 / 0 of 24 | - | - | - |
| zstd | 6 | 0 / 0 of 36 | - | - | - |
| xz | 6 | 0 / 0 of 36 | - | - | - |
| openssl | 6 | 3 / 0 of 6 | - | - | - |
| x264 | 6 | 2 / 0 of 54 | - | - | - |
| x265 | 6 | 3 / 1 of 72 | - | - | - |
| ffmpeg_av1 | 6 | 0 / 1 of 84 | - | - | - |
| llama | 4 | 2 / 0 of 8 | - | - | - |
| llama_avx512 | 6 | 3 / 5 of 12 | - | - | - |
| go_hash | 6 | 0 / 0 of 39 | - | - | - |
| regs (constructed) | 6 | 0 / 6 of 6 | - | - | - |
| regs_vex (constructed) | 6 | 0 / 6 of 6 | - | - | - |
| in_handler (constructed) | 6 | 0 / 6 of 6 | **0**/6, 6 dead | **6**/6 | **64**/96, 32 different |
| throw (constructed) | 6 | 1 / 0 of 8 | - | - | - |

## Totals

| | criu | transplant | control |
|---|---|---|---|
| All real programs | 0/6 (0-39 %) | 6/6 (61-100 %) | 81/96 (76-90 %) |
| Only snapshots whose control was identical | 0/6 (0-39 %) | 6/6 (61-100 %) | |
| Only snapshots with a thread at or near AVX-512 | - | - | |
| Constructed programs | 0/6 (0-39 %) | 6/6 (61-100 %) | 64/96 (57-75 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| torch_tf | 357, 481 | - | 0 | - | - | 124 | 0 | 6/6 | 0 | - |
| in_handler | 20372, 20416 | - | 0 | - | - | 1 | 0 | 6/6 | 0 | - |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|

## Between machines that both have AVX-512

| Program | From | To | criu | transplant |
|---|---|---|---|---|
| in_handler | AMD | AMD | **33**/33 | **33**/33 |
| in_handler | AMD | Intel | **5**/15, 10 different | **15**/15 |
| in_handler | Intel | AMD | **11**/33, 22 different | **33**/33 |
| in_handler | Intel | Intel | **15**/15 | **15**/15 |
| torch_tf | AMD | AMD | **33**/33 | **33**/33 |
| torch_tf | AMD | Intel | **0**/15, 15 different | **15**/15 |
| torch_tf | Intel | AMD | **33**/33 | **33**/33 |
| torch_tf | Intel | Intel | **15**/15 | **15**/15 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| in_handler | AMD | Intel | 15 | **0** (0 to 0) | **0** (0 to 0) | **2** (2 to 4) | **0.949** (0.9 to 1.01) | 0 |
| in_handler | Intel | AMD | 33 | **0** (0 to 0) | **0** (0 to 0) | **3** (2 to 3) | **0.97** (0.947 to 0.994) | 0 |
| in_handler | Intel | AMD, no AVX-512 | 3 | **0** (0 to 0) | **0** (0 to 0) | **4** (4 to 4) | - | 0 |
| torch_tf | AMD | Intel | 15 | **946** (946 to 946) | **0** (0 to 0) | **118** (115 to 162) | **0.781** (0.723 to 0.852) | 0 |
| torch_tf | Intel | AMD | 33 | **946** (946 to 946) | **0** (0 to 0) | **133** (115 to 176) | **0.986** (0.916 to 1.05) | 0 |
| torch_tf | Intel | AMD, no AVX-512 | 3 | **946** (946 to 946) | **0** (0 to 0) | **187** (187 to 188) | - | 0 |

## Failures of transplant (first and second wakes): none



## Failures of the control with the software model outside the program (`transplant+trap`): none



## Failures of the software-only control (`transplant+soft`), which is not the normal mode: none



## Failures of plain CRIU between machines that both have AVX-512: 47

- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-10`): wrong line, 7135 good lines; first bad: {"line": 0, "got": "m 7924 46ffdb9e97aeae20", "want": "m 7924 4eda80791f0b7984", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-10`): wrong line, 7128 good lines; first bad: {"line": 0, "got": "m 16871 80c927406657469d", "want": "m 16871 0ca98beaa1fbe83c", "stream": "m"}
- `criu`: **torch_tf** `snap-10/torch_tf/0`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-10`): wrong line, 0 good lines; first bad: {"line": 0, "got": "683 c764504c40daf4af", "want": "683 ad5d749cf0bf8bd9"}
- `criu`: **torch_tf** `snap-10/torch_tf/1`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-10`): wrong line, 0 good lines; first bad: {"line": 0, "got": "775 6793ba53e4831788", "want": "775 17e0f4815afeeff8"}
- `criu`: **torch_tf** `snap-10/torch_tf/2`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-10`): wrong line, 0 good lines; first bad: {"line": 0, "got": "1034 7445a920b5bc6d31", "want": "1034 2c9d8060e5011a85"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-11`): wrong line, 10860 good lines; first bad: {"line": 0, "got": "m 2098 9d15926cfce10469", "want": "m 2098 0796e8761444edc2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-11`): wrong line, 10791 good lines; first bad: {"line": 0, "got": "m 5150 78627ca1bf12a53d", "want": "m 5150 913dc1343ed7cbff", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-12`): wrong line, 10238 good lines; first bad: {"line": 0, "got": "m 2098 9d15926cfce10469", "want": "m 2098 0796e8761444edc2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-12`): wrong line, 10225 good lines; first bad: {"line": 0, "got": "m 5150 78627ca1bf12a53d", "want": "m 5150 913dc1343ed7cbff", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-14`): wrong line, 9436 good lines; first bad: {"line": 0, "got": "m 7924 46ffdb9e97aeae20", "want": "m 7924 4eda80791f0b7984", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-14`): wrong line, 9422 good lines; first bad: {"line": 0, "got": "m 16871 80c927406657469d", "want": "m 16871 0ca98beaa1fbe83c", "stream": "m"}
- `criu`: **torch_tf** `snap-10/torch_tf/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-14`): wrong line, 0 good lines; first bad: {"line": 0, "got": "683 c764504c40daf4af", "want": "683 ad5d749cf0bf8bd9"}
- `criu`: **torch_tf** `snap-10/torch_tf/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-14`): wrong line, 0 good lines; first bad: {"line": 0, "got": "775 6793ba53e4831788", "want": "775 17e0f4815afeeff8"}
- `criu`: **torch_tf** `snap-10/torch_tf/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-14`): wrong line, 0 good lines; first bad: {"line": 0, "got": "1034 7445a920b5bc6d31", "want": "1034 2c9d8060e5011a85"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-15`): wrong line, 10668 good lines; first bad: {"line": 0, "got": "m 2098 9d15926cfce10469", "want": "m 2098 0796e8761444edc2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-15`): wrong line, 10714 good lines; first bad: {"line": 0, "got": "m 5150 78627ca1bf12a53d", "want": "m 5150 913dc1343ed7cbff", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-16`): wrong line, 10509 good lines; first bad: {"line": 0, "got": "m 2098 9d15926cfce10469", "want": "m 2098 0796e8761444edc2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-16`): wrong line, 10317 good lines; first bad: {"line": 0, "got": "m 5150 78627ca1bf12a53d", "want": "m 5150 913dc1343ed7cbff", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-17`): wrong line, 8840 good lines; first bad: {"line": 0, "got": "m 2098 9d15926cfce10469", "want": "m 2098 0796e8761444edc2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-17`): wrong line, 8844 good lines; first bad: {"line": 0, "got": "m 5150 78627ca1bf12a53d", "want": "m 5150 913dc1343ed7cbff", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-18`): wrong line, 8886 good lines; first bad: {"line": 0, "got": "m 2098 9d15926cfce10469", "want": "m 2098 0796e8761444edc2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-18`): wrong line, 8856 good lines; first bad: {"line": 0, "got": "m 5150 78627ca1bf12a53d", "want": "m 5150 913dc1343ed7cbff", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-1`): wrong line, 10762 good lines; first bad: {"line": 0, "got": "m 2098 9d15926cfce10469", "want": "m 2098 0796e8761444edc2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-1`): wrong line, 10267 good lines; first bad: {"line": 0, "got": "m 5150 78627ca1bf12a53d", "want": "m 5150 913dc1343ed7cbff", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-2`): wrong line, 8869 good lines; first bad: {"line": 0, "got": "m 2098 9d15926cfce10469", "want": "m 2098 0796e8761444edc2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-2`): wrong line, 8838 good lines; first bad: {"line": 0, "got": "m 5150 78627ca1bf12a53d", "want": "m 5150 913dc1343ed7cbff", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-4`): wrong line, 8871 good lines; first bad: {"line": 0, "got": "m 2098 9d15926cfce10469", "want": "m 2098 0796e8761444edc2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-4`): wrong line, 8875 good lines; first bad: {"line": 0, "got": "m 5150 78627ca1bf12a53d", "want": "m 5150 913dc1343ed7cbff", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-5`): wrong line, 8866 good lines; first bad: {"line": 0, "got": "m 2098 9d15926cfce10469", "want": "m 2098 0796e8761444edc2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-5`): wrong line, 8860 good lines; first bad: {"line": 0, "got": "m 5150 78627ca1bf12a53d", "want": "m 5150 913dc1343ed7cbff", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-6`): wrong line, 9395 good lines; first bad: {"line": 0, "got": "m 7924 46ffdb9e97aeae20", "want": "m 7924 4eda80791f0b7984", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-6`): wrong line, 9390 good lines; first bad: {"line": 0, "got": "m 16871 80c927406657469d", "want": "m 16871 0ca98beaa1fbe83c", "stream": "m"}
- `criu`: **torch_tf** `snap-10/torch_tf/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-6`): wrong line, 0 good lines; first bad: {"line": 0, "got": "683 c764504c40daf4af", "want": "683 ad5d749cf0bf8bd9"}
- `criu`: **torch_tf** `snap-10/torch_tf/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-6`): wrong line, 0 good lines; first bad: {"line": 0, "got": "775 6793ba53e4831788", "want": "775 17e0f4815afeeff8"}
- `criu`: **torch_tf** `snap-10/torch_tf/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-6`): wrong line, 0 good lines; first bad: {"line": 0, "got": "1034 7445a920b5bc6d31", "want": "1034 2c9d8060e5011a85"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6973P-C with AVX-512 (`res-ctl-7`): wrong line, 10033 good lines; first bad: {"line": 0, "got": "m 7924 46ffdb9e97aeae20", "want": "m 7924 4eda80791f0b7984", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6973P-C with AVX-512 (`res-ctl-7`): wrong line, 10126 good lines; first bad: {"line": 0, "got": "m 16871 80c927406657469d", "want": "m 16871 0ca98beaa1fbe83c", "stream": "m"}
- `criu`: **torch_tf** `snap-10/torch_tf/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6973P-C with AVX-512 (`res-ctl-7`): wrong line, 0 good lines; first bad: {"line": 0, "got": "683 c764504c40daf4af", "want": "683 ad5d749cf0bf8bd9"}
- `criu`: **torch_tf** `snap-10/torch_tf/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6973P-C with AVX-512 (`res-ctl-7`): wrong line, 0 good lines; first bad: {"line": 0, "got": "775 6793ba53e4831788", "want": "775 17e0f4815afeeff8"}
- `criu`: **torch_tf** `snap-10/torch_tf/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6973P-C with AVX-512 (`res-ctl-7`): wrong line, 0 good lines; first bad: {"line": 0, "got": "1034 7445a920b5bc6d31", "want": "1034 2c9d8060e5011a85"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-8`): wrong line, 9440 good lines; first bad: {"line": 0, "got": "m 7924 46ffdb9e97aeae20", "want": "m 7924 4eda80791f0b7984", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-8`): wrong line, 9423 good lines; first bad: {"line": 0, "got": "m 16871 80c927406657469d", "want": "m 16871 0ca98beaa1fbe83c", "stream": "m"}
- `criu`: **torch_tf** `snap-10/torch_tf/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-8`): wrong line, 0 good lines; first bad: {"line": 0, "got": "683 c764504c40daf4af", "want": "683 ad5d749cf0bf8bd9"}
- `criu`: **torch_tf** `snap-10/torch_tf/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-8`): wrong line, 0 good lines; first bad: {"line": 0, "got": "775 6793ba53e4831788", "want": "775 17e0f4815afeeff8"}
- `criu`: **torch_tf** `snap-10/torch_tf/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-8`): wrong line, 0 good lines; first bad: {"line": 0, "got": "1034 7445a920b5bc6d31", "want": "1034 2c9d8060e5011a85"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-9`): wrong line, 10221 good lines; first bad: {"line": 0, "got": "m 2098 9d15926cfce10469", "want": "m 2098 0796e8761444edc2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-9`): wrong line, 10239 good lines; first bad: {"line": 0, "got": "m 5150 78627ca1bf12a53d", "want": "m 5150 913dc1343ed7cbff", "stream": "m"}

## How the other tools failed (most common last words)

- criu: 2 x ('dead', ('traps: in_handler[1562374] trap invalid opcode ip:562764be25e9 sp:7ffe5bf61c28 error:0 in in_handler[15e9,5627',), 'None', '')
- criu: 2 x ('dead', ('traps: in_handler[1562029] trap invalid opcode ip:55634b7735e9 sp:7fff4632ee28 error:0 in in_handler[15e9,5563',), 'None', '')
- criu: 1 x ('dead', ('traps: in_handler[1562374] trap invalid opcode ip:562764be24c0 sp:7ffe5bf62268 error:0 in in_handler[14c0,5627',), 'None', '')
- criu: 1 x ('dead', ('traps: in_handler[1562029] trap invalid opcode ip:55634b7734c0 sp:7fff4632f568 error:0 in in_handler[14c0,5563',), 'None', '')
- criu: 1 x ('dead', ('traps: python3.12[1208484] trap invalid opcode ip:7f06bbda1e84 sp:7ffcb39fcc28 error:0 in libc.so.6[1a1e84,7f0',), 'None', '')
- criu: 1 x ('dead', ('traps: python3.12[1208484] trap invalid opcode ip:7f06bbda1e84 sp:7ffcb39fbe38 error:0 in libc.so.6[1a1e84,7f0',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 20436 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 20552 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 20482 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 20397 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 20386 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 20372 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 597 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 644 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 626 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 365 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 357 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 359 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7135 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 32270 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30103 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9436 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 32174 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31122 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26206 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26137 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 32015 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26169 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26214 | 15.01 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26114 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9395 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 10033 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9440 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31367 | 15.01 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19833 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31361 | 15.01 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29134 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25279 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31065 | 15.01 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30456 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25354 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25215 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31371 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25374 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25301 | 15.01 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25221 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26243 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 28559 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26186 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30430 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 19797 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 32275 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 29929 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27939 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31824 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31186 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26213 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26222 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31718 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26070 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26105 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26127 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 28056 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 30402 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 28059 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30857 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19370 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31407 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29398 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26557 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31469 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29838 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25323 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25251 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30937 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25331 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25341 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25273 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25175 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 28364 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25866 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29656 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7128 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31843 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30264 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9422 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31784 | 15.01 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30502 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 25946 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26153 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 32000 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26086 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26254 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26154 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9390 | 15.01 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 10126 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9423 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30207 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19709 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31229 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29927 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25660 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31638 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30255 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25413 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25321 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31398 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25306 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25301 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25281 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26326 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 28605 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26429 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29577 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 19440 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10860 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10238 | 15.01 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27913 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10668 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10509 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8840 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8886 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10762 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8869 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8871 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8866 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 28000 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 29310 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27981 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10221 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19933 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31421 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29878 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27019 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31118 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30216 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25362 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25263 | 15.01 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31216 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25381 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25460 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25173 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26113 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 29079 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26751 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29704 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 19819 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 32232 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 30518 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27934 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 31990 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 31018 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 26167 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 26120 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 31618 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 26065 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 26161 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 26117 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 28005 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 29551 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27976 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 30329 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19293 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31452 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29410 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25418 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31201 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30114 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25295 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25402 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30381 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25366 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25385 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25336 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27093 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 28586 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26414 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29551 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 19653 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10791 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10225 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27978 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10714 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10317 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8844 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8856 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10267 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8838 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8875 | 15.01 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8860 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27966 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 29569 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 28049 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10239 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19528 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31491 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29369 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25442 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31426 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29801 | 15.01 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25291 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25381 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29785 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25305 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25371 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25408 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26001 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 29578 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25143 | 15.01 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29896 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 982 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1131 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1051 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 995 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 790 | 15.01 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 802 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 922 | 15.01 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 850 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 806 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 790 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 991 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 511 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 948 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1169 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 655 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 984 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 967 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 763 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 835 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 986 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 864 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 865 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 809 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 638 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 656 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 666 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1098 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1000 | 15.01 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1149 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 948 | 15.01 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 969 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 796 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 769 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 988 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 818 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 838 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 791 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1053 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 512 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1042 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1185 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 665 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1033 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 989 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 812 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 842 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 946 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 901 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 881 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 791 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 605 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 664 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 668 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1088 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1030 | 15.01 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1095 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1032 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1039 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 792 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 823 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 987 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 848 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 822 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 819 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1048 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 500 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1061 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1065 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 612 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1036 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1046 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 754 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 850 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 916 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 833 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 888 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 827 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 625 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 671 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 661 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 968 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1119 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1623 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1761 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1296 | 15.01 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1539 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1607 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 955 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 994 | 15.01 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1406 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1082 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1068 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 987 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1285 | 15.01 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 1259 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1319 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1576 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1101 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1653 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1710 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1274 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1513 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1535 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 946 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 955 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1405 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1052 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1056 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 935 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1277 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1324 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1303 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1680 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1090 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1713 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1694 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1281 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1498 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1555 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 939 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 951 | 15.01 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1406 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1069 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1050 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 955 | 15.01 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1290 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 1314 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1302 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1711 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1112 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1675 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1748 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1295 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1477 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1559 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 966 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 944 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1389 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1053 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1040 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 931 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1277 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1327 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1319 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1639 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1126 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1737 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1729 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1310 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1564 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1509 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 945 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 967 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1526 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1079 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1060 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 974 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1283 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 1304 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1326 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1660 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1129 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1589 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1586 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1284 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1480 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1510 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 945 | 15.01 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 959 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1476 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1071 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1052 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 961 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1301 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1329 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1299 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1570 | 15.0 |  |

</details>

## Not captured, not woken

- {"prog": "llama", "exit_code": -4, "original_alive_at_end": false, "truth_lines": 73, "snapshots": 1, "err": "..\nllama_context: non-unified KV cache requires ggml_set_rows() - forcing unified KV cache\nllama_context: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n"}
- {"prog": "llama", "snap": 1, "pid": 1460943, "ok": false, "after_start": 12.61, "random_wait": 3.324, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1460943: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}
- {"prog": "llama", "snap": 2, "pid": 1460943, "ok": false, "after_start": 13.75, "random_wait": 1.073, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1460943: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}

Machines: INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x1; AMD EPYC 9V45 96-Core Processor (AVX-512) x6; Intel(R) Xeon(R) 6975P-C (AVX-512) x3; AMD EPYC 9V74 80-Core Processor (AVX-512) x5; Intel(R) Xeon(R) 6973P-C (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x1
