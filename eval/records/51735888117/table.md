Tool: bc8a4e4, src/ as in main at ba9832f. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | transplant+cached | transplant+trap | transplant+soft | dravx | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|---|---|---|---|
| node_json | 2 | 0 / 0 of 14 | **0**/2, 2 dead | **0**/2, 2 dead | **0**/2, 2 dead | **0**/1, 1 dead | **1**/1 | **0**/2, 2 dead | **2**/2 |
| java | 2 | 0 / 0 of 26 | **0**/2, 2 different | **0**/2, 2 different | **0**/2, 2 different | **0**/1, 1 different | **0**/1, 1 different | **0**/2, 2 dead | **2**/2 |
| redis | 2 | 0 / 0 of 12 | **0**/2, 2 dead | **2**/2 | **2**/2 | **1**/1 | **1**/1 | **0**/2, 2 dead | **2**/2 |
| sqlite_cli | 2 | 0 / 1 of 6 | **0**/2, 2 dead | **2**/2 | **2**/2 | **1**/1 | **1**/1 | **0**/2, 2 dead | **2**/2 |
| gzip | 2 | 0 / 0 of 8 | **0**/2, 2 dead | **2**/2 | **2**/2 | **1**/1 | **1**/1 | **0**/2, 2 dead | **2**/2 |
| zstd | 2 | 0 / 1 of 12 | **0**/2, 2 dead | **2**/2 | **2**/2 | **1**/1 | **1**/1 | **0**/2, 2 dead | **2**/2 |
| xz | 2 | 0 / 0 of 12 | **0**/2, 2 dead | **2**/2 | **2**/2 | **1**/1 | **0**/1, 1 stalled | **0**/2, 2 dead | **2**/2 |
| openssl | 2 | 2 / 0 of 2 | **0**/2, 2 dead | **2**/2 | **2**/2 | **0**/1, 1 stalled | **0**/1, 1 stalled | **0**/2, 2 dead | **2**/2 |
| x264 | 2 | 1 / 0 of 18 | **0**/2, 2 dead | **2**/2 | **2**/2 | **1**/1 | **0**/1, 1 stalled | **0**/2, 2 dead | **2**/2 |
| x265 | 2 | 1 / 0 of 24 | **0**/2, 2 dead | **2**/2 | **2**/2 | **1**/1 | **0**/1, 1 stalled | **0**/2, 2 dead | **2**/2 |
| ffmpeg_av1 | 2 | 0 / 0 of 28 | **0**/2, 2 dead | **2**/2 | **2**/2 | **1**/1 | **1**/1 | **0**/2, 2 dead | **2**/2 |
| llama | 1 | 0 / 0 of 2 | **0**/1, 1 dead | **0**/1, 1 dead | **0**/1, 1 dead | **0**/1, 1 dead | **0**/1, 1 stalled | **0**/1, 1 dead | **0**/1, 1 dead |
| go_hash | 2 | 0 / 0 of 12 | **0**/2, 2 dead | **2**/2 | **2**/2 | **1**/1 | **1**/1 | **0**/2, 2 dead | **2**/2 |
| regs (constructed) | 2 | 0 / 2 of 2 | **0**/2, 2 dead | **2**/2 | **2**/2 | **1**/1 | **1**/1 | **0**/2, 2 dead | **2**/2 |
| regs_vex (constructed) | 2 | 0 / 2 of 2 | **0**/2, 2 dead | **0**/2, 2 different | **0**/2, 2 different | **0**/1, 1 different | **0**/1, 1 different | **0**/2, 2 dead | **2**/2 |
| throw (constructed) | 2 | 0 / 1 of 3 | **0**/2, 2 dead | **2**/2 | **2**/2 | **1**/1 | **1**/1 | **0**/2, 2 dead | **2**/2 |

## Totals

| | criu | transplant | transplant+cached | transplant+trap | transplant+soft | dravx | control |
|---|---|---|---|---|---|---|---|
| All real programs | 0/25 (0-13 %) | 20/25 (61-91 %) | 20/25 (61-91 %) | 9/13 (42-87 %) | 7/13 (29-77 %) | 0/25 (0-13 %) | 24/25 (80-99 %) |
| Only snapshots whose control was identical | 0/24 (0-14 %) | 20/24 (64-93 %) | 20/24 (64-93 %) | 9/12 (47-91 %) | 7/12 (32-81 %) | 0/24 (0-14 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/6 (0-39 %) | 6/6 (61-100 %) | 6/6 (61-100 %) | 1/2 (9-91 %) | 0/2 (0-66 %) | 0/6 (0-39 %) | |
| Constructed programs | 0/6 (0-39 %) | 4/6 (30-90 %) | 4/6 (30-90 %) | 2/3 (21-94 %) | 2/3 (21-94 %) | 0/6 (0-39 %) | 6/6 (61-100 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| node_json | 1, 2 | - | 0 | - | - | 6 | 0 | 0/2 | 0 | yes |
| java | 292, 824 | - | 0 | - | - | 52 | 0 | 0/2 | 0 | yes |
| redis | 85332, 85702 | **0.662** (0.641 to 0.683) | 2 | **5,691** (5,681 to 5,702) | **8,602** (8,343 to 8,861) | 16 | 0 | 0/2 | 0 | yes |
| sqlite_cli | 32892, 33096 | **0.687** (0.685 to 0.689) | 2 | **2,256** (2,248 to 2,264) | **3,283** (3,264 to 3,302) | 12 | 0 | 0/2 | 0 | yes |
| gzip | 3397, 3397 | **1.01** (1 to 1.01) | 2 | **230** (230 to 231) | **229** (228 to 229) | 7 | 0 | 0/2 | 0 | yes |
| zstd | 4835, 4857 | **1.02** (1.02 to 1.03) | 2 | **327** (325 to 329) | **319** (319 to 320) | 15 | 0 | 0/2 | 0 | yes |
| xz | 4714, 4808 | **0.787** (0.765 to 0.809) | 2 | **323** (317 to 328) | **411** (392 to 429) | 11 | 0 | 0/2 | 0 | yes |
| openssl | 45, 45 | **0.00324** (0.00323 to 0.00325) | 2 | **3.2** (3.2 to 3.2) | **988** (986 to 990) | 25 | 0 | 0/2 | 0 | yes |
| x264 | 906, 917 | **0.331** (0.326 to 0.335) | 2 | **66.9** (66.4 to 67.4) | **202** (201 to 204) | 84 | 0 | 0/2 | 0 | yes |
| x265 | 494, 496 | **0.306** (0.304 to 0.307) | 2 | **35.7** (35.6 to 35.8) | **117** (116 to 117) | 118 | 0 | 0/2 | 0 | no, from line 0 |
| ffmpeg_av1 | 1173, 1175 | **0.187** (0.185 to 0.189) | 2 | **82.6** (82 to 83.2) | **442** (441 to 443) | 274 | 0 | 2/2 | 0 | yes |
| llama | 0, 0 | - | 0 | - | - | 24 | 0 | 0/1 | 0 | no, from line 0 |
| go_hash | 4425, 4588 | **0.0609** (0.0524 to 0.0694) | 2 | **278** (240 to 315) | **4,563** (4,544 to 4,583) | 12 | 0 | 2/2 | 0 | yes |
| regs | 11996, 12010 | - | 0 | - | - | 3 | 0 | 2/2 | 0 | crashed |
| regs_vex | 0, 0 | - | 0 | - | - | 3 | 0 | 2/2 | 0 | crashed |
| throw | 31754, 31880 | **0.358** (0.355 to 0.36) | 2 | **2,128** (2,126 to 2,129) | **5,947** (5,914 to 5,981) | 10 | 0 | 1/2 | 0 | no, from line 62 |

Geometric mean of the medians of 10 real programs: **0.26**, on AMD EPYC 7763 64-Core Processor. Without a speed, because no wake passed: node_json, java, llama.

### Second wakes

The same snapshot again, with the translations of the first wake beside it.

| Program | Wakes | Outcome | Lines checked (fewest) | Traps, first wake | Traps, second wake | Speed, second divided by first |
|---|---:|---|---:|---:|---:|---:|
| node_json | 2 | **0**/2, 2 dead | 0 | **6** (6 to 6) | **0** (0 to 0) | - |
| java | 2 | **0**/2, 2 different | 386 | **51.5** (51 to 52) | **2.5** (1 to 4) | - |
| redis | 2 | **2**/2 | 85533 | **16** (16 to 16) | **0** (0 to 0) | **1** (1 to 1.01) |
| sqlite_cli | 2 | **2**/2 | 33564 | **12** (12 to 12) | **0** (0 to 0) | **1** (1 to 1) |
| gzip | 2 | **2**/2 | 3434 | **7** (7 to 7) | **0** (0 to 0) | **0.996** (0.996 to 0.996) |
| zstd | 2 | **2**/2 | 4842 | **15** (15 to 15) | **0.5** (0 to 1) | **1.01** (1 to 1.01) |
| xz | 2 | **2**/2 | 4905 | **11** (11 to 11) | **0** (0 to 0) | **1.03** (1.01 to 1.05) |
| openssl | 2 | **2**/2 | 48 | **25** (25 to 25) | **1** (1 to 1) | **1** (1 to 1) |
| x264 | 2 | **2**/2 | 971 | **83.5** (83 to 84) | **0** (0 to 0) | **1** (0.967 to 1.04) |
| x265 | 2 | **2**/2 | 522 | **118** (110 to 125) | **1.5** (0 to 3) | **0.98** (0.944 to 1.02) |
| ffmpeg_av1 | 2 | **2**/2 | 1218 | **274** (273 to 276) | **0** (0 to 0) | **1.01** (1 to 1.01) |
| llama | 1 | **0**/1, 1 dead | 0 | **24** (24 to 24) | **0** (0 to 0) | - |
| go_hash | 2 | **2**/2 | 4762 | **12.5** (12 to 13) | **0** (0 to 0) | **1.15** (1.03 to 1.27) |
| regs | 2 | **2**/2 | 11989 | **3** (3 to 3) | **1** (1 to 1) | **0.994** (0.989 to 1) |
| regs_vex | 2 | **0**/2, 2 different | 0 | **3** (3 to 3) | **1** (1 to 1) | - |
| throw | 2 | **2**/2 | 33683 | **10** (10 to 10) | **0.5** (0 to 1) | **1.08** (1.06 to 1.09) |

### Cold start

Seconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. "Woken again": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).

| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |
|---|---:|---:|---:|---:|---:|---:|---:|
| redis | 2 | **0.0725** (0.07 to 0.075) | **0.101** (0.1 to 0.101) | **0.127** (0.127 to 0.127) | **0.0725** (0.07 to 0.075) | **0.101** (0.1 to 0.101) | **0.841** (0.818 to 0.864) |
| sqlite_cli | 2 | **0.174** (0.172 to 0.177) | **0.08** (0.08 to 0.08) | **0.015** (0.015 to 0.015) | **0.174** (0.172 to 0.177) | **0.08** (0.08 to 0.08) | **0.015** (0.015 to 0.015) |
| gzip | 2 | **0.247** (0.239 to 0.256) | **0.104** (0.101 to 0.106) | **0.0685** (0.066 to 0.071) | **0.247** (0.239 to 0.256) | **0.104** (0.101 to 0.106) | **0.0685** (0.066 to 0.071) |
| zstd | 2 | **0.108** (0.106 to 0.111) | **0.128** (0.126 to 0.13) | **0.0815** (0.061 to 0.102) | **0.108** (0.106 to 0.111) | **0.128** (0.126 to 0.13) | **0.0815** (0.061 to 0.102) |
| xz | 2 | **0.294** (0.291 to 0.297) | **0.132** (0.121 to 0.142) | **0.118** (0.117 to 0.119) | **0.294** (0.291 to 0.297) | **0.132** (0.121 to 0.142) | **0.118** (0.117 to 0.119) |
| openssl | 2 | **0.172** (0.101 to 0.243) | **0.266** (0.192 to 0.34) | **0.005** (0.005 to 0.005) | **1.49** (1.42 to 1.56) | **0.266** (0.192 to 0.34) | **0.005** (0.005 to 0.005) |
| x264 | 2 | **1.16** (1.16 to 1.16) | **0.192** (0.19 to 0.193) | **0.191** (0.188 to 0.193) | **1.53** (1.31 to 1.75) | **0.582** (0.347 to 0.817) | **0.191** (0.188 to 0.193) |
| x265 | 2 | **1.12** (1.11 to 1.12) | **0.254** (0.218 to 0.289) | **0.225** (0.221 to 0.228) | **1.12** (1.11 to 1.12) | **0.566** (0.218 to 0.913) | **0.225** (0.221 to 0.228) |
| ffmpeg_av1 | 2 | **0.19** (0.183 to 0.196) | **0.217** (0.215 to 0.219) | **0.056** (0.056 to 0.056) | **1.21** (1.19 to 1.23) | **0.217** (0.215 to 0.219) | **0.056** (0.056 to 0.056) |
| go_hash | 2 | **0.057** (0.057 to 0.057) | **0.0655** (0.065 to 0.066) | **0.005** (0.005 to 0.005) | **0.057** (0.057 to 0.057) | **0.0655** (0.065 to 0.066) | **0.005** (0.005 to 0.005) |
| throw | 2 | **0.0555** (0.055 to 0.056) | **0.0645** (0.064 to 0.065) | **0.005** (0.005 to 0.005) | **0.0555** (0.055 to 0.056) | **0.0645** (0.064 to 0.065) | **0.005** (0.005 to 0.005) |

### What translation and running the model inside the program contribute

Speed against the same fresh starts. trap: the software model stays outside the program. soft: nothing is translated.

| Program | transplant | trap | soft |
|---|---:|---:|---:|
| node_json | - | - | **0.00311** (0.00311 to 0.00311) |
| redis | **0.662** (0.641 to 0.683) | **0.66** (0.66 to 0.66) | **0.00183** (0.00183 to 0.00183) |
| sqlite_cli | **0.687** (0.685 to 0.689) | **0.671** (0.671 to 0.671) | **0.00104** (0.00104 to 0.00104) |
| gzip | **1.01** (1 to 1.01) | **0.997** (0.997 to 0.997) | **0.763** (0.763 to 0.763) |
| zstd | **1.02** (1.02 to 1.03) | **0.993** (0.993 to 0.993) | **0.0757** (0.0757 to 0.0757) |
| xz | **0.787** (0.765 to 0.809) | **0.824** (0.824 to 0.824) | **0** (0 to 0) |
| openssl | **0.00324** (0.00323 to 0.00325) | **0** (0 to 0) | **0.000202** (0.000202 to 0.000202) |
| x264 | **0.331** (0.326 to 0.335) | **0.00197** (0.00197 to 0.00197) | **0** (0 to 0) |
| x265 | **0.306** (0.304 to 0.307) | **0** (0 to 0) | **0** (0 to 0) |
| ffmpeg_av1 | **0.187** (0.185 to 0.189) | **0.00361** (0.00361 to 0.00361) | **0.000451** (0.000451 to 0.000451) |
| llama | - | - | **0** (0 to 0) |
| go_hash | **0.0609** (0.0524 to 0.0694) | **0.00127** (0.00127 to 0.00127) | **0.0024** (0.0024 to 0.0024) |
| throw | **0.358** (0.355 to 0.36) | **0.182** (0.182 to 0.182) | **0.0001** (0.0001 to 0.0001) |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| ffmpeg_av1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 8833 |
| ffmpeg_av1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 11411 |
| go_hash | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 86505 |
| go_hash | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 131871 |
| gzip | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 4341 |
| gzip | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 4917 |
| java | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 98182 |
| java | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 121129 |
| llama | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/1, first difference at line 0 | 0 |
| llama | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 0/1, first difference at line 0 | 0 |
| node_json | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 100232 |
| node_json | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 142214 |
| openssl | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 18746 |
| openssl | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 43803 |
| redis | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 160253 |
| redis | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 321019 |
| regs | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 0 |
| regs | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 21629 |
| regs_vex | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 0 |
| regs_vex | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 21653 |
| sqlite_cli | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 62026 |
| sqlite_cli | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 82403 |
| throw | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/2, first difference at line 62 | 62 |
| throw | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 124804 |
| x264 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 4001 |
| x264 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 6311 |
| x265 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/2, first difference at line 0 | 0 |
| x265 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | 0/1, first difference at line 0 | 0 |
| xz | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 7424 |
| xz | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 11662 |
| zstd | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 6037 |
| zstd | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 9222 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| gzip | Intel | AMD, no AVX-512 | 4 | **78** (78 to 78) | **1,576** (1,576 to 1,576) | **177** (175 to 178) | - | 0 |
| java | Intel | AMD, no AVX-512 | 4 | **161** (161 to 161) | **286** (286 to 286) | **120** (118 to 123) | - | 0 |
| llama | Intel | AMD, no AVX-512 | 3 | **39** (39 to 39) | **1** (1 to 1) | **53** (53 to 54) | - | 0 |
| regs | Intel | AMD, no AVX-512 | 4 | **0** (0 to 0) | **1** (1 to 1) | **14** (14 to 15) | - | 0 |
| regs_vex | Intel | AMD, no AVX-512 | 4 | **0** (0 to 0) | **1** (1 to 1) | **13.5** (13 to 15) | - | 0 |
| sqlite_cli | Intel | AMD, no AVX-512 | 4 | **78** (78 to 78) | **789** (789 to 789) | **122** (120 to 125) | - | 0 |
| x264 | Intel | AMD, no AVX-512 | 4 | **151** (151 to 151) | **17,127** (17,127 to 17,127) | **922** (918 to 927) | - | 0 |
| x265 | Intel | AMD, no AVX-512 | 4 | **117** (117 to 117) | **16,211** (16,211 to 16,211) | **492** (487 to 497) | - | 0 |
| xz | Intel | AMD, no AVX-512 | 4 | **78** (78 to 78) | **1,576** (1,576 to 1,576) | **178** (177 to 180) | - | 0 |

## Every failure of transplant

- **java** `snap-2/java.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different after 2.47 s, 1357 good lines; first bad: {"line": 1357, "got": "#", "want": "44636 17e74573b49762a9"}; stats {"traps": 51, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'996\n           1 enter at 0x7f529ab9bc46\n           1 enter at 0x7f529ab9cd9c\n           1 enter at 0x7f529ab9d40d\n           1 enter at 0x7f529ab9d98b\n           1 enter at 0x7f529ab9dbc6\n           1 enter at 0x7f529aba084b\n           1 enter at 0x7f529aba16d5\n           1 enter at 0x7f529aba1e84\n'` stderr: `''`
- **java** `snap-2/java.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different after 2.27 s, 1357 good lines; first bad: {"line": 1357, "got": "#", "want": "44636 17e74573b49762a9"}; stats {"traps": 1, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' 0 rewound\ntransplant: events ["signal 11 event 0: 2 x 92 us", "signal 18 event 0: 1 x 60 us", "signal 4 event 0: 1 x 137 us", "signal 5 event 0: 5 x 18 us", "signal 5 event 128: 13 x 5 us", "signal 6 event 0: 1 x 86 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **java** `snap-2/java.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different after 3.39 s, 37 good lines; first bad: {"line": 37, "got": "#", "want": "43316 cc89eb4d80f7df97"}; stats {"traps": 70594, "executed": 70541, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'436\n           1 enter at 0x7f529ab9b996\n           1 enter at 0x7f529ab9bc46\n           1 enter at 0x7f529ab9cd9c\n           1 enter at 0x7f529ab9d40d\n           1 enter at 0x7f529ab9d98b\n           1 enter at 0x7f529ab9dbc6\n           1 enter at 0x7f529aba084b\n           1 enter at 0x7f529aba1e84\n'` stderr: `''`
- **java** `snap-2/java.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different after 6.61 s, 18 good lines; first bad: {"line": 18, "got": "#", "want": "43297 71820193d18491c0"}; stats {"traps": 126808, "executed": 1090755, "cleared": 95302, "ambiguous": 245886, "rewound": 0}; kernel [];   tool: `'EX_Vpbroadcastd_zmm_k1z_r32\n          31 EVEX_Vextracti64x2_xmmm128_k1z_zmm_imm8\n          31 EVEX_Vmovdqu32_ymm_k1z_ymmm256\n          31 EVEX_Vmovdqu32_ymmm256_k1z_ymm\n          31 EVEX_Vshufi64x2_zmm_k1z_zmm_zmmm512b64_imm8\n          31 VEX_Kmovw_kr_r32\n          19 EVEX_Vmovdqa64_zmm_k1z_zmmm512\n'` stderr: `''`
- **java** `snap-2/java.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different after 0.74 s, 292 good lines; first bad: {"line": 292, "got": "#", "want": "56886 bc35c78077700bc3"}; stats {"traps": 52, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'436\n           1 enter at 0x7f529ab9b996\n           1 enter at 0x7f529ab9bc46\n           1 enter at 0x7f529ab9cd9c\n           1 enter at 0x7f529ab9d40d\n           1 enter at 0x7f529ab9d98b\n           1 enter at 0x7f529ab9dbc6\n           1 enter at 0x7f529aba084b\n           1 enter at 0x7f529aba1e84\n'` stderr: `''`
- **java** `snap-2/java.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different after 0.69 s, 386 good lines; first bad: {"line": 386, "got": "#", "want": "56980 b3f3fcbfe3568f52"}; stats {"traps": 4, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'l 11 event 0: 4 x 100 us", "signal 18 event 0: 1 x 72 us", "signal 4 event 0: 4 x 86 us", "signal 5 event 0: 9 x 21 us", "signal 5 event 128: 13 x 7 us", "signal 6 event 0: 1 x 61 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n           3 enter at 0x7f529aba16d5\n'` stderr: `''`
- **openssl** `snap-3/openssl.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): stalled, 1 good lines; first bad: null; stats {"traps": 330318, "executed": 335449, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'114\n           1 enter at 0x7fd1c0d226b5\n           1 enter at 0x7fd1c0e32984\n           1 enter at 0x7fd1c0e3521d\n           1 enter at 0x7fd1c0e6d80c\n           1 enter at 0x7fd1c0edc6a2\n           1 enter at 0x7fd1c0f0422b\n           1 enter at 0x7fd1c0f04392\n           1 enter at 0x7fd1c0f04b5d\n'` stderr: `''`
- **openssl** `snap-3/openssl.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): stalled, 2 good lines; first bad: null; stats {"traps": 278698, "executed": 2308638, "cleared": 86, "ambiguous": 81950, "rewound": 0}; kernel [];   tool: `' EVEX_Vpshufd_zmm_k1z_zmmm512b32_imm8\n         238 EVEX_Vpslldq_zmm_zmmm512_imm8\n         228 EVEX_Vpsrldq_zmm_zmmm512_imm8\n         226 VEX_Kmovd_r32_kr\n         190 EVEX_Vpcmpeqb_kr_k1_ymm_ymmm256\n         176 EVEX_Vpternlogq_xmm_k1z_xmm_xmmm128b64_imm8\n         174 EVEX_Vmovdqa64_xmm_k1z_xmmm128\n'` stderr: `''`
- **regs_vex** `snap-5/regs_vex.tar.zst` snap0, from Intel(R) Xeon(R) 6973P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different, 0 good lines; first bad: {"line": 0, "got": "6160 985da994ad0cf21d", "want": "6160 5946081d22e76dac"}; stats {"traps": 3, "executed": 0, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'gnal 4 event 0: 3 x 4035 us", "signal 5 event 128: 1 x 5 us", "translate: 3 x 2083 us"]\ntransplant: 3 functions translated; instructions left to software in them: {"VEX_Kaddq_kr_kr_kr": 2}\n           1 enter at 0x5614a156a27c\n           1 enter at 0x7fa2e319b244\n           1 enter at 0x7fa2e31a1e84\n'` stderr: `''`
- **regs_vex** `snap-5/regs_vex.tar.zst` snap0, from Intel(R) Xeon(R) 6973P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different, 0 good lines; first bad: {"line": 0, "got": "6160 985da994ad0cf21d", "want": "6160 5946081d22e76dac"}; stats {"traps": 1, "executed": 0, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'nstructions executed, 0 upper halves cleared, 16 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 48 us", "signal 4 event 0: 1 x 58 us", "signal 5 event 128: 1 x 5 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n           1 enter at 0x5614a156a27c\n'` stderr: `''`
- **regs_vex** `snap-5/regs_vex.tar.zst` snap0, from Intel(R) Xeon(R) 6973P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different, 0 good lines; first bad: {"line": 0, "got": "6160 985da994ad0cf21d", "want": "6160 5946081d22e76dac"}; stats {"traps": 353870, "executed": 353867, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'ignal 5 event 128: 1 x 5 us", "translate: 3 x 2523 us"]\ntransplant: 3 functions translated; instructions left to software in them: {"VEX_Kaddq_kr_kr_kr": 2}\n      353867 VEX_Kaddq_kr_kr_kr\n           1 enter at 0x5614a156a27c\n           1 enter at 0x7fa2e319b244\n           1 enter at 0x7fa2e31a1e84\n'` stderr: `''`
- **regs_vex** `snap-5/regs_vex.tar.zst` snap0, from Intel(R) Xeon(R) 6973P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different, 0 good lines; first bad: {"line": 0, "got": "6160 985da994ad0cf21d", "want": "6160 5946081d22e76dac"}; stats {"traps": 309770, "executed": 2174495, "cleared": 2464, "ambiguous": 4938912, "rewound": 0}; kernel [];   tool: `'b_ymm_k1z_r32\n         462 EVEX_Vpminub_ymm_k1z_ymm_ymmm256\n         462 EVEX_Vptestnmb_kr_k1_ymm_ymmm256\n         462 EVEX_Vpxorq_ymm_k1z_ymm_ymmm256b64\n         462 VEX_Kmovd_r32_kr\n           5 EVEX_Vmovdqu8_zmmm512_k1z_zmm\n           5 EVEX_Vpbroadcastb_zmm_k1z_r32\n           5 VEX_Kmovq_kr_r64\n'` stderr: `''`
- **regs_vex** `snap-5/regs_vex.tar.zst` snap1, from Intel(R) Xeon(R) 6973P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different, 0 good lines; first bad: {"line": 0, "got": "9287 737eff59cefab9ba", "want": "9287 1c4ce97045113a34"}; stats {"traps": 3, "executed": 0, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'gnal 4 event 0: 3 x 3802 us", "signal 5 event 128: 1 x 5 us", "translate: 3 x 2032 us"]\ntransplant: 3 functions translated; instructions left to software in them: {"VEX_Kaddq_kr_kr_kr": 2}\n           1 enter at 0x5614a156a27c\n           1 enter at 0x7fa2e319b244\n           1 enter at 0x7fa2e31a1e84\n'` stderr: `''`
- **regs_vex** `snap-5/regs_vex.tar.zst` snap1, from Intel(R) Xeon(R) 6973P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different, 0 good lines; first bad: {"line": 0, "got": "9287 737eff59cefab9ba", "want": "9287 1c4ce97045113a34"}; stats {"traps": 1, "executed": 0, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'nstructions executed, 0 upper halves cleared, 16 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 44 us", "signal 4 event 0: 1 x 45 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n           1 enter at 0x5614a156a27c\n'` stderr: `''`
- **x264** `snap-4/x264.tar.zst` snap0, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): stalled, 2 good lines; first bad: null; stats {"traps": 326230, "executed": 2723082, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'absw_ymm_k1z_ymmm256\n        3600 EVEX_Vmovntdq_m512_zmm\n        3504 EVEX_Vpbroadcastd_ymm_k1z_xmmm32\n        3504 EVEX_Vpmaddubsw_ymm_k1z_ymm_ymmm256\n        3257 EVEX_Vmovdqa32_ymmm256_k1z_ymm\n        3119 EVEX_Vpunpckhdq_zmm_k1z_zmm_zmmm512b32\n        3119 EVEX_Vpunpckldq_zmm_k1z_zmm_zmmm512b32\n'` stderr: `''`
- **llama** `snap-2/llama.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-13`): dead after 0.17 s, 0 good lines; first bad: null; stats {"traps": 24, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'64d\n           1 enter at 0x7facce3a1e84\n           1 enter at 0x7facce4772f8\n           1 enter at 0x7facce4c8720\n           1 enter at 0x7facce4d0f90\n           1 enter at 0x7facce4eb950\n           1 enter at 0x7facce4ebb94\n           1 enter at 0x7facce502f2e\n           1 enter at 0x7facce507d18\n'` stderr: `' is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\n'`
- **llama** `snap-2/llama.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-13`): dead after 0.05 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ter 14.3 ms\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 1 x 82 us", "signal 18 event 0: 1 x 56 us", "signal 5 event 128: 1 x 12 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `' is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\n'`
- **llama** `snap-2/llama.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-13`): dead after 0.32 s, 0 good lines; first bad: null; stats {"traps": 3102, "executed": 3078, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'64d\n           1 enter at 0x7facce3a1e84\n           1 enter at 0x7facce4772f8\n           1 enter at 0x7facce4c8720\n           1 enter at 0x7facce4d0f90\n           1 enter at 0x7facce4eb950\n           1 enter at 0x7facce4ebb94\n           1 enter at 0x7facce502f2e\n           1 enter at 0x7facce507d18\n'` stderr: `' is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\n'`
- **llama** `snap-2/llama.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-13`): stalled, 0 good lines; first bad: null; stats {"traps": 689608, "executed": 716167, "cleared": 4971, "ambiguous": 21100, "rewound": 0}; kernel [];   tool: `'12b32_er\n          54 EVEX_Vfmadd213ps_zmm_k1z_zmm_zmmm512b32_er\n          33 EVEX_Vmovaps_zmmm512_k1z_zmm\n           6 EVEX_Vcvttsd2usi_r32_xmmm64_sae\n           6 EVEX_Vcvtusi2sd_xmm_xmm_rm32_er\n           6 EVEX_Vcvtusi2ss_xmm_xmm_rm32_er\n           6 EVEX_Vrndscalesd_xmm_k1z_xmm_xmmm64_imm8_sae\n'` stderr: `' is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\n'`
- **x265** `snap-5/x265.tar.zst` snap0, from Intel(R) Xeon(R) 6973P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-13`): stalled, 0 good lines; first bad: null; stats {"traps": 272423, "executed": 3639370, "cleared": 52801, "ambiguous": 387152, "rewound": 0}; kernel [];   tool: `'mm_zmmm512\n       14208 EVEX_Vpunpcklbw_zmm_k1z_zmm_zmmm512\n       14162 EVEX_Vpmulhrsw_zmm_k1z_zmm_zmmm512\n       12896 EVEX_Vinserti32x4_ymm_k1z_ymm_xmmm128_imm8\n       12828 EVEX_Vpxord_zmm_k1z_zmm_zmmm512b32\n       12814 EVEX_Vmovdqu64_zmmm512_k1z_zmm\n       12752 EVEX_Vpabsd_zmm_k1z_zmmm512b32\n'` stderr: `''`
- **node_json** `snap-1/node_json.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-15`): dead after 0.03 s, 2 good lines; first bad: null; stats {"traps": 6, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ated; instructions left to software in them: {"EVEX_Vmovdqa64_zmm_k1z_zmmm512": 8}\n           1 enter at 0x260fcc7\n           1 enter at 0x7f00de398409\n           1 enter at 0x7f00de398694\n           1 enter at 0x7f00de39b436\n           1 enter at 0x7f00de3a164d\n           1 enter at 0x7f00de3a1e84\n'` stderr: `''`
- **node_json** `snap-1/node_json.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-15`): dead after 0.05 s, 1 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'s, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 2 x 79 us", "signal 18 event 0: 1 x 60 us", "signal 5 event 0: 2 x 30 us", "signal 5 event 128: 6 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **node_json** `snap-1/node_json.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-15`): dead after 0.06 s, 2 good lines; first bad: null; stats {"traps": 9, "executed": 3, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' {"EVEX_Vmovdqa64_zmm_k1z_zmmm512": 8}\n           3 EVEX_Vmovdqa64_zmm_k1z_zmmm512\n           1 enter at 0x260fcc7\n           1 enter at 0x7f00de398409\n           1 enter at 0x7f00de398694\n           1 enter at 0x7f00de39b436\n           1 enter at 0x7f00de3a164d\n           1 enter at 0x7f00de3a1e84\n'` stderr: `''`
- **node_json** `snap-1/node_json.tar.zst` snap1, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-15`): dead after 0.07 s, 1 good lines; first bad: null; stats {"traps": 6, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ated; instructions left to software in them: {"EVEX_Vmovdqa64_zmm_k1z_zmmm512": 8}\n           1 enter at 0x260fcc7\n           1 enter at 0x7f00de398409\n           1 enter at 0x7f00de398694\n           1 enter at 0x7f00de39b436\n           1 enter at 0x7f00de3a164d\n           1 enter at 0x7f00de3a1e84\n'` stderr: `''`
- **node_json** `snap-1/node_json.tar.zst` snap1, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-15`): dead after 0.0 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'s, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 2 x 68 us", "signal 18 event 0: 1 x 76 us", "signal 5 event 0: 2 x 30 us", "signal 5 event 128: 6 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **xz** `snap-2/xz.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-15`): stalled, 0 good lines; first bad: null; stats {"traps": 369948, "executed": 1479081, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'9005 VEX_Kmovd_kr_r32\n      359005 VEX_Kmovd_r32_kr\n       21527 EVEX_Vmovdqu64_zmm_k1z_zmmm512\n       20968 EVEX_Vmovdqa64_zmmm512_k1z_zmm\n         559 EVEX_Vmovdqu64_zmmm512_k1z_zmm\n           3 EVEX_Vpbroadcastb_zmm_k1z_r32\n           2 EVEX_Vmovdqu8_zmmm512_k1z_zmm\n           2 VEX_Kmovq_kr_r64\n'` stderr: `''`

## How the other tools failed (most common last words)

- criu: 2 x ('different', (), 'None', '')
- criu: 2 x ('dead', ('traps: regs[1520724] trap invalid opcode ip:5614a156a27c sp:7ffd80372100 error:0 in regs[127c,5614a156a000+100',), 'None', '')
- criu: 2 x ('dead', (), 'None', '')
- criu: 2 x ('dead', ('traps: python3.12[1321323] trap invalid opcode ip:7f18a8da164d sp:7ffd5bd93f88 error:0 in libc.so.6[1a164d,7f1',), 'None', '')
- criu: 2 x ('dead', ('traps: regs[1507259] trap invalid opcode ip:5584d08e951c sp:7ffcd7348ad0 error:0 in regs[151c,5584d08e9000+100',), 'None', '')
- criu: 1 x ('dead', ('traps: dav1d-worker[1443225] trap invalid opcode ip:7f9253a381a0 sp:7f924a176ac8 error:0 in libdav1d.so.7[141a',), 'None', '')
- dravx: 3 x ('dead', (), '[1]', 'e a valid DynamoRIO root\nWARNING: overriding existing registration\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions')
- dravx: 2 x ('dead', (), '[1, 1, 1, 1]', 'n\nERROR: unable to attach; check pid and system ptrace permissions\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions')
- dravx: 2 x ('dead', (), '[1]', 'rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions')
- dravx: 1 x ('dead', ('traps: ffmpeg[1443223] trap int3 ip:7f9257098060 sp:7ffc65001fc8 error:0 in libc.so.6[98060,7f9257028000+18900',), '[1]', 'rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions')
- dravx: 1 x ('dead', ('traps: ffmpeg[1443223] trap int3 ip:7f9257098060 sp:7ffc65001fc8 error:0',), '[1]', 'e a valid DynamoRIO root\nWARNING: overriding existing registration\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions')
- dravx: 1 x ('dead', ('traps: java[1260518] trap int3 ip:7f529aa98060 sp:7ffcc5655468 error:0 in libc.so.6[98060,7f529aa28000+189000]',), '[1]', 'rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions')

## Self-test of the other tools on these machines

- 1 x {"method": "dravx", "test": "starts regs itself", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": "api -stack_size 56K -signal_stack_size 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007fe4524b96bb 0x30322e302e303120>\n"}
- 3 x {"method": "dravx", "test": "attaches to bash, running", "alive": false, "first_line": null, "line_100": null, "attach_exit": [1], "tool_mapped": [], "output": false, "said": "/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions\n"}
- 3 x {"method": "dravx", "test": "attaches to bash, stopped", "alive": false, "first_line": null, "line_100": null, "attach_exit": [1], "tool_mapped": [], "output": false, "said": "/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions\n"}
- 1 x {"method": "dravx", "test": "starts regs itself", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": "api -stack_size 56K -signal_stack_size 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007fb8f50b96bb 0x30322e302e303120>\n"}
- 1 x {"method": "dravx", "test": "starts regs itself", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": "api -stack_size 56K -signal_stack_size 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007f2d956b96bb 0x30322e302e303120>\n"}

## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| ffmpeg_av1 | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1173 | 15.0 |  |
| ffmpeg_av1 | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1261 | 15.0 |  |
| ffmpeg_av1 | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 9 | 15.0 |  |
| ffmpeg_av1 | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 30 | 15.0 |  |
| ffmpeg_av1 | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.01 | 0.01 |
| ffmpeg_av1 | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1177 | 15.0 |  |
| ffmpeg_av1 | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1218 | 15.0 |  |
| go_hash | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| go_hash | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.01 | 0.01 |
| go_hash | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4425 | 15.0 |  |
| go_hash | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 4762 | 15.0 |  |
| go_hash | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 165 | 15.0 |  |
| go_hash | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 88 | 15.0 |  |
| go_hash | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.01 | 0.01 |
| go_hash | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| go_hash | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4751 | 15.0 |  |
| go_hash | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 4836 | 15.0 |  |
| gzip | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| gzip | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3397 | 15.0 |  |
| gzip | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3439 | 15.0 |  |
| gzip | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 2600 | 15.0 |  |
| gzip | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 3403 | 15.01 |  |
| gzip | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| gzip | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3397 | 15.0 |  |
| gzip | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3434 | 15.0 |  |
| java | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.01 | 0.01 |
| java | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 1357 | 2.47 | 2.47 |
| java | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | different | 1357 | 2.27 | 2.27 |
| java | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+soft | different | 18 | 6.61 | 6.61 |
| java | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+trap | different | 37 | 3.39 | 3.39 |
| java | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| java | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 292 | 0.74 | 0.74 |
| java | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | different | 386 | 0.69 | 0.69 |
| llama | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| llama | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | dead | 0 | 0.17 | 0.17 |
| llama | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | dead | 0 | 0.05 | 0.05 |
| llama | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 15.0 |  |
| llama | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+trap | dead | 0 | 0.32 | 0.32 |
| node_json | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.01 | 0.01 |
| node_json | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | dead | 2 | 0.03 | 0.03 |
| node_json | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | dead | 1 | 0.05 | 0.05 |
| node_json | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 248 | 15.0 |  |
| node_json | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | dead | 2 | 0.06 | 0.06 |
| node_json | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| node_json | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | dead | 1 | 0.07 | 0.07 |
| node_json | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | dead | 0 | 0.0 |  |
| openssl | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| openssl | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 45 | 15.0 |  |
| openssl | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 48 | 15.01 |  |
| openssl | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 2 | 15.0 |  |
| openssl | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | stalled | 1 | 15.0 |  |
| openssl | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| openssl | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 45 | 15.0 |  |
| openssl | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 48 | 15.0 |  |
| redis | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| redis | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 85332 | 15.0 |  |
| redis | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 85533 | 15.0 |  |
| redis | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 247 | 15.0 |  |
| redis | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 86407 | 15.0 |  |
| redis | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| redis | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 86072 | 15.01 |  |
| redis | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 85625 | 15.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12025 | 15.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11989 | 15.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 153 | 15.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 178 | 15.0 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 11996 | 15.0 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 12064 | 15.0 |  |
| regs_vex | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| regs_vex | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 0 | 15.0 |  |
| regs_vex | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | different | 0 | 15.0 |  |
| regs_vex | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+soft | different | 0 | 15.0 |  |
| regs_vex | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+trap | different | 0 | 15.0 |  |
| regs_vex | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| regs_vex | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 0 | 15.0 |  |
| regs_vex | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | different | 0 | 15.0 |  |
| sqlite_cli | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| sqlite_cli | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 33299 | 15.02 |  |
| sqlite_cli | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 33564 | 15.02 |  |
| sqlite_cli | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 54 | 15.0 |  |
| sqlite_cli | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 33225 | 15.02 |  |
| sqlite_cli | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| sqlite_cli | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 32892 | 15.01 |  |
| sqlite_cli | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 33626 | 15.02 |  |
| throw | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| throw | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 31754 | 15.0 |  |
| throw | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 34790 | 15.0 |  |
| throw | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 8 | 15.0 |  |
| throw | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 16358 | 15.0 |  |
| throw | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| throw | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 32007 | 15.0 |  |
| throw | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 33683 | 15.01 |  |
| x264 | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| x264 | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| x264 | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 906 | 15.0 |  |
| x264 | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 978 | 15.0 |  |
| x264 | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 2 | 15.0 |  |
| x264 | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 5 | 15.0 |  |
| x264 | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| x264 | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| x264 | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 928 | 15.0 |  |
| x264 | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 971 | 15.0 |  |
| x265 | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| x265 | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 494 | 15.0 |  |
| x265 | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 522 | 15.0 |  |
| x265 | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 15.0 |  |
| x265 | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 17 | 15.0 |  |
| x265 | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| x265 | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 498 | 15.0 |  |
| x265 | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 536 | 15.0 |  |
| xz | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| xz | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 4714 | 15.0 |  |
| xz | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 4905 | 15.0 |  |
| xz | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 15.0 |  |
| xz | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 4891 | 15.0 |  |
| xz | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| xz | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 4901 | 15.0 |  |
| xz | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 4956 | 15.0 |  |
| zstd | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| zstd | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4835 | 15.0 |  |
| zstd | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 4922 | 15.0 |  |
| zstd | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 373 | 15.0 |  |
| zstd | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 4843 | 15.0 |  |
| zstd | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| zstd | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4879 | 15.0 |  |
| zstd | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 4842 | 15.0 |  |
| ffmpeg_av1 | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 8454 | 15.0 |  |
| ffmpeg_av1 | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 8717 | 15.01 |  |
| go_hash | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 105814 | 15.01 |  |
| go_hash | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 105560 | 15.0 |  |
| gzip | snap-5 0 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 3880 | 15.0 |  |
| gzip | snap-5 1 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 3906 | 15.0 |  |
| java | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 78997 | 15.0 |  |
| java | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 79023 | 15.0 |  |
| llama | snap-2 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | dead | 0 | 0.01 | 0.01 |
| node_json | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 112794 | 15.01 |  |
| node_json | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 113152 | 15.0 |  |
| openssl | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 34128 | 15.0 |  |
| openssl | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 34572 | 15.0 |  |
| redis | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 250393 | 15.01 |  |
| redis | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 258868 | 15.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 19089 | 15.0 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 19031 | 15.0 |  |
| regs_vex | snap-5 0 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 19126 | 15.0 |  |
| regs_vex | snap-5 1 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 19153 | 15.0 |  |
| sqlite_cli | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 64846 | 15.02 |  |
| sqlite_cli | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 65168 | 15.03 |  |
| throw | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 131106 | 15.0 |  |
| throw | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 130962 | 15.01 |  |
| x264 | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 4571 | 15.0 |  |
| x264 | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 4647 | 15.0 |  |
| x265 | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 3002 | 15.0 |  |
| x265 | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 3037 | 15.0 |  |
| xz | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 9123 | 15.0 |  |
| xz | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 9125 | 15.0 |  |
| zstd | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 7269 | 15.0 |  |
| zstd | snap-1 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 7336 | 15.0 |  |

</details>

## Not captured, not woken

- {"prog": "llama", "original_alive_at_end": false, "truth_lines": 53, "snapshots": 1, "err": "..\nllama_context: non-unified KV cache requires ggml_set_rows() - forcing unified KV cache\nllama_context: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n"}
- {"prog": "llama", "snap": 1, "pid": 1465796, "ok": false, "after_start": 10.64, "random_wait": 2.976, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1465796: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}

Machines: AMD EPYC 9V45 96-Core Processor (AVX-512) x2; Intel(R) Xeon(R) 6975P-C (AVX-512) x2; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x1; AMD EPYC 9V74 80-Core Processor (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x3
