Tool: 7be7fd4. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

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
| torch_tf | 6 | 0 / 0 of 48 | **0**/30, 29 dead, 1 restore failed | **30**/30 | **57**/78, 21 different |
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
| in_handler (constructed) | 6 | 0 / 6 of 6 | **0**/30, 30 dead | **30**/30 | **52**/78, 26 different |
| throw (constructed) | 6 | 1 / 0 of 8 | - | - | - |

## Totals

| | criu | transplant | control |
|---|---|---|---|
| All real programs | 0/30 (0-11 %) | 30/30 (89-100 %) | 57/78 (62-82 %) |
| Only snapshots whose control was identical | 0/30 (0-11 %) | 30/30 (89-100 %) | |
| Only snapshots with a thread at or near AVX-512 | - | - | |
| Constructed programs | 0/30 (0-11 %) | 30/30 (89-100 %) | 52/78 (56-76 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| torch_tf | 336, 468 | - | 0 | - | - | 114 | 0 | 30/30 | 0 | - |
| in_handler | 19733, 20282 | - | 0 | - | - | 1 | 0 | 30/30 | 0 | - |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|

## Between machines that both have AVX-512

| Program | From | To | criu | transplant |
|---|---|---|---|---|
| in_handler | AMD | AMD | **18**/18 | **18**/18 |
| in_handler | AMD | Intel | **7**/21, 14 different | **21**/21 |
| in_handler | Intel | AMD | **6**/18, 12 different | **18**/18 |
| in_handler | Intel | Intel | **21**/21 | **21**/21 |
| torch_tf | AMD | AMD | **18**/18 | **18**/18 |
| torch_tf | AMD | Intel | **0**/21, 21 different | **21**/21 |
| torch_tf | Intel | AMD | **18**/18 | **18**/18 |
| torch_tf | Intel | Intel | **21**/21 | **21**/21 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| in_handler | AMD | Intel | 21 | **0** (0 to 0) | **1** (1 to 1) | **3** (2 to 5) | **0.967** (0.893 to 1.05) | 0 |
| in_handler | Intel | AMD | 18 | **0** (0 to 0) | **1** (1 to 1) | **4** (3 to 5) | **0.967** (0.954 to 1) | 0 |
| in_handler | Intel | AMD, no AVX-512 | 15 | **0** (0 to 0) | **1** (1 to 1) | **5** (4 to 5) | - | 0 |
| torch_tf | AMD | Intel | 21 | **946** (946 to 946) | **1,293** (1,293 to 1,293) | **122** (114 to 166) | **0.773** (0.73 to 0.835) | 0 |
| torch_tf | Intel | AMD | 18 | **946** (946 to 946) | **1,293** (1,293 to 1,293) | **151** (121 to 165) | **0.994** (0.936 to 1.05) | 0 |
| torch_tf | Intel | AMD, no AVX-512 | 15 | **946** (946 to 946) | **1,293** (1,293 to 1,293) | **204** (199 to 208) | - | 0 |

## Failures of transplant (first and second wakes): none



## Failures of the older version that is woken for comparison: none



## Failures of the control with the software model outside the program (`transplant+trap`): none



## Failures of the software-only control (`transplant+soft`), which is not the normal mode: none



## Failures of plain CRIU between machines that both have AVX-512: 47

- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-10`): wrong line, 9407 good lines; first bad: {"line": 0, "got": "m 7924 46ffdb9e97aeae20", "want": "m 7924 4eda80791f0b7984", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-10`): wrong line, 9411 good lines; first bad: {"line": 0, "got": "m 16871 80c927406657469d", "want": "m 16871 0ca98beaa1fbe83c", "stream": "m"}
- `criu`: **torch_tf** `snap-10/torch_tf/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-10`): wrong line, 0 good lines; first bad: {"line": 0, "got": "683 c764504c40daf4af", "want": "683 ad5d749cf0bf8bd9"}
- `criu`: **torch_tf** `snap-10/torch_tf/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-10`): wrong line, 0 good lines; first bad: {"line": 0, "got": "775 6793ba53e4831788", "want": "775 17e0f4815afeeff8"}
- `criu`: **torch_tf** `snap-10/torch_tf/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-10`): wrong line, 0 good lines; first bad: {"line": 0, "got": "1034 7445a920b5bc6d31", "want": "1034 2c9d8060e5011a85"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-11`): wrong line, 8851 good lines; first bad: {"line": 0, "got": "m 2098 9d15926cfce10469", "want": "m 2098 0796e8761444edc2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-11`): wrong line, 8846 good lines; first bad: {"line": 0, "got": "m 5150 78627ca1bf12a53d", "want": "m 5150 913dc1343ed7cbff", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): wrong line, 7544 good lines; first bad: {"line": 0, "got": "m 7924 46ffdb9e97aeae20", "want": "m 7924 4eda80791f0b7984", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): wrong line, 7634 good lines; first bad: {"line": 0, "got": "m 16871 80c927406657469d", "want": "m 16871 0ca98beaa1fbe83c", "stream": "m"}
- `criu`: **torch_tf** `snap-10/torch_tf/0`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): wrong line, 0 good lines; first bad: {"line": 0, "got": "683 c764504c40daf4af", "want": "683 ad5d749cf0bf8bd9"}
- `criu`: **torch_tf** `snap-10/torch_tf/1`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): wrong line, 0 good lines; first bad: {"line": 0, "got": "775 6793ba53e4831788", "want": "775 17e0f4815afeeff8"}
- `criu`: **torch_tf** `snap-10/torch_tf/2`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): wrong line, 0 good lines; first bad: {"line": 0, "got": "1034 7445a920b5bc6d31", "want": "1034 2c9d8060e5011a85"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-13`): wrong line, 8879 good lines; first bad: {"line": 0, "got": "m 2098 9d15926cfce10469", "want": "m 2098 0796e8761444edc2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-13`): wrong line, 8836 good lines; first bad: {"line": 0, "got": "m 5150 78627ca1bf12a53d", "want": "m 5150 913dc1343ed7cbff", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-14`): wrong line, 8306 good lines; first bad: {"line": 0, "got": "m 7924 46ffdb9e97aeae20", "want": "m 7924 4eda80791f0b7984", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-14`): wrong line, 8419 good lines; first bad: {"line": 0, "got": "m 16871 80c927406657469d", "want": "m 16871 0ca98beaa1fbe83c", "stream": "m"}
- `criu`: **torch_tf** `snap-10/torch_tf/0`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-14`): wrong line, 0 good lines; first bad: {"line": 0, "got": "683 c764504c40daf4af", "want": "683 ad5d749cf0bf8bd9"}
- `criu`: **torch_tf** `snap-10/torch_tf/1`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-14`): wrong line, 0 good lines; first bad: {"line": 0, "got": "775 6793ba53e4831788", "want": "775 17e0f4815afeeff8"}
- `criu`: **torch_tf** `snap-10/torch_tf/2`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-14`): wrong line, 0 good lines; first bad: {"line": 0, "got": "1034 7445a920b5bc6d31", "want": "1034 2c9d8060e5011a85"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-16`): wrong line, 9419 good lines; first bad: {"line": 0, "got": "m 7924 46ffdb9e97aeae20", "want": "m 7924 4eda80791f0b7984", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-16`): wrong line, 9404 good lines; first bad: {"line": 0, "got": "m 16871 80c927406657469d", "want": "m 16871 0ca98beaa1fbe83c", "stream": "m"}
- `criu`: **torch_tf** `snap-10/torch_tf/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-16`): wrong line, 0 good lines; first bad: {"line": 0, "got": "683 c764504c40daf4af", "want": "683 ad5d749cf0bf8bd9"}
- `criu`: **torch_tf** `snap-10/torch_tf/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-16`): wrong line, 0 good lines; first bad: {"line": 0, "got": "775 6793ba53e4831788", "want": "775 17e0f4815afeeff8"}
- `criu`: **torch_tf** `snap-10/torch_tf/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-16`): wrong line, 0 good lines; first bad: {"line": 0, "got": "1034 7445a920b5bc6d31", "want": "1034 2c9d8060e5011a85"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 7194 good lines; first bad: {"line": 0, "got": "m 7924 46ffdb9e97aeae20", "want": "m 7924 4eda80791f0b7984", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 7131 good lines; first bad: {"line": 0, "got": "m 16871 80c927406657469d", "want": "m 16871 0ca98beaa1fbe83c", "stream": "m"}
- `criu`: **torch_tf** `snap-10/torch_tf/0`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 0 good lines; first bad: {"line": 0, "got": "683 c764504c40daf4af", "want": "683 ad5d749cf0bf8bd9"}
- `criu`: **torch_tf** `snap-10/torch_tf/1`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 0 good lines; first bad: {"line": 0, "got": "775 6793ba53e4831788", "want": "775 17e0f4815afeeff8"}
- `criu`: **torch_tf** `snap-10/torch_tf/2`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 0 good lines; first bad: {"line": 0, "got": "1034 7445a920b5bc6d31", "want": "1034 2c9d8060e5011a85"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-18`): wrong line, 9371 good lines; first bad: {"line": 0, "got": "m 7924 46ffdb9e97aeae20", "want": "m 7924 4eda80791f0b7984", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-18`): wrong line, 9366 good lines; first bad: {"line": 0, "got": "m 16871 80c927406657469d", "want": "m 16871 0ca98beaa1fbe83c", "stream": "m"}
- `criu`: **torch_tf** `snap-10/torch_tf/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-18`): wrong line, 0 good lines; first bad: {"line": 0, "got": "683 c764504c40daf4af", "want": "683 ad5d749cf0bf8bd9"}
- `criu`: **torch_tf** `snap-10/torch_tf/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-18`): wrong line, 0 good lines; first bad: {"line": 0, "got": "775 6793ba53e4831788", "want": "775 17e0f4815afeeff8"}
- `criu`: **torch_tf** `snap-10/torch_tf/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-18`): wrong line, 0 good lines; first bad: {"line": 0, "got": "1034 7445a920b5bc6d31", "want": "1034 2c9d8060e5011a85"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-1`): wrong line, 10187 good lines; first bad: {"line": 0, "got": "m 2098 9d15926cfce10469", "want": "m 2098 0796e8761444edc2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-1`): wrong line, 10131 good lines; first bad: {"line": 0, "got": "m 5150 78627ca1bf12a53d", "want": "m 5150 913dc1343ed7cbff", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-2`): wrong line, 10310 good lines; first bad: {"line": 0, "got": "m 2098 9d15926cfce10469", "want": "m 2098 0796e8761444edc2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-2`): wrong line, 10468 good lines; first bad: {"line": 0, "got": "m 5150 78627ca1bf12a53d", "want": "m 5150 913dc1343ed7cbff", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-4`): wrong line, 8841 good lines; first bad: {"line": 0, "got": "m 2098 9d15926cfce10469", "want": "m 2098 0796e8761444edc2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-4`): wrong line, 8816 good lines; first bad: {"line": 0, "got": "m 5150 78627ca1bf12a53d", "want": "m 5150 913dc1343ed7cbff", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-6`): wrong line, 9381 good lines; first bad: {"line": 0, "got": "m 7924 46ffdb9e97aeae20", "want": "m 7924 4eda80791f0b7984", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-6`): wrong line, 9447 good lines; first bad: {"line": 0, "got": "m 16871 80c927406657469d", "want": "m 16871 0ca98beaa1fbe83c", "stream": "m"}
- `criu`: **torch_tf** `snap-10/torch_tf/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-6`): wrong line, 0 good lines; first bad: {"line": 0, "got": "683 c764504c40daf4af", "want": "683 ad5d749cf0bf8bd9"}
- `criu`: **torch_tf** `snap-10/torch_tf/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-6`): wrong line, 0 good lines; first bad: {"line": 0, "got": "775 6793ba53e4831788", "want": "775 17e0f4815afeeff8"}
- `criu`: **torch_tf** `snap-10/torch_tf/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-6`): wrong line, 0 good lines; first bad: {"line": 0, "got": "1034 7445a920b5bc6d31", "want": "1034 2c9d8060e5011a85"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-8`): wrong line, 10444 good lines; first bad: {"line": 0, "got": "m 2098 9d15926cfce10469", "want": "m 2098 0796e8761444edc2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-8`): wrong line, 10602 good lines; first bad: {"line": 0, "got": "m 5150 78627ca1bf12a53d", "want": "m 5150 913dc1343ed7cbff", "stream": "m"}

## How the other tools failed (most common last words)

- criu: 10 x ('dead', ('traps: in_handler[1562374] trap invalid opcode ip:562764be25e9 sp:7ffe5bf61c28 error:0 in in_handler[15e9,5627',), 'None', '')
- criu: 10 x ('dead', ('traps: in_handler[1562029] trap invalid opcode ip:55634b7735e9 sp:7fff4632ee28 error:0 in in_handler[15e9,5563',), 'None', '')
- criu: 5 x ('dead', ('traps: in_handler[1562374] trap invalid opcode ip:562764be24c0 sp:7ffe5bf62268 error:0 in in_handler[14c0,5627',), 'None', '')
- criu: 5 x ('dead', ('traps: in_handler[1562029] trap invalid opcode ip:55634b7734c0 sp:7fff4632f568 error:0 in in_handler[14c0,5563',), 'None', '')
- criu: 5 x ('dead', ('traps: python3.12[1208484] trap invalid opcode ip:7f06bbda1e84 sp:7ffcb39fcc28 error:0 in libc.so.6[1a1e84,7f0',), 'None', '')
- criu: 5 x ('dead', ('traps: python3.12[1208484] trap invalid opcode ip:7f06bbda1e84 sp:7ffcb39fbe38 error:0 in libc.so.6[1a1e84,7f0',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 20029 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 20250 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 20282 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 20171 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19733 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 20457 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 20491 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 20437 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 20221 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 20394 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 20020 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 20382 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 20304 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 20206 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 20149 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 20374 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 20316 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 20209 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 20042 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19886 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 20523 | 15.01 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 20319 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 20465 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 20400 | 15.01 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 20416 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 20111 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 20283 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 20392 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 20089 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 20265 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 579 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 614 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 588 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 565 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 601 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 651 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 616 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 619 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 615 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 645 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 625 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 659 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 629 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 633 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 674 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 336 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 365 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 372 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 356 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 346 | 15.01 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 364 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 362 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 364 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 356 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 365 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 362 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 359 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 363 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 348 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 364 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9407 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26155 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7544 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 25909 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 8306 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9419 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7194 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9371 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30292 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 29737 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26106 | 15.01 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9381 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31048 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25720 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 24961 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 20586 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25162 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23239 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25333 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 20442 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25723 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29536 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 28886 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25078 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25421 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30625 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27977 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26128 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 21424 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26209 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 24258 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27966 | 15.01 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 21224 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27833 | 15.01 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30427 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 29822 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26004 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27749 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31573 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26307 | 15.01 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25192 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 21831 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25194 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23524 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27318 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 20313 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26999 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29626 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29069 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25216 | 15.01 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25919 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30041 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9411 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26185 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7634 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26180 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 8419 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9404 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7131 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9366 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30414 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 29826 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26179 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9447 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30495 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27112 | 15.01 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25186 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 21312 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25329 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23101 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26785 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 20490 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25943 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29688 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 28974 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25185 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26754 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29499 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27962 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8851 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 21383 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8879 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 23686 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27935 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 19734 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27838 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10187 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10310 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8841 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27771 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10444 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25612 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25148 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 20541 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25200 | 15.01 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23531 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25629 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19530 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25874 | 15.01 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29287 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30559 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25175 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25590 | 15.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30802 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 28047 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 26141 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 21323 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 26126 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 23684 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27875 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 19643 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27952 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 30405 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 31376 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 26205 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27798 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 31610 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25937 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25170 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 21136 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25309 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23176 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25229 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 18932 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25687 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29591 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30647 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25203 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25384 | 15.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30666 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 28010 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8846 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 20813 | 15.01 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8836 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 23644 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27922 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 19482 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27966 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10131 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10468 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8816 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27772 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10602 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25487 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25160 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 20871 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25140 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 22722 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25077 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19239 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25706 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 28779 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30771 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25092 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26583 | 15.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30847 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 747 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 769 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1005 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1179 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 773 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 943 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 632 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 774 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 556 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 804 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 582 | 15.01 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 622 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 489 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 634 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1005 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1082 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 805 | 15.01 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 628 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 930 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 783 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 769 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1051 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1132 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 755 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1012 | 15.01 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 655 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 717 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 546 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 823 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 582 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 579 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 463 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 640 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1081 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1190 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 820 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 588 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1011 | 15.01 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 782 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 827 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1071 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1169 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 741 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1031 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 630 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 740 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 527 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 813 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 604 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 639 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 468 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 673 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 984 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1226 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 743 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 653 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1019 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1326 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 926 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1163 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1003 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1326 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1287 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1000 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1310 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1678 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1852 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 972 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1286 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1499 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1317 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 919 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1148 | 15.01 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 976 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1288 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1285 | 15.01 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1026 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1304 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1727 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1712 | 15.01 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 937 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1272 | 15.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1426 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1332 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 929 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1150 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1005 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1264 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1306 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 998 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1314 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1758 | 15.01 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1813 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 933 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1295 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1435 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1325 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 953 | 15.01 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1120 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 985 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1291 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1318 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1023 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1314 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1723 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1638 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 937 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1300 | 15.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1412 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1301 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 960 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1130 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 997 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1260 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1289 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1015 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1303 | 15.01 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1728 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1736 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 981 | 15.01 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1264 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1439 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1321 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 954 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1129 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 982 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1279 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1298 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1019 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1318 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1623 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1659 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 997 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1263 | 15.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1420 | 15.01 |  |

</details>

## Not captured, not woken

- {"prog": "llama", "exit_code": -4, "original_alive_at_end": false, "truth_lines": 73, "snapshots": 1, "err": "..\nllama_context: non-unified KV cache requires ggml_set_rows() - forcing unified KV cache\nllama_context: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n"}
- {"prog": "llama", "snap": 1, "pid": 1460943, "ok": false, "after_start": 12.61, "random_wait": 3.324, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1460943: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}
- {"prog": "llama", "snap": 2, "pid": 1460943, "ok": false, "after_start": 13.75, "random_wait": 1.073, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1460943: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}

Machines: Intel(R) Xeon(R) 6975P-C (AVX-512) x4; AMD EPYC 9V74 80-Core Processor (AVX-512) x3; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x3; AMD EPYC 9V45 96-Core Processor (AVX-512) x3; AMD EPYC 7763 64-Core Processor (no AVX-512) x5
