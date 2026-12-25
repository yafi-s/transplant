Tool: de3feb8. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | transplant+cached | transplant+trap | transplant+soft | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|---|---|---|
| bash_loop | 6 | 1 / 1 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| perl_text | 6 | 0 / 0 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| py_idle | 6 | 0 / 0 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| py_json | 6 | 0 / 0 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| py_sqlite | 6 | 0 / 0 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| np_blas | 6 | 3 / 0 of 12 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| np_blas_mt | 6 | 4 / 1 of 24 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| np_sort | 6 | 2 / 1 of 12 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| np_ufunc | 6 | 1 / 1 of 12 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **0**/1, 1 different | **3**/3 |
| torch_mlp | 6 | 0 / 1 of 24 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| torch_tf | 6 | 0 / 0 of 48 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| torch_conv | 6 | 3 / 0 of 24 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| node_json | 6 | 1 / 0 of 42 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| java | 6 | 0 / 0 of 78 | **0**/3, 2 different, 1 restore failed | **3**/3 | **3**/3 | - | - | **3**/3 |
| redis | 6 | 0 / 0 of 36 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| sqlite_cli | 6 | 0 / 0 of 18 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| gzip | 6 | 0 / 0 of 24 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| zstd | 6 | 0 / 0 of 36 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| xz | 6 | 0 / 0 of 36 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| openssl | 6 | 3 / 0 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| x264 | 6 | 2 / 0 of 54 | **0**/3, 2 dead, 1 restore failed | **3**/3 | **3**/3 | - | - | **3**/3 |
| x265 | 6 | 3 / 1 of 72 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| ffmpeg_av1 | 6 | 0 / 1 of 84 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| llama | 4 | 2 / 0 of 8 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| llama_avx512 | 6 | 3 / 5 of 12 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| go_hash | 6 | 0 / 0 of 39 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| regs (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| regs_vex (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **0**/1, 1 different | **3**/3 |
| in_handler (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| throw (constructed) | 6 | 1 / 0 of 8 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |

## Totals

| | criu | transplant | transplant+cached | transplant+trap | transplant+soft | control |
|---|---|---|---|---|---|---|
| All real programs | 0/78 (0-5 %) | 78/78 (95-100 %) | 78/78 (95-100 %) | 4/4 (51-100 %) | 3/4 (30-95 %) | 78/78 (95-100 %) |
| Only snapshots whose control was identical | 0/78 (0-5 %) | 78/78 (95-100 %) | 78/78 (95-100 %) | 4/4 (51-100 %) | 3/4 (30-95 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/20 (0-16 %) | 20/20 (84-100 %) | 20/20 (84-100 %) | 1/1 (21-100 %) | 0/1 (0-79 %) | |
| Constructed programs | 0/12 (0-24 %) | 12/12 (76-100 %) | 12/12 (76-100 %) | 2/2 (34-100 %) | 1/2 (9-91 %) | 12/12 (76-100 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| bash_loop | 690219, 691174 | **0.971** (0.964 to 0.99) | 3 | **23,053** (22,954 to 23,058) | **23,742** (23,284 to 23,808) | 0 | 0 | 0/3 | 0 | yes |
| perl_text | 272307, 274590 | **0.996** (0.993 to 0.998) | 3 | **9,142** (9,076 to 9,144) | **9,174** (9,090 to 9,208) | 0 | 0 | 0/3 | 0 | yes |
| py_idle | 598, 598 | **1** (1 to 1) | 3 | **19.9** (19.9 to 19.9) | **19.9** (19.9 to 19.9) | 0 | 0 | 0/3 | 0 | yes |
| py_json | 62423, 62452 | **0.96** (0.948 to 0.972) | 3 | **2,081** (2,076 to 2,083) | **2,164** (2,141 to 2,199) | 1 | 0 | 0/3 | 0 | yes |
| py_sqlite | 81023, 81535 | **0.681** (0.681 to 0.687) | 3 | **2,923** (2,917 to 2,963) | **4,292** (4,281 to 4,313) | 1 | 0 | 0/3 | 0 | yes |
| np_blas | 30154, 30289 | **0.787** (0.783 to 0.799) | 3 | **1,020** (1,013 to 1,020) | **1,293** (1,276 to 1,296) | 6 | 0 | 0/3 | 0 | no, from line 0 |
| np_blas_mt | 820, 834 | **0.458** (0.453 to 0.46) | 3 | **28** (27.8 to 28.2) | **61.3** (61.1 to 61.3) | 12 | 0 | 0/3 | 0 | no, from line 0 |
| np_sort | 7132, 7150 | **0.249** (0.247 to 0.252) | 3 | **243** (243 to 245) | **976** (971 to 986) | 58 | 0 | 3/3 | 0 | yes |
| np_ufunc | 13732, 13781 | **0.351** (0.35 to 0.357) | 3 | **462** (460 to 468) | **1,315** (1,313 to 1,317) | 18 | 0 | 3/3 | 0 | no, from line 0 |
| torch_mlp | 90000, 90040 | **0.958** (0.954 to 0.981) | 3 | **3,021** (3,018 to 3,022) | **3,150** (3,081 to 3,168) | 3 | 0 | 0/3 | 0 | no, from line 0 |
| torch_tf | 741, 743 | **0.568** (0.56 to 0.578) | 3 | **25.6** (25.6 to 25.8) | **45.4** (44.3 to 45.7) | 159 | 0 | 3/3 | 0 | no, from line 0 |
| torch_conv | 1690, 1705 | **0.46** (0.43 to 0.507) | 3 | **57.4** (56.7 to 57.6) | **125** (113 to 132) | 11 | 0 | 1/3 | 0 | no, from line 0 |
| node_json | 128244, 128529 | **0.782** (0.772 to 0.793) | 3 | **4,298** (4,282 to 4,301) | **5,499** (5,418 to 5,544) | 2 | 0 | 0/3 | 0 | yes |
| java | 105338, 105842 | **0.809** (0.807 to 0.818) | 3 | **3,546** (3,525 to 3,554) | **4,365** (4,347 to 4,381) | 56 | 0 | 0/3 | 0 | yes |
| redis | 248443, 251073 | **0.994** (0.943 to 1.05) | 3 | **8,388** (8,379 to 8,471) | **8,430** (8,063 to 8,896) | 2 | 0 | 0/3 | 0 | yes |
| sqlite_cli | 94335, 94376 | **0.944** (0.929 to 0.959) | 3 | **3,193** (3,171 to 3,194) | **3,384** (3,331 to 3,413) | 1 | 0 | 0/3 | 0 | yes |
| gzip | 6874, 6879 | **1** (0.999 to 1) | 3 | **230** (230 to 231) | **230** (230 to 230) | 0 | 0 | 0/3 | 0 | yes |
| zstd | 9653, 9750 | **1.01** (0.978 to 1.01) | 3 | **324** (320 to 325) | **323** (321 to 327) | 0 | 0 | 0/3 | 0 | yes |
| xz | 10291, 10351 | **0.8** (0.78 to 0.803) | 3 | **348** (343 to 349) | **435** (435 to 440) | 1 | 0 | 0/3 | 0 | yes |
| openssl | 15977, 16022 | **0.543** (0.542 to 0.543) | 3 | **537** (536 to 539) | **990** (986 to 992) | 44 | 0 | 3/3 | 0 | yes |
| x264 | 3339, 3341 | **0.549** (0.546 to 0.554) | 3 | **113** (113 to 114) | **206** (206 to 206) | 72 | 0 | 0/3 | 0 | yes |
| x265 | 1597, 1597 | **0.454** (0.449 to 0.459) | 3 | **54.2** (53.5 to 54.9) | **119** (119 to 120) | 98 | 0 | 0/3 | 0 | no, from line 0 |
| ffmpeg_av1 | 10911, 10947 | **0.857** (0.85 to 0.878) | 3 | **379** (378 to 390) | **444** (443 to 445) | 280 | 0 | 3/3 | 0 | yes |
| llama | 108, 108 | **0.74** (0.72 to 0.766) | 3 | **3.7** (3.6 to 3.7) | **5** (4.83 to 5) | 48 | 0 | 0/3 | 0 | no, from line 0 |
| llama_avx512 | 109, 109 | **0.696** (0.696 to 0.74) | 3 | **3.6** (3.6 to 3.7) | **5.17** (5 to 5.17) | 52 | 0 | 0/3 | 0 | no, from line 0 |
| go_hash | 130719, 133229 | **0.982** (0.96 to 0.987) | 3 | **4,433** (4,351 to 4,456) | **4,531** (4,492 to 4,538) | 14 | 0 | 3/3 | 0 | yes |
| regs | 15766, 15822 | - | 0 | - | - | 0 | 0 | 0/3 | 0 | - |
| regs_vex | 31241, 31337 | - | 0 | - | - | 0 | 0 | 0/3 | 0 | - |
| in_handler | 40842, 41190 | - | 0 | - | - | 1 | 0 | 3/3 | 0 | - |
| throw | 116323, 116534 | **0.642** (0.633 to 0.643) | 3 | **3,879** (3,876 to 3,885) | **6,039** (6,039 to 6,126) | 2 | 0 | 0/3 | 0 | yes |

Geometric mean of the medians of 26 real programs: **0.71**, on AMD EPYC 7763 64-Core Processor. 

### Second wakes

The same snapshot again, with the translations of the first wake beside it.

| Program | Wakes | Outcome | Lines checked (fewest) | Traps, first wake | Traps, second wake | Speed, second divided by first |
|---|---:|---|---:|---:|---:|---:|
| bash_loop | 3 | **3**/3 | 689613 | **0** (0 to 0) | **0** (0 to 0) | **1** (1 to 1) |
| perl_text | 3 | **3**/3 | 274735 | **0** (0 to 0) | **0** (0 to 0) | **1** (0.998 to 1.01) |
| py_idle | 3 | **3**/3 | 598 | **0** (0 to 0) | **0** (0 to 0) | **1** (1 to 1) |
| py_json | 3 | **3**/3 | 62282 | **1** (1 to 1) | **0** (0 to 0) | **1** (0.997 to 1) |
| py_sqlite | 3 | **3**/3 | 81511 | **1** (1 to 1) | **0** (0 to 0) | **1.01** (1.01 to 1.01) |
| np_blas | 3 | **3**/3 | 30473 | **6** (4 to 6) | **0** (0 to 0) | **0.999** (0.995 to 1.01) |
| np_blas_mt | 3 | **3**/3 | 837 | **12** (12 to 16) | **0** (0 to 0) | **1** (0.989 to 1.01) |
| np_sort | 3 | **3**/3 | 7282 | **58** (56 to 60) | **0** (0 to 0) | **1.01** (0.99 to 1.01) |
| np_ufunc | 3 | **3**/3 | 13830 | **18** (17 to 18) | **0** (0 to 0) | **1** (0.998 to 1.01) |
| torch_mlp | 3 | **3**/3 | 88091 | **3** (3 to 3) | **0** (0 to 0) | **0.98** (0.973 to 1) |
| torch_tf | 3 | **3**/3 | 768 | **159** (143 to 162) | **0** (0 to 0) | **1.01** (1 to 1.02) |
| torch_conv | 3 | **3**/3 | 1724 | **11** (11 to 13) | **0** (0 to 1) | **1** (1 to 1.02) |
| node_json | 3 | **3**/3 | 128471 | **2** (2 to 2) | **0** (0 to 0) | **0.998** (0.996 to 1) |
| java | 3 | **3**/3 | 105600 | **56** (44 to 56) | **0** (0 to 0) | **1** (0.998 to 1) |
| redis | 3 | **3**/3 | 253149 | **2** (2 to 2) | **0** (0 to 0) | **1.02** (0.994 to 1.03) |
| sqlite_cli | 3 | **3**/3 | 93594 | **1** (1 to 1) | **0** (0 to 0) | **0.984** (0.979 to 1) |
| gzip | 3 | **3**/3 | 6869 | **0** (0 to 0) | **0** (0 to 0) | **0.995** (0.991 to 1.01) |
| zstd | 3 | **3**/3 | 9705 | **0** (0 to 0) | **0** (0 to 0) | **1** (0.984 to 1.02) |
| xz | 3 | **3**/3 | 10295 | **1** (1 to 1) | **0** (0 to 0) | **0.994** (0.984 to 1) |
| openssl | 3 | **3**/3 | 16103 | **44** (44 to 45) | **0** (0 to 0) | **1** (0.997 to 1) |
| x264 | 3 | **3**/3 | 3365 | **72** (67 to 76) | **0** (0 to 0) | **0.996** (0.988 to 1) |
| x265 | 3 | **3**/3 | 1613 | **98** (96 to 101) | **0** (0 to 0) | **0.998** (0.987 to 1) |
| ffmpeg_av1 | 3 | **3**/3 | 11347 | **280** (274 to 298) | **0** (0 to 0) | **1.01** (0.974 to 1.01) |
| llama | 3 | **3**/3 | 109 | **48** (47 to 51) | **0** (0 to 0) | **1** (0.973 to 1) |
| llama_avx512 | 3 | **3**/3 | 110 | **52** (48 to 53) | **0** (0 to 0) | **1** (1 to 1.03) |
| go_hash | 3 | **3**/3 | 131569 | **14** (12 to 16) | **0** (0 to 0) | **0.994** (0.99 to 1) |
| regs | 3 | **3**/3 | 15786 | **0** (0 to 0) | **0** (0 to 0) | **1** (0.994 to 1.01) |
| regs_vex | 3 | **3**/3 | 31247 | **0** (0 to 0) | **0** (0 to 0) | **1** (0.998 to 1.01) |
| in_handler | 3 | **3**/3 | 40235 | **1** (1 to 2) | **0** (0 to 0) | **0.986** (0.967 to 0.991) |
| throw | 3 | **3**/3 | 105038 | **2** (2 to 5) | **0** (0 to 0) | **0.906** (0.902 to 0.909) |

### Cold start

Seconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. "Woken again": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).

| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |
|---|---:|---:|---:|---:|---:|---:|---:|
| bash_loop | 3 | **0.06** (0.059 to 0.069) | **0.065** (0.065 to 0.071) | **0.005** (0.005 to 0.005) | **0.06** (0.059 to 0.069) | **0.065** (0.065 to 0.071) | **0.005** (0.005 to 0.005) |
| perl_text | 3 | **0.065** (0.065 to 0.065) | **0.065** (0.065 to 0.065) | **0.005** (0.005 to 0.005) | **0.065** (0.065 to 0.065) | **0.065** (0.065 to 0.065) | **0.005** (0.005 to 0.005) |
| py_idle | 3 | **0.087** (0.086 to 0.088) | **0.08** (0.08 to 0.08) | **0.015** (0.015 to 0.015) | **0.087** (0.086 to 0.088) | **0.08** (0.08 to 0.08) | **0.015** (0.015 to 0.015) |
| py_json | 3 | **0.08** (0.08 to 0.082) | **0.075** (0.074 to 0.081) | **0.02** (0.02 to 0.02) | **0.08** (0.08 to 0.082) | **0.075** (0.074 to 0.081) | **0.02** (0.02 to 0.02) |
| py_sqlite | 3 | **0.102** (0.102 to 0.103) | **0.08** (0.075 to 0.081) | **0.02** (0.02 to 0.02) | **0.103** (0.102 to 0.24) | **0.08** (0.075 to 0.235) | **0.02** (0.02 to 0.02) |
| np_blas | 3 | **0.126** (0.106 to 0.174) | **0.106** (0.106 to 0.111) | **0.082** (0.082 to 0.082) | **0.126** (0.106 to 0.174) | **0.106** (0.106 to 0.111) | **0.082** (0.082 to 0.082) |
| np_blas_mt | 3 | **0.237** (0.216 to 0.239) | **0.147** (0.141 to 0.147) | **0.123** (0.123 to 0.128) | **0.237** (0.216 to 0.239) | **0.147** (0.141 to 0.147) | **0.123** (0.123 to 0.128) |
| np_sort | 3 | **0.553** (0.396 to 0.672) | **0.157** (0.157 to 0.157) | **0.082** (0.082 to 0.082) | **0.672** (0.671 to 0.683) | **0.157** (0.157 to 0.157) | **0.082** (0.082 to 0.082) |
| np_ufunc | 3 | **0.148** (0.14 to 0.19) | **0.111** (0.106 to 0.112) | **0.076** (0.076 to 0.076) | **0.148** (0.14 to 0.19) | **0.111** (0.106 to 0.112) | **0.076** (0.076 to 0.076) |
| torch_mlp | 3 | **0.299** (0.299 to 0.309) | **0.176** (0.176 to 0.176) | **1.08** (1.08 to 1.1) | **0.299** (0.299 to 0.309) | **0.176** (0.176 to 0.176) | **1.08** (1.08 to 1.1) |
| torch_tf | 3 | **1.06** (0.616 to 1.15) | **0.35** (0.349 to 0.368) | **4.19** (4.18 to 4.4) | **1.19** (1.15 to 1.19) | **0.35** (0.349 to 0.368) | **4.19** (4.18 to 4.4) |
| torch_conv | 3 | **0.395** (0.298 to 0.52) | **0.211** (0.196 to 0.217) | **1.14** (1.12 to 1.18) | **0.498** (0.395 to 0.52) | **0.211** (0.196 to 0.217) | **1.14** (1.12 to 1.18) |
| node_json | 3 | **0.149** (0.148 to 0.153) | **0.104** (0.1 to 0.106) | **0.025** (0.025 to 0.025) | **0.149** (0.148 to 0.153) | **0.104** (0.1 to 0.106) | **0.025** (0.025 to 0.025) |
| java | 3 | **0.176** (0.176 to 0.283) | **0.176** (0.176 to 0.176) | **0.111** (0.106 to 0.116) | **0.283** (0.283 to 0.283) | **0.176** (0.176 to 0.176) | **0.297** (0.29 to 0.357) |
| redis | 3 | **0.143** (0.143 to 0.147) | **0.116** (0.111 to 0.116) | **0.127** (0.127 to 0.127) | **0.143** (0.143 to 0.147) | **0.116** (0.111 to 0.116) | **0.127** (0.127 to 1.24) |
| sqlite_cli | 3 | **0.139** (0.133 to 0.144) | **0.116** (0.116 to 0.116) | **0.015** (0.015 to 0.015) | **0.139** (0.133 to 0.144) | **0.116** (0.116 to 0.116) | **0.015** (0.015 to 0.015) |
| gzip | 3 | **0.165** (0.164 to 0.169) | **0.147** (0.143 to 0.154) | **0.066** (0.066 to 0.071) | **0.165** (0.164 to 0.169) | **0.147** (0.143 to 0.154) | **0.066** (0.066 to 0.071) |
| zstd | 3 | **0.193** (0.188 to 0.194) | **0.168** (0.166 to 0.171) | **0.061** (0.061 to 0.061) | **0.193** (0.188 to 0.194) | **0.168** (0.166 to 0.171) | **0.061** (0.061 to 0.061) |
| xz | 3 | **0.167** (0.163 to 0.177) | **0.164** (0.157 to 0.167) | **0.117** (0.117 to 0.117) | **0.167** (0.163 to 0.177) | **0.164** (0.157 to 0.167) | **0.117** (0.117 to 0.117) |
| openssl | 3 | **0.081** (0.08 to 0.086) | **0.09** (0.09 to 0.095) | **0.005** (0.005 to 0.005) | **0.208** (0.204 to 0.21) | **0.09** (0.09 to 0.095) | **0.005** (0.005 to 0.005) |
| x264 | 3 | **0.533** (0.53 to 0.557) | **0.269** (0.265 to 0.27) | **0.193** (0.189 to 0.205) | **0.533** (0.53 to 0.557) | **0.269** (0.265 to 0.27) | **0.193** (0.189 to 0.205) |
| x265 | 3 | **0.681** (0.565 to 0.705) | **0.302** (0.289 to 0.32) | **0.221** (0.216 to 0.23) | **0.75** (0.681 to 0.934) | **0.371** (0.289 to 0.503) | **0.221** (0.216 to 0.23) |
| ffmpeg_av1 | 3 | **0.354** (0.352 to 0.357) | **0.257** (0.255 to 0.263) | **0.056** (0.056 to 0.056) | **1.09** (1.06 to 1.68) | **0.257** (0.255 to 0.263) | **0.056** (0.056 to 0.056) |
| llama | 3 | **0.231** (0.162 to 0.427) | **0.178** (0.11 to 0.353) | **0.296** (0.296 to 0.301) | **0.231** (0.162 to 0.427) | **0.178** (0.11 to 0.353) | **0.301** (0.296 to 8.77) |
| llama_avx512 | 3 | **0.418** (0.404 to 0.439) | **0.338** (0.325 to 0.366) | **0.292** (0.291 to 0.293) | **0.418** (0.404 to 0.439) | **0.338** (0.325 to 0.366) | **0.292** (0.291 to 0.293) |
| go_hash | 3 | **0.075** (0.075 to 0.075) | **0.07** (0.069 to 0.071) | **0.005** (0.005 to 0.005) | **0.075** (0.075 to 0.075) | **0.07** (0.069 to 0.071) | **0.005** (0.005 to 0.005) |
| throw | 3 | **0.075** (0.064 to 0.076) | **0.07** (0.064 to 0.071) | **0.005** (0.005 to 0.005) | **0.075** (0.064 to 0.076) | **0.07** (0.064 to 0.071) | **0.005** (0.005 to 0.005) |

### What translation and running the model inside the program contribute

Speed against the same fresh starts. trap: the software model stays outside the program. soft: nothing is translated.

| Program | transplant | trap | soft |
|---|---:|---:|---:|
| bash_loop | **0.971** (0.964 to 0.99) | **0.97** (0.97 to 0.97) | **0.00019** (0.00019 to 0.00019) |
| perl_text | **0.996** (0.993 to 0.998) | **0.991** (0.991 to 0.991) | **0.0581** (0.0581 to 0.0581) |
| py_idle | **1** (1 to 1) | - | - |
| py_json | **0.96** (0.948 to 0.972) | - | - |
| py_sqlite | **0.681** (0.681 to 0.687) | - | - |
| np_blas | **0.787** (0.783 to 0.799) | - | - |
| np_blas_mt | **0.458** (0.453 to 0.46) | - | - |
| np_sort | **0.249** (0.247 to 0.252) | - | - |
| np_ufunc | **0.351** (0.35 to 0.357) | **0.351** (0.351 to 0.351) | - |
| torch_mlp | **0.958** (0.954 to 0.981) | - | - |
| torch_tf | **0.568** (0.56 to 0.578) | - | - |
| torch_conv | **0.46** (0.43 to 0.507) | - | - |
| node_json | **0.782** (0.772 to 0.793) | - | - |
| java | **0.809** (0.807 to 0.818) | - | - |
| redis | **0.994** (0.943 to 1.05) | **1.01** (1.01 to 1.01) | **0.00165** (0.00165 to 0.00165) |
| sqlite_cli | **0.944** (0.929 to 0.959) | - | - |
| gzip | **1** (0.999 to 1) | - | - |
| zstd | **1.01** (0.978 to 1.01) | - | - |
| xz | **0.8** (0.78 to 0.803) | - | - |
| openssl | **0.543** (0.542 to 0.543) | - | - |
| x264 | **0.549** (0.546 to 0.554) | - | - |
| x265 | **0.454** (0.449 to 0.459) | - | - |
| ffmpeg_av1 | **0.857** (0.85 to 0.878) | - | - |
| llama | **0.74** (0.72 to 0.766) | - | - |
| llama_avx512 | **0.696** (0.696 to 0.74) | - | - |
| go_hash | **0.982** (0.96 to 0.987) | - | - |
| throw | **0.642** (0.633 to 0.643) | - | - |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| bash_loop | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 372286 |
| bash_loop | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 619352 |
| ffmpeg_av1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 7507 |
| ffmpeg_av1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 8602 |
| go_hash | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 72172 |
| go_hash | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | 1/1 | 61508 |
| gzip | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 3659 |
| gzip | Intel(R) Xeon(R) 6973P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 3727 |
| java | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 85423 |
| java | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 101166 |
| llama | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| llama | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/1, first difference at line 0 | 0 |
| llama_avx512 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| llama_avx512 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 118 |
| node_json | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 85976 |
| node_json | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 116970 |
| np_blas | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 26023 |
| np_blas_mt | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas_mt | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | 1/1 | 1186 |
| np_sort | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 15442 |
| np_sort | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 8596 |
| np_ufunc | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_ufunc | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | 1/1 | 27293 |
| openssl | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 15794 |
| openssl | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 28440 |
| perl_text | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 153236 |
| perl_text | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 266300 |
| py_idle | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 319 |
| py_idle | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 320 |
| py_json | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 34304 |
| py_json | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 51292 |
| py_sqlite | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 69670 |
| py_sqlite | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 133520 |
| redis | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 130330 |
| redis | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 209901 |
| sqlite_cli | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 53844 |
| sqlite_cli | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 79714 |
| throw | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 90629 |
| throw | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | 1/1 | 73620 |
| torch_conv | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_conv | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 3233 |
| torch_mlp | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_mlp | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 0/1, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 0/1, first difference at line 0 | 0 |
| x264 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 3430 |
| x264 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 4393 |
| x265 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| x265 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 0/1, first difference at line 0 | 0 |
| xz | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 6909 |
| xz | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 9857 |
| zstd | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 5092 |
| zstd | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 6469 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| ffmpeg_av1 | Intel | AMD, no AVX-512 | 3 | **75** (75 to 75) | **0** (0 to 0) | **144** (141 to 145) | - | 0 |
| go_hash | Intel | AMD, no AVX-512 | 3 | **0** (0 to 0) | **0** (0 to 0) | **2** (2 to 2) | - | 0 |
| gzip | Intel | AMD, no AVX-512 | 3 | **78** (78 to 78) | **0** (0 to 0) | **44** (44 to 45) | - | 0 |
| in_handler | Intel | AMD, no AVX-512 | 3 | **0** (0 to 0) | **0** (0 to 0) | **4** (4 to 5) | - | 0 |
| llama_avx512 | Intel | AMD, no AVX-512 | 3 | **39** (39 to 39) | **0** (0 to 0) | **13** (13 to 13) | - | 0 |
| node_json | Intel | AMD, no AVX-512 | 3 | **39** (39 to 39) | **0** (0 to 0) | **42** (42 to 44) | - | 0 |
| np_blas_mt | Intel | AMD, no AVX-512 | 3 | **39** (39 to 39) | **0** (0 to 0) | **45** (40 to 46) | - | 0 |
| np_sort | Intel | AMD, no AVX-512 | 3 | **39** (39 to 39) | **0** (0 to 0) | **48** (48 to 50) | - | 0 |
| np_ufunc | Intel | AMD, no AVX-512 | 5 | **39** (39 to 39) | **0** (0 to 0) | **48** (42 to 49) | - | 0 |
| py_idle | Intel | AMD, no AVX-512 | 3 | **39** (39 to 39) | **0** (0 to 0) | **18** (18 to 18) | - | 0 |
| py_sqlite | Intel | AMD, no AVX-512 | 3 | **39** (39 to 39) | **0** (0 to 0) | **20** (20 to 21) | - | 0 |
| redis | Intel | AMD, no AVX-512 | 5 | **78** (78 to 78) | **0** (0 to 0) | **33** (32 to 34) | - | 0 |
| regs | Intel | AMD, no AVX-512 | 5 | **0** (0 to 0) | **0** (0 to 0) | **4** (4 to 6) | - | 0 |
| sqlite_cli | Intel | AMD, no AVX-512 | 3 | **78** (78 to 78) | **0** (0 to 0) | **34** (33 to 35) | - | 0 |
| torch_tf | Intel | AMD, no AVX-512 | 3 | **946** (946 to 946) | **0** (0 to 0) | **183** (183 to 188) | - | 0 |
| x264 | Intel | AMD, no AVX-512 | 3 | **151** (151 to 151) | **0** (0 to 0) | **167** (164 to 168) | - | 0 |
| zstd | Intel | AMD, no AVX-512 | 3 | **78** (78 to 78) | **0** (0 to 0) | **48** (48 to 49) | - | 0 |

## Failures of transplant (first and second wakes): none



## Failures of the control with the software model outside the program (`transplant+trap`): none



## Failures of the software-only control (`transplant+soft`), which is not the normal mode: 2

- `transplant+soft`: **np_ufunc** `snap-9/np_ufunc/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-1`): wrong line, 11 good lines; first bad: {"line": 11, "got": "18666 1a2d0a9d7af34e3c", "want": "18666 1ef1c0a36de18d6c"}; stats {"traps": 444655, "executed": 4224005, "cleared": 132655, "ambiguous": 5086449, "rewound": 0} tool: `'u64_ymm_k1z_ymmm256\n        6546 EVEX_Vmovups_zmmm512_k1z_zmm\n        5654 EVEX_Vmovaps_zmmm512_k1z_zmm\n        5632 EVEX_Vcvtps2dq_zmm_k1z_zmmm512b32_er\n        5632 EVEX_Vfpclassps_kr_k1_zmmm512b32_imm8\n        5632 EVEX_Vmovdqu32_zmmm512_k1z_zmm\n        5632 EVEX_Vmulps_zmm_k1z_zmm_zmmm512b32_er\n'` stderr: `''`
- `transplant+soft`: **regs_vex** `snap-5/regs_vex/0`, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-1`): wrong line, 0 good lines; first bad: {"line": 0, "got": "7277 e6debda5b4f40318", "want": "7277 d952261d8d03fec0"}; stats {"traps": 540916, "executed": 3797040, "cleared": 4304, "ambiguous": 8624144, "rewound": 0} tool: `'b_ymm_k1z_r32\n         807 EVEX_Vpminub_ymm_k1z_ymm_ymmm256\n         807 EVEX_Vptestnmb_kr_k1_ymm_ymmm256\n         807 EVEX_Vpxorq_ymm_k1z_ymm_ymmm256b64\n         807 VEX_Kmovd_r32_kr\n          12 EVEX_Vmovdqu8_zmmm512_k1z_zmm\n          12 EVEX_Vpbroadcastb_zmm_k1z_r32\n          12 VEX_Kmovq_kr_r64\n'` stderr: `''`

## Failures of plain CRIU between machines that both have AVX-512: none



## How the other tools failed (most common last words)

- criu: 3 x ('dead', (), 'None', '')
- criu: 3 x ('dead', ('traps: regs[1542384] trap invalid opcode ip:563b2211527c sp:7ffc626b2070 error:0 in regs[127c,563b22115000+100',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1187548] trap invalid opcode ip:7f3c25fa1e84 sp:7fff01e8a598 error:0 in libc.so.6[1a1e84,7f3',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1322295] trap invalid opcode ip:7f9fb0da164d sp:7fff8fb4e768 error:0 in libc.so.6[1a164d,7f9',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1044947] trap invalid opcode ip:7f0cc57a1e84 sp:7ffd3ec90708 error:0 in libc.so.6[1a1e84,7f0',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1080354] trap invalid opcode ip:7f3c94ba164d sp:7ffdf6218648 error:0 in libc.so.6[1a164d,7f3',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 690219 | 30.03 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 691814 | 30.03 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 134 | 30.01 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 693617 | 30.03 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 691174 | 30.04 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 694843 | 30.04 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.02 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 693214 | 30.04 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 689613 | 30.05 |  |
| ffmpeg_av1 | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 11211 | 30.0 |  |
| ffmpeg_av1 | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11380 | 30.0 |  |
| ffmpeg_av1 | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10911 | 30.0 |  |
| ffmpeg_av1 | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11347 | 30.0 |  |
| ffmpeg_av1 | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10947 | 30.0 |  |
| ffmpeg_av1 | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11357 | 30.0 |  |
| go_hash | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| go_hash | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 133229 | 30.0 |  |
| go_hash | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 131938 | 30.0 |  |
| go_hash | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| go_hash | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 133320 | 30.0 |  |
| go_hash | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 131639 | 30.0 |  |
| go_hash | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| go_hash | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 130719 | 30.0 |  |
| go_hash | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 131569 | 30.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 6889 | 30.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6910 | 30.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 6874 | 30.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6869 | 30.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 6879 | 30.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6905 | 30.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 40842 | 30.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 40235 | 30.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 41372 | 30.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 40259 | 30.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 41190 | 30.01 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 40281 | 30.0 |  |
| java | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| java | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 105842 | 30.0 |  |
| java | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 106019 | 30.0 |  |
| java | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 105985 | 30.0 |  |
| java | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 106032 | 30.0 |  |
| java | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 105338 | 30.0 |  |
| java | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 105600 | 30.0 |  |
| llama | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 108 | 30.0 |  |
| llama | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 109 | 30.0 |  |
| llama | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 108 | 30.0 |  |
| llama | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 109 | 30.0 |  |
| llama | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 109 | 30.0 |  |
| llama | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 110 | 30.0 |  |
| llama_avx512 | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 109 | 30.0 |  |
| llama_avx512 | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 110 | 30.01 |  |
| llama_avx512 | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 109 | 30.0 |  |
| llama_avx512 | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 110 | 30.0 |  |
| llama_avx512 | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 111 | 30.0 |  |
| llama_avx512 | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 112 | 30.0 |  |
| node_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 128244 | 30.0 |  |
| node_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 128471 | 30.0 |  |
| node_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 128672 | 30.0 |  |
| node_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 128924 | 30.0 |  |
| node_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 128529 | 30.0 |  |
| node_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 128553 | 30.0 |  |
| np_blas | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30154 | 30.0 |  |
| np_blas | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30527 | 30.0 |  |
| np_blas | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30487 | 30.0 |  |
| np_blas | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30473 | 30.0 |  |
| np_blas | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30289 | 30.01 |  |
| np_blas | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30583 | 30.0 |  |
| np_blas_mt | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 820 | 30.0 |  |
| np_blas_mt | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 837 | 30.0 |  |
| np_blas_mt | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 836 | 30.0 |  |
| np_blas_mt | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 845 | 30.0 |  |
| np_blas_mt | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 834 | 30.0 |  |
| np_blas_mt | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 840 | 30.0 |  |
| np_sort | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7217 | 30.0 |  |
| np_sort | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7372 | 30.0 |  |
| np_sort | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7150 | 30.0 |  |
| np_sort | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7282 | 30.01 |  |
| np_sort | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7132 | 30.0 |  |
| np_sort | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7325 | 30.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13732 | 30.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13830 | 30.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+soft | different | 11 | 30.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 13795 | 30.0 |  |
| np_ufunc | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13934 | 30.0 |  |
| np_ufunc | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13990 | 30.0 |  |
| np_ufunc | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13781 | 30.0 |  |
| np_ufunc | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 14010 | 30.0 |  |
| openssl | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 16022 | 30.0 |  |
| openssl | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 16137 | 30.0 |  |
| openssl | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 16028 | 30.0 |  |
| openssl | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 16103 | 30.0 |  |
| openssl | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15977 | 30.0 |  |
| openssl | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 16104 | 30.0 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 274590 | 30.0 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 274735 | 30.0 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 16208 | 30.01 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 273470 | 30.0 |  |
| perl_text | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 274860 | 30.01 |  |
| perl_text | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 275177 | 30.01 |  |
| perl_text | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 272307 | 30.01 |  |
| perl_text | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 275149 | 30.01 |  |
| py_idle | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 598 | 30.0 |  |
| py_idle | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 598 | 30.0 |  |
| py_idle | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.02 | 0.02 |
| py_idle | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 598 | 30.0 |  |
| py_json | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 62565 | 30.0 |  |
| py_json | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 62452 | 30.0 |  |
| py_json | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 62423 | 30.0 |  |
| py_json | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 62282 | 30.0 |  |
| py_json | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 62452 | 30.0 |  |
| py_json | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 62651 | 30.0 |  |
| py_sqlite | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 81023 | 30.0 |  |
| py_sqlite | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 81575 | 30.0 |  |
| py_sqlite | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 81535 | 30.0 |  |
| py_sqlite | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 81511 | 30.0 |  |
| py_sqlite | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 88001 | 30.0 |  |
| py_sqlite | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 88397 | 30.01 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 251611 | 30.0 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 253975 | 30.0 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 419 | 30.0 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 251495 | 30.0 |  |
| redis | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 248443 | 30.0 |  |
| redis | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 254672 | 30.0 |  |
| redis | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 251073 | 30.0 |  |
| redis | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 253149 | 30.0 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15831 | 30.0 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15795 | 30.0 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 265 | 30.01 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 15825 | 30.0 |  |
| regs | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15766 | 30.0 |  |
| regs | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15836 | 30.0 |  |
| regs | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15822 | 30.0 |  |
| regs | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15786 | 30.0 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 31337 | 30.0 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31419 | 30.0 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | different | 0 | 30.0 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 31304 | 30.01 |  |
| regs_vex | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 31241 | 30.0 |  |
| regs_vex | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31398 | 30.0 |  |
| regs_vex | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 31363 | 30.0 |  |
| regs_vex | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31247 | 30.0 |  |
| sqlite_cli | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 94335 | 30.03 |  |
| sqlite_cli | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 93594 | 30.03 |  |
| sqlite_cli | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 95183 | 30.03 |  |
| sqlite_cli | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 93946 | 30.03 |  |
| sqlite_cli | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 94376 | 30.04 |  |
| sqlite_cli | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 94923 | 30.04 |  |
| throw | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 116323 | 30.0 |  |
| throw | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 105524 | 30.0 |  |
| throw | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 116608 | 30.01 |  |
| throw | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 105038 | 30.0 |  |
| throw | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 116534 | 30.0 |  |
| throw | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 105265 | 30.0 |  |
| torch_conv | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1690 | 30.0 |  |
| torch_conv | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1727 | 30.0 |  |
| torch_conv | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1705 | 30.0 |  |
| torch_conv | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1724 | 30.0 |  |
| torch_conv | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1714 | 30.0 |  |
| torch_conv | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1725 | 30.0 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 90040 | 30.01 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 90265 | 30.0 |  |
| torch_mlp | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 90066 | 30.0 |  |
| torch_mlp | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 88091 | 30.0 |  |
| torch_mlp | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 90000 | 30.0 |  |
| torch_mlp | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 88649 | 30.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 741 | 30.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 773 | 30.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 743 | 30.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 773 | 30.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 744 | 30.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 768 | 30.0 |  |
| x264 | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| x264 | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3341 | 30.0 |  |
| x264 | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3369 | 30.01 |  |
| x264 | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3362 | 30.0 |  |
| x264 | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3396 | 30.0 |  |
| x264 | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3339 | 30.0 |  |
| x264 | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3365 | 30.0 |  |
| x265 | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1603 | 30.0 |  |
| x265 | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1636 | 30.0 |  |
| x265 | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| x265 | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1597 | 30.01 |  |
| x265 | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1619 | 30.0 |  |
| x265 | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| x265 | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1597 | 30.0 |  |
| x265 | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1613 | 30.0 |  |
| xz | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 10351 | 30.0 |  |
| xz | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10404 | 30.0 |  |
| xz | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 10291 | 30.0 |  |
| xz | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10360 | 30.0 |  |
| xz | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 10445 | 30.0 |  |
| xz | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10295 | 30.0 |  |
| zstd | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 9750 | 30.0 |  |
| zstd | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9705 | 30.0 |  |
| zstd | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 9653 | 30.0 |  |
| zstd | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9776 | 30.0 |  |
| zstd | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 9767 | 30.0 |  |
| zstd | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9811 | 30.0 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 1170214 | 30.03 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 1162931 | 30.04 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 1173193 | 30.05 |  |
| ffmpeg_av1 | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 15237 | 30.01 |  |
| ffmpeg_av1 | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 15249 | 30.0 |  |
| ffmpeg_av1 | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 15209 | 30.0 |  |
| go_hash | snap-8 0 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 117110 | 30.01 |  |
| go_hash | snap-8 1 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 117689 | 30.0 |  |
| go_hash | snap-8 2 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 117197 | 30.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 7025 | 30.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 7015 | 30.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 7021 | 30.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 54808 | 30.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 51926 | 30.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 50460 | 30.0 |  |
| java | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 155348 | 30.01 |  |
| java | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 155318 | 30.0 |  |
| java | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 155676 | 30.01 |  |
| llama | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 110 | 30.0 |  |
| llama | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 117 | 30.0 |  |
| llama | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 130 | 30.0 |  |
| llama_avx512 | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 186 | 30.0 |  |
| llama_avx512 | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 175 | 30.0 |  |
| llama_avx512 | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 168 | 30.0 |  |
| node_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 219154 | 30.0 |  |
| node_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 220453 | 30.01 |  |
| node_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 219765 | 30.01 |  |
| np_blas | snap-5 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 48740 | 30.0 |  |
| np_blas | snap-5 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 48869 | 30.0 |  |
| np_blas | snap-5 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 48620 | 30.0 |  |
| np_blas_mt | snap-7 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 2289 | 30.0 |  |
| np_blas_mt | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 2193 | 30.0 |  |
| np_blas_mt | snap-7 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 2077 | 30.0 |  |
| np_sort | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 16049 | 30.0 |  |
| np_sort | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 16028 | 30.0 |  |
| np_sort | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 16118 | 30.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 51383 | 30.0 |  |
| np_ufunc | snap-9 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 51805 | 30.0 |  |
| np_ufunc | snap-9 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 51452 | 30.0 |  |
| openssl | snap-5 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 53465 | 30.01 |  |
| openssl | snap-5 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 53482 | 30.0 |  |
| openssl | snap-5 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 53376 | 30.0 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 480192 | 30.0 |  |
| perl_text | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 480972 | 30.01 |  |
| perl_text | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 468601 | 30.01 |  |
| py_idle | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 599 | 30.0 |  |
| py_idle | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 599 | 30.0 |  |
| py_idle | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 599 | 30.0 |  |
| py_json | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 96096 | 30.01 |  |
| py_json | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 95673 | 30.0 |  |
| py_json | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 95975 | 30.0 |  |
| py_sqlite | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 241011 | 30.0 |  |
| py_sqlite | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 238309 | 30.01 |  |
| py_sqlite | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 242629 | 30.01 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 402125 | 30.0 |  |
| redis | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 399816 | 30.0 |  |
| redis | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 405195 | 30.01 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 28391 | 30.0 |  |
| regs | snap-9 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 28539 | 30.0 |  |
| regs | snap-9 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 28330 | 30.0 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 40459 | 30.0 |  |
| regs_vex | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 40172 | 30.0 |  |
| regs_vex | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 39731 | 30.0 |  |
| sqlite_cli | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 145594 | 30.03 |  |
| sqlite_cli | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 145207 | 30.04 |  |
| sqlite_cli | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 143958 | 30.04 |  |
| throw | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 147731 | 30.01 |  |
| throw | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 150217 | 30.0 |  |
| throw | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 147343 | 30.0 |  |
| torch_conv | snap-5 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 4957 | 30.0 |  |
| torch_conv | snap-5 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5229 | 30.0 |  |
| torch_conv | snap-5 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5193 | 30.0 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 121026 | 30.0 |  |
| torch_mlp | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 122237 | 30.0 |  |
| torch_mlp | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 120846 | 30.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 2058 | 30.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 2018 | 30.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 2076 | 30.0 |  |
| x264 | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 7825 | 30.0 |  |
| x264 | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 7820 | 30.0 |  |
| x264 | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 7815 | 30.01 |  |
| x265 | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 5976 | 30.0 |  |
| x265 | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 5955 | 30.0 |  |
| x265 | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 6088 | 30.0 |  |
| xz | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 18619 | 30.0 |  |
| xz | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 18426 | 30.0 |  |
| xz | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 18374 | 30.0 |  |
| zstd | snap-9 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 11736 | 30.0 |  |
| zstd | snap-9 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 11790 | 30.0 |  |
| zstd | snap-9 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 11843 | 30.0 |  |

</details>

## Not captured, not woken

- {"prog": "llama", "exit_code": -4, "original_alive_at_end": false, "truth_lines": 73, "snapshots": 1, "err": "..\nllama_context: non-unified KV cache requires ggml_set_rows() - forcing unified KV cache\nllama_context: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n"}
- {"prog": "llama", "snap": 1, "pid": 1460943, "ok": false, "after_start": 12.61, "random_wait": 3.324, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1460943: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}
- {"prog": "llama", "snap": 2, "pid": 1460943, "ok": false, "after_start": 13.75, "random_wait": 1.073, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1460943: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}

Machines: Intel(R) Xeon(R) 6973P-C (AVX-512) x2; AMD EPYC 9V74 80-Core Processor (AVX-512) x3; Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz (AVX-512) x1; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x2; Intel(R) Xeon(R) 6975P-C (AVX-512) x1; AMD EPYC 9V45 96-Core Processor (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x2
