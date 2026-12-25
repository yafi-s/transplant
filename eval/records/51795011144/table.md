Tool: 18f6a0c, src/ as in main at 18f6a0c. Woken on: AMD EPYC 7763 64-Core Processor, AMD EPYC 9V74 80-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | transplant+cached | transplant+trap | transplant+soft | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|---|---|---|
| bash_loop | 6 | 1 / 1 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| perl_text | 6 | 0 / 0 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| py_idle | 6 | 0 / 0 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| py_json | 6 | 0 / 0 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| py_sqlite | 6 | 0 / 0 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| np_blas | 6 | 0 / 0 of 12 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| np_blas_mt | 6 | 5 / 1 of 24 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **0**/1, 1 harness error | **3**/3 |
| np_sort | 6 | 2 / 2 of 12 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **0**/1, 1 harness error | **3**/3 |
| np_ufunc | 6 | 0 / 1 of 12 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **0**/1, 1 different | **3**/3 |
| torch_mlp | 6 | 0 / 0 of 24 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| torch_tf | 6 | 2 / 0 of 48 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **0**/1, 1 harness error | **0**/3, 3 different |
| torch_conv | 6 | 1 / 0 of 24 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **0**/1, 1 harness error | **3**/3 |
| node_json | 6 | 0 / 1 of 42 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| java | 6 | 1 / 0 of 78 | **0**/3, 2 different, 1 restore failed | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| redis | 6 | 0 / 0 of 36 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| sqlite_cli | 6 | 0 / 0 of 18 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| gzip | 6 | 0 / 0 of 24 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| zstd | 6 | 0 / 0 of 36 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| xz | 6 | 0 / 0 of 36 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| openssl | 6 | 3 / 1 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **0**/1, 1 harness error | **3**/3 |
| x264 | 6 | 2 / 2 of 54 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **0**/1, 1 harness error | **3**/3 |
| x265 | 6 | 5 / 0 of 72 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **0**/1, 1 harness error | **3**/3 |
| ffmpeg_av1 | 6 | 1 / 0 of 84 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| llama | 6 | 3 / 0 of 12 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **0**/1, 1 harness error | **3**/3 |
| llama_avx512 | 6 | 0 / 2 of 12 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **0**/1, 1 harness error | **3**/3 |
| go_hash | 6 | 0 / 0 of 39 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| regs (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| regs_vex (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **0**/1, 1 different | **3**/3 |
| in_handler (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **0**/1, 1 stalled | **3**/3 |
| throw (constructed) | 6 | 0 / 2 of 10 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |

## Totals

| | criu | transplant | transplant+cached | transplant+trap | transplant+soft | control |
|---|---|---|---|---|---|---|
| All real programs | 0/78 (0-5 %) | 78/78 (95-100 %) | 78/78 (95-100 %) | 26/26 (87-100 %) | 16/26 (43-78 %) | 75/78 (89-99 %) |
| Only snapshots whose control was identical | 0/75 (0-5 %) | 75/75 (95-100 %) | 75/75 (95-100 %) | 25/25 (87-100 %) | 16/25 (45-80 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/13 (0-23 %) | 13/13 (77-100 %) | 13/13 (77-100 %) | 3/3 (44-100 %) | 0/3 (0-56 %) | |
| Constructed programs | 0/12 (0-24 %) | 12/12 (76-100 %) | 12/12 (76-100 %) | 4/4 (51-100 %) | 2/4 (15-85 %) | 12/12 (76-100 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| bash_loop | 470234, 520012 | **0.726** (0.656 to 0.734) | 3 | **17,353** (15,716 to 17,546) | **23,918** (23,917 to 23,969) | 11 | 0 | 0/3 | 0 | yes |
| perl_text | 167772, 168634 | **0.622** (0.619 to 0.622) | 3 | **5,619** (5,575 to 5,624) | **9,027** (9,008 to 9,045) | 1 | 0 | 0/3 | 0 | yes |
| py_idle | 598, 599 | **1** (1 to 1) | 3 | **19.9** (19.9 to 19.9) | **19.9** (19.9 to 19.9) | 1 | 0 | 0/3 | 0 | yes |
| py_json | 34493, 34561 | **0.541** (0.534 to 0.543) | 3 | **1,153** (1,153 to 1,158) | **2,132** (2,130 to 2,159) | 7 | 0 | 0/3 | 0 | yes |
| py_sqlite | 52913, 52926 | **0.382** (0.378 to 0.431) | 3 | **1,630** (1,607 to 1,846) | **4,264** (4,250 to 4,283) | 4 | 0 | 0/3 | 0 | yes |
| np_blas | 15311, 15395 | **0.398** (0.396 to 0.401) | 3 | **515** (514 to 518) | **1,293** (1,280 to 1,309) | 11 | 0 | 0/3 | 0 | no, from line 0 |
| np_blas_mt | 369, 370 | **0.222** (0.22 to 0.226) | 3 | **12.6** (12.4 to 13.1) | **56.4** (55.9 to 59) | 17 | 0 | 0/3 | 0 | no, from line 0 |
| np_sort | 4478, 4518 | **0.156** (0.156 to 0.156) | 3 | **153** (153 to 154) | **982** (981 to 985) | 61 | 0 | 3/3 | 0 | yes |
| np_ufunc | 7485, 7542 | **0.192** (0.191 to 0.193) | 3 | **252** (252 to 253) | **1,315** (1,307 to 1,320) | 23 | 0 | 3/3 | 0 | no, from line 0 |
| torch_mlp | 82563, 82877 | **0.886** (0.877 to 0.894) | 3 | **2,785** (2,780 to 2,795) | **3,143** (3,125 to 3,168) | 8 | 0 | 0/3 | 0 | no, from line 0 |
| torch_tf | 1213, 1227 | **0.945** (0.944 to 1.03) | 3 | **42.1** (41.6 to 42.4) | **44.6** (40.4 to 44.9) | 95 | 0 | 3/3 | 0 | no, from line 0 |
| torch_conv | 914, 918 | **0.259** (0.244 to 0.269) | 3 | **31.5** (31.5 to 31.6) | **121** (117 to 129) | 18 | 0 | 0/3 | 0 | no, from line 0 |
| node_json | 101398, 101639 | **0.607** (0.607 to 0.608) | 3 | **3,397** (3,396 to 3,400) | **5,596** (5,595 to 5,598) | 8 | 0 | 0/3 | 0 | yes |
| java | 43705, 43849 | **0.372** (0.371 to 0.407) | 3 | **1,471** (1,471 to 1,475) | **3,968** (3,617 to 3,969) | 68 | 0 | 0/3 | 0 | yes |
| redis | 176672, 177022 | **0.686** (0.68 to 0.72) | 3 | **5,998** (5,879 to 6,030) | **8,566** (8,377 to 8,822) | 16 | 0 | 0/3 | 0 | yes |
| sqlite_cli | 64949, 65104 | **0.65** (0.643 to 0.662) | 3 | **2,163** (2,156 to 2,183) | **3,354** (3,268 to 3,359) | 12 | 0 | 0/3 | 0 | yes |
| gzip | 6800, 6895 | **0.991** (0.985 to 0.991) | 3 | **230** (227 to 231) | **232** (231 to 233) | 7 | 0 | 0/3 | 0 | yes |
| zstd | 9626, 9635 | **1** (0.983 to 1.02) | 3 | **319** (319 to 327) | **320** (318 to 324) | 15 | 0 | 0/3 | 0 | yes |
| xz | 10422, 10441 | **0.788** (0.787 to 0.788) | 3 | **349** (348 to 349) | **442** (442 to 442) | 11 | 0 | 0/3 | 0 | yes |
| openssl | 13834, 13842 | **0.468** (0.468 to 0.471) | 3 | **464** (463 to 465) | **989** (988 to 991) | 49 | 0 | 3/3 | 0 | yes |
| x264 | 3201, 3215 | **0.538** (0.533 to 0.544) | 3 | **111** (110 to 112) | **206** (206 to 206) | 86 | 0 | 0/3 | 0 | yes |
| x265 | 1368, 1370 | **0.395** (0.391 to 0.399) | 3 | **46.7** (46.5 to 46.9) | **118** (118 to 119) | 111 | 0 | 1/3 | 0 | no, from line 0 |
| ffmpeg_av1 | 2929, 2930 | **0.232** (0.23 to 0.232) | 3 | **102** (102 to 102) | **441** (441 to 442) | 294 | 0 | 3/3 | 0 | yes |
| llama | 68, 68 | **0.432** (0.426 to 0.432) | 3 | **2.3** (2.2 to 2.3) | **5.33** (5.17 to 5.33) | 56 | 0 | 0/3 | 0 | no, from line 0 |
| llama_avx512 | 68, 68 | **0.426** (0.413 to 0.432) | 3 | **2.2** (2.2 to 2.3) | **5.33** (5.17 to 5.33) | 59 | 0 | 0/3 | 0 | no, from line 0 |
| go_hash | 130421, 133499 | **0.978** (0.9 to 0.984) | 3 | **4,451** (4,089 to 4,466) | **4,544** (4,540 to 4,552) | 15 | 0 | 3/3 | 0 | yes |
| regs | 30371, 30422 | - | 0 | - | - | 2 | 0 | 0/3 | 0 | - |
| regs_vex | 26737, 26811 | - | 0 | - | - | 2 | 0 | 0/3 | 0 | - |
| in_handler | 36863, 37954 | - | 0 | - | - | 3 | 0 | 3/3 | 0 | - |
| throw | 71200, 71740 | **0.396** (0.395 to 0.399) | 3 | **2,397** (2,385 to 2,426) | **6,052** (6,045 to 6,074) | 13 | 0 | 0/3 | 0 | yes |

Geometric mean of the medians of 26 real programs: **0.50**, on AMD EPYC 7763 64-Core Processor and AMD EPYC 9V74 80-Core Processor. 

### Second wakes

The same snapshot again, with the translations of the first wake beside it.

| Program | Wakes | Outcome | Lines checked (fewest) | Traps, first wake | Traps, second wake | Speed, second divided by first |
|---|---:|---|---:|---:|---:|---:|
| bash_loop | 3 | **3**/3 | 517404 | **11** (10 to 11) | **0** (0 to 0) | **0.993** (0.986 to 1.1) |
| perl_text | 3 | **3**/3 | 168958 | **1** (1 to 1) | **0** (0 to 0) | **1** (1 to 1.01) |
| py_idle | 3 | **3**/3 | 599 | **1** (1 to 1) | **0** (0 to 0) | **1.01** (1.01 to 1.01) |
| py_json | 3 | **3**/3 | 34530 | **7** (7 to 7) | **0** (0 to 0) | **0.999** (0.999 to 1) |
| py_sqlite | 3 | **3**/3 | 53021 | **4** (4 to 4) | **0** (0 to 0) | **1** (0.997 to 1) |
| np_blas | 3 | **3**/3 | 15363 | **11** (11 to 11) | **0** (0 to 0) | **0.998** (0.998 to 1) |
| np_blas_mt | 3 | **3**/3 | 372 | **17** (14 to 18) | **0** (0 to 0) | **1.01** (0.984 to 1.04) |
| np_sort | 3 | **3**/3 | 4560 | **61** (61 to 64) | **0** (0 to 0) | **1** (0.998 to 1) |
| np_ufunc | 3 | **3**/3 | 7487 | **23** (22 to 23) | **0** (0 to 0) | **0.996** (0.994 to 0.998) |
| torch_mlp | 3 | **3**/3 | 84742 | **8** (8 to 8) | **0** (0 to 0) | **1.02** (1.01 to 1.02) |
| torch_tf | 3 | **3**/3 | 1256 | **95** (80 to 96) | **0** (0 to 0) | **0.981** (0.974 to 1.02) |
| torch_conv | 3 | **3**/3 | 947 | **18** (18 to 18) | **0** (0 to 0) | **1** (1 to 1.01) |
| node_json | 3 | **3**/3 | 101558 | **8** (7 to 8) | **0** (0 to 0) | **1.01** (0.995 to 1.01) |
| java | 3 | **3**/3 | 42074 | **68** (62 to 68) | **0** (0 to 0) | **0.999** (0.998 to 1) |
| redis | 3 | **3**/3 | 175828 | **16** (16 to 16) | **0** (0 to 0) | **0.997** (0.987 to 1.01) |
| sqlite_cli | 3 | **3**/3 | 64726 | **12** (12 to 12) | **0** (0 to 0) | **1** (0.998 to 1.01) |
| gzip | 3 | **3**/3 | 6884 | **7** (7 to 7) | **0** (0 to 0) | **1** (0.993 to 1.01) |
| zstd | 3 | **3**/3 | 9635 | **15** (15 to 19) | **0** (0 to 0) | **1.02** (0.999 to 1.02) |
| xz | 3 | **3**/3 | 10449 | **11** (10 to 15) | **0** (0 to 0) | **1** (1 to 1) |
| openssl | 3 | **3**/3 | 13923 | **49** (49 to 50) | **0** (0 to 0) | **1** (1 to 1.01) |
| x264 | 3 | **3**/3 | 3275 | **86** (85 to 89) | **0** (0 to 0) | **0.986** (0.984 to 1.01) |
| x265 | 3 | **3**/3 | 1403 | **111** (102 to 124) | **0** (0 to 0) | **1** (0.996 to 1.01) |
| ffmpeg_av1 | 3 | **3**/3 | 3058 | **294** (292 to 300) | **0** (0 to 0) | **1** (0.998 to 1.01) |
| llama | 3 | **3**/3 | 67 | **56** (56 to 57) | **0** (0 to 0) | **0.957** (0.955 to 0.957) |
| llama_avx512 | 3 | **3**/3 | 68 | **59** (58 to 59) | **0** (0 to 0) | **1** (1 to 1.05) |
| go_hash | 3 | **3**/3 | 133831 | **15** (15 to 17) | **0** (0 to 0) | **1** (0.998 to 1.09) |
| regs | 3 | **3**/3 | 30400 | **2** (2 to 2) | **0** (0 to 0) | **0.997** (0.997 to 1) |
| regs_vex | 3 | **3**/3 | 26841 | **2** (2 to 2) | **0** (0 to 0) | **1** (1 to 1) |
| in_handler | 3 | **3**/3 | 37591 | **3** (3 to 3) | **0** (0 to 0) | **1** (1 to 1.02) |
| throw | 3 | **3**/3 | 71435 | **13** (10 to 15) | **0** (0 to 0) | **1.01** (0.998 to 1.02) |

### Cold start

Seconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. "Woken again": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).

| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |
|---|---:|---:|---:|---:|---:|---:|---:|
| bash_loop | 3 | **0.08** (0.08 to 0.081) | **0.06** (0.06 to 0.06) | **0.005** (0.005 to 0.005) | **0.08** (0.08 to 0.081) | **0.06** (0.06 to 0.06) | **0.005** (0.005 to 0.005) |
| perl_text | 3 | **0.059** (0.054 to 0.065) | **0.054** (0.054 to 0.066) | **0.005** (0.005 to 0.005) | **0.059** (0.054 to 0.065) | **0.054** (0.054 to 0.066) | **0.005** (0.005 to 0.005) |
| py_idle | 3 | **0.08** (0.08 to 0.086) | **0.065** (0.065 to 0.065) | **0.015** (0.015 to 0.015) | **0.08** (0.08 to 0.086) | **0.065** (0.065 to 0.065) | **0.015** (0.015 to 0.015) |
| py_json | 3 | **0.131** (0.116 to 0.138) | **0.064** (0.064 to 0.074) | **0.02** (0.02 to 0.02) | **0.131** (0.116 to 0.138) | **0.064** (0.064 to 0.074) | **0.02** (0.02 to 0.02) |
| py_sqlite | 3 | **0.131** (0.131 to 0.136) | **0.069** (0.065 to 0.075) | **0.02** (0.02 to 0.02) | **0.131** (0.131 to 0.136) | **0.069** (0.065 to 0.075) | **0.02** (0.02 to 0.02) |
| np_blas | 3 | **0.259** (0.255 to 0.266) | **0.102** (0.102 to 0.106) | **0.081** (0.076 to 0.087) | **0.259** (0.255 to 0.266) | **0.102** (0.102 to 0.106) | **0.081** (0.076 to 0.087) |
| np_blas_mt | 3 | **0.287** (0.266 to 0.381) | **0.124** (0.116 to 0.148) | **0.128** (0.128 to 0.138) | **0.451** (0.266 to 0.493) | **0.124** (0.116 to 0.148) | **0.128** (0.128 to 0.138) |
| np_sort | 3 | **0.351** (0.317 to 0.36) | **0.146** (0.146 to 0.146) | **0.076** (0.076 to 0.081) | **0.571** (0.548 to 0.592) | **0.146** (0.146 to 0.146) | **0.076** (0.076 to 0.081) |
| np_ufunc | 3 | **0.111** (0.111 to 0.116) | **0.1** (0.095 to 0.102) | **0.076** (0.076 to 0.076) | **0.111** (0.111 to 0.116) | **0.1** (0.095 to 0.102) | **0.076** (0.076 to 0.076) |
| torch_mlp | 3 | **0.33** (0.293 to 0.34) | **0.17** (0.167 to 0.176) | **1.15** (1.15 to 1.16) | **0.33** (0.293 to 0.34) | **0.17** (0.167 to 0.176) | **1.15** (1.15 to 1.16) |
| torch_tf | 3 | **0.532** (0.515 to 0.546) | **0.233** (0.233 to 0.242) | **4.36** (4.31 to 4.38) | **0.587** (0.546 to 0.613) | **0.233** (0.233 to 0.242) | **4.36** (4.31 to 4.38) |
| torch_conv | 3 | **1.06** (0.981 to 1.06) | **0.226** (0.221 to 0.232) | **1.07** (1.07 to 1.08) | **1.06** (1.06 to 1.11) | **0.226** (0.221 to 0.232) | **1.07** (1.07 to 1.08) |
| node_json | 3 | **0.205** (0.2 to 0.212) | **0.087** (0.085 to 0.106) | **0.025** (0.025 to 0.025) | **0.205** (0.2 to 0.212) | **0.087** (0.085 to 0.106) | **0.025** (0.025 to 0.031) |
| java | 3 | **0.253** (0.253 to 0.28) | **0.186** (0.181 to 0.197) | **0.113** (0.105 to 0.113) | **0.253** (0.253 to 0.28) | **0.186** (0.181 to 0.197) | **0.319** (0.165 to 0.328) |
| redis | 3 | **0.234** (0.224 to 0.24) | **0.1** (0.095 to 0.101) | **0.127** (0.127 to 0.127) | **0.24** (0.224 to 0.275) | **0.1** (0.095 to 0.101) | **0.127** (0.127 to 0.61) |
| sqlite_cli | 3 | **0.115** (0.111 to 0.116) | **0.085** (0.08 to 0.087) | **0.015** (0.015 to 0.015) | **0.115** (0.111 to 0.116) | **0.085** (0.08 to 0.087) | **0.015** (0.015 to 0.015) |
| gzip | 3 | **0.137** (0.136 to 0.151) | **0.107** (0.1 to 0.116) | **0.066** (0.066 to 0.066) | **0.137** (0.136 to 0.151) | **0.107** (0.1 to 0.116) | **0.066** (0.066 to 0.066) |
| zstd | 3 | **0.177** (0.172 to 0.182) | **0.125** (0.12 to 0.136) | **0.061** (0.061 to 0.066) | **0.177** (0.172 to 0.182) | **0.125** (0.12 to 0.136) | **0.061** (0.061 to 0.066) |
| xz | 3 | **0.152** (0.151 to 0.153) | **0.11** (0.105 to 0.11) | **0.112** (0.112 to 0.118) | **0.152** (0.151 to 0.153) | **0.11** (0.105 to 0.11) | **0.112** (0.112 to 0.118) |
| openssl | 3 | **0.097** (0.091 to 0.112) | **0.08** (0.079 to 0.085) | **0.005** (0.005 to 0.005) | **0.22** (0.214 to 0.229) | **0.08** (0.079 to 0.085) | **0.005** (0.005 to 0.005) |
| x264 | 3 | **0.838** (0.82 to 0.877) | **0.229** (0.225 to 0.232) | **0.194** (0.193 to 0.199) | **0.887** (0.877 to 1.42) | **0.229** (0.225 to 0.232) | **0.194** (0.193 to 0.199) |
| x265 | 3 | **0.911** (0.769 to 0.966) | **0.315** (0.259 to 0.322) | **0.221** (0.219 to 0.23) | **0.911** (0.769 to 0.966) | **0.322** (0.259 to 0.64) | **0.221** (0.219 to 0.23) |
| ffmpeg_av1 | 3 | **0.749** (0.74 to 1.14) | **0.244** (0.234 to 0.244) | **0.056** (0.056 to 0.056) | **1.59** (1.53 to 1.59) | **0.244** (0.234 to 0.244) | **0.056** (0.056 to 0.056) |
| llama | 3 | **0.306** (0.285 to 0.316) | **0.245** (0.219 to 0.249) | **0.286** (0.281 to 0.286) | **0.306** (0.285 to 0.316) | **0.245** (0.219 to 0.249) | **0.286** (0.281 to 0.286) |
| llama_avx512 | 3 | **0.332** (0.324 to 0.347) | **0.271** (0.266 to 0.275) | **0.286** (0.286 to 0.292) | **0.332** (0.324 to 0.347) | **0.271** (0.266 to 0.275) | **0.286** (0.286 to 0.292) |
| go_hash | 3 | **0.07** (0.059 to 0.075) | **0.064** (0.064 to 0.07) | **0.005** (0.005 to 0.005) | **0.07** (0.059 to 0.075) | **0.064** (0.064 to 0.07) | **0.005** (0.005 to 0.005) |
| throw | 3 | **0.103** (0.081 to 0.108) | **0.064** (0.059 to 0.069) | **0.005** (0.005 to 0.005) | **0.103** (0.081 to 0.108) | **0.064** (0.059 to 0.069) | **0.005** (0.005 to 0.005) |

### What translation and running the model inside the program contribute

Speed against the same fresh starts. trap: the software model stays outside the program. soft: nothing is translated.

| Program | transplant | trap | soft |
|---|---:|---:|---:|
| bash_loop | **0.726** (0.656 to 0.734) | **0.727** (0.727 to 0.727) | **0.000184** (0.000184 to 0.000184) |
| perl_text | **0.622** (0.619 to 0.622) | **0.623** (0.623 to 0.623) | **0.0592** (0.0592 to 0.0592) |
| py_idle | **1** (1 to 1) | **1.01** (1.01 to 1.01) | **0.996** (0.996 to 0.996) |
| py_json | **0.541** (0.534 to 0.543) | **0.543** (0.543 to 0.543) | **0.000797** (0.000797 to 0.000797) |
| py_sqlite | **0.382** (0.378 to 0.431) | **0.377** (0.377 to 0.377) | **0.00134** (0.00134 to 0.00134) |
| np_blas | **0.398** (0.396 to 0.401) | **0.4** (0.4 to 0.4) | **0.000155** (0.000155 to 0.000155) |
| np_blas_mt | **0.222** (0.22 to 0.226) | **0.222** (0.222 to 0.222) | - |
| np_sort | **0.156** (0.156 to 0.156) | **0.0428** (0.0428 to 0.0428) | - |
| np_ufunc | **0.192** (0.191 to 0.193) | **0.00574** (0.00574 to 0.00574) | - |
| torch_mlp | **0.886** (0.877 to 0.894) | **0.887** (0.887 to 0.887) | **0.00186** (0.00186 to 0.00186) |
| torch_tf | **0.945** (0.944 to 1.03) | **0.836** (0.836 to 0.836) | - |
| torch_conv | **0.259** (0.244 to 0.269) | **0.269** (0.269 to 0.269) | - |
| node_json | **0.607** (0.607 to 0.608) | **0.609** (0.609 to 0.609) | **0.00273** (0.00273 to 0.00273) |
| java | **0.372** (0.371 to 0.407) | **0.405** (0.405 to 0.405) | **0.00138** (0.00138 to 0.00138) |
| redis | **0.686** (0.68 to 0.72) | **0.666** (0.666 to 0.666) | **0.00141** (0.00141 to 0.00141) |
| sqlite_cli | **0.65** (0.643 to 0.662) | **0.657** (0.657 to 0.657) | **0.00107** (0.00107 to 0.00107) |
| gzip | **0.991** (0.985 to 0.991) | **0.991** (0.991 to 0.991) | **0.73** (0.73 to 0.73) |
| zstd | **1** (0.983 to 1.02) | **0.995** (0.995 to 0.995) | **0.0617** (0.0617 to 0.0617) |
| xz | **0.788** (0.787 to 0.788) | **0.788** (0.788 to 0.788) | **0** (0 to 0) |
| openssl | **0.468** (0.468 to 0.471) | **0.471** (0.471 to 0.471) | - |
| x264 | **0.538** (0.533 to 0.544) | **0.536** (0.536 to 0.536) | - |
| x265 | **0.395** (0.391 to 0.399) | **0.395** (0.395 to 0.395) | - |
| ffmpeg_av1 | **0.232** (0.23 to 0.232) | **0.00815** (0.00815 to 0.00815) | **0.000226** (0.000226 to 0.000226) |
| llama | **0.432** (0.426 to 0.432) | **0.169** (0.169 to 0.169) | - |
| llama_avx512 | **0.426** (0.413 to 0.432) | **0.174** (0.174 to 0.174) | - |
| go_hash | **0.978** (0.9 to 0.984) | **0.953** (0.953 to 0.953) | **0.00189** (0.00189 to 0.00189) |
| throw | **0.396** (0.395 to 0.399) | **0.4** (0.4 to 0.4) | **8.26e-05** (8.26e-05 to 8.26e-05) |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| bash_loop | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor (no AVX-512) | 3/3 | 378300 |
| bash_loop | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 601990 |
| ffmpeg_av1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 7482 |
| ffmpeg_av1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 8771 |
| go_hash | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 72665 |
| go_hash | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 85701 |
| gzip | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 3664 |
| gzip | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 5148 |
| java | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor (no AVX-512) | 3/3 | 71545 |
| java | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 104273 |
| llama | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| llama | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/1, first difference at line 0 | 0 |
| llama_avx512 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| llama_avx512 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 64 |
| node_json | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 88486 |
| node_json | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 1/1 | 118112 |
| np_blas | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 23686 |
| np_blas_mt | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas_mt | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 1043 |
| np_sort | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 15556 |
| np_sort | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 41491 |
| np_ufunc | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_ufunc | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 48793 |
| openssl | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 15824 |
| openssl | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 30860 |
| perl_text | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 147873 |
| perl_text | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 248546 |
| py_idle | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor (no AVX-512) | 3/3 | 319 |
| py_idle | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 320 |
| py_json | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 34082 |
| py_json | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 64832 |
| py_sqlite | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 69195 |
| py_sqlite | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 92345 |
| redis | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 131583 |
| redis | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 256851 |
| sqlite_cli | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 53559 |
| sqlite_cli | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 79083 |
| throw | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 90457 |
| throw | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 100259 |
| torch_conv | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_conv | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 2855 |
| torch_mlp | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_mlp | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 113375 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/1, first difference at line 0 | 0 |
| x264 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 3434 |
| x264 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 4382 |
| x265 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| x265 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 0/1, first difference at line 0 | 0 |
| xz | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 7056 |
| xz | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 10224 |
| zstd | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 5062 |
| zstd | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 9365 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| ffmpeg_av1 | Intel | AMD, no AVX-512 | 5 | **75** (75 to 75) | **0** (0 to 0) | **519** (518 to 581) | - | 0 |
| in_handler | Intel | AMD, no AVX-512 | 5 | **0** (0 to 0) | **0** (0 to 0) | **8** (8 to 11) | - | 0 |
| java | Intel | AMD, no AVX-512 | 5 | **161** (161 to 161) | **0** (0 to 0) | **60** (60 to 66) | - | 0 |
| node_json | Intel | AMD, no AVX-512 | 5 | **39** (39 to 39) | **0** (0 to 0) | **96** (95 to 98) | - | 0 |
| np_blas | Intel | AMD, no AVX-512 | 5 | **39** (39 to 39) | **0** (0 to 0) | **144** (140 to 145) | - | 0 |
| np_blas_mt | Intel | AMD, no AVX-512 | 4 | **39** (39 to 39) | **0** (0 to 0) | **146** (141 to 152) | - | 0 |
| openssl | Intel | AMD, no AVX-512 | 4 | **0** (0 to 0) | **0** (0 to 0) | **21** (21 to 22) | - | 0 |
| py_json | Intel | AMD, no AVX-512 | 5 | **39** (39 to 39) | **0** (0 to 0) | **52** (51 to 53) | - | 0 |
| py_sqlite | Intel | AMD, no AVX-512 | 5 | **39** (39 to 39) | **0** (0 to 0) | **58** (57 to 58) | - | 0 |
| redis | Intel | AMD, no AVX-512 | 5 | **78** (78 to 78) | **0** (0 to 0) | **102** (99 to 107) | - | 0 |
| regs_vex | Intel | AMD, no AVX-512 | 5 | **0** (0 to 0) | **0** (0 to 0) | **8** (8 to 9) | - | 0 |
| throw | Intel | AMD, no AVX-512 | 5 | **39** (39 to 39) | **0** (0 to 0) | **22** (21 to 22) | - | 0 |
| torch_conv | Intel | AMD, no AVX-512 | 4 | **946** (946 to 946) | **0** (0 to 0) | **608** (606 to 611) | - | 0 |
| x264 | Intel | AMD, no AVX-512 | 4 | **151** (151 to 151) | **0** (0 to 0) | **523** (516 to 526) | - | 0 |
| x265 | Intel | AMD, no AVX-512 | 4 | **117** (117 to 117) | **0** (0 to 0) | **245** (242 to 259) | - | 0 |

## Failures of transplant (first and second wakes): none



## Failures of the control with the software model outside the program (`transplant+trap`): none



## Failures of the software-only control (`transplant+soft`), which is not the normal mode: 12

- `transplant+soft`: **np_blas_mt** `snap-8/np_blas_mt/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor (`res-tgt-11`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined") tool: `''` stderr: `''`
- `transplant+soft`: **regs_vex** `snap-4/regs_vex/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor (`res-tgt-11`): wrong line, 0 good lines; first bad: {"line": 0, "got": "3119 eb6b0fdead3e1496", "want": "3119 865f5ea6d7c4ed2a"}; stats {"traps": 518980, "executed": 3642960, "cleared": 4128, "ambiguous": 8274144, "rewound": 0} tool: `'_ymm_k1z_r32\n         774 EVEX_Vmovdqu64_ymm_k1z_ymmm256\n         774 EVEX_Vpminub_ymm_k1z_ymm_ymmm256\n         774 EVEX_Vptestnmb_kr_k1_ymm_ymmm256\n         774 EVEX_Vpxorq_ymm_k1z_ymm_ymmm256b64\n         774 VEX_Kmovd_r32_kr\n          20 EVEX_Vmovdqu8_ymmm256_k1z_ymm\n          20 VEX_Kmovd_kr_r32\n'` stderr: `''`
- `transplant+soft`: **torch_tf** `snap-11/torch_tf/0`, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 9V74 80-Core Processor (`res-tgt-11`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined") tool: `''` stderr: `''`
- `transplant+soft`: **llama** `snap-1/llama/0`, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-17`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined") tool: `''` stderr: `''`
- `transplant+soft`: **np_sort** `snap-1/np_sort/0`, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-17`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined") tool: `''` stderr: `''`
- `transplant+soft`: **x264** `snap-6/x264/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-17`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined") tool: `''` stderr: `''`
- `transplant+soft`: **llama_avx512** `snap-1/llama_avx512/0`, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-4`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined") tool: `''` stderr: `''`
- `transplant+soft`: **np_ufunc** `snap-1/np_ufunc/0`, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-4`): wrong line, 2 good lines; first bad: {"line": 2, "got": "14076 5172ec834930bade", "want": "14076 2eb2613f05123ccc"}; stats {"traps": 431252, "executed": 4188641, "cleared": 141845, "ambiguous": 5143238, "rewound": 0} tool: `'mmm512_k1z_zmm\n        5911 EVEX_Vmovaps_zmmm512_k1z_zmm\n        5888 EVEX_Vcvtps2dq_zmm_k1z_zmmm512b32_er\n        5888 EVEX_Vfpclassps_kr_k1_zmmm512b32_imm8\n        5888 EVEX_Vmovdqu32_zmmm512_k1z_zmm\n        5888 EVEX_Vmulps_zmm_k1z_zmm_zmmm512b32_er\n        5888 EVEX_Vorps_zmm_k1z_zmm_zmmm512b32\n'` stderr: `''`
- `transplant+soft`: **x265** `snap-7/x265/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-4`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined") tool: `''` stderr: `''`
- `transplant+soft`: **openssl** `snap-4/openssl/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-7`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined") tool: `''` stderr: `''`
- `transplant+soft`: **torch_conv** `snap-4/torch_conv/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-7`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined") tool: `''` stderr: `''`
- `transplant+soft`: **in_handler** `snap-6/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-9`): stalled (fewer than 3 lines), 0 good lines; first bad: null; stats {"traps": 522405, "executed": 3741799, "cleared": 24432, "ambiguous": 8175120, "rewound": 0} tool: `'        2036 EVEX_Vpcmpub_kr_k1_ymm_ymmm256_imm8\n         128 EVEX_Vpbroadcastb_ymm_k1z_r32\n         128 EVEX_Vpminub_ymm_k1z_ymm_ymmm256\n         128 EVEX_Vptestnmb_kr_k1_ymm_ymmm256\n           3 EVEX_Vmovdqu8_zmmm512_k1z_zmm\n           3 EVEX_Vpbroadcastb_zmm_k1z_r32\n           3 VEX_Kmovq_kr_r64\n'` stderr: `''`

## Failures of plain CRIU between machines that both have AVX-512: 3

- `criu`: **torch_tf** `snap-11/torch_tf/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-8`): wrong line, 0 good lines; first bad: {"line": 0, "got": "556 a130311de55ae46d", "want": "556 0b67272caafa5d31"}
- `criu`: **torch_tf** `snap-11/torch_tf/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-8`): wrong line, 0 good lines; first bad: {"line": 0, "got": "602 d865973d5e1ff8c2", "want": "602 746b7bad9eb7eedf"}
- `criu`: **torch_tf** `snap-11/torch_tf/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-8`): wrong line, 0 good lines; first bad: {"line": 0, "got": "669 642b6b448d249363", "want": "669 701b99d31ef37a2c"}

## How the other tools failed (most common last words)

- criu: 3 x ('dead', ('traps: python3.12[1048196] trap invalid opcode ip:7f2d733a1e84 sp:7ffd127cd238 error:0 in libc.so.6[1a1e84,7f2',), 'None', '')
- criu: 3 x ('dead', ('traps: regs[1546748] trap invalid opcode ip:56484122027c sp:7ffe0a5f8f60 error:0 in regs[127c,564841220000+100',), 'None', '')
- criu: 3 x ('dead', ('traps: llm[1464845] trap invalid opcode ip:7fc311f4df96 sp:7ffdfe5a50b8 error:0 in libggml-cpu-icelake.so[aef9',), 'None', '')
- criu: 3 x ('dead', (), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1087695] trap invalid opcode ip:7f01cef98694 sp:7ffd904c4bd8 error:0 in libc.so.6[198694,7f0',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1326097] trap invalid opcode ip:7f3ac6ba164d sp:7ffd083069a8 error:0 in libc.so.6[1a164d,7f3',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 470234 | 30.03 |  |
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 522391 | 30.03 |  |
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+soft | identical | 129 | 30.01 |  |
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+trap | identical | 519382 | 30.01 |  |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 520012 | 30.01 |  |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 523300 | 30.03 |  |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 524963 | 30.03 |  |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 517404 | 30.03 |  |
| ffmpeg_av1 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2930 | 30.0 |  |
| ffmpeg_av1 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3058 | 30.0 |  |
| ffmpeg_av1 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 6 | 30.0 |  |
| ffmpeg_av1 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 117 | 30.0 |  |
| ffmpeg_av1 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2929 | 30.0 |  |
| ffmpeg_av1 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3077 | 30.0 |  |
| ffmpeg_av1 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2940 | 30.0 |  |
| ffmpeg_av1 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3069 | 30.0 |  |
| go_hash | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| go_hash | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 133886 | 30.0 |  |
| go_hash | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 134003 | 30.0 |  |
| go_hash | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 256 | 30.0 |  |
| go_hash | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 129998 | 30.01 |  |
| go_hash | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| go_hash | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 130421 | 30.01 |  |
| go_hash | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 134172 | 30.0 |  |
| go_hash | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| go_hash | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 133499 | 30.0 |  |
| go_hash | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 133831 | 30.0 |  |
| gzip | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6895 | 30.0 |  |
| gzip | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6884 | 30.0 |  |
| gzip | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 5060 | 30.0 |  |
| gzip | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 6900 | 30.0 |  |
| gzip | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| gzip | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6800 | 30.0 |  |
| gzip | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6905 | 30.0 |  |
| gzip | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6899 | 30.0 |  |
| gzip | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6910 | 30.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 36863 | 30.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 37591 | 30.01 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 30.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 37630 | 30.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 37954 | 30.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 37905 | 30.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 38011 | 30.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 37876 | 30.0 |  |
| java | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | criu | restore_failed | 0 | 0 |  |
| java | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 43705 | 30.0 |  |
| java | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 42074 | 30.0 |  |
| java | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+soft | identical | 152 | 30.0 |  |
| java | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+trap | identical | 43618 | 30.0 |  |
| java | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 43911 | 30.0 |  |
| java | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 44114 | 30.01 |  |
| java | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 43849 | 30.0 |  |
| java | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 44021 | 30.0 |  |
| llama | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 69 | 30.0 |  |
| llama | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 69 | 30.0 |  |
| llama | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | harness_error | 0 | 0 |  |
| llama | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 26 | 30.0 |  |
| llama | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 68 | 30.0 |  |
| llama | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 67 | 30.0 |  |
| llama | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 68 | 30.0 |  |
| llama | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 68 | 30.0 |  |
| llama_avx512 | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 68 | 30.0 |  |
| llama_avx512 | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 69 | 30.0 |  |
| llama_avx512 | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | harness_error | 0 | 0 |  |
| llama_avx512 | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 26 | 30.01 |  |
| llama_avx512 | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 69 | 30.0 |  |
| llama_avx512 | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 69 | 30.0 |  |
| llama_avx512 | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 68 | 30.0 |  |
| llama_avx512 | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 68 | 30.0 |  |
| node_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 101663 | 30.0 |  |
| node_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 101558 | 30.0 |  |
| node_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 457 | 30.0 |  |
| node_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 101708 | 30.0 |  |
| node_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 101398 | 30.01 |  |
| node_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 101998 | 30.0 |  |
| node_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 101639 | 30.01 |  |
| node_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 102406 | 30.01 |  |
| np_blas | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15311 | 30.0 |  |
| np_blas | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15448 | 30.0 |  |
| np_blas | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 6 | 30.0 |  |
| np_blas | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 15395 | 30.0 |  |
| np_blas | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15416 | 30.01 |  |
| np_blas | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15537 | 30.0 |  |
| np_blas | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15395 | 30.0 |  |
| np_blas | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15363 | 30.0 |  |
| np_blas_mt | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 383 | 30.0 |  |
| np_blas_mt | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 395 | 30.0 |  |
| np_blas_mt | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+soft | harness_error | 0 | 0 |  |
| np_blas_mt | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+trap | identical | 392 | 30.0 |  |
| np_blas_mt | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 370 | 30.0 |  |
| np_blas_mt | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 372 | 30.0 |  |
| np_blas_mt | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 369 | 30.0 |  |
| np_blas_mt | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 380 | 30.01 |  |
| np_sort | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4524 | 30.01 |  |
| np_sort | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 4560 | 30.0 |  |
| np_sort | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | harness_error | 0 | 0 |  |
| np_sort | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 1216 | 30.0 |  |
| np_sort | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4478 | 30.0 |  |
| np_sort | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 4592 | 30.0 |  |
| np_sort | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4518 | 30.0 |  |
| np_sort | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 4599 | 30.0 |  |
| np_ufunc | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7485 | 30.0 |  |
| np_ufunc | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7487 | 30.0 |  |
| np_ufunc | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | different | 2 | 30.0 |  |
| np_ufunc | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 223 | 30.0 |  |
| np_ufunc | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7563 | 30.0 |  |
| np_ufunc | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7552 | 30.0 |  |
| np_ufunc | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7542 | 30.0 |  |
| np_ufunc | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7545 | 30.0 |  |
| openssl | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13842 | 30.0 |  |
| openssl | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13923 | 30.0 |  |
| openssl | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | harness_error | 0 | 0 |  |
| openssl | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 13858 | 30.0 |  |
| openssl | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13834 | 30.0 |  |
| openssl | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13930 | 30.0 |  |
| openssl | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13885 | 30.0 |  |
| openssl | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 14008 | 30.01 |  |
| perl_text | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 168902 | 30.0 |  |
| perl_text | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 169264 | 30.0 |  |
| perl_text | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 18311 | 30.0 |  |
| perl_text | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 169204 | 30.01 |  |
| perl_text | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| perl_text | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 168634 | 30.0 |  |
| perl_text | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 169142 | 30.0 |  |
| perl_text | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 167772 | 30.0 |  |
| perl_text | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 168958 | 30.0 |  |
| py_idle | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| py_idle | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_idle | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+soft | identical | 595 | 30.0 |  |
| py_idle | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+trap | identical | 599 | 30.0 |  |
| py_idle | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.03 | 0.03 |
| py_idle | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 599 | 30.0 |  |
| py_idle | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_idle | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.02 | 0.02 |
| py_idle | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 599 | 30.0 |  |
| py_idle | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_json | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 34611 | 30.0 |  |
| py_json | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 34617 | 30.0 |  |
| py_json | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 51 | 30.0 |  |
| py_json | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 34664 | 30.0 |  |
| py_json | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 34493 | 30.0 |  |
| py_json | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 34679 | 30.0 |  |
| py_json | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 34561 | 30.0 |  |
| py_json | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 34530 | 30.0 |  |
| py_sqlite | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 53104 | 30.0 |  |
| py_sqlite | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 53194 | 30.0 |  |
| py_sqlite | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 171 | 30.0 |  |
| py_sqlite | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 53044 | 30.0 |  |
| py_sqlite | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 52926 | 30.0 |  |
| py_sqlite | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 53021 | 30.0 |  |
| py_sqlite | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 52913 | 30.0 |  |
| py_sqlite | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 53109 | 30.0 |  |
| redis | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 177022 | 30.0 |  |
| redis | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 175828 | 30.01 |  |
| redis | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 371 | 30.0 |  |
| redis | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 176083 | 30.01 |  |
| redis | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 177362 | 30.01 |  |
| redis | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 177212 | 30.0 |  |
| redis | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 176672 | 30.0 |  |
| redis | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 178028 | 30.0 |  |
| regs | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30371 | 30.0 |  |
| regs | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30400 | 30.0 |  |
| regs | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 262 | 30.01 |  |
| regs | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 30338 | 30.0 |  |
| regs | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30422 | 30.0 |  |
| regs | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30409 | 30.0 |  |
| regs | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30441 | 30.0 |  |
| regs | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30414 | 30.0 |  |
| regs_vex | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 26737 | 30.0 |  |
| regs_vex | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 26841 | 30.0 |  |
| regs_vex | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+soft | different | 0 | 30.0 |  |
| regs_vex | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+trap | identical | 26785 | 30.0 |  |
| regs_vex | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 26811 | 30.0 |  |
| regs_vex | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 26856 | 30.0 |  |
| regs_vex | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 26861 | 30.0 |  |
| regs_vex | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 26900 | 30.0 |  |
| sqlite_cli | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| sqlite_cli | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 65132 | 30.03 |  |
| sqlite_cli | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 64726 | 30.03 |  |
| sqlite_cli | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 109 | 30.01 |  |
| sqlite_cli | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 65274 | 30.03 |  |
| sqlite_cli | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 65104 | 30.03 |  |
| sqlite_cli | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 65870 | 30.03 |  |
| sqlite_cli | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 64949 | 30.03 |  |
| sqlite_cli | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 65023 | 30.03 |  |
| throw | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 71740 | 30.0 |  |
| throw | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 71435 | 30.0 |  |
| throw | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 13 | 30.0 |  |
| throw | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 72736 | 30.0 |  |
| throw | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 72769 | 30.0 |  |
| throw | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 73384 | 30.0 |  |
| throw | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 71200 | 30.0 |  |
| throw | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 72794 | 30.0 |  |
| torch_conv | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 922 | 30.0 |  |
| torch_conv | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 948 | 30.0 |  |
| torch_conv | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | harness_error | 0 | 0 |  |
| torch_conv | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 921 | 30.0 |  |
| torch_conv | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 918 | 30.0 |  |
| torch_conv | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 947 | 30.0 |  |
| torch_conv | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 914 | 30.0 |  |
| torch_conv | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 953 | 30.0 |  |
| torch_mlp | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 82563 | 30.01 |  |
| torch_mlp | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 85422 | 30.0 |  |
| torch_mlp | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 176 | 30.0 |  |
| torch_mlp | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 84185 | 30.0 |  |
| torch_mlp | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 83460 | 30.0 |  |
| torch_mlp | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 85131 | 30.0 |  |
| torch_mlp | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 82877 | 30.0 |  |
| torch_mlp | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 84742 | 30.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 1213 | 30.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 1256 | 30.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+soft | harness_error | 0 | 0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+trap | identical | 1085 | 30.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 1227 | 30.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 1288 | 30.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 1243 | 30.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 1269 | 30.0 |  |
| x264 | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3201 | 30.0 |  |
| x264 | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3287 | 30.0 |  |
| x264 | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | harness_error | 0 | 0 |  |
| x264 | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 3232 | 30.01 |  |
| x264 | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3215 | 30.0 |  |
| x264 | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3307 | 30.0 |  |
| x264 | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3215 | 30.0 |  |
| x264 | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3275 | 30.0 |  |
| x265 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1378 | 30.0 |  |
| x265 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1403 | 30.0 |  |
| x265 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | harness_error | 0 | 0 |  |
| x265 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 1378 | 30.0 |  |
| x265 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1368 | 30.0 |  |
| x265 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1407 | 30.0 |  |
| x265 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1370 | 30.0 |  |
| x265 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1403 | 30.0 |  |
| xz | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 10468 | 30.01 |  |
| xz | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10468 | 30.0 |  |
| xz | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 14 | 30.0 |  |
| xz | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 10454 | 30.0 |  |
| xz | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 10422 | 30.0 |  |
| xz | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10449 | 30.0 |  |
| xz | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 10441 | 30.0 |  |
| xz | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10468 | 30.0 |  |
| zstd | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9626 | 30.0 |  |
| zstd | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9662 | 30.0 |  |
| zstd | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 606 | 30.0 |  |
| zstd | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 9608 | 30.0 |  |
| zstd | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9680 | 30.01 |  |
| zstd | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9728 | 30.0 |  |
| zstd | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9635 | 30.0 |  |
| zstd | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9635 | 30.0 |  |
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 1127402 | 30.03 |  |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 1126822 | 30.03 |  |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 1125539 | 30.03 |  |
| ffmpeg_av1 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 15499 | 30.01 |  |
| ffmpeg_av1 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 15473 | 30.0 |  |
| ffmpeg_av1 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 15433 | 30.0 |  |
| go_hash | snap-10 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 158180 | 30.0 |  |
| go_hash | snap-10 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 160170 | 30.01 |  |
| go_hash | snap-10 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 161037 | 30.01 |  |
| gzip | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 9752 | 30.0 |  |
| gzip | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 9689 | 30.0 |  |
| gzip | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 9741 | 30.0 |  |
| in_handler | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 50984 | 30.0 |  |
| in_handler | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 50924 | 30.0 |  |
| in_handler | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 50373 | 30.0 |  |
| java | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 158294 | 30.01 |  |
| java | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 158283 | 30.0 |  |
| java | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 158620 | 30.0 |  |
| llama | snap-1 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 114 | 30.0 |  |
| llama | snap-1 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 110 | 30.0 |  |
| llama | snap-1 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 110 | 30.0 |  |
| llama_avx512 | snap-1 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 106 | 30.0 |  |
| llama_avx512 | snap-1 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 106 | 30.0 |  |
| llama_avx512 | snap-1 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 105 | 30.0 |  |
| node_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 221243 | 30.01 |  |
| node_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 221076 | 30.01 |  |
| node_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 222539 | 30.01 |  |
| np_blas | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 44220 | 30.0 |  |
| np_blas | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 44328 | 30.0 |  |
| np_blas | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 44110 | 30.0 |  |
| np_blas_mt | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 2014 | 30.0 |  |
| np_blas_mt | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 2017 | 30.0 |  |
| np_blas_mt | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 1991 | 30.0 |  |
| np_sort | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 78018 | 30.0 |  |
| np_sort | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 78146 | 30.0 |  |
| np_sort | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 77995 | 30.0 |  |
| np_ufunc | snap-1 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 90924 | 30.0 |  |
| np_ufunc | snap-1 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 90737 | 30.0 |  |
| np_ufunc | snap-1 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 90369 | 30.0 |  |
| openssl | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 57669 | 30.0 |  |
| openssl | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 57820 | 30.0 |  |
| openssl | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 57883 | 30.0 |  |
| perl_text | snap-10 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 458926 | 30.01 |  |
| perl_text | snap-10 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 459063 | 30.0 |  |
| perl_text | snap-10 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 459778 | 30.01 |  |
| py_idle | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 599 | 30.0 |  |
| py_idle | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 599 | 30.0 |  |
| py_idle | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 599 | 30.0 |  |
| py_json | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 110048 | 30.0 |  |
| py_json | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 104178 | 30.0 |  |
| py_json | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 101926 | 30.0 |  |
| py_sqlite | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 172083 | 30.0 |  |
| py_sqlite | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 171927 | 30.0 |  |
| py_sqlite | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 172864 | 30.01 |  |
| redis | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 472217 | 30.01 |  |
| redis | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 440516 | 30.01 |  |
| redis | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 425517 | 30.01 |  |
| regs | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 38260 | 30.0 |  |
| regs | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 38174 | 30.0 |  |
| regs | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 38254 | 30.0 |  |
| regs_vex | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 26513 | 30.0 |  |
| regs_vex | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 26461 | 30.0 |  |
| regs_vex | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 25942 | 30.0 |  |
| sqlite_cli | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 145732 | 30.04 |  |
| sqlite_cli | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 144980 | 30.04 |  |
| sqlite_cli | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 144474 | 30.04 |  |
| throw | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 197179 | 30.01 |  |
| throw | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 193578 | 30.0 |  |
| throw | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 197063 | 30.01 |  |
| torch_conv | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 4637 | 30.0 |  |
| torch_conv | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 4554 | 30.0 |  |
| torch_conv | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 4518 | 30.0 |  |
| torch_mlp | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 178842 | 30.01 |  |
| torch_mlp | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 169506 | 30.01 |  |
| torch_mlp | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 156002 | 30.01 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 30.0 |  |
| torch_tf | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 30.0 |  |
| torch_tf | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 30.0 |  |
| x264 | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 7754 | 30.0 |  |
| x264 | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 7799 | 30.0 |  |
| x264 | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 7641 | 30.0 |  |
| x265 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 4923 | 30.0 |  |
| x265 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 4915 | 30.0 |  |
| x265 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 4817 | 30.0 |  |
| xz | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 18739 | 30.0 |  |
| xz | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 18931 | 30.0 |  |
| xz | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 18855 | 30.0 |  |
| zstd | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 16128 | 30.0 |  |
| zstd | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 15497 | 30.0 |  |
| zstd | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 15146 | 30.0 |  |

</details>

## Not captured, not woken


Machines: Intel(R) Xeon(R) 6975P-C (AVX-512) x5; Intel(R) Xeon(R) 6973P-C (AVX-512) x2; AMD EPYC 9V45 96-Core Processor (AVX-512) x2; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x3; AMD EPYC 9V74 80-Core Processor (AVX-512) x1; AMD EPYC 9V74 80-Core Processor (no AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x4
