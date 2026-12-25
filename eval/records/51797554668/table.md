Tool: 18f6a0c, src/ as in main at 18f6a0c. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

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
| torch_tf | 6 | 2 / 0 of 48 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **0**/1, 1 harness error | **3**/3 |
| torch_conv | 6 | 1 / 0 of 24 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **0**/1, 1 harness error | **3**/3 |
| node_json | 6 | 0 / 1 of 42 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| java | 6 | 1 / 0 of 78 | **0**/3, 3 different | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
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
| All real programs | 0/78 (0-5 %) | 78/78 (95-100 %) | 78/78 (95-100 %) | 26/26 (87-100 %) | 16/26 (43-78 %) | 78/78 (95-100 %) |
| Only snapshots whose control was identical | 0/78 (0-5 %) | 78/78 (95-100 %) | 78/78 (95-100 %) | 26/26 (87-100 %) | 16/26 (43-78 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/19 (0-17 %) | 19/19 (83-100 %) | 19/19 (83-100 %) | 5/5 (57-100 %) | 0/5 (0-43 %) | |
| Constructed programs | 0/12 (0-24 %) | 12/12 (76-100 %) | 12/12 (76-100 %) | 4/4 (51-100 %) | 2/4 (15-85 %) | 12/12 (76-100 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| bash_loop | 430330, 433373 | **0.614** (0.611 to 0.623) | 3 | **14,398** (14,296 to 14,415) | **23,381** (23,121 to 23,436) | 10 | 0 | 0/3 | 0 | yes |
| perl_text | 167727, 168108 | **0.622** (0.617 to 0.627) | 3 | **5,607** (5,586 to 5,625) | **9,008** (8,912 to 9,122) | 1 | 0 | 0/3 | 0 | yes |
| py_idle | 598, 598 | **1.01** (1 to 1.01) | 3 | **20** (19.9 to 20) | **19.9** (19.9 to 19.9) | 1 | 0 | 0/3 | 0 | yes |
| py_json | 32350, 32555 | **0.519** (0.511 to 0.521) | 3 | **1,088** (1,079 to 1,092) | **2,099** (2,096 to 2,111) | 7 | 0 | 0/3 | 0 | yes |
| py_sqlite | 53980, 54006 | **0.433** (0.401 to 0.446) | 3 | **1,832** (1,673 to 1,889) | **4,233** (4,171 to 4,234) | 4 | 0 | 0/3 | 0 | yes |
| np_blas | 15189, 15256 | **0.399** (0.397 to 0.399) | 3 | **513** (513 to 514) | **1,286** (1,285 to 1,297) | 11 | 0 | 0/3 | 0 | no, from line 0 |
| np_blas_mt | 420, 434 | **0.235** (0.233 to 0.237) | 3 | **14.5** (14.5 to 14.7) | **62** (61.7 to 62.2) | 15 | 0 | 0/3 | 0 | no, from line 0 |
| np_sort | 4499, 4514 | **0.158** (0.157 to 0.158) | 3 | **154** (154 to 155) | **979** (974 to 980) | 66 | 0 | 3/3 | 0 | yes |
| np_ufunc | 7555, 7569 | **0.194** (0.193 to 0.197) | 3 | **253** (253 to 254) | **1,312** (1,283 to 1,314) | 23 | 0 | 3/3 | 0 | no, from line 0 |
| torch_mlp | 81977, 82807 | **0.876** (0.875 to 0.881) | 3 | **2,777** (2,753 to 2,778) | **3,153** (3,147 to 3,172) | 8 | 0 | 0/3 | 0 | no, from line 0 |
| torch_tf | 336, 344 | **0.277** (0.271 to 0.3) | 3 | **12** (11.9 to 12.1) | **43.4** (40.4 to 43.9) | 191 | 0 | 3/3 | 0 | no, from line 0 |
| torch_conv | 897, 897 | **0.274** (0.248 to 0.286) | 3 | **30.8** (30.7 to 31.1) | **112** (109 to 124) | 18 | 0 | 0/3 | 0 | no, from line 0 |
| node_json | 101545, 101651 | **0.621** (0.62 to 0.627) | 3 | **3,436** (3,418 to 3,443) | **5,514** (5,489 to 5,537) | 8 | 0 | 0/3 | 0 | yes |
| java | 69420, 69899 | **0.537** (0.534 to 0.54) | 3 | **2,348** (2,341 to 2,357) | **4,370** (4,365 to 4,382) | 51 | 0 | 1/3 | 0 | yes |
| redis | 166390, 172005 | **0.663** (0.638 to 0.689) | 3 | **5,767** (5,526 to 5,788) | **8,659** (8,375 to 8,728) | 16 | 0 | 0/3 | 0 | yes |
| sqlite_cli | 64959, 65901 | **0.665** (0.662 to 0.671) | 3 | **2,206** (2,160 to 2,229) | **3,318** (3,220 to 3,366) | 12 | 0 | 0/3 | 0 | yes |
| gzip | 6790, 6795 | **0.992** (0.982 to 1) | 3 | **227** (226 to 228) | **229** (227 to 230) | 7 | 0 | 0/3 | 0 | yes |
| zstd | 9527, 9632 | **1** (0.968 to 1.01) | 3 | **319** (317 to 323) | **319** (318 to 328) | 19 | 0 | 0/3 | 0 | yes |
| xz | 10413, 10437 | **0.787** (0.775 to 0.79) | 3 | **350** (345 to 352) | **445** (445 to 445) | 11 | 0 | 0/3 | 0 | yes |
| openssl | 13726, 13754 | **0.469** (0.468 to 0.473) | 3 | **463** (462 to 465) | **986** (982 to 989) | 49 | 0 | 3/3 | 0 | yes |
| x264 | 3231, 3254 | **0.542** (0.526 to 0.548) | 3 | **112** (109 to 112) | **207** (205 to 207) | 85 | 0 | 0/3 | 0 | yes |
| x265 | 1352, 1356 | **0.399** (0.396 to 0.4) | 3 | **46.1** (46.1 to 46.5) | **116** (115 to 117) | 113 | 0 | 2/3 | 0 | no, from line 0 |
| ffmpeg_av1 | 2974, 2996 | **0.233** (0.232 to 0.234) | 3 | **102** (102 to 103) | **440** (440 to 442) | 288 | 0 | 3/3 | 0 | yes |
| llama | 69, 69 | **0.418** (0.4 to 0.432) | 3 | **2.3** (2.2 to 2.3) | **5.5** (5.33 to 5.5) | 58 | 0 | 0/3 | 0 | no, from line 0 |
| llama_avx512 | 66, 66 | **0.435** (0.42 to 0.485) | 3 | **2.1** (2.1 to 2.1) | **4.83** (4.33 to 5) | 58 | 0 | 0/3 | 0 | no, from line 0 |
| go_hash | 134324, 134690 | **0.982** (0.974 to 0.986) | 3 | **4,493** (4,468 to 4,522) | **4,585** (4,574 to 4,586) | 13 | 0 | 3/3 | 0 | yes |
| regs | 30272, 30286 | - | 0 | - | - | 2 | 0 | 0/3 | 0 | - |
| regs_vex | 30311, 30356 | - | 0 | - | - | 2 | 0 | 0/3 | 0 | - |
| in_handler | 37883, 37951 | - | 0 | - | - | 3 | 0 | 3/3 | 0 | - |
| throw | 69553, 73021 | **0.401** (0.373 to 0.406) | 3 | **2,425** (2,299 to 2,446) | **6,046** (6,028 to 6,155) | 14 | 0 | 0/3 | 0 | yes |

Geometric mean of the medians of 26 real programs: **0.49**, on AMD EPYC 7763 64-Core Processor. 

### Second wakes

The same snapshot again, with the translations of the first wake beside it.

| Program | Wakes | Outcome | Lines checked (fewest) | Traps, first wake | Traps, second wake | Speed, second divided by first |
|---|---:|---|---:|---:|---:|---:|
| bash_loop | 3 | **3**/3 | 429991 | **10** (10 to 11) | **0** (0 to 0) | **0.999** (0.994 to 1) |
| perl_text | 3 | **3**/3 | 167179 | **1** (1 to 1) | **0** (0 to 0) | **0.998** (0.994 to 1) |
| py_idle | 3 | **3**/3 | 599 | **1** (1 to 1) | **0** (0 to 0) | **1** (0.995 to 1.01) |
| py_json | 3 | **3**/3 | 32097 | **7** (7 to 7) | **0** (0 to 0) | **0.996** (0.994 to 1) |
| py_sqlite | 3 | **3**/3 | 54206 | **4** (4 to 4) | **0** (0 to 0) | **1.01** (0.998 to 1.02) |
| np_blas | 3 | **3**/3 | 15393 | **11** (11 to 11) | **0** (0 to 0) | **1** (1 to 1) |
| np_blas_mt | 3 | **3**/3 | 436 | **15** (14 to 21) | **1** (0 to 1) | **0.993** (0.986 to 1.01) |
| np_sort | 3 | **3**/3 | 4564 | **66** (63 to 69) | **0** (0 to 0) | **0.999** (0.992 to 1) |
| np_ufunc | 3 | **3**/3 | 7594 | **23** (23 to 23) | **0** (0 to 0) | **1.01** (1 to 1.01) |
| torch_mlp | 3 | **3**/3 | 83286 | **8** (8 to 8) | **0** (0 to 0) | **1.01** (1.01 to 1.02) |
| torch_tf | 3 | **3**/3 | 347 | **191** (159 to 193) | **0** (0 to 0) | **0.983** (0.975 to 1) |
| torch_conv | 3 | **3**/3 | 920 | **18** (18 to 18) | **0** (0 to 0) | **1** (0.99 to 1.01) |
| node_json | 3 | **3**/3 | 101663 | **8** (8 to 8) | **0** (0 to 0) | **0.995** (0.994 to 0.995) |
| java | 3 | **3**/3 | 70376 | **51** (51 to 60) | **0** (0 to 0) | **1** (0.997 to 1.01) |
| redis | 3 | **3**/3 | 171415 | **16** (16 to 16) | **0** (0 to 0) | **0.996** (0.987 to 1.05) |
| sqlite_cli | 3 | **3**/3 | 65259 | **12** (12 to 12) | **0** (0 to 0) | **0.995** (0.982 to 1.01) |
| gzip | 3 | **3**/3 | 6800 | **7** (7 to 7) | **0** (0 to 0) | **1** (1 to 1.01) |
| zstd | 3 | **3**/3 | 9545 | **19** (15 to 20) | **0** (0 to 0) | **1** (0.999 to 1.01) |
| xz | 3 | **3**/3 | 10485 | **11** (10 to 11) | **0** (0 to 0) | **1** (1 to 1.02) |
| openssl | 3 | **3**/3 | 13861 | **49** (49 to 50) | **0** (0 to 0) | **0.998** (0.995 to 0.999) |
| x264 | 3 | **3**/3 | 3312 | **85** (81 to 86) | **0** (0 to 0) | **0.995** (0.984 to 1.02) |
| x265 | 3 | **3**/3 | 1368 | **113** (111 to 125) | **0** (0 to 0) | **1** (0.979 to 1.01) |
| ffmpeg_av1 | 3 | **3**/3 | 3052 | **288** (269 to 290) | **0** (0 to 0) | **1** (0.99 to 1.01) |
| llama | 3 | **3**/3 | 68 | **58** (56 to 58) | **0** (0 to 0) | **0.957** (0.957 to 1.05) |
| llama_avx512 | 3 | **3**/3 | 66 | **58** (58 to 59) | **0** (0 to 0) | **1** (1 to 1.05) |
| go_hash | 3 | **3**/3 | 134729 | **13** (13 to 15) | **0** (0 to 0) | **1** (0.997 to 1.01) |
| regs | 3 | **3**/3 | 30233 | **2** (2 to 2) | **0** (0 to 0) | **0.997** (0.997 to 0.999) |
| regs_vex | 3 | **3**/3 | 30357 | **2** (2 to 2) | **0** (0 to 0) | **1** (0.998 to 1) |
| in_handler | 3 | **3**/3 | 38024 | **3** (3 to 3) | **0** (0 to 0) | **1** (0.998 to 1) |
| throw | 3 | **3**/3 | 73285 | **14** (10 to 15) | **0** (0 to 0) | **1.01** (0.998 to 1.07) |

### Cold start

Seconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. "Woken again": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).

| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |
|---|---:|---:|---:|---:|---:|---:|---:|
| bash_loop | 3 | **0.08** (0.075 to 0.081) | **0.054** (0.054 to 0.054) | **0.005** (0.005 to 0.005) | **0.08** (0.075 to 0.081) | **0.054** (0.054 to 0.054) | **0.005** (0.005 to 0.005) |
| perl_text | 3 | **0.059** (0.054 to 0.065) | **0.055** (0.054 to 0.064) | **0.005** (0.005 to 0.005) | **0.059** (0.054 to 0.065) | **0.055** (0.054 to 0.064) | **0.005** (0.005 to 0.005) |
| py_idle | 3 | **0.126** (0.121 to 0.128) | **0.064** (0.064 to 0.07) | **0.015** (0.015 to 0.015) | **0.126** (0.121 to 0.128) | **0.064** (0.064 to 0.07) | **0.015** (0.015 to 0.015) |
| py_json | 3 | **0.131** (0.131 to 0.136) | **0.069** (0.064 to 0.07) | **0.02** (0.02 to 0.02) | **0.131** (0.131 to 0.136) | **0.069** (0.064 to 0.07) | **0.02** (0.02 to 0.02) |
| py_sqlite | 3 | **0.142** (0.136 to 0.142) | **0.064** (0.064 to 0.066) | **0.02** (0.02 to 0.02) | **0.142** (0.142 to 0.676) | **0.066** (0.064 to 0.63) | **0.02** (0.02 to 0.02) |
| np_blas | 3 | **0.241** (0.24 to 0.267) | **0.101** (0.101 to 0.103) | **0.082** (0.082 to 0.087) | **0.241** (0.24 to 0.267) | **0.101** (0.101 to 0.103) | **0.082** (0.082 to 0.087) |
| np_blas_mt | 3 | **0.218** (0.207 to 0.248) | **0.126** (0.126 to 0.162) | **0.127** (0.123 to 0.127) | **0.218** (0.207 to 0.248) | **0.126** (0.126 to 0.162) | **0.127** (0.123 to 0.127) |
| np_sort | 3 | **0.364** (0.358 to 0.369) | **0.152** (0.148 to 0.152) | **0.082** (0.082 to 0.082) | **0.595** (0.587 to 0.595) | **0.152** (0.148 to 0.152) | **0.082** (0.082 to 0.082) |
| np_ufunc | 3 | **0.122** (0.106 to 0.203) | **0.102** (0.095 to 0.105) | **0.076** (0.076 to 0.076) | **0.198** (0.122 to 0.203) | **0.102** (0.095 to 0.105) | **0.076** (0.076 to 0.076) |
| torch_mlp | 3 | **0.324** (0.308 to 0.329) | **0.165** (0.156 to 0.165) | **1.05** (1.05 to 1.09) | **0.324** (0.308 to 0.329) | **0.165** (0.156 to 0.165) | **1.05** (1.05 to 1.09) |
| torch_tf | 3 | **1.67** (1.49 to 1.7) | **0.408** (0.372 to 0.534) | **4.35** (4.3 to 4.42) | **1.7** (1.67 to 1.75) | **0.408** (0.372 to 0.534) | **4.35** (4.3 to 4.42) |
| torch_conv | 3 | **1.01** (0.989 to 1.1) | **0.222** (0.212 to 0.228) | **1.19** (1.18 to 1.2) | **1.01** (0.989 to 1.1) | **0.222** (0.212 to 0.228) | **1.19** (1.18 to 1.2) |
| node_json | 3 | **0.209** (0.197 to 0.223) | **0.085** (0.085 to 0.106) | **0.025** (0.025 to 0.025) | **0.209** (0.197 to 0.223) | **0.085** (0.085 to 0.106) | **0.025** (0.025 to 0.025) |
| java | 3 | **0.345** (0.259 to 0.354) | **0.186** (0.186 to 0.192) | **0.114** (0.114 to 0.119) | **0.345** (0.342 to 0.354) | **0.186** (0.186 to 0.192) | **0.383** (0.36 to 0.398) |
| redis | 3 | **0.131** (0.131 to 0.133) | **0.1** (0.1 to 0.1) | **0.127** (0.127 to 0.127) | **0.131** (0.131 to 0.133) | **0.1** (0.1 to 0.1) | **0.127** (0.127 to 0.482) |
| sqlite_cli | 3 | **0.116** (0.111 to 0.121) | **0.082** (0.075 to 0.087) | **0.015** (0.015 to 0.015) | **0.116** (0.111 to 0.121) | **0.082** (0.075 to 0.087) | **0.015** (0.015 to 0.015) |
| gzip | 3 | **0.147** (0.121 to 0.168) | **0.106** (0.101 to 0.116) | **0.071** (0.066 to 0.072) | **0.147** (0.121 to 0.168) | **0.106** (0.101 to 0.116) | **0.071** (0.066 to 0.072) |
| zstd | 3 | **0.176** (0.174 to 0.181) | **0.127** (0.125 to 0.131) | **0.062** (0.061 to 0.072) | **0.176** (0.174 to 0.181) | **0.127** (0.125 to 0.131) | **0.062** (0.061 to 0.072) |
| xz | 3 | **0.265** (0.236 to 0.269) | **0.112** (0.105 to 0.126) | **0.112** (0.112 to 0.113) | **0.265** (0.236 to 0.269) | **0.112** (0.105 to 0.126) | **0.112** (0.112 to 0.113) |
| openssl | 3 | **0.097** (0.095 to 0.112) | **0.09** (0.08 to 0.09) | **0.005** (0.005 to 0.005) | **0.22** (0.218 to 0.225) | **0.09** (0.08 to 0.09) | **0.005** (0.005 to 0.005) |
| x264 | 3 | **0.865** (0.811 to 0.884) | **0.228** (0.223 to 0.234) | **0.188** (0.184 to 0.189) | **0.865** (0.811 to 0.884) | **0.228** (0.223 to 0.234) | **0.188** (0.184 to 0.189) |
| x265 | 3 | **0.947** (0.75 to 1) | **0.29** (0.24 to 0.357) | **0.231** (0.225 to 0.234) | **0.947** (0.75 to 1) | **0.357** (0.24 to 0.519) | **0.231** (0.225 to 0.234) |
| ffmpeg_av1 | 3 | **0.24** (0.229 to 0.25) | **0.245** (0.242 to 0.246) | **0.061** (0.056 to 0.061) | **1.03** (0.991 to 1.15) | **0.245** (0.242 to 0.246) | **0.061** (0.056 to 0.061) |
| llama | 3 | **0.218** (0.203 to 0.321) | **0.151** (0.136 to 0.266) | **0.275** (0.275 to 0.28) | **0.218** (0.203 to 0.321) | **0.151** (0.136 to 0.266) | **0.275** (0.275 to 0.28) |
| llama_avx512 | 3 | **0.272** (0.21 to 0.445) | **0.205** (0.142 to 0.367) | **0.308** (0.303 to 0.324) | **0.272** (0.21 to 0.445) | **0.205** (0.142 to 0.367) | **0.308** (0.303 to 0.324) |
| go_hash | 3 | **0.064** (0.064 to 0.07) | **0.069** (0.066 to 0.075) | **0.005** (0.005 to 0.005) | **0.064** (0.064 to 0.07) | **0.069** (0.066 to 0.075) | **0.005** (0.005 to 0.005) |
| throw | 3 | **0.102** (0.101 to 0.102) | **0.061** (0.059 to 0.064) | **0.005** (0.005 to 0.005) | **0.102** (0.101 to 0.102) | **0.061** (0.059 to 0.064) | **0.005** (0.005 to 0.005) |

### What translation and running the model inside the program contribute

Speed against the same fresh starts. trap: the software model stays outside the program. soft: nothing is translated.

| Program | transplant | trap | soft |
|---|---:|---:|---:|
| bash_loop | **0.614** (0.611 to 0.623) | **0.614** (0.614 to 0.614) | **0.000192** (0.000192 to 0.000192) |
| perl_text | **0.622** (0.617 to 0.627) | **0.631** (0.631 to 0.631) | **0.0581** (0.0581 to 0.0581) |
| py_idle | **1.01** (1 to 1.01) | **1** (1 to 1) | **0.996** (0.996 to 0.996) |
| py_json | **0.519** (0.511 to 0.521) | **0.52** (0.52 to 0.52) | **0.000907** (0.000907 to 0.000907) |
| py_sqlite | **0.433** (0.401 to 0.446) | **0.401** (0.401 to 0.401) | **0.00321** (0.00321 to 0.00321) |
| np_blas | **0.399** (0.397 to 0.399) | **0.4** (0.4 to 0.4) | **0.000156** (0.000156 to 0.000156) |
| np_blas_mt | **0.235** (0.233 to 0.237) | **0.235** (0.235 to 0.235) | - |
| np_sort | **0.158** (0.157 to 0.158) | **0.0419** (0.0419 to 0.0419) | - |
| np_ufunc | **0.194** (0.193 to 0.197) | **0.00593** (0.00593 to 0.00593) | - |
| torch_mlp | **0.876** (0.875 to 0.881) | **0.891** (0.891 to 0.891) | **0.00187** (0.00187 to 0.00187) |
| torch_tf | **0.277** (0.271 to 0.3) | **0.0159** (0.0159 to 0.0159) | - |
| torch_conv | **0.274** (0.248 to 0.286) | **0.274** (0.274 to 0.274) | - |
| node_json | **0.621** (0.62 to 0.627) | **0.62** (0.62 to 0.62) | **0.00255** (0.00255 to 0.00255) |
| java | **0.537** (0.534 to 0.54) | **0.541** (0.541 to 0.541) | **0.00115** (0.00115 to 0.00115) |
| redis | **0.663** (0.638 to 0.689) | **0.64** (0.64 to 0.64) | **0.00162** (0.00162 to 0.00162) |
| sqlite_cli | **0.665** (0.662 to 0.671) | **0.649** (0.649 to 0.649) | **0.00104** (0.00104 to 0.00104) |
| gzip | **0.992** (0.982 to 1) | **0.996** (0.996 to 0.996) | **0.735** (0.735 to 0.735) |
| zstd | **1** (0.968 to 1.01) | **1.01** (1.01 to 1.01) | **0.0626** (0.0626 to 0.0626) |
| xz | **0.787** (0.775 to 0.79) | **0.787** (0.787 to 0.787) | **0** (0 to 0) |
| openssl | **0.469** (0.468 to 0.473) | **0.466** (0.466 to 0.466) | - |
| x264 | **0.542** (0.526 to 0.548) | **0.538** (0.538 to 0.538) | - |
| x265 | **0.399** (0.396 to 0.4) | **0.399** (0.399 to 0.399) | - |
| ffmpeg_av1 | **0.233** (0.232 to 0.234) | **0.00727** (0.00727 to 0.00727) | **0** (0 to 0) |
| llama | **0.418** (0.4 to 0.432) | **0.169** (0.169 to 0.169) | - |
| llama_avx512 | **0.435** (0.42 to 0.485) | **0.185** (0.185 to 0.185) | - |
| go_hash | **0.982** (0.974 to 0.986) | **0.954** (0.954 to 0.954) | **0.00188** (0.00188 to 0.00188) |
| throw | **0.401** (0.373 to 0.406) | **0.384** (0.384 to 0.384) | **8.12e-05** (8.12e-05 to 8.12e-05) |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| bash_loop | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 371193 |
| bash_loop | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 707143 |
| ffmpeg_av1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 7487 |
| ffmpeg_av1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 8581 |
| go_hash | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 73270 |
| go_hash | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 94468 |
| gzip | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 3622 |
| gzip | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 3150 |
| java | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 85202 |
| java | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 127527 |
| llama | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| llama | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 93 |
| llama_avx512 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| llama_avx512 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 98 |
| node_json | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 86821 |
| node_json | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 158569 |
| np_blas | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 28942 |
| np_blas_mt | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas_mt | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 1052 |
| np_sort | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 15523 |
| np_sort | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 27986 |
| np_ufunc | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_ufunc | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 34287 |
| openssl | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 15741 |
| openssl | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 38183 |
| perl_text | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 149655 |
| perl_text | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 203827 |
| py_idle | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 319 |
| py_idle | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 1/1 | 320 |
| py_json | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 33511 |
| py_json | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 39415 |
| py_sqlite | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 67966 |
| py_sqlite | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 94728 |
| redis | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 130739 |
| redis | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 279350 |
| sqlite_cli | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 52365 |
| sqlite_cli | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 101256 |
| throw | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 90224 |
| throw | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 117541 |
| torch_conv | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_conv | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 1/1 | 2613 |
| torch_mlp | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_mlp | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/1, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 0/1, first difference at line 0 | 0 |
| x264 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 3440 |
| x264 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 5488 |
| x265 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| x265 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 0/1, first difference at line 0 | 0 |
| xz | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 7056 |
| xz | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 1/1 | 9816 |
| zstd | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 5105 |
| zstd | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 5800 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| in_handler | Intel | AMD, no AVX-512 | 5 | **0** (0 to 0) | **0** (0 to 0) | **8** (8 to 9) | - | 0 |
| java | Intel | AMD, no AVX-512 | 5 | **161** (161 to 161) | **0** (0 to 0) | **61** (60 to 63) | - | 0 |
| node_json | Intel | AMD, no AVX-512 | 5 | **39** (39 to 39) | **0** (0 to 0) | **98** (97 to 99) | - | 0 |
| np_blas | Intel | AMD, no AVX-512 | 5 | **39** (39 to 39) | **0** (0 to 0) | **146** (144 to 147) | - | 0 |
| openssl | Intel | AMD, no AVX-512 | 4 | **0** (0 to 0) | **0** (0 to 0) | **22.5** (22 to 23) | - | 0 |
| py_idle | Intel | AMD, no AVX-512 | 5 | **39** (39 to 39) | **0** (0 to 0) | **54** (52 to 56) | - | 0 |
| py_json | Intel | AMD, no AVX-512 | 5 | **39** (39 to 39) | **0** (0 to 0) | **50** (50 to 52) | - | 0 |
| py_sqlite | Intel | AMD, no AVX-512 | 5 | **39** (39 to 39) | **0** (0 to 0) | **59** (58 to 61) | - | 0 |
| regs | Intel | AMD, no AVX-512 | 5 | **0** (0 to 0) | **0** (0 to 0) | **8** (8 to 9) | - | 0 |
| regs_vex | Intel | AMD, no AVX-512 | 5 | **0** (0 to 0) | **0** (0 to 0) | **8** (8 to 8) | - | 0 |
| throw | Intel | AMD, no AVX-512 | 5 | **39** (39 to 39) | **0** (0 to 0) | **21** (21 to 22) | - | 0 |
| torch_conv | Intel | AMD, no AVX-512 | 4 | **946** (946 to 946) | **0** (0 to 0) | **629** (622 to 732) | - | 0 |
| torch_tf | Intel | AMD, no AVX-512 | 4 | **946** (946 to 946) | **0** (0 to 0) | **651** (644 to 665) | - | 0 |
| x264 | Intel | AMD, no AVX-512 | 4 | **151** (151 to 151) | **0** (0 to 0) | **508** (507 to 513) | - | 0 |
| x265 | Intel | AMD, no AVX-512 | 4 | **117** (117 to 117) | **0** (0 to 0) | **256** (249 to 269) | - | 0 |
| xz | Intel | AMD, no AVX-512 | 5 | **78** (78 to 78) | **0** (0 to 0) | **121** (119 to 122) | - | 0 |

## Failures of transplant (first and second wakes): none



## Failures of the control with the software model outside the program (`transplant+trap`): none



## Failures of the software-only control (`transplant+soft`), which is not the normal mode: 12

- `transplant+soft`: **in_handler** `snap-7/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-10`): stalled (fewer than 3 lines), 0 good lines; first bad: null; stats {"traps": 527379, "executed": 3777462, "cleared": 24672, "ambiguous": 8252944, "rewound": 0} tool: `'movq_kr_km64\n        7196 VEX_Kmovq_m64_kr\n        2056 EVEX_Vpcmpub_kr_k1_ymm_ymmm256_imm8\n         131 EVEX_Vpbroadcastb_ymm_k1z_r32\n         128 EVEX_Vpminub_ymm_k1z_ymm_ymmm256\n         128 EVEX_Vptestnmb_kr_k1_ymm_ymmm256\n           3 EVEX_Vmovdqu8_ymmm256_k1z_ymm\n           3 VEX_Kmovd_kr_r32\n'` stderr: `''`
- `transplant+soft`: **llama** `snap-9/llama/0`, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-10`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined") tool: `''` stderr: `''`
- `transplant+soft`: **np_blas_mt** `snap-9/np_blas_mt/0`, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-10`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined") tool: `''` stderr: `''`
- `transplant+soft`: **np_ufunc** `snap-10/np_ufunc/0`, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-10`): wrong line, 9 good lines; first bad: {"line": 9, "got": "10999 1ebed8976da98afd", "want": "10999 b1c527ef399dd42e"}; stats {"traps": 432297, "executed": 4201245, "cleared": 142345, "ambiguous": 5155247, "rewound": 0} tool: `'mmm512_k1z_zmm\n        5911 EVEX_Vmovaps_zmmm512_k1z_zmm\n        5888 EVEX_Vcvtps2dq_zmm_k1z_zmmm512b32_er\n        5888 EVEX_Vfpclassps_kr_k1_zmmm512b32_imm8\n        5888 EVEX_Vmovdqu32_zmmm512_k1z_zmm\n        5888 EVEX_Vmulps_zmm_k1z_zmm_zmmm512b32_er\n        5888 EVEX_Vorps_zmm_k1z_zmm_zmmm512b32\n'` stderr: `''`
- `transplant+soft`: **regs_vex** `snap-6/regs_vex/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-10`): wrong line, 0 good lines; first bad: {"line": 0, "got": "3635 6836d567f9caa41e", "want": "3635 6f60568827a6b668"}; stats {"traps": 533690, "executed": 3746254, "cleared": 4240, "ambiguous": 8508848, "rewound": 0} tool: `'b_ymm_k1z_r32\n         795 EVEX_Vpminub_ymm_k1z_ymm_ymmm256\n         795 EVEX_Vptestnmb_kr_k1_ymm_ymmm256\n         795 EVEX_Vpxorq_ymm_k1z_ymm_ymmm256b64\n         795 VEX_Kmovd_r32_kr\n          16 EVEX_Vmovdqu8_zmmm512_k1z_zmm\n          16 EVEX_Vpbroadcastb_zmm_k1z_r32\n          16 VEX_Kmovq_kr_r64\n'` stderr: `''`
- `transplant+soft`: **x264** `snap-7/x264/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-10`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined") tool: `''` stderr: `''`
- `transplant+soft`: **llama_avx512** `snap-10/llama_avx512/0`, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-18`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined") tool: `''` stderr: `''`
- `transplant+soft`: **np_sort** `snap-9/np_sort/0`, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-18`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined") tool: `''` stderr: `''`
- `transplant+soft`: **openssl** `snap-6/openssl/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-18`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined") tool: `''` stderr: `''`
- `transplant+soft`: **torch_conv** `snap-6/torch_conv/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-18`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined") tool: `''` stderr: `''`
- `transplant+soft`: **torch_tf** `snap-4/torch_tf/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-18`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined") tool: `''` stderr: `''`
- `transplant+soft`: **x265** `snap-8/x265/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-18`): our own script failed, 0 good lines; first bad: null; NameError("name 'states' is not defined") tool: `''` stderr: `''`

## Failures of plain CRIU between machines that both have AVX-512: none



## How the other tools failed (most common last words)

- criu: 3 x ('dead', (), 'None', '')
- criu: 3 x ('dead', ('traps: in_handler[1565585] trap invalid opcode ip:55b3716eb5e9 sp:7ffd947d0a68 error:0 in in_handler[15e9,55b3',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1283016] trap invalid opcode ip:7f25141a1e84 sp:7ffd06602d68 error:0 in libc.so.6[1a1e84,7f2',), 'None', '')
- criu: 3 x ('dead', ('traps: regs[1546817] trap invalid opcode ip:558d451db27c sp:7ffdeb0b66e0 error:0 in regs[127c,558d451db000+100',), 'None', '')
- criu: 3 x ('different', (), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1041455] trap invalid opcode ip:7f48623996c4 sp:7ffe9a1e37a8 error:0 in libc.so.6[1996c4,7f4',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| bash_loop | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 430330 | 30.02 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 431402 | 30.02 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 133 | 30.0 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 431169 | 30.02 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 433373 | 30.02 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 429991 | 30.03 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 433619 | 30.03 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 433151 | 30.03 |  |
| ffmpeg_av1 | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 2998 | 30.0 |  |
| ffmpeg_av1 | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3052 | 30.0 |  |
| ffmpeg_av1 | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 12 | 30.0 |  |
| ffmpeg_av1 | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 119 | 30.0 |  |
| ffmpeg_av1 | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 2996 | 30.0 |  |
| ffmpeg_av1 | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3061 | 30.0 |  |
| ffmpeg_av1 | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 2974 | 30.0 |  |
| ffmpeg_av1 | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3079 | 30.0 |  |
| go_hash | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| go_hash | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 134690 | 30.0 |  |
| go_hash | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 135203 | 30.0 |  |
| go_hash | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 259 | 30.0 |  |
| go_hash | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 131332 | 30.0 |  |
| go_hash | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.01 | 0.01 |
| go_hash | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 134324 | 30.0 |  |
| go_hash | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 135253 | 30.0 |  |
| go_hash | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.01 | 0.01 |
| go_hash | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 135046 | 30.0 |  |
| go_hash | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 134729 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6790 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6837 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 5033 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 6821 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6795 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6800 | 30.01 |  |
| gzip | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6815 | 30.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6836 | 30.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 38044 | 30.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 38024 | 30.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 30.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 37955 | 30.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 37951 | 30.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 38052 | 30.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 37883 | 30.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 38106 | 30.0 |  |
| java | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 70053 | 30.0 |  |
| java | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 70393 | 30.0 |  |
| java | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 152 | 30.0 |  |
| java | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 70288 | 30.01 |  |
| java | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 69899 | 30.0 |  |
| java | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 70430 | 30.0 |  |
| java | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 69420 | 30.0 |  |
| java | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 70376 | 30.0 |  |
| llama | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 70 | 30.0 |  |
| llama | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 70 | 30.0 |  |
| llama | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | harness_error | 0 | 0 |  |
| llama | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 27 | 30.0 |  |
| llama | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 69 | 30.0 |  |
| llama | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 70 | 30.0 |  |
| llama | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 69 | 30.0 |  |
| llama | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 68 | 30.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 66 | 30.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 66 | 30.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | harness_error | 0 | 0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 25 | 30.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 66 | 30.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 67 | 30.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 66 | 30.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 66 | 30.0 |  |
| node_json | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 101651 | 30.01 |  |
| node_json | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 102388 | 30.01 |  |
| node_json | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 421 | 30.0 |  |
| node_json | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 102345 | 30.0 |  |
| node_json | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 101545 | 30.0 |  |
| node_json | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 101663 | 30.0 |  |
| node_json | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 102104 | 30.01 |  |
| node_json | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 102689 | 30.0 |  |
| np_blas | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15189 | 30.0 |  |
| np_blas | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15393 | 30.0 |  |
| np_blas | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 6 | 30.0 |  |
| np_blas | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 15316 | 30.0 |  |
| np_blas | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15287 | 30.0 |  |
| np_blas | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15456 | 30.0 |  |
| np_blas | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15256 | 30.0 |  |
| np_blas | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15404 | 30.0 |  |
| np_blas_mt | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 420 | 30.0 |  |
| np_blas_mt | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 438 | 30.0 |  |
| np_blas_mt | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | harness_error | 0 | 0 |  |
| np_blas_mt | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 434 | 30.0 |  |
| np_blas_mt | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 438 | 30.0 |  |
| np_blas_mt | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 436 | 30.0 |  |
| np_blas_mt | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 434 | 30.0 |  |
| np_blas_mt | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 436 | 30.0 |  |
| np_sort | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4499 | 30.0 |  |
| np_sort | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 4564 | 30.0 |  |
| np_sort | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | harness_error | 0 | 0 |  |
| np_sort | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 1194 | 30.0 |  |
| np_sort | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4514 | 30.0 |  |
| np_sort | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 4599 | 30.0 |  |
| np_sort | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4541 | 30.0 |  |
| np_sort | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 4622 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7555 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7625 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | different | 9 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 226 | 30.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7569 | 30.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7641 | 30.01 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7578 | 30.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7594 | 30.0 |  |
| openssl | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13726 | 30.0 |  |
| openssl | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13885 | 30.0 |  |
| openssl | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | harness_error | 0 | 0 |  |
| openssl | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 13669 | 30.0 |  |
| openssl | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13829 | 30.0 |  |
| openssl | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13928 | 30.0 |  |
| openssl | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13754 | 30.0 |  |
| openssl | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13861 | 30.0 |  |
| perl_text | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| perl_text | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 167727 | 30.0 |  |
| perl_text | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 167179 | 30.0 |  |
| perl_text | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 15677 | 30.0 |  |
| perl_text | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 168348 | 30.0 |  |
| perl_text | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 168536 | 30.0 |  |
| perl_text | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 168678 | 30.0 |  |
| perl_text | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| perl_text | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 168108 | 30.0 |  |
| perl_text | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 167859 | 30.0 |  |
| py_idle | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 599 | 30.01 |  |
| py_idle | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 593 | 30.0 |  |
| py_idle | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 598 | 30.0 |  |
| py_idle | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_idle | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| py_idle | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 32555 | 30.0 |  |
| py_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 32690 | 30.0 |  |
| py_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 57 | 30.0 |  |
| py_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 32651 | 30.0 |  |
| py_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 32604 | 30.0 |  |
| py_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 32684 | 30.0 |  |
| py_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 32350 | 30.0 |  |
| py_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 32097 | 30.0 |  |
| py_sqlite | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 53980 | 30.0 |  |
| py_sqlite | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 54206 | 30.0 |  |
| py_sqlite | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 271 | 30.0 |  |
| py_sqlite | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 54162 | 30.0 |  |
| py_sqlite | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 54006 | 30.0 |  |
| py_sqlite | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 54530 | 30.0 |  |
| py_sqlite | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 54143 | 30.0 |  |
| py_sqlite | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 54222 | 30.0 |  |
| redis | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 173377 | 30.0 |  |
| redis | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 171415 | 30.0 |  |
| redis | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 423 | 30.0 |  |
| redis | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 168608 | 30.0 |  |
| redis | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 172005 | 30.01 |  |
| redis | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 171904 | 30.0 |  |
| redis | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 166390 | 30.0 |  |
| redis | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 172012 | 30.01 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30286 | 30.01 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30307 | 30.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 258 | 30.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 30434 | 30.0 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30272 | 30.0 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30233 | 30.0 |  |
| regs | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30317 | 30.0 |  |
| regs | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30383 | 30.0 |  |
| regs_vex | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30373 | 30.0 |  |
| regs_vex | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30370 | 30.0 |  |
| regs_vex | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | different | 0 | 30.0 |  |
| regs_vex | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 30393 | 30.0 |  |
| regs_vex | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30311 | 30.0 |  |
| regs_vex | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30435 | 30.0 |  |
| regs_vex | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30356 | 30.0 |  |
| regs_vex | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30357 | 30.0 |  |
| sqlite_cli | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| sqlite_cli | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 65997 | 30.03 |  |
| sqlite_cli | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 66399 | 30.03 |  |
| sqlite_cli | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 107 | 30.0 |  |
| sqlite_cli | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 65501 | 30.02 |  |
| sqlite_cli | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 65901 | 30.04 |  |
| sqlite_cli | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 65297 | 30.03 |  |
| sqlite_cli | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 64959 | 30.03 |  |
| sqlite_cli | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 65259 | 30.03 |  |
| throw | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 69553 | 30.0 |  |
| throw | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 73380 | 30.0 |  |
| throw | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 13 | 30.0 |  |
| throw | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 70753 | 30.0 |  |
| throw | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 73021 | 30.0 |  |
| throw | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 73285 | 30.0 |  |
| throw | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 73356 | 30.0 |  |
| throw | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 73378 | 30.0 |  |
| torch_conv | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 897 | 30.0 |  |
| torch_conv | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 920 | 30.0 |  |
| torch_conv | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | harness_error | 0 | 0 |  |
| torch_conv | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 891 | 30.0 |  |
| torch_conv | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 897 | 30.01 |  |
| torch_conv | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 929 | 30.0 |  |
| torch_conv | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 904 | 30.0 |  |
| torch_conv | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 934 | 30.0 |  |
| torch_mlp | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 81977 | 30.0 |  |
| torch_mlp | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 83831 | 30.01 |  |
| torch_mlp | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 176 | 30.0 |  |
| torch_mlp | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 83399 | 30.0 |  |
| torch_mlp | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 82807 | 30.0 |  |
| torch_mlp | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 85065 | 30.01 |  |
| torch_mlp | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 82936 | 30.01 |  |
| torch_mlp | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 83286 | 30.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 336 | 30.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 347 | 30.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | harness_error | 0 | 0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 19 | 30.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 346 | 30.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 357 | 30.01 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 344 | 30.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 361 | 30.0 |  |
| x264 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3231 | 30.0 |  |
| x264 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3312 | 30.0 |  |
| x264 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | harness_error | 0 | 0 |  |
| x264 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 3273 | 30.0 |  |
| x264 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3254 | 30.0 |  |
| x264 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3331 | 30.0 |  |
| x264 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3261 | 30.0 |  |
| x264 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3341 | 30.0 |  |
| x265 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1356 | 30.0 |  |
| x265 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1368 | 30.0 |  |
| x265 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | harness_error | 0 | 0 |  |
| x265 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 1356 | 30.0 |  |
| x265 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| x265 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1352 | 30.0 |  |
| x265 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1389 | 30.0 |  |
| x265 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| x265 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1356 | 30.0 |  |
| x265 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1391 | 30.0 |  |
| xz | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10413 | 30.0 |  |
| xz | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10508 | 30.0 |  |
| xz | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 14 | 30.0 |  |
| xz | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 10481 | 30.0 |  |
| xz | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10458 | 30.0 |  |
| xz | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10485 | 30.0 |  |
| xz | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10437 | 30.0 |  |
| xz | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10504 | 30.0 |  |
| zstd | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9632 | 30.0 |  |
| zstd | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9755 | 30.0 |  |
| zstd | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 601 | 30.0 |  |
| zstd | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 9825 | 30.0 |  |
| zstd | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9527 | 30.0 |  |
| zstd | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9591 | 30.0 |  |
| zstd | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9656 | 30.0 |  |
| zstd | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9545 | 30.0 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1312750 | 30.04 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1239602 | 30.04 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1165946 | 30.05 |  |
| ffmpeg_av1 | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 15170 | 30.0 |  |
| ffmpeg_av1 | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 15160 | 30.0 |  |
| ffmpeg_av1 | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 15192 | 30.0 |  |
| go_hash | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 176743 | 30.0 |  |
| go_hash | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 175946 | 30.01 |  |
| go_hash | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 176546 | 30.01 |  |
| gzip | snap-10 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5951 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5919 | 30.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5919 | 30.0 |  |
| in_handler | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 51065 | 30.0 |  |
| in_handler | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 51430 | 30.0 |  |
| in_handler | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 50871 | 30.0 |  |
| java | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 165940 | 30.0 |  |
| java | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 163279 | 30.0 |  |
| java | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 158590 | 30.01 |  |
| llama | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 162 | 30.0 |  |
| llama | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 155 | 30.0 |  |
| llama | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 155 | 30.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 162 | 30.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 161 | 30.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 163 | 30.0 |  |
| node_json | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 299875 | 30.01 |  |
| node_json | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 291623 | 30.01 |  |
| node_json | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 273846 | 30.0 |  |
| np_blas | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 54840 | 30.01 |  |
| np_blas | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 54841 | 30.0 |  |
| np_blas | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 54806 | 30.0 |  |
| np_blas_mt | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 2054 | 30.0 |  |
| np_blas_mt | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 2009 | 30.0 |  |
| np_blas_mt | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 2018 | 30.0 |  |
| np_sort | snap-9 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 25019 | 30.0 |  |
| np_sort | snap-9 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 22834 | 30.0 |  |
| np_sort | snap-9 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 21500 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 65109 | 30.01 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 65577 | 30.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 65225 | 30.01 |  |
| openssl | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 61417 | 30.0 |  |
| openssl | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 59393 | 30.0 |  |
| openssl | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 56711 | 30.01 |  |
| perl_text | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 373192 | 30.01 |  |
| perl_text | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 373691 | 30.0 |  |
| perl_text | snap-11 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 372695 | 30.01 |  |
| py_idle | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 599 | 30.0 |  |
| py_idle | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 599 | 30.0 |  |
| py_idle | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 599 | 30.0 |  |
| py_json | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 72646 | 30.01 |  |
| py_json | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 73129 | 30.0 |  |
| py_json | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 73255 | 30.0 |  |
| py_sqlite | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 179079 | 30.01 |  |
| py_sqlite | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 178871 | 30.0 |  |
| py_sqlite | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 179142 | 30.0 |  |
| redis | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 548254 | 30.01 |  |
| redis | snap-9 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 545263 | 30.0 |  |
| redis | snap-9 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 532189 | 30.01 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 32418 | 30.0 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 32353 | 30.0 |  |
| regs | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 31807 | 30.01 |  |
| regs_vex | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 36070 | 30.0 |  |
| regs_vex | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 36164 | 30.01 |  |
| regs_vex | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 35538 | 30.0 |  |
| sqlite_cli | snap-9 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 189183 | 30.04 |  |
| sqlite_cli | snap-9 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 189463 | 30.04 |  |
| sqlite_cli | snap-9 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 190571 | 30.04 |  |
| throw | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 234519 | 30.01 |  |
| throw | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 233996 | 30.0 |  |
| throw | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 233982 | 30.0 |  |
| torch_conv | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 4282 | 30.0 |  |
| torch_conv | snap-6 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 4254 | 30.0 |  |
| torch_conv | snap-6 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 4250 | 30.0 |  |
| torch_mlp | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 123490 | 30.01 |  |
| torch_mlp | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 125594 | 30.0 |  |
| torch_mlp | snap-11 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 123713 | 30.01 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 2013 | 30.0 |  |
| torch_tf | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1938 | 30.0 |  |
| torch_tf | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1890 | 30.0 |  |
| x264 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 7935 | 30.0 |  |
| x264 | snap-7 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 7763 | 30.0 |  |
| x264 | snap-7 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 7496 | 30.0 |  |
| x265 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 4526 | 30.0 |  |
| x265 | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 4508 | 30.0 |  |
| x265 | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 4512 | 30.0 |  |
| xz | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 18425 | 30.0 |  |
| xz | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 18224 | 30.0 |  |
| xz | snap-4 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 18529 | 30.0 |  |
| zstd | snap-11 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 10797 | 30.0 |  |
| zstd | snap-11 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 10709 | 30.0 |  |
| zstd | snap-11 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 10580 | 30.01 |  |

</details>

## Not captured, not woken


Machines: AMD EPYC 9V45 96-Core Processor (AVX-512) x2; AMD EPYC 9V74 80-Core Processor (AVX-512) x6; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x1; Intel(R) Xeon(R) 6973P-C (AVX-512) x2; Intel(R) Xeon(R) 6975P-C (AVX-512) x2; AMD EPYC 7763 64-Core Processor (no AVX-512) x2
