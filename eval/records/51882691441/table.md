Tool: 7be7fd4. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | transplant+cached | transplant+third | transplant@e36101c4bd8b | transplant@e36101c4bd8b+cached | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|---|---|---|---|
| bash_loop | 6 | 1 / 1 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| perl_text | 6 | 0 / 0 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| py_idle | 6 | 0 / 0 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| py_json | 6 | 0 / 0 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| py_sqlite | 6 | 0 / 0 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| np_blas | 6 | 3 / 0 of 12 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| np_blas_mt | 6 | 4 / 1 of 24 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| np_sort | 6 | 2 / 1 of 12 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| np_ufunc | 6 | 1 / 1 of 12 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| torch_mlp | 6 | 0 / 1 of 24 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| torch_tf | 6 | 0 / 0 of 48 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| torch_conv | 6 | 3 / 0 of 24 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| node_json | 6 | 1 / 0 of 42 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| java | 6 | 0 / 0 of 78 | **0**/3, 3 different | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **0**/3, 3 different |
| redis | 6 | 0 / 0 of 36 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| sqlite_cli | 6 | 0 / 0 of 18 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| gzip | 6 | 0 / 0 of 24 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| zstd | 6 | 0 / 0 of 36 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| xz | 6 | 0 / 0 of 36 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| openssl | 6 | 3 / 0 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| x264 | 6 | 2 / 0 of 54 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| x265 | 6 | 3 / 1 of 72 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| ffmpeg_av1 | 6 | 0 / 1 of 84 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| llama | 4 | 2 / 0 of 8 | **0**/1, 1 dead | **0**/1, 1 dead | **0**/1, 1 dead | **0**/1, 1 dead | **0**/1, 1 dead | **0**/1, 1 dead | **0**/1, 1 dead |
| llama_avx512 | 6 | 3 / 5 of 12 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| go_hash | 6 | 0 / 0 of 39 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| regs (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| regs_vex (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| in_handler (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| throw (constructed) | 6 | 1 / 0 of 8 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |

## Totals

| | criu | transplant | transplant+cached | transplant+third | transplant@e36101c4bd8b | transplant@e36101c4bd8b+cached | control |
|---|---|---|---|---|---|---|---|
| All real programs | 0/76 (0-5 %) | 75/76 (93-100 %) | 75/76 (93-100 %) | 25/26 (81-99 %) | 75/76 (93-100 %) | 75/76 (93-100 %) | 72/76 (87-98 %) |
| Only snapshots whose control was identical | 0/72 (0-5 %) | 72/72 (95-100 %) | 72/72 (95-100 %) | 24/24 (86-100 %) | 72/72 (95-100 %) | 72/72 (95-100 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/14 (0-22 %) | 14/14 (78-100 %) | 14/14 (78-100 %) | 5/5 (57-100 %) | 14/14 (78-100 %) | 14/14 (78-100 %) | |
| Constructed programs | 0/12 (0-24 %) | 12/12 (76-100 %) | 12/12 (76-100 %) | 4/4 (51-100 %) | 12/12 (76-100 %) | 12/12 (76-100 %) | 12/12 (76-100 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| bash_loop | 689542, 689949 | **0.974** (0.964 to 0.977) | 3 | **23,007** (22,997 to 23,102) | **23,725** (23,550 to 23,858) | 0 | 0 | 0/3 | 0 | yes |
| perl_text | 265072, 266004 | **0.982** (0.981 to 1) | 3 | **8,845** (8,841 to 8,874) | **9,007** (8,842 to 9,047) | 0 | 0 | 0/3 | 0 | yes |
| py_idle | 599, 599 | **0.997** (0.997 to 0.997) | 3 | **20** (20 to 20) | **20.1** (20.1 to 20.1) | 0 | 0 | 0/3 | 0 | yes |
| py_json | 62553, 62636 | **0.955** (0.954 to 0.972) | 3 | **2,089** (2,085 to 2,092) | **2,185** (2,148 to 2,189) | 1 | 0 | 0/3 | 0 | yes |
| py_sqlite | 81491, 86073 | **0.688** (0.688 to 0.689) | 3 | **2,935** (2,928 to 2,967) | **4,258** (4,255 to 4,311) | 1 | 0 | 0/3 | 0 | yes |
| np_blas | 30199, 30249 | **0.789** (0.786 to 0.79) | 3 | **1,017** (1,017 to 1,020) | **1,292** (1,286 to 1,294) | 6 | 0 | 0/3 | 0 | no, from line 0 |
| np_blas_mt | 853, 853 | **0.459** (0.457 to 0.465) | 3 | **28.5** (28.5 to 28.7) | **62** (61.7 to 62.4) | 12 | 0 | 0/3 | 0 | no, from line 0 |
| np_sort | 7205, 7309 | **0.252** (0.251 to 0.257) | 3 | **247** (246 to 251) | **979** (979 to 984) | 56 | 0 | 3/3 | 0 | yes |
| np_ufunc | 13766, 13851 | **0.351** (0.35 to 0.355) | 3 | **464** (460 to 465) | **1,312** (1,310 to 1,326) | 18 | 0 | 3/3 | 0 | no, from line 0 |
| torch_mlp | 30842, 31038 | **0.337** (0.337 to 0.339) | 3 | **1,052** (1,043 to 1,056) | **3,101** (3,094 to 3,132) | 33 | 0 | 3/3 | 0 | no, from line 0 |
| torch_tf | 1272, 1295 | **0.995** (0.955 to 1.02) | 3 | **44.1** (42.6 to 45.9) | **44.6** (44.3 to 45.1) | 89 | 0 | 3/3 | 0 | no, from line 0 |
| torch_conv | 1623, 1625 | **0.436** (0.433 to 0.48) | 3 | **55.1** (54.8 to 55.1) | **126** (114 to 127) | 13 | 0 | 0/3 | 0 | no, from line 0 |
| node_json | 129371, 129503 | **0.78** (0.778 to 0.792) | 3 | **4,327** (4,317 to 4,337) | **5,535** (5,477 to 5,560) | 2 | 0 | 0/3 | 0 | yes |
| java | 103561, 103625 | **0.798** (0.792 to 0.804) | 3 | **3,498** (3,496 to 3,499) | **4,385** (4,352 to 4,417) | 93 | 0 | 0/3 | 0 | yes |
| redis | 244609, 250856 | **1.01** (0.911 to 1.02) | 3 | **8,299** (8,043 to 8,607) | **8,477** (8,255 to 8,824) | 2 | 0 | 0/3 | 0 | yes |
| sqlite_cli | 92666, 93184 | **0.935** (0.911 to 0.95) | 3 | **3,120** (3,104 to 3,183) | **3,405** (3,286 to 3,407) | 1 | 0 | 0/3 | 0 | yes |
| gzip | 6874, 6889 | **1** (0.989 to 1) | 3 | **231** (229 to 231) | **230** (230 to 231) | 0 | 0 | 0/3 | 0 | yes |
| zstd | 9662, 9722 | **0.999** (0.999 to 1.01) | 3 | **324** (324 to 327) | **324** (320 to 327) | 0 | 0 | 0/3 | 0 | yes |
| xz | 10397, 10402 | **0.791** (0.785 to 0.793) | 3 | **349** (349 to 352) | **445** (440 to 445) | 1 | 0 | 0/3 | 0 | yes |
| openssl | 15985, 16032 | **0.547** (0.546 to 0.552) | 3 | **538** (538 to 540) | **983** (973 to 989) | 45 | 0 | 3/3 | 0 | yes |
| x264 | 3359, 3362 | **0.562** (0.557 to 0.567) | 3 | **114** (113 to 114) | **202** (201 to 203) | 70 | 0 | 0/3 | 0 | yes |
| x265 | 1573, 1613 | **0.451** (0.449 to 0.459) | 3 | **54.5** (53 to 54.8) | **119** (118 to 121) | 94 | 0 | 2/3 | 0 | no, from line 0 |
| ffmpeg_av1 | 11014, 11109 | **0.858** (0.856 to 0.873) | 3 | **379** (379 to 385) | **442** (442 to 442) | 296 | 0 | 3/3 | 0 | yes |
| llama | 0, 0 | - | 0 | - | - | 27 | 0 | 0/1 | 0 | no, from line 0 |
| llama_avx512 | 113, 113 | **0.713** (0.713 to 0.732) | 3 | **3.8** (3.8 to 3.9) | **5.33** (5.33 to 5.33) | 48 | 0 | 0/3 | 0 | no, from line 0 |
| go_hash | 131305, 131907 | **0.964** (0.955 to 0.972) | 3 | **4,395** (4,350 to 4,414) | **4,555** (4,543 to 4,558) | 16 | 0 | 3/3 | 0 | yes |
| regs | 15718, 15742 | - | 0 | - | - | 0 | 0 | 0/3 | 0 | - |
| regs_vex | 31079, 31211 | - | 0 | - | - | 0 | 0 | 0/3 | 0 | - |
| in_handler | 40013, 40160 | - | 0 | - | - | 1 | 0 | 3/3 | 0 | - |
| throw | 113655, 114656 | **0.626** (0.62 to 0.637) | 3 | **3,829** (3,799 to 3,859) | **6,162** (5,967 to 6,178) | 2 | 0 | 0/3 | 0 | yes |

Geometric mean of the medians of 25 real programs: **0.69**, on AMD EPYC 7763 64-Core Processor. Without a speed, because no wake passed: llama.

### Second wakes

The same snapshot again, with the translations of the first wake beside it.

| Program | Wakes | Outcome | Lines checked (fewest) | Traps, first wake | Traps, second wake | Speed, second divided by first |
|---|---:|---|---:|---:|---:|---:|
| bash_loop | 3 | **3**/3 | 691157 | **0** (0 to 0) | **0** (0 to 0) | **0.999** (0.996 to 1) |
| perl_text | 3 | **3**/3 | 265327 | **0** (0 to 0) | **0** (0 to 0) | **1** (1 to 1) |
| py_idle | 3 | **3**/3 | 599 | **0** (0 to 0) | **0** (0 to 0) | **0.995** (0.995 to 0.995) |
| py_json | 3 | **3**/3 | 62367 | **1** (1 to 1) | **0** (0 to 0) | **1** (0.998 to 1) |
| py_sqlite | 3 | **3**/3 | 82014 | **1** (1 to 1) | **0** (0 to 0) | **1** (1 to 1) |
| np_blas | 3 | **3**/3 | 30494 | **6** (4 to 6) | **0** (0 to 0) | **1.01** (0.997 to 1.01) |
| np_blas_mt | 3 | **3**/3 | 857 | **12** (8 to 14) | **0** (0 to 0) | **1** (0.997 to 1.01) |
| np_sort | 3 | **3**/3 | 7382 | **56** (55 to 60) | **0** (0 to 0) | **1** (0.991 to 1.01) |
| np_ufunc | 3 | **3**/3 | 13845 | **18** (18 to 18) | **0** (0 to 0) | **1.01** (0.992 to 1.01) |
| torch_mlp | 3 | **3**/3 | 31267 | **33** (32 to 33) | **0** (0 to 0) | **1** (0.993 to 1.02) |
| torch_tf | 3 | **3**/3 | 1368 | **89** (88 to 89) | **0** (0 to 0) | **1.05** (0.985 to 1.07) |
| torch_conv | 3 | **3**/3 | 1656 | **13** (13 to 13) | **0** (0 to 0) | **1.01** (1.01 to 1.01) |
| node_json | 3 | **3**/3 | 129554 | **2** (2 to 2) | **0** (0 to 0) | **1** (0.997 to 1) |
| java | 3 | **3**/3 | 104013 | **93** (92 to 93) | **61** (60 to 61) | **0.999** (0.996 to 1) |
| redis | 3 | **3**/3 | 243818 | **2** (2 to 2) | **0** (0 to 0) | **0.996** (0.991 to 1.03) |
| sqlite_cli | 3 | **3**/3 | 93862 | **1** (1 to 1) | **0** (0 to 0) | **1.01** (0.996 to 1.03) |
| gzip | 3 | **3**/3 | 6905 | **0** (0 to 0) | **0** (0 to 0) | **1** (0.995 to 1.01) |
| zstd | 3 | **3**/3 | 9593 | **0** (0 to 0) | **0** (0 to 0) | **0.993** (0.978 to 0.997) |
| xz | 3 | **3**/3 | 10370 | **1** (1 to 1) | **0** (0 to 0) | **0.992** (0.985 to 0.999) |
| openssl | 3 | **3**/3 | 16132 | **45** (44 to 45) | **0** (0 to 0) | **1** (0.998 to 1) |
| x264 | 3 | **3**/3 | 3372 | **70** (70 to 78) | **0** (0 to 0) | **0.993** (0.99 to 1) |
| x265 | 3 | **3**/3 | 1614 | **94** (91 to 114) | **0** (0 to 0) | **1** (0.987 to 1) |
| ffmpeg_av1 | 3 | **3**/3 | 11283 | **296** (293 to 297) | **0** (0 to 0) | **0.999** (0.997 to 1.02) |
| llama | 1 | **0**/1, 1 dead | 0 | **27** (27 to 27) | **2** (2 to 2) | - |
| llama_avx512 | 3 | **3**/3 | 111 | **48** (46 to 48) | **0** (0 to 0) | **0.974** (0.974 to 1.03) |
| go_hash | 3 | **3**/3 | 131117 | **16** (16 to 17) | **0** (0 to 0) | **0.998** (0.99 to 1) |
| regs | 3 | **3**/3 | 15780 | **0** (0 to 0) | **0** (0 to 0) | **1** (0.999 to 1) |
| regs_vex | 3 | **3**/3 | 31217 | **0** (0 to 0) | **0** (0 to 0) | **1** (0.999 to 1) |
| in_handler | 3 | **3**/3 | 39406 | **1** (1 to 2) | **0** (0 to 0) | **0.979** (0.975 to 0.985) |
| throw | 3 | **3**/3 | 113902 | **2** (1 to 3) | **0** (0 to 0) | **1** (0.984 to 1.01) |

### Cold start

Seconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. "Woken again": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).

| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |
|---|---:|---:|---:|---:|---:|---:|---:|
| bash_loop | 3 | **0.038** (0.037 to 0.04) | **0.023** (0.018 to 0.026) | **0.002** (0.002 to 0.002) | **0.038** (0.037 to 0.04) | **0.023** (0.018 to 0.026) | **0.002** (0.002 to 0.002) |
| perl_text | 3 | **0.04** (0.04 to 0.04) | **0.02** (0.02 to 0.021) | **0.002** (0.002 to 0.002) | **0.04** (0.04 to 0.04) | **0.02** (0.02 to 0.021) | **0.002** (0.002 to 0.002) |
| py_idle | 3 | **0.044** (0.043 to 0.044) | **0.023** (0.022 to 0.024) | **0.013** (0.013 to 0.013) | **0.044** (0.043 to 0.044) | **0.023** (0.022 to 0.024) | **0.013** (0.013 to 0.013) |
| py_json | 3 | **0.059** (0.059 to 0.06) | **0.039** (0.037 to 0.039) | **0.021** (0.021 to 0.021) | **0.059** (0.059 to 0.06) | **0.039** (0.037 to 0.039) | **0.021** (0.021 to 0.021) |
| py_sqlite | 3 | **0.055** (0.054 to 0.056) | **0.038** (0.038 to 0.039) | **0.017** (0.017 to 0.017) | **0.237** (0.054 to 1.52) | **0.266** (0.038 to 1.5) | **0.017** (0.017 to 0.017) |
| np_blas | 3 | **0.127** (0.125 to 0.17) | **0.069** (0.068 to 0.071) | **0.084** (0.08 to 0.088) | **0.17** (0.125 to 0.788) | **0.069** (0.068 to 0.071) | **0.084** (0.08 to 0.088) |
| np_blas_mt | 3 | **0.156** (0.08 to 0.199) | **0.093** (0.082 to 0.109) | **0.121** (0.121 to 0.124) | **0.199** (0.156 to 0.204) | **0.093** (0.082 to 0.109) | **0.121** (0.121 to 0.124) |
| np_sort | 3 | **0.313** (0.276 to 0.583) | **0.095** (0.089 to 0.098) | **0.076** (0.076 to 0.078) | **0.575** (0.547 to 0.583) | **0.095** (0.089 to 0.098) | **0.076** (0.076 to 0.078) |
| np_ufunc | 3 | **0.067** (0.066 to 0.07) | **0.067** (0.066 to 0.071) | **0.076** (0.074 to 0.076) | **0.067** (0.066 to 0.07) | **0.067** (0.066 to 0.071) | **0.076** (0.074 to 0.076) |
| torch_mlp | 3 | **0.507** (0.496 to 0.516) | **0.161** (0.16 to 0.166) | **1.16** (1.11 to 1.22) | **0.507** (0.496 to 0.516) | **0.161** (0.16 to 0.166) | **1.16** (1.11 to 1.22) |
| torch_tf | 3 | **0.412** (0.401 to 0.465) | **0.212** (0.21 to 0.221) | **4.06** (4.03 to 4.06) | **0.465** (0.401 to 0.489) | **0.212** (0.21 to 0.221) | **4.06** (4.03 to 4.06) |
| torch_conv | 3 | **0.548** (0.498 to 0.612) | **0.182** (0.173 to 0.185) | **1.12** (1.12 to 1.13) | **0.622** (0.612 to 0.674) | **0.182** (0.173 to 0.185) | **1.12** (1.12 to 1.13) |
| node_json | 3 | **0.114** (0.106 to 0.121) | **0.062** (0.052 to 0.063) | **0.023** (0.023 to 0.023) | **0.114** (0.106 to 0.121) | **0.062** (0.052 to 0.063) | **0.025** (0.023 to 0.031) |
| java | 3 | **0.312** (0.296 to 0.372) | **0.171** (0.166 to 0.183) | **0.11** (0.106 to 0.115) | **0.312** (0.296 to 0.372) | **0.171** (0.166 to 0.183) | **0.319** (0.316 to 0.344) |
| redis | 3 | **0.082** (0.081 to 0.083) | **0.064** (0.063 to 0.065) | **0.127** (0.127 to 0.127) | **0.082** (0.081 to 0.083) | **0.064** (0.063 to 0.065) | **1.14** (0.127 to 2.21) |
| sqlite_cli | 3 | **0.071** (0.071 to 0.075) | **0.036** (0.035 to 0.036) | **0.013** (0.013 to 0.013) | **0.071** (0.071 to 0.075) | **0.036** (0.035 to 0.036) | **0.013** (0.013 to 0.013) |
| gzip | 3 | **0.09** (0.085 to 0.092) | **0.041** (0.04 to 0.044) | **0.067** (0.065 to 0.067) | **0.09** (0.085 to 0.092) | **0.041** (0.04 to 0.044) | **0.067** (0.065 to 0.067) |
| zstd | 3 | **0.108** (0.106 to 0.113) | **0.059** (0.058 to 0.06) | **0.061** (0.061 to 0.061) | **0.108** (0.106 to 0.113) | **0.059** (0.058 to 0.06) | **0.061** (0.061 to 0.061) |
| xz | 3 | **0.166** (0.157 to 0.168) | **0.078** (0.066 to 0.083) | **0.114** (0.112 to 0.115) | **0.166** (0.157 to 0.168) | **0.078** (0.066 to 0.083) | **0.114** (0.112 to 0.115) |
| openssl | 3 | **0.061** (0.056 to 0.065) | **0.045** (0.043 to 0.047) | **0.007** (0.007 to 0.007) | **0.184** (0.175 to 0.186) | **0.045** (0.043 to 0.047) | **0.007** (0.007 to 0.007) |
| x264 | 3 | **0.324** (0.32 to 0.351) | **0.195** (0.193 to 0.197) | **0.196** (0.194 to 0.197) | **0.324** (0.32 to 0.351) | **0.195** (0.193 to 0.197) | **0.196** (0.194 to 0.197) |
| x265 | 3 | **0.695** (0.682 to 0.738) | **0.218** (0.176 to 0.227) | **0.228** (0.217 to 0.229) | **0.738** (0.695 to 1.07) | **0.218** (0.176 to 0.227) | **0.228** (0.217 to 0.229) |
| ffmpeg_av1 | 3 | **0.2** (0.198 to 0.203) | **0.216** (0.214 to 0.216) | **0.055** (0.054 to 0.057) | **0.955** (0.946 to 0.964) | **0.216** (0.214 to 0.216) | **0.055** (0.054 to 0.057) |
| llama_avx512 | 3 | **0.322** (0.291 to 0.398) | **0.264** (0.219 to 0.3) | **0.282** (0.279 to 0.284) | **0.322** (0.291 to 0.398) | **0.264** (0.219 to 0.3) | **0.282** (0.279 to 0.851) |
| go_hash | 3 | **0.044** (0.034 to 0.046) | **0.04** (0.04 to 0.04) | **0.002** (0.002 to 0.002) | **0.044** (0.034 to 0.046) | **0.04** (0.04 to 0.04) | **0.002** (0.002 to 0.002) |
| throw | 3 | **0.052** (0.052 to 0.053) | **0.029** (0.028 to 0.032) | **0.002** (0.002 to 0.002) | **0.052** (0.052 to 0.053) | **0.029** (0.028 to 0.032) | **0.002** (0.002 to 0.002) |

## Builds compared, same snapshots

| Program | Snapshot | transplant | transplant@e36101c4bd8b | transplant@e36101c4bd8b+cached |
|---|---|---|---|---|
| bash_loop | snap-1 snap0 | **1**/1 | **1**/1 | **1**/1 |
| bash_loop | snap-1 snap1 | **1**/1 | **1**/1 | **1**/1 |
| bash_loop | snap-1 snap2 | **1**/1 | **1**/1 | **1**/1 |
| ffmpeg_av1 | snap-10 snap0 | **1**/1 | **1**/1 | **1**/1 |
| ffmpeg_av1 | snap-10 snap1 | **1**/1 | **1**/1 | **1**/1 |
| ffmpeg_av1 | snap-10 snap2 | **1**/1 | **1**/1 | **1**/1 |
| go_hash | snap-5 snap0 | **1**/1 | **1**/1 | **1**/1 |
| go_hash | snap-5 snap1 | **1**/1 | **1**/1 | **1**/1 |
| go_hash | snap-5 snap2 | **1**/1 | **1**/1 | **1**/1 |
| gzip | snap-10 snap0 | **1**/1 | **1**/1 | **1**/1 |
| gzip | snap-10 snap1 | **1**/1 | **1**/1 | **1**/1 |
| gzip | snap-10 snap2 | **1**/1 | **1**/1 | **1**/1 |
| in_handler | snap-10 snap0 | **1**/1 | **1**/1 | **1**/1 |
| in_handler | snap-10 snap1 | **1**/1 | **1**/1 | **1**/1 |
| in_handler | snap-10 snap2 | **1**/1 | **1**/1 | **1**/1 |
| java | snap-3 snap0 | **1**/1 | **1**/1 | **1**/1 |
| java | snap-3 snap1 | **1**/1 | **1**/1 | **1**/1 |
| java | snap-3 snap2 | **1**/1 | **1**/1 | **1**/1 |
| llama | snap-4 snap0 | **0**/1, 1 dead | **0**/1, 1 dead | **0**/1, 1 dead |
| llama_avx512 | snap-10 snap0 | **1**/1 | **1**/1 | **1**/1 |
| llama_avx512 | snap-10 snap1 | **1**/1 | **1**/1 | **1**/1 |
| llama_avx512 | snap-10 snap2 | **1**/1 | **1**/1 | **1**/1 |
| node_json | snap-10 snap0 | **1**/1 | **1**/1 | **1**/1 |
| node_json | snap-10 snap1 | **1**/1 | **1**/1 | **1**/1 |
| node_json | snap-10 snap2 | **1**/1 | **1**/1 | **1**/1 |
| np_blas | snap-4 snap0 | **1**/1 | **1**/1 | **1**/1 |
| np_blas | snap-4 snap1 | **1**/1 | **1**/1 | **1**/1 |
| np_blas | snap-4 snap2 | **1**/1 | **1**/1 | **1**/1 |
| np_blas_mt | snap-10 snap0 | **1**/1 | **1**/1 | **1**/1 |
| np_blas_mt | snap-10 snap1 | **1**/1 | **1**/1 | **1**/1 |
| np_blas_mt | snap-10 snap2 | **1**/1 | **1**/1 | **1**/1 |
| np_sort | snap-5 snap0 | **1**/1 | **1**/1 | **1**/1 |
| np_sort | snap-5 snap1 | **1**/1 | **1**/1 | **1**/1 |
| np_sort | snap-5 snap2 | **1**/1 | **1**/1 | **1**/1 |
| np_ufunc | snap-10 snap0 | **1**/1 | **1**/1 | **1**/1 |
| np_ufunc | snap-10 snap1 | **1**/1 | **1**/1 | **1**/1 |
| np_ufunc | snap-10 snap2 | **1**/1 | **1**/1 | **1**/1 |
| openssl | snap-11 snap0 | **1**/1 | **1**/1 | **1**/1 |
| openssl | snap-11 snap1 | **1**/1 | **1**/1 | **1**/1 |
| openssl | snap-11 snap2 | **1**/1 | **1**/1 | **1**/1 |
| perl_text | snap-11 snap0 | **1**/1 | **1**/1 | **1**/1 |
| perl_text | snap-11 snap1 | **1**/1 | **1**/1 | **1**/1 |
| perl_text | snap-11 snap2 | **1**/1 | **1**/1 | **1**/1 |
| py_idle | snap-10 snap0 | **1**/1 | **1**/1 | **1**/1 |
| py_idle | snap-10 snap1 | **1**/1 | **1**/1 | **1**/1 |
| py_idle | snap-10 snap2 | **1**/1 | **1**/1 | **1**/1 |
| py_json | snap-2 snap0 | **1**/1 | **1**/1 | **1**/1 |
| py_json | snap-2 snap1 | **1**/1 | **1**/1 | **1**/1 |
| py_json | snap-2 snap2 | **1**/1 | **1**/1 | **1**/1 |
| py_sqlite | snap-10 snap0 | **1**/1 | **1**/1 | **1**/1 |
| py_sqlite | snap-10 snap1 | **1**/1 | **1**/1 | **1**/1 |
| py_sqlite | snap-10 snap2 | **1**/1 | **1**/1 | **1**/1 |
| redis | snap-10 snap0 | **1**/1 | **1**/1 | **1**/1 |
| redis | snap-10 snap1 | **1**/1 | **1**/1 | **1**/1 |
| redis | snap-10 snap2 | **1**/1 | **1**/1 | **1**/1 |
| regs | snap-10 snap0 | **1**/1 | **1**/1 | **1**/1 |
| regs | snap-10 snap1 | **1**/1 | **1**/1 | **1**/1 |
| regs | snap-10 snap2 | **1**/1 | **1**/1 | **1**/1 |
| regs_vex | snap-1 snap0 | **1**/1 | **1**/1 | **1**/1 |
| regs_vex | snap-1 snap1 | **1**/1 | **1**/1 | **1**/1 |
| regs_vex | snap-1 snap2 | **1**/1 | **1**/1 | **1**/1 |
| sqlite_cli | snap-5 snap0 | **1**/1 | **1**/1 | **1**/1 |
| sqlite_cli | snap-5 snap1 | **1**/1 | **1**/1 | **1**/1 |
| sqlite_cli | snap-5 snap2 | **1**/1 | **1**/1 | **1**/1 |
| throw | snap-12 snap0 | **1**/1 | **1**/1 | **1**/1 |
| throw | snap-12 snap1 | **1**/1 | **1**/1 | **1**/1 |
| throw | snap-12 snap2 | **1**/1 | **1**/1 | **1**/1 |
| torch_conv | snap-12 snap0 | **1**/1 | **1**/1 | **1**/1 |
| torch_conv | snap-12 snap1 | **1**/1 | **1**/1 | **1**/1 |
| torch_conv | snap-12 snap2 | **1**/1 | **1**/1 | **1**/1 |
| torch_mlp | snap-1 snap0 | **1**/1 | **1**/1 | **1**/1 |
| torch_mlp | snap-1 snap1 | **1**/1 | **1**/1 | **1**/1 |
| torch_mlp | snap-1 snap2 | **1**/1 | **1**/1 | **1**/1 |
| torch_tf | snap-10 snap0 | **1**/1 | **1**/1 | **1**/1 |
| torch_tf | snap-10 snap1 | **1**/1 | **1**/1 | **1**/1 |
| torch_tf | snap-10 snap2 | **1**/1 | **1**/1 | **1**/1 |
| x264 | snap-10 snap0 | **1**/1 | **1**/1 | **1**/1 |
| x264 | snap-10 snap1 | **1**/1 | **1**/1 | **1**/1 |
| x264 | snap-10 snap2 | **1**/1 | **1**/1 | **1**/1 |
| x265 | snap-2 snap0 | **1**/1 | **1**/1 | **1**/1 |
| x265 | snap-2 snap1 | **1**/1 | **1**/1 | **1**/1 |
| x265 | snap-2 snap2 | **1**/1 | **1**/1 | **1**/1 |
| xz | snap-1 snap0 | **1**/1 | **1**/1 | **1**/1 |
| xz | snap-1 snap1 | **1**/1 | **1**/1 | **1**/1 |
| xz | snap-1 snap2 | **1**/1 | **1**/1 | **1**/1 |
| zstd | snap-5 snap0 | **1**/1 | **1**/1 | **1**/1 |
| zstd | snap-5 snap1 | **1**/1 | **1**/1 | **1**/1 |
| zstd | snap-5 snap2 | **1**/1 | **1**/1 | **1**/1 |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| bash_loop | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 375879 |
| bash_loop | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 738678 |
| ffmpeg_av1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 7493 |
| ffmpeg_av1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 10147 |
| go_hash | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 72673 |
| go_hash | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 61388 |
| gzip | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 3670 |
| gzip | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 3827 |
| java | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 85256 |
| java | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 100738 |
| llama | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/1, first difference at line 0 | 0 |
| llama | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 0/1, first difference at line 0 | 0 |
| llama_avx512 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| llama_avx512 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 68 |
| node_json | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 86525 |
| node_json | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 133709 |
| np_blas | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 23137 |
| np_blas_mt | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas_mt | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 1187 |
| np_sort | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 15537 |
| np_sort | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 31402 |
| np_ufunc | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_ufunc | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 34740 |
| openssl | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 15555 |
| openssl | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 37101 |
| perl_text | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 144143 |
| perl_text | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 278517 |
| py_idle | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 320 |
| py_idle | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 320 |
| py_json | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 34117 |
| py_json | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 42540 |
| py_sqlite | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 69214 |
| py_sqlite | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 138445 |
| redis | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 130489 |
| redis | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 204187 |
| sqlite_cli | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 53811 |
| sqlite_cli | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 83234 |
| throw | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 89144 |
| throw | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 99911 |
| torch_conv | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_conv | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 3420 |
| torch_mlp | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_mlp | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 108114 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 1043 |
| x264 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 3404 |
| x264 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 5242 |
| x265 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| x265 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 0/1, first difference at line 0 | 0 |
| xz | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 7029 |
| xz | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 7438 |
| zstd | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 5120 |
| zstd | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 6178 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| bash_loop | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **1** (1 to 1) | **7** (7 to 7) | - | 0 |
| java | Intel | AMD, no AVX-512 | 6 | **161** (161 to 161) | **143** (143 to 143) | **22** (22 to 25) | - | 0 |
| llama | Intel | AMD, no AVX-512 | 2 | **39** (39 to 39) | **1** (1 to 1) | **13** (13 to 13) | - | 0 |
| np_blas | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **812** (812 to 812) | **44** (41 to 49) | - | 0 |
| openssl | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **17** (17 to 17) | **8** (8 to 9) | - | 0 |
| perl_text | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **1** (1 to 1) | **10** (9 to 12) | - | 0 |
| py_json | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **787** (787 to 787) | **18** (17 to 19) | - | 0 |
| regs_vex | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **1** (1 to 1) | **5** (4 to 6) | - | 0 |
| throw | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **1** (1 to 1) | **8.5** (8 to 9) | - | 0 |
| torch_conv | Intel | AMD, no AVX-512 | 6 | **946** (946 to 946) | **1,284** (1,284 to 1,284) | **178** (178 to 182) | - | 0 |
| torch_mlp | Intel | AMD, no AVX-512 | 6 | **946** (946 to 946) | **1,284** (1,284 to 1,284) | **180** (177 to 183) | - | 0 |
| x265 | Intel | AMD, no AVX-512 | 6 | **117** (117 to 117) | **16,211** (16,211 to 16,211) | **74.5** (72 to 78) | - | 0 |
| xz | Intel | AMD, no AVX-512 | 6 | **78** (78 to 78) | **1,576** (1,576 to 1,576) | **45** (45 to 47) | - | 0 |

## Failures of transplant (first and second wakes, third ones): 3

- `transplant`: **llama** `snap-4/llama/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-4`): dead after 0.16 s, 0 good lines; first bad: null; stats {"traps": 27, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0} tool: `'92a\n           1 enter at 0x7f8cfdac8720\n           1 enter at 0x7f8cfdad0f90\n           1 enter at 0x7f8cfdaeb950\n           1 enter at 0x7f8cfdaebb94\n           1 enter at 0x7f8cfdb02f2e\n           1 enter at 0x7f8cfdb07d18\n           1 enter at 0x7f8cfdb4bcc2\n           1 enter at 0x7f8cfdb4c3e6\n'` stderr: `' is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\n'`
- `transplant+cached`: **llama** `snap-4/llama/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-4`): dead after 0.04 s, 0 good lines; first bad: null; stats {"traps": 2, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0} tool: `'0: 1 x 392 us", "signal 18 event 0: 1 x 12 us", "signal 4 event 0: 2 x 101 us", "signal 5 event 128: 1 x 10 us", "where threads stand: 1 x 852 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n           1 enter at 0x7f8cfdaa62d9\n           1 enter at 0x7f8cfdac592a\n'` stderr: `' is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\n'`
- `transplant+third`: **llama** `snap-4/llama/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-4`): dead after 0.04 s, 0 good lines; first bad: null; stats {"traps": 2, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0} tool: `' 0: 1 x 508 us", "signal 18 event 0: 1 x 14 us", "signal 4 event 0: 2 x 90 us", "signal 5 event 128: 1 x 11 us", "where threads stand: 1 x 873 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n           1 enter at 0x7f8cfdaa62d9\n           1 enter at 0x7f8cfdac592a\n'` stderr: `' is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\n'`

## Failures of the older version that is woken for comparison: 2

- `transplant@e36101c4bd8b`: **llama** `snap-4/llama/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-4`): dead after 0.15 s, 0 good lines; first bad: null; stats {"traps": 27, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0} tool: `'92a\n           1 enter at 0x7f8cfdac8720\n           1 enter at 0x7f8cfdad0f90\n           1 enter at 0x7f8cfdaeb950\n           1 enter at 0x7f8cfdaebb94\n           1 enter at 0x7f8cfdb02f2e\n           1 enter at 0x7f8cfdb07d18\n           1 enter at 0x7f8cfdb4bcc2\n           1 enter at 0x7f8cfdb4c3e6\n'` stderr: `' is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\n'`
- `transplant@e36101c4bd8b+cached`: **llama** `snap-4/llama/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-4`): dead after 0.04 s, 0 good lines; first bad: null; stats {"traps": 2, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0} tool: `'t 0: 1 x 382 us", "signal 18 event 0: 1 x 50 us", "signal 4 event 0: 2 x 89 us", "signal 5 event 128: 1 x 9 us", "where threads stand: 1 x 828 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n           1 enter at 0x7f8cfdaa62d9\n           1 enter at 0x7f8cfdac592a\n'` stderr: `' is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\n'`

## Failures of the control with the software model outside the program (`transplant+trap`): none



## Failures of the software-only control (`transplant+soft`), which is not the normal mode: none



## Failures of plain CRIU between machines that both have AVX-512: 4

- `criu`: **java** `snap-3/java/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-15`): wrong line after 0.35 s, 1568 good lines; first bad: {"line": 1568, "got": "#", "want": "59596 b46fd291ea099c0b"}
- `criu`: **java** `snap-3/java/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-15`): wrong line after 0.23 s, 779 good lines; first bad: {"line": 779, "got": "#", "want": "68145 c580476801641ed8"}
- `criu`: **java** `snap-3/java/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-15`): wrong line after 0.31 s, 1261 good lines; first bad: {"line": 1261, "got": "#", "want": "74555 7e9ee97956bd1d7e"}
- `criu`: **llama** `snap-4/llama/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-16`): dead after 0.0 s, 0 good lines; first bad: null; kernel ['llm[1460943]: segfault at 100000070 ip 00007f8cfe38bfd4 sp 00007ffdb588bed8 error 4 in libggml-base.so[29fd4,7f8cfe373000+6a000] likely on CPU 3 (core 1, socket 0)']

## How the other tools failed (most common last words)

- criu: 3 x ('different', (), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1046237] trap invalid opcode ip:7fc068fa1e84 sp:7ffca03e7068 error:0 in libc.so.6[1a1e84,7fc',), 'None', '')
- criu: 3 x ('dead', ('traps: regs[1546846] trap invalid opcode ip:5563096ed27c sp:7ffe7dbbf900 error:0 in regs[127c,5563096ed000+100',), 'None', '')
- criu: 3 x ('dead', (), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1088466] trap invalid opcode ip:7f0fb3f98694 sp:7ffebdb752f8 error:0 in libc.so.6[198694,7f0',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1324008] trap invalid opcode ip:7f0258da164d sp:7fffac654b88 error:0 in libc.so.6[1a164d,7f0',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 689949 | 30.04 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 691157 | 30.04 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 691831 | 30.03 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 227518 | 10.02 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 230677 | 10.02 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 689542 | 30.03 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 694982 | 30.04 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 229326 | 10.02 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 229350 | 10.03 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 691139 | 30.04 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 692406 | 30.04 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 229905 | 10.03 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 230006 | 10.03 |  |
| ffmpeg_av1 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 11014 | 30.0 |  |
| ffmpeg_av1 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11283 | 30.0 |  |
| ffmpeg_av1 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 11229 | 30.01 |  |
| ffmpeg_av1 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 3435 | 10.0 |  |
| ffmpeg_av1 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 3765 | 10.0 |  |
| ffmpeg_av1 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 11109 | 30.0 |  |
| ffmpeg_av1 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11521 | 30.0 |  |
| ffmpeg_av1 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 3501 | 10.0 |  |
| ffmpeg_av1 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 3756 | 10.0 |  |
| ffmpeg_av1 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 11195 | 30.0 |  |
| ffmpeg_av1 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11449 | 30.0 |  |
| ffmpeg_av1 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 3466 | 10.0 |  |
| ffmpeg_av1 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 3791 | 10.0 |  |
| go_hash | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| go_hash | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 131907 | 30.01 |  |
| go_hash | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 131643 | 30.0 |  |
| go_hash | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 131743 | 30.01 |  |
| go_hash | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 43654 | 10.01 |  |
| go_hash | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 44235 | 10.0 |  |
| go_hash | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| go_hash | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 131305 | 30.0 |  |
| go_hash | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 131117 | 30.0 |  |
| go_hash | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 43705 | 10.0 |  |
| go_hash | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 44129 | 10.0 |  |
| go_hash | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| go_hash | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 132101 | 30.0 |  |
| go_hash | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 131196 | 30.0 |  |
| go_hash | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 42677 | 10.0 |  |
| go_hash | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 43165 | 10.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6889 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6905 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 6926 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 2291 | 10.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 2296 | 10.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6899 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6915 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 2291 | 10.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 2296 | 10.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6874 | 30.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6905 | 30.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 2291 | 10.01 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 2307 | 10.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 40160 | 30.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 39444 | 30.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 39295 | 30.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 13600 | 10.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 13113 | 10.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 40708 | 30.01 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 39779 | 30.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 13602 | 10.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 13280 | 10.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 40013 | 30.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 39406 | 30.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 13446 | 10.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 13260 | 10.01 |  |
| java | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 103911 | 30.0 |  |
| java | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 104013 | 30.01 |  |
| java | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 104778 | 30.0 |  |
| java | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 33905 | 10.0 |  |
| java | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 34440 | 10.0 |  |
| java | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 103625 | 30.0 |  |
| java | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 104387 | 30.01 |  |
| java | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 34045 | 10.0 |  |
| java | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 34630 | 10.0 |  |
| java | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 103561 | 30.0 |  |
| java | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 104830 | 30.0 |  |
| java | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 34000 | 10.0 |  |
| java | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 34655 | 10.0 |  |
| llama | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | dead | 0 | 0.16 | 0.16 |
| llama | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | dead | 0 | 0.04 | 0.04 |
| llama | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | dead | 0 | 0.04 | 0.04 |
| llama | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | dead | 0 | 0.15 | 0.15 |
| llama | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | dead | 0 | 0.04 | 0.04 |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 113 | 30.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 116 | 30.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 116 | 30.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 38 | 10.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 38 | 10.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 115 | 30.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 115 | 30.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 36 | 10.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 38 | 10.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 113 | 30.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 111 | 30.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 37 | 10.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 38 | 10.0 |  |
| node_json | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 129371 | 30.0 |  |
| node_json | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 129806 | 30.0 |  |
| node_json | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 129442 | 30.0 |  |
| node_json | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 43108 | 10.0 |  |
| node_json | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 43035 | 10.0 |  |
| node_json | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 129503 | 30.0 |  |
| node_json | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 129554 | 30.0 |  |
| node_json | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 42783 | 10.01 |  |
| node_json | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 42832 | 10.0 |  |
| node_json | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 129585 | 30.0 |  |
| node_json | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 129850 | 30.0 |  |
| node_json | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 42842 | 10.0 |  |
| node_json | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 42978 | 10.0 |  |
| np_blas | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30249 | 30.0 |  |
| np_blas | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30494 | 30.0 |  |
| np_blas | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 30476 | 30.0 |  |
| np_blas | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 10065 | 10.0 |  |
| np_blas | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 10196 | 10.0 |  |
| np_blas | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30199 | 30.0 |  |
| np_blas | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30625 | 30.0 |  |
| np_blas | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 10043 | 10.0 |  |
| np_blas | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 10140 | 10.0 |  |
| np_blas | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30443 | 30.0 |  |
| np_blas | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30809 | 30.0 |  |
| np_blas | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 10041 | 10.0 |  |
| np_blas | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 10098 | 10.0 |  |
| np_blas_mt | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 853 | 30.0 |  |
| np_blas_mt | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 857 | 30.01 |  |
| np_blas_mt | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 853 | 30.0 |  |
| np_blas_mt | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 267 | 10.0 |  |
| np_blas_mt | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 280 | 10.0 |  |
| np_blas_mt | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 854 | 30.01 |  |
| np_blas_mt | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 859 | 30.0 |  |
| np_blas_mt | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 277 | 10.0 |  |
| np_blas_mt | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 285 | 10.0 |  |
| np_blas_mt | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 853 | 30.0 |  |
| np_blas_mt | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 858 | 30.0 |  |
| np_blas_mt | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 280 | 10.0 |  |
| np_blas_mt | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 284 | 10.0 |  |
| np_sort | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7309 | 30.0 |  |
| np_sort | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7479 | 30.0 |  |
| np_sort | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 7468 | 30.0 |  |
| np_sort | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 2377 | 10.0 |  |
| np_sort | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 2472 | 10.0 |  |
| np_sort | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7381 | 30.0 |  |
| np_sort | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7456 | 30.0 |  |
| np_sort | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 2342 | 10.0 |  |
| np_sort | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 2471 | 10.0 |  |
| np_sort | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7205 | 30.0 |  |
| np_sort | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7382 | 30.0 |  |
| np_sort | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 2333 | 10.0 |  |
| np_sort | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 2440 | 10.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 13766 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13909 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 13942 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 4561 | 10.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 4646 | 10.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 13851 | 30.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 14070 | 30.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 4556 | 10.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 4673 | 10.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 13915 | 30.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13845 | 30.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 4623 | 10.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 4675 | 10.0 |  |
| openssl | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15985 | 30.0 |  |
| openssl | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 16132 | 30.0 |  |
| openssl | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 16125 | 30.0 |  |
| openssl | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 5274 | 10.0 |  |
| openssl | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 5384 | 10.0 |  |
| openssl | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 16032 | 30.0 |  |
| openssl | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 16137 | 30.0 |  |
| openssl | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 5250 | 10.0 |  |
| openssl | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 5383 | 10.0 |  |
| openssl | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 16066 | 30.0 |  |
| openssl | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 16145 | 30.0 |  |
| openssl | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 5234 | 10.0 |  |
| openssl | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 5394 | 10.0 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 266150 | 30.0 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 266022 | 30.0 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 266940 | 30.0 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 88829 | 10.0 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 88545 | 10.0 |  |
| perl_text | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 266004 | 30.01 |  |
| perl_text | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 265685 | 30.0 |  |
| perl_text | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 88783 | 10.0 |  |
| perl_text | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 88695 | 10.0 |  |
| perl_text | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 265072 | 30.0 |  |
| perl_text | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 265327 | 30.0 |  |
| perl_text | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 88295 | 10.0 |  |
| perl_text | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 88467 | 10.0 |  |
| py_idle | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| py_idle | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 30.0 |  |
| py_idle | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_idle | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 599 | 30.0 |  |
| py_idle | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 200 | 10.0 |  |
| py_idle | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 200 | 10.0 |  |
| py_idle | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 30.0 |  |
| py_idle | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_idle | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 200 | 10.0 |  |
| py_idle | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 200 | 10.0 |  |
| py_idle | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 30.0 |  |
| py_idle | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_idle | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 200 | 10.0 |  |
| py_idle | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 200 | 10.0 |  |
| py_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 62553 | 30.0 |  |
| py_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 62447 | 30.0 |  |
| py_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 62376 | 30.0 |  |
| py_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 20643 | 10.0 |  |
| py_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 20938 | 10.0 |  |
| py_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 62678 | 30.0 |  |
| py_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 62547 | 30.0 |  |
| py_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 20789 | 10.0 |  |
| py_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 20943 | 10.0 |  |
| py_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 62636 | 30.0 |  |
| py_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 62367 | 30.0 |  |
| py_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 20589 | 10.0 |  |
| py_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 20777 | 10.0 |  |
| py_sqlite | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 81491 | 30.0 |  |
| py_sqlite | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 82014 | 30.0 |  |
| py_sqlite | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 81997 | 30.01 |  |
| py_sqlite | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 24745 | 10.0 |  |
| py_sqlite | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 24863 | 10.0 |  |
| py_sqlite | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 86073 | 30.01 |  |
| py_sqlite | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 86276 | 30.0 |  |
| py_sqlite | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 27678 | 10.0 |  |
| py_sqlite | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 27598 | 10.0 |  |
| py_sqlite | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 88058 | 30.0 |  |
| py_sqlite | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 88061 | 30.01 |  |
| py_sqlite | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 28763 | 10.0 |  |
| py_sqlite | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 28832 | 10.0 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 244609 | 30.01 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 243818 | 30.0 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 253457 | 30.0 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 83001 | 10.0 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 83016 | 10.01 |  |
| redis | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 250856 | 30.0 |  |
| redis | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 255469 | 30.0 |  |
| redis | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 83248 | 10.0 |  |
| redis | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 83011 | 10.0 |  |
| redis | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 252306 | 30.0 |  |
| redis | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 248572 | 30.0 |  |
| redis | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 82134 | 10.0 |  |
| redis | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 84652 | 10.0 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15742 | 30.0 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15808 | 30.0 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 15824 | 30.0 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 5252 | 10.0 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 5229 | 10.01 |  |
| regs | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15718 | 30.0 |  |
| regs | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15780 | 30.0 |  |
| regs | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 5247 | 10.0 |  |
| regs | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 5235 | 10.0 |  |
| regs | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15768 | 30.0 |  |
| regs | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15786 | 30.0 |  |
| regs | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 5254 | 10.0 |  |
| regs | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 5253 | 10.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 31302 | 30.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31281 | 30.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 31394 | 30.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 10408 | 10.01 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 10447 | 10.0 |  |
| regs_vex | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 31079 | 30.0 |  |
| regs_vex | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31265 | 30.0 |  |
| regs_vex | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 10381 | 10.0 |  |
| regs_vex | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 10354 | 10.0 |  |
| regs_vex | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 31211 | 30.0 |  |
| regs_vex | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31217 | 30.0 |  |
| regs_vex | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 10322 | 10.0 |  |
| regs_vex | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 10336 | 10.0 |  |
| sqlite_cli | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 92666 | 30.04 |  |
| sqlite_cli | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 93862 | 30.03 |  |
| sqlite_cli | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 94577 | 30.03 |  |
| sqlite_cli | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 31684 | 10.02 |  |
| sqlite_cli | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 32140 | 10.02 |  |
| sqlite_cli | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 94674 | 30.04 |  |
| sqlite_cli | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 95254 | 30.04 |  |
| sqlite_cli | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 31430 | 10.01 |  |
| sqlite_cli | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 31422 | 10.02 |  |
| sqlite_cli | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.02 |  |
| sqlite_cli | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 93184 | 30.04 |  |
| sqlite_cli | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 94416 | 30.04 |  |
| sqlite_cli | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 31187 | 10.03 |  |
| sqlite_cli | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 31061 | 10.01 |  |
| throw | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 114909 | 30.0 |  |
| throw | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 113902 | 30.0 |  |
| throw | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 111470 | 30.0 |  |
| throw | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 38385 | 10.01 |  |
| throw | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 38619 | 10.0 |  |
| throw | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 113655 | 30.0 |  |
| throw | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 113985 | 30.0 |  |
| throw | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 38161 | 10.0 |  |
| throw | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 38378 | 10.0 |  |
| throw | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 114656 | 30.0 |  |
| throw | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 115028 | 30.0 |  |
| throw | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 39009 | 10.0 |  |
| throw | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 38800 | 10.0 |  |
| torch_conv | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1633 | 30.0 |  |
| torch_conv | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1666 | 30.0 |  |
| torch_conv | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 1665 | 30.0 |  |
| torch_conv | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 524 | 10.0 |  |
| torch_conv | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 551 | 10.0 |  |
| torch_conv | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1625 | 30.0 |  |
| torch_conv | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1656 | 30.0 |  |
| torch_conv | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 524 | 10.0 |  |
| torch_conv | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 548 | 10.0 |  |
| torch_conv | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1623 | 30.0 |  |
| torch_conv | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1658 | 30.0 |  |
| torch_conv | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 525 | 10.0 |  |
| torch_conv | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 552 | 10.0 |  |
| torch_mlp | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 31038 | 30.0 |  |
| torch_mlp | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31267 | 30.0 |  |
| torch_mlp | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 29127 | 30.0 |  |
| torch_mlp | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 9978 | 10.0 |  |
| torch_mlp | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 10473 | 10.0 |  |
| torch_mlp | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30842 | 30.0 |  |
| torch_mlp | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31711 | 30.0 |  |
| torch_mlp | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 9989 | 10.0 |  |
| torch_mlp | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 10358 | 10.0 |  |
| torch_mlp | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 31157 | 30.01 |  |
| torch_mlp | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31730 | 30.0 |  |
| torch_mlp | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 9552 | 10.0 |  |
| torch_mlp | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 10391 | 10.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1295 | 30.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1368 | 30.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 1376 | 30.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 448 | 10.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 432 | 10.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1329 | 30.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1371 | 30.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 436 | 10.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 429 | 10.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1272 | 30.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1381 | 30.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 399 | 10.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 427 | 10.0 |  |
| x264 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3359 | 30.0 |  |
| x264 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3384 | 30.0 |  |
| x264 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 3385 | 30.0 |  |
| x264 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 1106 | 10.0 |  |
| x264 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 1118 | 10.0 |  |
| x264 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3362 | 30.0 |  |
| x264 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3372 | 30.0 |  |
| x264 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 1097 | 10.01 |  |
| x264 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 1124 | 10.0 |  |
| x264 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3386 | 30.0 |  |
| x264 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3387 | 30.0 |  |
| x264 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 1119 | 10.0 |  |
| x264 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 1138 | 10.0 |  |
| x265 | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1618 | 30.0 |  |
| x265 | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1641 | 30.0 |  |
| x265 | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 1647 | 30.0 |  |
| x265 | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 516 | 10.0 |  |
| x265 | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 547 | 10.0 |  |
| x265 | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1613 | 30.0 |  |
| x265 | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1630 | 30.0 |  |
| x265 | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 514 | 10.0 |  |
| x265 | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 536 | 10.0 |  |
| x265 | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1573 | 30.0 |  |
| x265 | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1614 | 30.0 |  |
| x265 | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 514 | 10.0 |  |
| x265 | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 541 | 10.01 |  |
| xz | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10464 | 30.0 |  |
| xz | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10384 | 30.0 |  |
| xz | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 10464 | 30.0 |  |
| xz | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 3433 | 10.0 |  |
| xz | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 3488 | 10.0 |  |
| xz | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10402 | 30.0 |  |
| xz | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10439 | 30.0 |  |
| xz | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 3432 | 10.0 |  |
| xz | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 3459 | 10.0 |  |
| xz | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10397 | 30.0 |  |
| xz | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10370 | 30.0 |  |
| xz | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 3421 | 10.0 |  |
| xz | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 3462 | 10.0 |  |
| zstd | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9764 | 30.0 |  |
| zstd | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9694 | 30.0 |  |
| zstd | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 9619 | 30.0 |  |
| zstd | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 3262 | 10.0 |  |
| zstd | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 3222 | 10.0 |  |
| zstd | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9722 | 30.0 |  |
| zstd | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9593 | 30.01 |  |
| zstd | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 3211 | 10.0 |  |
| zstd | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 3316 | 10.0 |  |
| zstd | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9662 | 30.0 |  |
| zstd | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9725 | 30.0 |  |
| zstd | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 3190 | 10.0 |  |
| zstd | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 3238 | 10.0 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1417483 | 30.04 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1356651 | 30.04 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1335689 | 30.05 |  |
| ffmpeg_av1 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 18204 | 30.0 |  |
| ffmpeg_av1 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 18062 | 30.0 |  |
| ffmpeg_av1 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 17894 | 30.0 |  |
| go_hash | snap-5 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 114906 | 30.0 |  |
| go_hash | snap-5 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 114695 | 30.01 |  |
| go_hash | snap-5 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 115026 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 7204 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 7261 | 30.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 7157 | 30.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 64556 | 30.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 64695 | 30.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 64771 | 30.01 |  |
| java | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 1568 | 0.35 | 0.35 |
| java | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 779 | 0.23 | 0.23 |
| java | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 1261 | 0.31 | 0.31 |
| llama | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 115 | 30.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 120 | 30.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 126 | 30.0 |  |
| node_json | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 255218 | 30.0 |  |
| node_json | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 253599 | 30.0 |  |
| node_json | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 251142 | 30.01 |  |
| np_blas | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 43828 | 30.0 |  |
| np_blas | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 43546 | 30.0 |  |
| np_blas | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 43648 | 30.0 |  |
| np_blas_mt | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 2308 | 30.0 |  |
| np_blas_mt | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 2284 | 30.0 |  |
| np_blas_mt | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 2294 | 30.0 |  |
| np_sort | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 59214 | 30.0 |  |
| np_sort | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 59002 | 30.01 |  |
| np_sort | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 59010 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 65822 | 30.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 64888 | 30.01 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 65476 | 30.0 |  |
| openssl | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 64526 | 30.0 |  |
| openssl | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 60102 | 30.0 |  |
| openssl | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 58238 | 30.0 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 512760 | 30.01 |  |
| perl_text | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 483162 | 30.0 |  |
| perl_text | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 449426 | 30.01 |  |
| py_idle | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 599 | 30.0 |  |
| py_idle | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 599 | 30.0 |  |
| py_idle | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 599 | 30.0 |  |
| py_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 80758 | 30.01 |  |
| py_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 79988 | 30.0 |  |
| py_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 79441 | 30.01 |  |
| py_sqlite | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 255776 | 30.0 |  |
| py_sqlite | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 256606 | 30.0 |  |
| py_sqlite | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 258042 | 30.01 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 409965 | 30.01 |  |
| redis | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 405094 | 30.0 |  |
| redis | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 405812 | 30.01 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 41285 | 30.0 |  |
| regs | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 41855 | 30.0 |  |
| regs | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 41845 | 30.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 38410 | 30.0 |  |
| regs_vex | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 38407 | 30.0 |  |
| regs_vex | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 38434 | 30.0 |  |
| sqlite_cli | snap-5 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 156130 | 30.04 |  |
| sqlite_cli | snap-5 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 154595 | 30.04 |  |
| sqlite_cli | snap-5 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 155119 | 30.05 |  |
| throw | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 200034 | 30.0 |  |
| throw | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 200354 | 30.0 |  |
| throw | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 199667 | 30.01 |  |
| torch_conv | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 5051 | 30.0 |  |
| torch_conv | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 5265 | 30.0 |  |
| torch_conv | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 5229 | 30.0 |  |
| torch_mlp | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 171860 | 30.01 |  |
| torch_mlp | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 170347 | 30.0 |  |
| torch_mlp | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 170458 | 30.01 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 1728 | 30.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 1748 | 30.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 1728 | 30.0 |  |
| x264 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 9308 | 30.01 |  |
| x264 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 9320 | 30.0 |  |
| x264 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 9449 | 30.0 |  |
| x265 | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 5944 | 30.0 |  |
| x265 | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 5976 | 30.0 |  |
| x265 | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 5968 | 30.0 |  |
| xz | snap-1 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 13741 | 30.0 |  |
| xz | snap-1 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 13727 | 30.0 |  |
| xz | snap-1 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 13661 | 30.0 |  |
| zstd | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 11775 | 30.0 |  |
| zstd | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 11744 | 30.0 |  |
| zstd | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 11886 | 30.0 |  |

</details>

## Not captured, not woken

- {"prog": "llama", "exit_code": -4, "original_alive_at_end": false, "truth_lines": 73, "snapshots": 1, "err": "..\nllama_context: non-unified KV cache requires ggml_set_rows() - forcing unified KV cache\nllama_context: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n"}
- {"prog": "llama", "snap": 1, "pid": 1460943, "ok": false, "after_start": 12.61, "random_wait": 3.324, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1460943: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}
- {"prog": "llama", "snap": 2, "pid": 1460943, "ok": false, "after_start": 13.75, "random_wait": 1.073, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1460943: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}

Machines: AMD EPYC 9V45 96-Core Processor (AVX-512) x4; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x3; AMD EPYC 9V74 80-Core Processor (AVX-512) x3; Intel(R) Xeon(R) 6975P-C (AVX-512) x3; AMD EPYC 7763 64-Core Processor (no AVX-512) x5
