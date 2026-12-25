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
| java | 6 | 0 / 0 of 78 | **0**/3, 3 different | **3**/3 | **3**/3 | - | - | **0**/3, 3 different |
| redis | 6 | 0 / 0 of 36 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| sqlite_cli | 6 | 0 / 0 of 18 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| gzip | 6 | 0 / 0 of 24 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| zstd | 6 | 0 / 0 of 36 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| xz | 6 | 0 / 0 of 36 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| openssl | 6 | 3 / 0 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| x264 | 6 | 2 / 0 of 54 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| x265 | 6 | 3 / 1 of 72 | **0**/3, 2 dead, 1 restore failed | **3**/3 | **3**/3 | - | - | **3**/3 |
| ffmpeg_av1 | 6 | 0 / 1 of 84 | **0**/3, 2 dead, 1 restore failed | **3**/3 | **3**/3 | - | - | **3**/3 |
| llama | 4 | 2 / 0 of 8 | **0**/1, 1 dead | **0**/1, 1 dead | **0**/1, 1 dead | - | - | **0**/1, 1 dead |
| llama_avx512 | 6 | 3 / 5 of 12 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| go_hash | 6 | 0 / 0 of 39 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |
| regs (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **1**/1 | **3**/3 |
| regs_vex (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **0**/1, 1 different | **3**/3 |
| in_handler (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **1**/3, 2 different |
| throw (constructed) | 6 | 1 / 0 of 8 | **0**/3, 3 dead | **3**/3 | **3**/3 | - | - | **3**/3 |

## Totals

| | criu | transplant | transplant+cached | transplant+trap | transplant+soft | control |
|---|---|---|---|---|---|---|
| All real programs | 0/76 (0-5 %) | 75/76 (93-100 %) | 75/76 (93-100 %) | 4/4 (51-100 %) | 3/4 (30-95 %) | 72/76 (87-98 %) |
| Only snapshots whose control was identical | 0/72 (0-5 %) | 72/72 (95-100 %) | 72/72 (95-100 %) | 4/4 (51-100 %) | 3/4 (30-95 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/14 (0-22 %) | 14/14 (78-100 %) | 14/14 (78-100 %) | - | - | |
| Constructed programs | 0/12 (0-24 %) | 12/12 (76-100 %) | 12/12 (76-100 %) | 2/2 (34-100 %) | 1/2 (9-91 %) | 10/12 (55-95 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| bash_loop | 681084, 682008 | **0.965** (0.963 to 0.974) | 3 | **22,738** (22,631 to 22,750) | **23,567** (23,233 to 23,630) | 0 | 0 | 0/3 | 0 | yes |
| perl_text | 263975, 263999 | **0.977** (0.974 to 0.981) | 3 | **8,787** (8,785 to 8,805) | **8,994** (8,973 to 9,020) | 0 | 0 | 0/3 | 0 | yes |
| py_idle | 599, 599 | **0.997** (0.997 to 1.01) | 3 | **20** (20 to 20) | **20.1** (19.9 to 20.1) | 0 | 0 | 0/3 | 0 | yes |
| py_json | 62170, 62182 | **0.963** (0.963 to 0.971) | 3 | **2,071** (2,066 to 2,088) | **2,151** (2,146 to 2,151) | 1 | 0 | 0/3 | 0 | yes |
| py_sqlite | 81294, 85414 | **0.694** (0.691 to 0.697) | 3 | **2,921** (2,904 to 2,935) | **4,210** (4,204 to 4,212) | 1 | 0 | 0/3 | 0 | yes |
| np_blas | 30461, 30542 | **0.794** (0.793 to 0.998) | 3 | **1,026** (1,025 to 1,027) | **1,292** (1,029 to 1,293) | 6 | 0 | 0/3 | 0 | no, from line 0 |
| np_blas_mt | 818, 833 | **0.462** (0.454 to 0.462) | 3 | **28.2** (28 to 28.4) | **61.5** (60.5 to 62) | 11 | 0 | 0/3 | 0 | no, from line 0 |
| np_sort | 7264, 7292 | **0.251** (0.25 to 0.252) | 3 | **247** (247 to 249) | **989** (983 to 991) | 56 | 0 | 3/3 | 0 | yes |
| np_ufunc | 13802, 13849 | **0.354** (0.353 to 0.356) | 3 | **463** (463 to 463) | **1,310** (1,302 to 1,312) | 18 | 0 | 3/3 | 0 | no, from line 0 |
| torch_mlp | 31114, 31142 | **0.338** (0.337 to 0.339) | 3 | **1,053** (1,052 to 1,056) | **3,113** (3,112 to 3,126) | 33 | 0 | 3/3 | 0 | no, from line 0 |
| torch_tf | 1270, 1323 | **0.982** (0.967 to 1.02) | 3 | **45.1** (44.8 to 45.8) | **46.4** (44 to 46.6) | 80 | 0 | 3/3 | 0 | no, from line 0 |
| torch_conv | 1630, 1639 | **0.491** (0.468 to 0.492) | 3 | **55.7** (55.4 to 55.9) | **114** (113 to 119) | 13 | 0 | 0/3 | 0 | no, from line 0 |
| node_json | 129245, 129982 | **0.776** (0.767 to 0.781) | 3 | **4,333** (4,296 to 4,343) | **5,584** (5,561 to 5,601) | 2 | 0 | 0/3 | 0 | yes |
| java | 103946, 103954 | **0.803** (0.8 to 0.812) | 3 | **3,490** (3,488 to 3,497) | **4,346** (4,305 to 4,359) | 93 | 0 | 0/3 | 0 | yes |
| redis | 249713, 250399 | **0.938** (0.921 to 0.979) | 3 | **8,272** (8,176 to 8,669) | **8,857** (8,714 to 8,979) | 2 | 0 | 0/3 | 0 | yes |
| sqlite_cli | 93608, 94243 | **0.949** (0.944 to 0.966) | 3 | **3,140** (3,137 to 3,146) | **3,307** (3,256 to 3,325) | 1 | 0 | 0/3 | 0 | yes |
| gzip | 6852, 6900 | **0.996** (0.992 to 1.02) | 3 | **230** (229 to 230) | **230** (225 to 232) | 0 | 0 | 0/3 | 0 | yes |
| zstd | 9711, 9733 | **0.994** (0.981 to 1.04) | 3 | **324** (321 to 335) | **323** (322 to 330) | 0 | 0 | 0/3 | 0 | yes |
| xz | 10343, 10343 | **0.791** (0.78 to 0.794) | 3 | **348** (345 to 349) | **440** (440 to 442) | 1 | 0 | 0/3 | 0 | yes |
| openssl | 16031, 16052 | **0.544** (0.544 to 0.544) | 3 | **538** (538 to 540) | **990** (990 to 992) | 45 | 0 | 3/3 | 0 | yes |
| x264 | 3368, 3375 | **0.553** (0.545 to 0.554) | 3 | **114** (113 to 114) | **206** (206 to 208) | 70 | 0 | 0/3 | 0 | yes |
| x265 | 1601, 1602 | **0.468** (0.451 to 0.471) | 3 | **54.5** (54.3 to 55.3) | **117** (116 to 120) | 94 | 0 | 2/3 | 0 | no, from line 0 |
| ffmpeg_av1 | 10928, 11117 | **0.859** (0.841 to 0.872) | 3 | **381** (373 to 385) | **443** (442 to 444) | 296 | 0 | 3/3 | 0 | yes |
| llama | 0, 0 | - | 0 | - | - | 27 | 0 | 0/1 | 0 | no, from line 0 |
| llama_avx512 | 114, 114 | **0.713** (0.713 to 0.713) | 3 | **3.8** (3.8 to 3.8) | **5.33** (5.33 to 5.33) | 48 | 0 | 0/3 | 0 | no, from line 0 |
| go_hash | 131760, 132026 | **0.966** (0.965 to 0.97) | 3 | **4,415** (4,409 to 4,417) | **4,569** (4,556 to 4,569) | 14 | 0 | 3/3 | 0 | yes |
| regs | 15798, 15810 | - | 0 | - | - | 0 | 0 | 0/3 | 0 | - |
| regs_vex | 31323, 31332 | - | 0 | - | - | 0 | 0 | 0/3 | 0 | - |
| in_handler | 41020, 41116 | - | 0 | - | - | 1 | 0 | 3/3 | 0 | - |
| throw | 114457, 117056 | **0.635** (0.624 to 0.642) | 3 | **3,890** (3,790 to 3,915) | **6,103** (6,074 to 6,126) | 2 | 0 | 0/3 | 0 | yes |

Geometric mean of the medians of 25 real programs: **0.70**, on AMD EPYC 7763 64-Core Processor. Without a speed, because no wake passed: llama.

### Second wakes

The same snapshot again, with the translations of the first wake beside it.

| Program | Wakes | Outcome | Lines checked (fewest) | Traps, first wake | Traps, second wake | Speed, second divided by first |
|---|---:|---|---:|---:|---:|---:|
| bash_loop | 3 | **3**/3 | 678893 | **0** (0 to 0) | **0** (0 to 0) | **0.999** (0.992 to 1) |
| perl_text | 3 | **3**/3 | 263188 | **0** (0 to 0) | **0** (0 to 0) | **1** (1 to 1) |
| py_idle | 3 | **3**/3 | 599 | **0** (0 to 0) | **0** (0 to 0) | **1** (0.995 to 1) |
| py_json | 3 | **3**/3 | 62264 | **1** (1 to 1) | **0** (0 to 0) | **1** (0.996 to 1) |
| py_sqlite | 3 | **3**/3 | 81110 | **1** (1 to 1) | **0** (0 to 0) | **1** (0.993 to 1) |
| np_blas | 3 | **3**/3 | 30581 | **6** (4 to 6) | **0** (0 to 0) | **1** (0.998 to 1) |
| np_blas_mt | 3 | **3**/3 | 840 | **11** (8 to 14) | **0** (0 to 0) | **0.996** (0.993 to 1.01) |
| np_sort | 3 | **3**/3 | 7380 | **56** (55 to 60) | **0** (0 to 0) | **0.997** (0.995 to 1) |
| np_ufunc | 3 | **3**/3 | 13952 | **18** (18 to 18) | **0** (0 to 0) | **1.01** (1.01 to 1.01) |
| torch_mlp | 3 | **3**/3 | 31643 | **33** (33 to 33) | **0** (0 to 0) | **1.01** (1 to 1.01) |
| torch_tf | 3 | **3**/3 | 1288 | **80** (80 to 81) | **0** (0 to 0) | **0.978** (0.977 to 1) |
| torch_conv | 3 | **3**/3 | 1660 | **13** (13 to 13) | **0** (0 to 0) | **1** (0.993 to 1) |
| node_json | 3 | **3**/3 | 129522 | **2** (2 to 2) | **0** (0 to 0) | **1** (0.991 to 1.01) |
| java | 3 | **3**/3 | 104653 | **93** (93 to 93) | **61** (61 to 61) | **1.01** (1 to 1.01) |
| redis | 3 | **3**/3 | 247494 | **2** (2 to 2) | **0** (0 to 0) | **1.02** (0.927 to 1.04) |
| sqlite_cli | 3 | **3**/3 | 93472 | **1** (1 to 1) | **0** (0 to 0) | **0.996** (0.99 to 1) |
| gzip | 3 | **3**/3 | 6837 | **0** (0 to 0) | **0** (0 to 0) | **0.993** (0.989 to 1.01) |
| zstd | 3 | **3**/3 | 9713 | **0** (0 to 0) | **0** (0 to 0) | **1** (0.967 to 1.02) |
| xz | 3 | **3**/3 | 10303 | **1** (1 to 1) | **0** (0 to 0) | **1** (0.981 to 1) |
| openssl | 3 | **3**/3 | 16105 | **45** (44 to 45) | **0** (0 to 0) | **1** (0.994 to 1) |
| x264 | 3 | **3**/3 | 3382 | **70** (70 to 79) | **0** (0 to 0) | **1** (0.989 to 1.02) |
| x265 | 3 | **3**/3 | 1624 | **94** (90 to 107) | **0** (0 to 0) | **0.993** (0.982 to 0.994) |
| ffmpeg_av1 | 3 | **3**/3 | 11364 | **296** (293 to 298) | **0** (0 to 0) | **0.999** (0.997 to 1.02) |
| llama | 1 | **0**/1, 1 dead | 0 | **27** (27 to 27) | **2** (2 to 2) | - |
| llama_avx512 | 3 | **3**/3 | 114 | **48** (46 to 48) | **0** (0 to 0) | **1.03** (1 to 1.03) |
| go_hash | 3 | **3**/3 | 131464 | **14** (13 to 14) | **0** (0 to 0) | **1** (0.998 to 1.01) |
| regs | 3 | **3**/3 | 15780 | **0** (0 to 0) | **0** (0 to 0) | **1** (0.996 to 1) |
| regs_vex | 3 | **3**/3 | 31324 | **0** (0 to 0) | **0** (0 to 0) | **0.999** (0.997 to 1) |
| in_handler | 3 | **3**/3 | 40388 | **1** (1 to 2) | **0** (0 to 0) | **0.987** (0.98 to 0.99) |
| throw | 3 | **3**/3 | 106459 | **2** (1 to 3) | **0** (0 to 0) | **0.994** (0.937 to 1) |

### Cold start

Seconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. "Woken again": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).

| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |
|---|---:|---:|---:|---:|---:|---:|---:|
| bash_loop | 3 | **0.065** (0.064 to 0.07) | **0.064** (0.059 to 0.065) | **0.005** (0.005 to 0.005) | **0.065** (0.064 to 0.07) | **0.064** (0.059 to 0.065) | **0.005** (0.005 to 0.005) |
| perl_text | 3 | **0.071** (0.071 to 0.071) | **0.065** (0.065 to 0.066) | **0.005** (0.005 to 0.005) | **0.071** (0.071 to 0.071) | **0.065** (0.065 to 0.066) | **0.005** (0.005 to 0.005) |
| py_idle | 3 | **0.08** (0.08 to 0.08) | **0.08** (0.079 to 0.082) | **0.015** (0.015 to 0.015) | **0.08** (0.08 to 0.08) | **0.08** (0.079 to 0.082) | **0.015** (0.015 to 0.015) |
| py_json | 3 | **0.092** (0.092 to 0.092) | **0.076** (0.075 to 0.08) | **0.02** (0.02 to 0.02) | **0.092** (0.092 to 0.092) | **0.076** (0.075 to 0.08) | **0.02** (0.02 to 0.02) |
| py_sqlite | 3 | **0.092** (0.09 to 0.092) | **0.075** (0.075 to 0.076) | **0.02** (0.02 to 0.02) | **0.289** (0.092 to 1.52) | **0.274** (0.075 to 1.49) | **0.02** (0.02 to 0.02) |
| np_blas | 3 | **0.2** (0.154 to 0.21) | **0.107** (0.106 to 0.111) | **0.076** (0.076 to 0.076) | **0.2** (0.154 to 0.261) | **0.107** (0.106 to 0.111) | **0.076** (0.076 to 0.076) |
| np_blas_mt | 3 | **0.2** (0.116 to 0.219) | **0.137** (0.116 to 0.149) | **0.123** (0.123 to 0.128) | **0.2** (0.116 to 0.219) | **0.137** (0.116 to 0.149) | **0.123** (0.123 to 0.128) |
| np_sort | 3 | **0.352** (0.315 to 0.638) | **0.157** (0.152 to 0.162) | **0.076** (0.076 to 0.076) | **0.612** (0.591 to 0.638) | **0.157** (0.152 to 0.162) | **0.076** (0.076 to 0.076) |
| np_ufunc | 3 | **0.105** (0.105 to 0.111) | **0.106** (0.105 to 0.107) | **0.076** (0.076 to 0.082) | **0.105** (0.105 to 0.111) | **0.106** (0.105 to 0.107) | **0.076** (0.076 to 0.082) |
| torch_mlp | 3 | **0.528** (0.524 to 0.53) | **0.206** (0.206 to 0.303) | **1.09** (1.09 to 1.09) | **0.528** (0.524 to 0.53) | **0.206** (0.206 to 0.303) | **1.09** (1.09 to 1.09) |
| torch_tf | 3 | **0.449** (0.444 to 0.51) | **0.249** (0.242 to 0.258) | **4.05** (4.03 to 4.1) | **0.51** (0.449 to 0.919) | **0.249** (0.242 to 0.258) | **4.05** (4.03 to 4.1) |
| torch_conv | 3 | **0.58** (0.53 to 0.639) | **0.226** (0.212 to 0.237) | **1.1** (1.1 to 1.1) | **0.639** (0.53 to 0.703) | **0.226** (0.212 to 0.237) | **1.1** (1.1 to 1.1) |
| node_json | 3 | **0.142** (0.138 to 0.148) | **0.1** (0.095 to 0.104) | **0.025** (0.025 to 0.025) | **0.142** (0.138 to 0.148) | **0.1** (0.095 to 0.104) | **0.025** (0.025 to 0.025) |
| java | 3 | **0.335** (0.316 to 0.386) | **0.207** (0.206 to 0.217) | **0.112** (0.107 to 0.118) | **0.335** (0.316 to 0.386) | **0.207** (0.206 to 0.217) | **0.317** (0.297 to 0.317) |
| redis | 3 | **0.121** (0.117 to 0.121) | **0.111** (0.111 to 0.116) | **0.127** (0.127 to 0.127) | **0.121** (0.117 to 0.121) | **0.111** (0.111 to 0.116) | **0.929** (0.127 to 1.17) |
| sqlite_cli | 3 | **0.116** (0.115 to 0.116) | **0.111** (0.11 to 0.112) | **0.015** (0.015 to 0.015) | **0.116** (0.115 to 0.116) | **0.111** (0.11 to 0.112) | **0.015** (0.015 to 0.015) |
| gzip | 3 | **0.152** (0.141 to 0.173) | **0.147** (0.146 to 0.148) | **0.066** (0.066 to 0.066) | **0.152** (0.141 to 0.173) | **0.147** (0.146 to 0.148) | **0.066** (0.066 to 0.066) |
| zstd | 3 | **0.166** (0.161 to 0.166) | **0.166** (0.161 to 0.173) | **0.061** (0.061 to 0.066) | **0.166** (0.161 to 0.166) | **0.166** (0.161 to 0.173) | **0.061** (0.061 to 0.066) |
| xz | 3 | **0.208** (0.193 to 0.208) | **0.162** (0.157 to 0.167) | **0.117** (0.112 to 0.117) | **0.208** (0.193 to 0.208) | **0.162** (0.157 to 0.167) | **0.117** (0.112 to 0.117) |
| openssl | 3 | **0.09** (0.086 to 0.091) | **0.09** (0.09 to 0.095) | **0.005** (0.005 to 0.005) | **0.209** (0.208 to 0.219) | **0.09** (0.09 to 0.095) | **0.005** (0.005 to 0.005) |
| x264 | 3 | **0.377** (0.369 to 0.408) | **0.264** (0.26 to 0.264) | **0.189** (0.188 to 0.193) | **0.377** (0.369 to 0.408) | **0.264** (0.26 to 0.264) | **0.189** (0.188 to 0.193) |
| x265 | 3 | **0.767** (0.745 to 0.784) | **0.306** (0.295 to 0.333) | **0.225** (0.22 to 0.226) | **0.907** (0.767 to 1.75) | **0.306** (0.295 to 0.452) | **0.225** (0.22 to 0.226) |
| ffmpeg_av1 | 3 | **0.218** (0.218 to 0.226) | **0.254** (0.249 to 0.254) | **0.056** (0.056 to 0.061) | **0.979** (0.961 to 1) | **0.254** (0.249 to 0.254) | **0.056** (0.056 to 0.061) |
| llama_avx512 | 3 | **0.346** (0.31 to 0.418) | **0.3** (0.265 to 0.347) | **0.28** (0.28 to 0.28) | **0.346** (0.31 to 0.418) | **0.282** (0.265 to 0.3), never in 1 | **0.28** (0.28 to 0.28) |
| go_hash | 3 | **0.074** (0.064 to 0.074) | **0.071** (0.07 to 0.071) | **0.005** (0.005 to 0.005) | **0.074** (0.064 to 0.074) | **0.071** (0.07 to 0.071) | **0.005** (0.005 to 0.005) |
| throw | 3 | **0.08** (0.08 to 0.081) | **0.071** (0.064 to 0.071) | **0.005** (0.005 to 0.005) | **0.08** (0.08 to 0.081) | **0.071** (0.064 to 0.071) | **0.005** (0.005 to 0.005) |

### What translation and running the model inside the program contribute

Speed against the same fresh starts. trap: the software model stays outside the program. soft: nothing is translated.

| Program | transplant | trap | soft |
|---|---:|---:|---:|
| bash_loop | **0.965** (0.963 to 0.974) | **0.957** (0.957 to 0.957) | **0.000195** (0.000195 to 0.000195) |
| perl_text | **0.977** (0.974 to 0.981) | **0.975** (0.975 to 0.975) | **0.0319** (0.0319 to 0.0319) |
| py_idle | **0.997** (0.997 to 1.01) | - | - |
| py_json | **0.963** (0.963 to 0.971) | - | - |
| py_sqlite | **0.694** (0.691 to 0.697) | - | - |
| np_blas | **0.794** (0.793 to 0.998) | - | - |
| np_blas_mt | **0.462** (0.454 to 0.462) | - | - |
| np_sort | **0.251** (0.25 to 0.252) | - | - |
| np_ufunc | **0.354** (0.353 to 0.356) | **0.354** (0.354 to 0.354) | - |
| torch_mlp | **0.338** (0.337 to 0.339) | - | - |
| torch_tf | **0.982** (0.967 to 1.02) | - | - |
| torch_conv | **0.491** (0.468 to 0.492) | - | - |
| node_json | **0.776** (0.767 to 0.781) | - | - |
| java | **0.803** (0.8 to 0.812) | - | - |
| redis | **0.938** (0.921 to 0.979) | **0.93** (0.93 to 0.93) | **0.00158** (0.00158 to 0.00158) |
| sqlite_cli | **0.949** (0.944 to 0.966) | - | - |
| gzip | **0.996** (0.992 to 1.02) | - | - |
| zstd | **0.994** (0.981 to 1.04) | - | - |
| xz | **0.791** (0.78 to 0.794) | - | - |
| openssl | **0.544** (0.544 to 0.544) | - | - |
| x264 | **0.553** (0.545 to 0.554) | - | - |
| x265 | **0.468** (0.451 to 0.471) | - | - |
| ffmpeg_av1 | **0.859** (0.841 to 0.872) | - | - |
| llama_avx512 | **0.713** (0.713 to 0.713) | - | - |
| go_hash | **0.966** (0.965 to 0.97) | - | - |
| throw | **0.635** (0.624 to 0.642) | - | - |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| bash_loop | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 372293 |
| bash_loop | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 437416 |
| ffmpeg_av1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 7520 |
| ffmpeg_av1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 10221 |
| go_hash | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 72836 |
| go_hash | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 74341 |
| gzip | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 3580 |
| gzip | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 4168 |
| java | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 84375 |
| java | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 100010 |
| llama | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/1, first difference at line 0 | 0 |
| llama | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 0/1, first difference at line 0 | 0 |
| llama_avx512 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| llama_avx512 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 67 |
| node_json | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 88230 |
| node_json | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 111154 |
| np_blas | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 24770 |
| np_blas_mt | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas_mt | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 915 |
| np_sort | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 15709 |
| np_sort | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 8572 |
| np_ufunc | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_ufunc | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 36187 |
| openssl | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 15793 |
| openssl | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 38136 |
| perl_text | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 147599 |
| perl_text | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 221505 |
| py_idle | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 319 |
| py_idle | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 319 |
| py_json | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 34306 |
| py_json | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 51855 |
| py_sqlite | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 68105 |
| py_sqlite | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 92036 |
| redis | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 137367 |
| redis | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 281804 |
| sqlite_cli | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 52516 |
| sqlite_cli | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 77800 |
| throw | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 90776 |
| throw | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 93161 |
| torch_conv | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_conv | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 2738 |
| torch_mlp | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_mlp | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 88599 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 1361 |
| x264 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 3431 |
| x264 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 3906 |
| x265 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| x265 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 0/1, first difference at line 0 | 0 |
| xz | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 6991 |
| xz | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 9938 |
| zstd | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 5176 |
| zstd | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 6605 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| bash_loop | Intel | AMD, no AVX-512 | 5 | **0** (0 to 0) | **0** (0 to 0) | **6** (6 to 7) | - | 0 |
| java | Intel | AMD, no AVX-512 | 3 | **161** (161 to 161) | **0** (0 to 0) | **22** (22 to 23) | - | 0 |
| llama | Intel | AMD, no AVX-512 | 1 | **39** (39 to 39) | **0** (0 to 0) | **13** (13 to 13) | - | 0 |
| np_blas | Intel | AMD, no AVX-512 | 3 | **39** (39 to 39) | **0** (0 to 0) | **49** (48 to 63) | - | 0 |
| openssl | Intel | AMD, no AVX-512 | 3 | **0** (0 to 0) | **0** (0 to 0) | **8** (8 to 8) | - | 0 |
| perl_text | Intel | AMD, no AVX-512 | 5 | **39** (39 to 39) | **0** (0 to 0) | **10** (9 to 10) | - | 0 |
| py_json | Intel | AMD, no AVX-512 | 3 | **39** (39 to 39) | **0** (0 to 0) | **19** (18 to 20) | - | 0 |
| regs_vex | Intel | AMD, no AVX-512 | 5 | **0** (0 to 0) | **0** (0 to 0) | **4** (4 to 5) | - | 0 |
| throw | Intel | AMD, no AVX-512 | 3 | **39** (39 to 39) | **0** (0 to 0) | **9** (8 to 9) | - | 0 |
| torch_conv | Intel | AMD, no AVX-512 | 3 | **946** (946 to 946) | **0** (0 to 0) | **180** (178 to 182) | - | 0 |
| torch_mlp | Intel | AMD, no AVX-512 | 3 | **946** (946 to 946) | **0** (0 to 0) | **176** (175 to 177) | - | 0 |
| x265 | Intel | AMD, no AVX-512 | 3 | **117** (117 to 117) | **0** (0 to 0) | **80** (79 to 81) | - | 0 |
| xz | Intel | AMD, no AVX-512 | 3 | **78** (78 to 78) | **0** (0 to 0) | **44** (44 to 45) | - | 0 |

## Failures of transplant (first and second wakes): 2

- `transplant`: **llama** `snap-4/llama/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): dead after 0.16 s, 0 good lines; first bad: null; stats {"traps": 27, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0} tool: `'92a\n           1 enter at 0x7f8cfdac8720\n           1 enter at 0x7f8cfdad0f90\n           1 enter at 0x7f8cfdaeb950\n           1 enter at 0x7f8cfdaebb94\n           1 enter at 0x7f8cfdb02f2e\n           1 enter at 0x7f8cfdb07d18\n           1 enter at 0x7f8cfdb4bcc2\n           1 enter at 0x7f8cfdb4c3e6\n'` stderr: `' is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\n'`
- `transplant+cached`: **llama** `snap-4/llama/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): dead after 0.06 s, 0 good lines; first bad: null; stats {"traps": 2, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0} tool: `': 1 x 536 us", "signal 18 event 0: 1 x 50 us", "signal 4 event 0: 2 x 74 us", "signal 5 event 128: 1 x 12 us", "where threads stand: 1 x 11576 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n           1 enter at 0x7f8cfdaa62d9\n           1 enter at 0x7f8cfdac592a\n'` stderr: `' is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\n'`

## Failures of the control with the software model outside the program (`transplant+trap`): none



## Failures of the software-only control (`transplant+soft`), which is not the normal mode: 2

- `transplant+soft`: **np_ufunc** `snap-10/np_ufunc/0`, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): wrong line, 10 good lines; first bad: {"line": 10, "got": "20502 a892f281f1761925", "want": "20502 4b78ad88cd2d3b1b"}; stats {"traps": 432522, "executed": 4204380, "cleared": 142342, "ambiguous": 5158686, "rewound": 0} tool: `'mmm512_k1z_zmm\n        5911 EVEX_Vmovaps_zmmm512_k1z_zmm\n        5888 EVEX_Vcvtps2dq_zmm_k1z_zmmm512b32_er\n        5888 EVEX_Vfpclassps_kr_k1_zmmm512b32_imm8\n        5888 EVEX_Vmovdqu32_zmmm512_k1z_zmm\n        5888 EVEX_Vmulps_zmm_k1z_zmm_zmmm512b32_er\n        5888 EVEX_Vorps_zmm_k1z_zmm_zmmm512b32\n'` stderr: `''`
- `transplant+soft`: **regs_vex** `snap-1/regs_vex/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-15`): wrong line, 0 good lines; first bad: {"line": 0, "got": "3183 7f726dbe57277e98", "want": "3183 7e142c2a729d2e8e"}; stats {"traps": 525674, "executed": 3689949, "cleared": 4176, "ambiguous": 8380944, "rewound": 0} tool: `'b_ymm_k1z_r32\n         783 EVEX_Vpminub_ymm_k1z_ymm_ymmm256\n         783 EVEX_Vptestnmb_kr_k1_ymm_ymmm256\n         783 EVEX_Vpxorq_ymm_k1z_ymm_ymmm256b64\n         783 VEX_Kmovd_r32_kr\n          19 EVEX_Vmovdqu8_zmmm512_k1z_zmm\n          19 EVEX_Vpbroadcastb_zmm_k1z_r32\n          19 VEX_Kmovq_kr_r64\n'` stderr: `''`

## Failures of plain CRIU between machines that both have AVX-512: 6

- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-16`): wrong line, 18780 good lines; first bad: {"line": 0, "got": "m 7924 46ffdb9e97aeae20", "want": "m 7924 4eda80791f0b7984", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-16`): wrong line, 18696 good lines; first bad: {"line": 0, "got": "m 16871 80c927406657469d", "want": "m 16871 0ca98beaa1fbe83c", "stream": "m"}
- `criu`: **java** `snap-3/java/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-17`): wrong line after 0.37 s, 1568 good lines; first bad: {"line": 1568, "got": "#", "want": "59596 b46fd291ea099c0b"}
- `criu`: **java** `snap-3/java/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-17`): wrong line after 0.22 s, 779 good lines; first bad: {"line": 779, "got": "#", "want": "68145 c580476801641ed8"}
- `criu`: **java** `snap-3/java/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-17`): wrong line after 0.3 s, 1261 good lines; first bad: {"line": 1261, "got": "#", "want": "74555 7e9ee97956bd1d7e"}
- `criu`: **llama** `snap-4/llama/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-2`): dead after 0.0 s, 0 good lines; first bad: null; kernel ['llm[1460943]: segfault at 100000070 ip 00007f8cfe38bfd4 sp 00007ffdb588bed8 error 4 in libggml-base.so[29fd4,7f8cfe373000+6a000] likely on CPU 3 (core 1, socket 0)']

## How the other tools failed (most common last words)

- criu: 3 x ('dead', ('traps: regs[1526508] trap invalid opcode ip:55db90b2e51c sp:7ffe3b13c890 error:0 in regs[151c,55db90b2e000+100',), 'None', '')
- criu: 3 x ('dead', (), 'None', '')
- criu: 3 x ('dead', ('traps: regs[1546846] trap invalid opcode ip:5563096ed27c sp:7ffe7dbbf900 error:0 in regs[127c,5563096ed000+100',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1046237] trap invalid opcode ip:7fc068fa1e84 sp:7ffca03e7068 error:0 in libc.so.6[1a1e84,7fc',), 'None', '')
- criu: 3 x ('different', (), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1088466] trap invalid opcode ip:7f0fb3f98694 sp:7ffebdb752f8 error:0 in libc.so.6[198694,7f0',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 683076 | 30.04 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 679736 | 30.03 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 134 | 30.01 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 680411 | 30.03 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 682008 | 30.03 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 678893 | 30.04 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 681084 | 30.04 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 681176 | 30.04 |  |
| ffmpeg_av1 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 10928 | 30.0 |  |
| ffmpeg_av1 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11364 | 30.0 |  |
| ffmpeg_av1 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 11239 | 30.01 |  |
| ffmpeg_av1 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11435 | 30.0 |  |
| ffmpeg_av1 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| ffmpeg_av1 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 11117 | 30.0 |  |
| ffmpeg_av1 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11444 | 30.0 |  |
| go_hash | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.01 | 0.01 |
| go_hash | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 131760 | 30.0 |  |
| go_hash | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 132994 | 30.0 |  |
| go_hash | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| go_hash | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 132323 | 30.0 |  |
| go_hash | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 131949 | 30.01 |  |
| go_hash | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| go_hash | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 132026 | 30.0 |  |
| go_hash | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 131464 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6905 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6837 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6852 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6899 | 30.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6900 | 30.01 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6863 | 30.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 41020 | 30.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 40388 | 30.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 41264 | 30.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 40548 | 30.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 41116 | 30.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 40592 | 30.0 |  |
| java | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 103954 | 30.0 |  |
| java | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 104817 | 30.01 |  |
| java | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 103946 | 30.0 |  |
| java | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 104653 | 30.0 |  |
| java | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 104101 | 30.0 |  |
| java | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 104824 | 30.0 |  |
| llama | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | dead | 0 | 0.16 | 0.16 |
| llama | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | dead | 0 | 0.06 | 0.06 |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 114 | 30.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 115 | 30.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 114 | 30.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 115 | 30.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 114 | 30.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 114 | 30.0 |  |
| node_json | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 129245 | 30.0 |  |
| node_json | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 129932 | 30.01 |  |
| node_json | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 130010 | 30.0 |  |
| node_json | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 130441 | 30.0 |  |
| node_json | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 129982 | 30.01 |  |
| node_json | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 129522 | 30.0 |  |
| np_blas | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30461 | 30.0 |  |
| np_blas | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30707 | 30.0 |  |
| np_blas | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30724 | 30.0 |  |
| np_blas | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30581 | 30.0 |  |
| np_blas | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30542 | 30.0 |  |
| np_blas | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30778 | 30.0 |  |
| np_blas_mt | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 818 | 30.01 |  |
| np_blas_mt | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 844 | 30.0 |  |
| np_blas_mt | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 833 | 30.0 |  |
| np_blas_mt | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 845 | 30.0 |  |
| np_blas_mt | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 849 | 30.0 |  |
| np_blas_mt | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 840 | 30.01 |  |
| np_sort | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7386 | 30.0 |  |
| np_sort | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7482 | 30.0 |  |
| np_sort | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7292 | 30.0 |  |
| np_sort | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7410 | 30.0 |  |
| np_sort | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7264 | 30.0 |  |
| np_sort | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7380 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 13802 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13952 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | different | 10 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 13881 | 30.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 13852 | 30.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13956 | 30.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 13849 | 30.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13980 | 30.0 |  |
| openssl | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 16031 | 30.0 |  |
| openssl | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 16181 | 30.0 |  |
| openssl | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 16062 | 30.0 |  |
| openssl | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 16105 | 30.0 |  |
| openssl | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 16052 | 30.0 |  |
| openssl | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 16137 | 30.0 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 263975 | 30.0 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 264435 | 30.0 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 11890 | 30.0 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 264786 | 30.0 |  |
| perl_text | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 264320 | 30.0 |  |
| perl_text | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 263188 | 30.0 |  |
| perl_text | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 263999 | 30.0 |  |
| perl_text | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 264443 | 30.01 |  |
| py_idle | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| py_idle | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 30.0 |  |
| py_idle | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_idle | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| py_idle | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 30.0 |  |
| py_idle | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_idle | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 30.0 |  |
| py_idle | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 62170 | 30.0 |  |
| py_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 62353 | 30.0 |  |
| py_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 62454 | 30.0 |  |
| py_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 62264 | 30.0 |  |
| py_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 62182 | 30.0 |  |
| py_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 62266 | 30.0 |  |
| py_sqlite | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 81294 | 30.0 |  |
| py_sqlite | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 81110 | 30.0 |  |
| py_sqlite | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 85414 | 30.0 |  |
| py_sqlite | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 85779 | 30.0 |  |
| py_sqlite | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 87561 | 30.0 |  |
| py_sqlite | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 87485 | 30.0 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 256249 | 30.0 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 247494 | 30.0 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 419 | 30.0 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 250483 | 30.0 |  |
| redis | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 250399 | 30.0 |  |
| redis | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 251496 | 30.01 |  |
| redis | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 249713 | 30.0 |  |
| redis | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 251538 | 30.01 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15798 | 30.0 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15838 | 30.0 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 263 | 30.0 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 15857 | 30.0 |  |
| regs | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15847 | 30.0 |  |
| regs | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15816 | 30.0 |  |
| regs | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15810 | 30.0 |  |
| regs | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15780 | 30.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 31332 | 30.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31324 | 30.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+soft | different | 0 | 30.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 31307 | 30.0 |  |
| regs_vex | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 31323 | 30.0 |  |
| regs_vex | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31372 | 30.01 |  |
| regs_vex | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 31350 | 30.0 |  |
| regs_vex | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31325 | 30.0 |  |
| sqlite_cli | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| sqlite_cli | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 93608 | 30.03 |  |
| sqlite_cli | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 93658 | 30.03 |  |
| sqlite_cli | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 94243 | 30.04 |  |
| sqlite_cli | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 93927 | 30.04 |  |
| sqlite_cli | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 94429 | 30.04 |  |
| sqlite_cli | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 93472 | 30.04 |  |
| throw | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 117239 | 30.0 |  |
| throw | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 116696 | 30.0 |  |
| throw | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 117056 | 30.0 |  |
| throw | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 116902 | 30.0 |  |
| throw | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 114457 | 30.0 |  |
| throw | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 106459 | 30.0 |  |
| torch_conv | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1639 | 30.0 |  |
| torch_conv | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1660 | 30.0 |  |
| torch_conv | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1630 | 30.0 |  |
| torch_conv | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1671 | 30.01 |  |
| torch_conv | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1644 | 30.0 |  |
| torch_conv | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1673 | 30.0 |  |
| torch_mlp | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 31114 | 30.0 |  |
| torch_mlp | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31765 | 30.0 |  |
| torch_mlp | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 31142 | 30.01 |  |
| torch_mlp | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31643 | 30.0 |  |
| torch_mlp | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 31305 | 30.01 |  |
| torch_mlp | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31982 | 30.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1270 | 30.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1307 | 30.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1323 | 30.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1370 | 30.01 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1331 | 30.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1288 | 30.0 |  |
| x264 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3375 | 30.0 |  |
| x264 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3382 | 30.01 |  |
| x264 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3368 | 30.0 |  |
| x264 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3413 | 30.0 |  |
| x264 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3380 | 30.0 |  |
| x264 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3405 | 30.0 |  |
| x265 | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1604 | 30.0 |  |
| x265 | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1624 | 30.0 |  |
| x265 | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1601 | 30.0 |  |
| x265 | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1630 | 30.0 |  |
| x265 | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| x265 | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1602 | 30.0 |  |
| x265 | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1639 | 30.0 |  |
| xz | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10343 | 30.0 |  |
| xz | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10303 | 30.0 |  |
| xz | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10415 | 30.0 |  |
| xz | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10402 | 30.0 |  |
| xz | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10343 | 30.0 |  |
| xz | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10397 | 30.0 |  |
| zstd | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9873 | 30.0 |  |
| zstd | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9738 | 30.0 |  |
| zstd | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9733 | 30.0 |  |
| zstd | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9847 | 30.0 |  |
| zstd | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9711 | 30.0 |  |
| zstd | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9713 | 30.0 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 792622 | 30.03 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 799574 | 30.03 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 796760 | 30.04 |  |
| ffmpeg_av1 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 17759 | 30.0 |  |
| ffmpeg_av1 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 17764 | 30.0 |  |
| ffmpeg_av1 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 17914 | 30.0 |  |
| go_hash | snap-5 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 138675 | 30.0 |  |
| go_hash | snap-5 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 138385 | 30.0 |  |
| go_hash | snap-5 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 138181 | 30.01 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 7807 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 7780 | 30.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 7791 | 30.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 18780 | 30.01 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 55694 | 30.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 18696 | 30.0 |  |
| java | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 1568 | 0.37 | 0.37 |
| java | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 779 | 0.22 | 0.22 |
| java | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 1261 | 0.3 | 0.3 |
| llama | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 125 | 30.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 145 | 30.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 133 | 30.0 |  |
| node_json | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 207759 | 30.01 |  |
| node_json | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 206995 | 30.0 |  |
| node_json | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 207492 | 30.01 |  |
| np_blas | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 46774 | 30.0 |  |
| np_blas | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 46662 | 30.0 |  |
| np_blas | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 46546 | 30.0 |  |
| np_blas_mt | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1769 | 30.0 |  |
| np_blas_mt | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1779 | 30.0 |  |
| np_blas_mt | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1797 | 30.0 |  |
| np_sort | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 16091 | 30.0 |  |
| np_sort | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 16006 | 30.0 |  |
| np_sort | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 16076 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 68142 | 30.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 68614 | 30.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 68325 | 30.0 |  |
| openssl | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 64526 | 30.0 |  |
| openssl | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 60102 | 30.0 |  |
| openssl | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 58238 | 30.0 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 396916 | 30.01 |  |
| perl_text | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 399347 | 30.0 |  |
| perl_text | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 397562 | 30.01 |  |
| py_idle | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 598 | 30.0 |  |
| py_idle | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 598 | 30.0 |  |
| py_idle | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 599 | 30.0 |  |
| py_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 97001 | 30.0 |  |
| py_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 96951 | 30.01 |  |
| py_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 96851 | 30.0 |  |
| py_sqlite | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 173159 | 30.0 |  |
| py_sqlite | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 175918 | 30.0 |  |
| py_sqlite | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 176913 | 30.01 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 540866 | 30.01 |  |
| redis | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 545073 | 30.0 |  |
| redis | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 541572 | 30.02 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 38312 | 30.0 |  |
| regs | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 38312 | 30.0 |  |
| regs | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 38313 | 30.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 26520 | 30.0 |  |
| regs_vex | snap-1 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 25610 | 30.0 |  |
| regs_vex | snap-1 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 25509 | 30.0 |  |
| sqlite_cli | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 146197 | 30.03 |  |
| sqlite_cli | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 147750 | 30.04 |  |
| sqlite_cli | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 147616 | 30.04 |  |
| throw | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 188865 | 30.01 |  |
| throw | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 189046 | 30.0 |  |
| throw | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 190366 | 30.01 |  |
| torch_conv | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 4254 | 30.0 |  |
| torch_conv | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 4051 | 30.0 |  |
| torch_conv | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 4197 | 30.0 |  |
| torch_mlp | snap-1 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 139396 | 30.01 |  |
| torch_mlp | snap-1 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 139486 | 30.0 |  |
| torch_mlp | snap-1 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 137550 | 30.01 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 2390 | 30.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 2231 | 30.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 2236 | 30.0 |  |
| x264 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 6908 | 30.0 |  |
| x264 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 6950 | 30.0 |  |
| x264 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 6963 | 30.0 |  |
| x265 | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 4864 | 30.0 |  |
| x265 | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 4827 | 30.0 |  |
| x265 | snap-2 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 4834 | 30.0 |  |
| xz | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 18693 | 30.0 |  |
| xz | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 18639 | 30.0 |  |
| xz | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 18613 | 30.0 |  |
| zstd | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 12530 | 30.0 |  |
| zstd | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 12703 | 30.0 |  |
| zstd | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 12499 | 30.0 |  |

</details>

## Not captured, not woken

- {"prog": "llama", "exit_code": -4, "original_alive_at_end": false, "truth_lines": 73, "snapshots": 1, "err": "..\nllama_context: non-unified KV cache requires ggml_set_rows() - forcing unified KV cache\nllama_context: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n"}
- {"prog": "llama", "snap": 1, "pid": 1460943, "ok": false, "after_start": 12.61, "random_wait": 3.324, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1460943: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}
- {"prog": "llama", "snap": 2, "pid": 1460943, "ok": false, "after_start": 13.75, "random_wait": 1.073, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1460943: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}

Machines: AMD EPYC 9V45 96-Core Processor (AVX-512) x2; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x4; Intel(R) Xeon(R) 6975P-C (AVX-512) x3; AMD EPYC 9V74 80-Core Processor (AVX-512) x3; AMD EPYC 7763 64-Core Processor (no AVX-512) x6
