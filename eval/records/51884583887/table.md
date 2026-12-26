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
| java | 6 | 0 / 0 of 78 | **0**/3, 3 different | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| redis | 6 | 0 / 0 of 36 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| sqlite_cli | 6 | 0 / 0 of 18 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| gzip | 6 | 0 / 0 of 24 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| zstd | 6 | 0 / 0 of 36 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| xz | 6 | 0 / 0 of 36 | **0**/3, 2 dead, 1 restore failed | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| openssl | 6 | 3 / 0 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| x264 | 6 | 2 / 0 of 54 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| x265 | 6 | 3 / 1 of 72 | **0**/3, 2 dead, 1 restore failed | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| ffmpeg_av1 | 6 | 0 / 1 of 84 | **0**/3, 1 dead, 2 restore failed | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| llama | 4 | 2 / 0 of 8 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| llama_avx512 | 6 | 3 / 5 of 12 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| go_hash | 6 | 0 / 0 of 39 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| regs (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| regs_vex (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| in_handler (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **1**/3, 2 different |
| throw (constructed) | 6 | 1 / 0 of 8 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |

## Totals

| | criu | transplant | transplant+cached | transplant+third | transplant@e36101c4bd8b | transplant@e36101c4bd8b+cached | control |
|---|---|---|---|---|---|---|---|
| All real programs | 0/78 (0-5 %) | 78/78 (95-100 %) | 78/78 (95-100 %) | 26/26 (87-100 %) | 78/78 (95-100 %) | 78/78 (95-100 %) | 78/78 (95-100 %) |
| Only snapshots whose control was identical | 0/78 (0-5 %) | 78/78 (95-100 %) | 78/78 (95-100 %) | 26/26 (87-100 %) | 78/78 (95-100 %) | 78/78 (95-100 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/20 (0-16 %) | 20/20 (84-100 %) | 20/20 (84-100 %) | 7/7 (65-100 %) | 20/20 (84-100 %) | 20/20 (84-100 %) | |
| Constructed programs | 0/12 (0-24 %) | 12/12 (76-100 %) | 12/12 (76-100 %) | 4/4 (51-100 %) | 12/12 (76-100 %) | 12/12 (76-100 %) | 10/12 (55-95 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| bash_loop | 679936, 682815 | **0.987** (0.981 to 0.99) | 3 | **22,794** (22,597 to 22,850) | **23,077** (22,897 to 23,241) | 0 | 0 | 0/3 | 0 | yes |
| perl_text | 270258, 270802 | **0.999** (0.993 to 1) | 3 | **9,054** (8,983 to 9,059) | **9,050** (9,032 to 9,066) | 0 | 0 | 0/3 | 0 | yes |
| py_idle | 598, 598 | **1** (1 to 1) | 3 | **19.9** (19.9 to 19.9) | **19.9** (19.9 to 19.9) | 0 | 0 | 0/3 | 0 | yes |
| py_json | 61807, 61932 | **0.958** (0.947 to 0.961) | 3 | **2,063** (2,060 to 2,072) | **2,155** (2,153 to 2,176) | 1 | 0 | 0/3 | 0 | yes |
| py_sqlite | 81340, 81360 | **0.691** (0.686 to 0.696) | 3 | **2,951** (2,950 to 2,963) | **4,272** (4,257 to 4,300) | 1 | 0 | 0/3 | 0 | yes |
| np_blas | 30293, 30441 | **0.774** (0.773 to 0.778) | 3 | **1,022** (1,020 to 1,024) | **1,317** (1,314 to 1,325) | 6 | 0 | 0/3 | 0 | no, from line 0 |
| np_blas_mt | 818, 840 | **0.459** (0.454 to 0.568) | 3 | **28.2** (28.2 to 28.3) | **61.7** (49.7 to 62.1) | 12 | 0 | 0/3 | 0 | no, from line 0 |
| np_sort | 7143, 7168 | **0.246** (0.246 to 0.247) | 3 | **243** (242 to 244) | **986** (983 to 993) | 58 | 0 | 3/3 | 0 | yes |
| np_ufunc | 13728, 13828 | **0.353** (0.349 to 0.356) | 3 | **465** (461 to 465) | **1,319** (1,305 to 1,320) | 18 | 0 | 3/3 | 0 | no, from line 0 |
| torch_mlp | 87478, 87505 | **0.95** (0.934 to 0.98) | 3 | **2,933** (2,931 to 3,019) | **3,086** (3,080 to 3,139) | 3 | 0 | 0/3 | 0 | no, from line 0 |
| torch_tf | 750, 752 | **0.566** (0.554 to 0.6) | 3 | **26** (26 to 26) | **46** (43.4 to 46.9) | 167 | 0 | 3/3 | 0 | no, from line 0 |
| torch_conv | 1700, 1715 | **0.469** (0.467 to 0.47) | 3 | **57.8** (57.5 to 57.9) | **123** (123 to 124) | 11 | 0 | 1/3 | 0 | no, from line 0 |
| node_json | 129029, 129675 | **0.782** (0.776 to 0.785) | 3 | **4,332** (4,323 to 4,332) | **5,527** (5,521 to 5,579) | 2 | 0 | 0/3 | 0 | yes |
| java | 105565, 105821 | **0.812** (0.806 to 0.815) | 3 | **3,545** (3,541 to 3,546) | **4,361** (4,351 to 4,398) | 56 | 0 | 0/3 | 0 | yes |
| redis | 244443, 245023 | **0.965** (0.96 to 0.976) | 3 | **8,199** (8,195 to 8,265) | **8,540** (8,394 to 8,569) | 2 | 0 | 0/3 | 0 | yes |
| sqlite_cli | 94016, 94391 | **0.951** (0.93 to 0.994) | 3 | **3,148** (3,123 to 3,191) | **3,284** (3,210 to 3,385) | 1 | 0 | 0/3 | 0 | yes |
| gzip | 6795, 6836 | **1** (0.999 to 1) | 3 | **228** (226 to 229) | **228** (226 to 228) | 0 | 0 | 0/3 | 0 | yes |
| zstd | 9660, 9673 | **0.982** (0.981 to 1.01) | 3 | **324** (322 to 326) | **328** (323 to 330) | 0 | 0 | 0/3 | 0 | yes |
| xz | 10346, 10445 | **0.779** (0.776 to 0.781) | 3 | **348** (343 to 349) | **445** (443 to 448) | 1 | 0 | 0/3 | 0 | yes |
| openssl | 15990, 16010 | **0.544** (0.542 to 0.554) | 3 | **537** (537 to 540) | **987** (976 to 991) | 44 | 0 | 3/3 | 0 | yes |
| x264 | 3338, 3360 | **0.546** (0.54 to 0.548) | 3 | **113** (113 to 113) | **208** (207 to 209) | 70 | 0 | 0/3 | 0 | yes |
| x265 | 1603, 1605 | **0.462** (0.454 to 0.466) | 3 | **55.1** (54.3 to 55.7) | **119** (119 to 119) | 98 | 0 | 0/3 | 0 | no, from line 0 |
| ffmpeg_av1 | 11041, 11150 | **0.861** (0.851 to 0.867) | 3 | **385** (379 to 385) | **446** (445 to 447) | 283 | 0 | 3/3 | 0 | yes |
| llama | 113, 114 | **0.691** (0.691 to 0.713) | 3 | **3.8** (3.8 to 3.8) | **5.5** (5.33 to 5.5) | 48 | 0 | 0/3 | 0 | no, from line 0 |
| llama_avx512 | 105, 107 | **0.745** (0.72 to 0.745) | 3 | **3.6** (3.6 to 3.6) | **4.83** (4.83 to 5) | 52 | 0 | 0/3 | 0 | no, from line 0 |
| go_hash | 132642, 133441 | **0.98** (0.969 to 0.985) | 3 | **4,462** (4,415 to 4,472) | **4,550** (4,538 to 4,558) | 14 | 0 | 3/3 | 0 | yes |
| regs | 15618, 15635 | - | 0 | - | - | 0 | 0 | 0/3 | 0 | - |
| regs_vex | 31293, 31311 | - | 0 | - | - | 0 | 0 | 0/3 | 0 | - |
| in_handler | 40295, 40496 | - | 0 | - | - | 1 | 0 | 3/3 | 0 | - |
| throw | 111785, 112193 | **0.625** (0.618 to 0.63) | 3 | **3,762** (3,756 to 3,763) | **6,013** (5,970 to 6,084) | 2 | 0 | 0/3 | 0 | yes |

Geometric mean of the medians of 26 real programs: **0.71**, on AMD EPYC 7763 64-Core Processor. 

### Second wakes

The same snapshot again, with the translations of the first wake beside it.

| Program | Wakes | Outcome | Lines checked (fewest) | Traps, first wake | Traps, second wake | Speed, second divided by first |
|---|---:|---|---:|---:|---:|---:|
| bash_loop | 3 | **3**/3 | 681582 | **0** (0 to 0) | **0** (0 to 0) | **0.998** (0.998 to 1) |
| perl_text | 3 | **3**/3 | 268351 | **0** (0 to 0) | **0** (0 to 0) | **0.992** (0.989 to 0.998) |
| py_idle | 3 | **3**/3 | 599 | **0** (0 to 0) | **0** (0 to 0) | **1** (1 to 1.01) |
| py_json | 3 | **3**/3 | 61786 | **1** (1 to 1) | **0** (0 to 0) | **1** (0.995 to 1) |
| py_sqlite | 3 | **3**/3 | 81244 | **1** (1 to 1) | **0** (0 to 0) | **1** (0.995 to 1) |
| np_blas | 3 | **3**/3 | 30422 | **6** (4 to 6) | **0** (0 to 0) | **1** (0.993 to 1) |
| np_blas_mt | 3 | **3**/3 | 834 | **12** (11 to 16) | **0** (0 to 0) | **1** (1 to 1.01) |
| np_sort | 3 | **3**/3 | 7333 | **58** (56 to 60) | **0** (0 to 0) | **1.01** (1 to 1.01) |
| np_ufunc | 3 | **3**/3 | 13822 | **18** (17 to 18) | **0** (0 to 0) | **0.998** (0.995 to 1) |
| torch_mlp | 3 | **3**/3 | 87754 | **3** (3 to 3) | **0** (0 to 0) | **1** (0.975 to 1.02) |
| torch_tf | 3 | **3**/3 | 775 | **167** (137 to 180) | **0** (0 to 0) | **1.01** (1 to 1.02) |
| torch_conv | 3 | **3**/3 | 1731 | **11** (11 to 13) | **0** (0 to 1) | **0.998** (0.998 to 1.01) |
| node_json | 3 | **3**/3 | 129059 | **2** (2 to 2) | **0** (0 to 0) | **0.996** (0.991 to 1) |
| java | 3 | **3**/3 | 105953 | **56** (44 to 56) | **0** (0 to 0) | **1** (1 to 1) |
| redis | 3 | **3**/3 | 247009 | **2** (2 to 2) | **0** (0 to 0) | **1.01** (0.997 to 1.02) |
| sqlite_cli | 3 | **3**/3 | 93586 | **1** (1 to 1) | **0** (0 to 0) | **0.989** (0.978 to 0.999) |
| gzip | 3 | **3**/3 | 6853 | **0** (0 to 0) | **0** (0 to 0) | **1.01** (1 to 1.02) |
| zstd | 3 | **3**/3 | 9734 | **0** (0 to 0) | **0** (0 to 0) | **1.01** (0.994 to 1.01) |
| xz | 3 | **3**/3 | 10009 | **1** (1 to 1) | **0** (0 to 0) | **1** (0.897 to 1.02) |
| openssl | 3 | **3**/3 | 16132 | **44** (44 to 45) | **0** (0 to 0) | **1** (0.998 to 1) |
| x264 | 3 | **3**/3 | 3364 | **70** (67 to 76) | **0** (0 to 0) | **1.01** (0.994 to 1.01) |
| x265 | 3 | **3**/3 | 1619 | **98** (96 to 101) | **0** (0 to 0) | **0.985** (0.975 to 0.995) |
| ffmpeg_av1 | 3 | **3**/3 | 11395 | **283** (273 to 298) | **0** (0 to 0) | **0.998** (0.995 to 1.01) |
| llama | 3 | **3**/3 | 112 | **48** (47 to 51) | **0** (0 to 0) | **0.974** (0.974 to 1.03) |
| llama_avx512 | 3 | **3**/3 | 106 | **52** (48 to 53) | **0** (0 to 0) | **0.972** (0.972 to 1) |
| go_hash | 3 | **3**/3 | 132826 | **14** (11 to 16) | **0** (0 to 0) | **1** (0.988 to 1) |
| regs | 3 | **3**/3 | 15625 | **0** (0 to 0) | **0** (0 to 0) | **0.997** (0.993 to 1) |
| regs_vex | 3 | **3**/3 | 31234 | **0** (0 to 0) | **0** (0 to 0) | **0.997** (0.995 to 1) |
| in_handler | 3 | **3**/3 | 39575 | **1** (1 to 2) | **0** (0 to 0) | **0.977** (0.968 to 0.979) |
| throw | 3 | **3**/3 | 110792 | **2** (2 to 5) | **0** (0 to 0) | **1.01** (0.988 to 1.01) |

### Cold start

Seconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. "Woken again": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).

| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |
|---|---:|---:|---:|---:|---:|---:|---:|
| bash_loop | 3 | **0.031** (0.03 to 0.038) | **0.02** (0.019 to 0.027) | **0.002** (0.002 to 0.002) | **0.031** (0.03 to 0.038) | **0.02** (0.019 to 0.027) | **0.002** (0.002 to 0.002) |
| perl_text | 3 | **0.034** (0.033 to 0.036) | **0.022** (0.021 to 0.023) | **0.002** (0.002 to 0.002) | **0.034** (0.033 to 0.036) | **0.022** (0.021 to 0.023) | **0.002** (0.002 to 0.002) |
| py_idle | 3 | **0.059** (0.059 to 0.06) | **0.022** (0.021 to 0.04) | **0.013** (0.013 to 0.013) | **0.059** (0.059 to 0.06) | **0.022** (0.021 to 0.04) | **0.013** (0.013 to 0.013) |
| py_json | 3 | **0.045** (0.044 to 0.046) | **0.038** (0.036 to 0.039) | **0.021** (0.021 to 0.021) | **0.045** (0.044 to 0.046) | **0.038** (0.036 to 0.039) | **0.021** (0.021 to 0.021) |
| py_sqlite | 3 | **0.07** (0.069 to 0.071) | **0.041** (0.04 to 0.041) | **0.017** (0.017 to 0.019) | **0.071** (0.07 to 0.222) | **0.041** (0.04 to 0.232) | **0.017** (0.017 to 0.019) |
| np_blas | 3 | **0.085** (0.066 to 0.137) | **0.066** (0.064 to 0.068) | **0.078** (0.078 to 0.08) | **0.085** (0.066 to 0.137) | **0.066** (0.064 to 0.068) | **0.078** (0.078 to 0.08) |
| np_blas_mt | 3 | **0.205** (0.192 to 0.207) | **0.104** (0.1 to 0.108) | **0.124** (0.123 to 0.125) | **0.205** (0.192 to 0.207) | **0.108** (0.104 to 1.69) | **0.124** (0.123 to 0.125) |
| np_sort | 3 | **0.553** (0.365 to 0.673) | **0.101** (0.099 to 0.105) | **0.078** (0.076 to 0.08) | **0.673** (0.632 to 0.674) | **0.101** (0.099 to 0.105) | **0.078** (0.076 to 0.08) |
| np_ufunc | 3 | **0.117** (0.11 to 0.153) | **0.069** (0.067 to 0.069) | **0.075** (0.075 to 0.076) | **0.117** (0.11 to 0.153) | **0.069** (0.067 to 0.069) | **0.075** (0.075 to 0.076) |
| torch_mlp | 3 | **0.254** (0.249 to 0.259) | **0.138** (0.133 to 0.146) | **1.07** (1.04 to 1.08) | **0.254** (0.249 to 0.259) | **0.138** (0.133 to 0.146) | **1.07** (1.04 to 1.08) |
| torch_tf | 3 | **1.02** (0.597 to 1.12) | **0.292** (0.269 to 0.297) | **4.06** (4.03 to 4.06) | **1.14** (1.14 to 1.86) | **0.292** (0.269 to 0.297) | **4.06** (4.03 to 4.06) |
| torch_conv | 3 | **0.358** (0.159 to 0.505) | **0.173** (0.16 to 0.18) | **1.14** (1.12 to 1.15) | **0.487** (0.357 to 0.505) | **0.173** (0.16 to 0.18) | **1.14** (1.12 to 1.15) |
| node_json | 3 | **0.12** (0.117 to 0.12) | **0.064** (0.063 to 0.064) | **0.023** (0.023 to 0.023) | **0.12** (0.117 to 0.12) | **0.064** (0.063 to 0.064) | **0.023** (0.023 to 0.027) |
| java | 3 | **0.148** (0.142 to 0.258) | **0.136** (0.134 to 0.137) | **0.112** (0.107 to 0.118) | **0.258** (0.253 to 0.258) | **0.136** (0.134 to 0.137) | **0.32** (0.285 to 0.358) |
| redis | 3 | **0.112** (0.108 to 0.113) | **0.069** (0.065 to 0.073) | **0.127** (0.127 to 0.129) | **0.112** (0.108 to 0.113) | **0.069** (0.065 to 0.073) | **1** (0.129 to 1.15) |
| sqlite_cli | 3 | **0.097** (0.096 to 0.097) | **0.037** (0.034 to 0.037) | **0.013** (0.013 to 0.013) | **0.097** (0.096 to 0.097) | **0.037** (0.034 to 0.037) | **0.013** (0.013 to 0.013) |
| gzip | 3 | **0.138** (0.132 to 0.141) | **0.044** (0.04 to 0.047) | **0.067** (0.065 to 0.069) | **0.138** (0.132 to 0.141) | **0.044** (0.04 to 0.047) | **0.067** (0.065 to 0.069) |
| zstd | 3 | **0.153** (0.15 to 0.153) | **0.056** (0.056 to 0.059) | **0.061** (0.058 to 0.061) | **0.153** (0.15 to 0.153) | **0.056** (0.056 to 0.059) | **0.061** (0.058 to 0.061) |
| xz | 3 | **0.106** (0.105 to 0.121) | **0.056** (0.047 to 0.066) | **0.115** (0.115 to 0.115) | **0.106** (0.105 to 0.121) | **0.056** (0.047 to 0.066) | **0.115** (0.115 to 0.115) |
| openssl | 3 | **0.049** (0.049 to 0.058) | **0.042** (0.041 to 0.043) | **0.007** (0.007 to 0.007) | **0.174** (0.173 to 0.174) | **0.042** (0.041 to 0.043) | **0.007** (0.007 to 0.007) |
| x264 | 3 | **0.508** (0.496 to 0.529) | **0.202** (0.198 to 0.212) | **0.19** (0.188 to 0.193) | **0.508** (0.496 to 0.529) | **0.202** (0.198 to 0.212) | **0.19** (0.188 to 0.193) |
| x265 | 3 | **0.629** (0.522 to 0.638) | **0.199** (0.196 to 0.207) | **0.223** (0.222 to 0.23) | **0.703** (0.629 to 0.852) | **0.252** (0.207 to 0.419) | **0.223** (0.222 to 0.23) |
| ffmpeg_av1 | 3 | **0.329** (0.324 to 0.332) | **0.218** (0.218 to 0.219) | **0.055** (0.054 to 0.055) | **1.04** (1.01 to 1.05) | **0.218** (0.218 to 0.219) | **0.055** (0.054 to 0.055) |
| llama | 3 | **0.202** (0.129 to 0.382) | **0.127** (0.067 to 0.302) | **0.279** (0.278 to 0.28) | **0.202** (0.129 to 0.382) | **0.127** (0.067 to 0.302) | **0.28** (0.279 to 0.28), never in 1 |
| llama_avx512 | 3 | **0.41** (0.399 to 0.411) | **0.301** (0.278 to 0.321) | **0.301** (0.299 to 0.305) | **0.41** (0.399 to 0.411) | **0.301** (0.278 to 0.321) | **0.301** (0.299 to 0.305) |
| go_hash | 3 | **0.044** (0.044 to 0.045) | **0.039** (0.038 to 0.04) | **0.002** (0.002 to 0.002) | **0.044** (0.044 to 0.045) | **0.039** (0.038 to 0.04) | **0.002** (0.002 to 0.002) |
| throw | 3 | **0.047** (0.034 to 0.047) | **0.029** (0.028 to 0.031) | **0.002** (0.002 to 0.002) | **0.047** (0.034 to 0.047) | **0.029** (0.028 to 0.031) | **0.002** (0.002 to 0.002) |

## Builds compared, same snapshots

| Program | Snapshot | transplant | transplant@e36101c4bd8b | transplant@e36101c4bd8b+cached |
|---|---|---|---|---|
| bash_loop | snap-10 snap0 | **1**/1 | **1**/1 | **1**/1 |
| bash_loop | snap-10 snap1 | **1**/1 | **1**/1 | **1**/1 |
| bash_loop | snap-10 snap2 | **1**/1 | **1**/1 | **1**/1 |
| ffmpeg_av1 | snap-3 snap0 | **1**/1 | **1**/1 | **1**/1 |
| ffmpeg_av1 | snap-3 snap1 | **1**/1 | **1**/1 | **1**/1 |
| ffmpeg_av1 | snap-3 snap2 | **1**/1 | **1**/1 | **1**/1 |
| go_hash | snap-8 snap0 | **1**/1 | **1**/1 | **1**/1 |
| go_hash | snap-8 snap1 | **1**/1 | **1**/1 | **1**/1 |
| go_hash | snap-8 snap2 | **1**/1 | **1**/1 | **1**/1 |
| gzip | snap-8 snap0 | **1**/1 | **1**/1 | **1**/1 |
| gzip | snap-8 snap1 | **1**/1 | **1**/1 | **1**/1 |
| gzip | snap-8 snap2 | **1**/1 | **1**/1 | **1**/1 |
| in_handler | snap-11 snap0 | **1**/1 | **1**/1 | **1**/1 |
| in_handler | snap-11 snap1 | **1**/1 | **1**/1 | **1**/1 |
| in_handler | snap-11 snap2 | **1**/1 | **1**/1 | **1**/1 |
| java | snap-5 snap0 | **1**/1 | **1**/1 | **1**/1 |
| java | snap-5 snap1 | **1**/1 | **1**/1 | **1**/1 |
| java | snap-5 snap2 | **1**/1 | **1**/1 | **1**/1 |
| llama | snap-5 snap0 | **1**/1 | **1**/1 | **1**/1 |
| llama | snap-5 snap1 | **1**/1 | **1**/1 | **1**/1 |
| llama | snap-5 snap2 | **1**/1 | **1**/1 | **1**/1 |
| llama_avx512 | snap-7 snap0 | **1**/1 | **1**/1 | **1**/1 |
| llama_avx512 | snap-7 snap1 | **1**/1 | **1**/1 | **1**/1 |
| llama_avx512 | snap-7 snap2 | **1**/1 | **1**/1 | **1**/1 |
| node_json | snap-2 snap0 | **1**/1 | **1**/1 | **1**/1 |
| node_json | snap-2 snap1 | **1**/1 | **1**/1 | **1**/1 |
| node_json | snap-2 snap2 | **1**/1 | **1**/1 | **1**/1 |
| np_blas | snap-5 snap0 | **1**/1 | **1**/1 | **1**/1 |
| np_blas | snap-5 snap1 | **1**/1 | **1**/1 | **1**/1 |
| np_blas | snap-5 snap2 | **1**/1 | **1**/1 | **1**/1 |
| np_blas_mt | snap-7 snap0 | **1**/1 | **1**/1 | **1**/1 |
| np_blas_mt | snap-7 snap1 | **1**/1 | **1**/1 | **1**/1 |
| np_blas_mt | snap-7 snap2 | **1**/1 | **1**/1 | **1**/1 |
| np_sort | snap-8 snap0 | **1**/1 | **1**/1 | **1**/1 |
| np_sort | snap-8 snap1 | **1**/1 | **1**/1 | **1**/1 |
| np_sort | snap-8 snap2 | **1**/1 | **1**/1 | **1**/1 |
| np_ufunc | snap-9 snap0 | **1**/1 | **1**/1 | **1**/1 |
| np_ufunc | snap-9 snap1 | **1**/1 | **1**/1 | **1**/1 |
| np_ufunc | snap-9 snap2 | **1**/1 | **1**/1 | **1**/1 |
| openssl | snap-5 snap0 | **1**/1 | **1**/1 | **1**/1 |
| openssl | snap-5 snap1 | **1**/1 | **1**/1 | **1**/1 |
| openssl | snap-5 snap2 | **1**/1 | **1**/1 | **1**/1 |
| perl_text | snap-5 snap0 | **1**/1 | **1**/1 | **1**/1 |
| perl_text | snap-5 snap1 | **1**/1 | **1**/1 | **1**/1 |
| perl_text | snap-5 snap2 | **1**/1 | **1**/1 | **1**/1 |
| py_idle | snap-12 snap0 | **1**/1 | **1**/1 | **1**/1 |
| py_idle | snap-12 snap1 | **1**/1 | **1**/1 | **1**/1 |
| py_idle | snap-12 snap2 | **1**/1 | **1**/1 | **1**/1 |
| py_json | snap-5 snap0 | **1**/1 | **1**/1 | **1**/1 |
| py_json | snap-5 snap1 | **1**/1 | **1**/1 | **1**/1 |
| py_json | snap-5 snap2 | **1**/1 | **1**/1 | **1**/1 |
| py_sqlite | snap-3 snap0 | **1**/1 | **1**/1 | **1**/1 |
| py_sqlite | snap-3 snap1 | **1**/1 | **1**/1 | **1**/1 |
| py_sqlite | snap-3 snap2 | **1**/1 | **1**/1 | **1**/1 |
| redis | snap-4 snap0 | **1**/1 | **1**/1 | **1**/1 |
| redis | snap-4 snap1 | **1**/1 | **1**/1 | **1**/1 |
| redis | snap-4 snap2 | **1**/1 | **1**/1 | **1**/1 |
| regs | snap-9 snap0 | **1**/1 | **1**/1 | **1**/1 |
| regs | snap-9 snap1 | **1**/1 | **1**/1 | **1**/1 |
| regs | snap-9 snap2 | **1**/1 | **1**/1 | **1**/1 |
| regs_vex | snap-5 snap0 | **1**/1 | **1**/1 | **1**/1 |
| regs_vex | snap-5 snap1 | **1**/1 | **1**/1 | **1**/1 |
| regs_vex | snap-5 snap2 | **1**/1 | **1**/1 | **1**/1 |
| sqlite_cli | snap-7 snap0 | **1**/1 | **1**/1 | **1**/1 |
| sqlite_cli | snap-7 snap1 | **1**/1 | **1**/1 | **1**/1 |
| sqlite_cli | snap-7 snap2 | **1**/1 | **1**/1 | **1**/1 |
| throw | snap-5 snap0 | **1**/1 | **1**/1 | **1**/1 |
| throw | snap-5 snap1 | **1**/1 | **1**/1 | **1**/1 |
| throw | snap-5 snap2 | **1**/1 | **1**/1 | **1**/1 |
| torch_conv | snap-5 snap0 | **1**/1 | **1**/1 | **1**/1 |
| torch_conv | snap-5 snap1 | **1**/1 | **1**/1 | **1**/1 |
| torch_conv | snap-5 snap2 | **1**/1 | **1**/1 | **1**/1 |
| torch_mlp | snap-5 snap0 | **1**/1 | **1**/1 | **1**/1 |
| torch_mlp | snap-5 snap1 | **1**/1 | **1**/1 | **1**/1 |
| torch_mlp | snap-5 snap2 | **1**/1 | **1**/1 | **1**/1 |
| torch_tf | snap-11 snap0 | **1**/1 | **1**/1 | **1**/1 |
| torch_tf | snap-11 snap1 | **1**/1 | **1**/1 | **1**/1 |
| torch_tf | snap-11 snap2 | **1**/1 | **1**/1 | **1**/1 |
| x264 | snap-12 snap0 | **1**/1 | **1**/1 | **1**/1 |
| x264 | snap-12 snap1 | **1**/1 | **1**/1 | **1**/1 |
| x264 | snap-12 snap2 | **1**/1 | **1**/1 | **1**/1 |
| x265 | snap-5 snap0 | **1**/1 | **1**/1 | **1**/1 |
| x265 | snap-5 snap1 | **1**/1 | **1**/1 | **1**/1 |
| x265 | snap-5 snap2 | **1**/1 | **1**/1 | **1**/1 |
| xz | snap-10 snap0 | **1**/1 | **1**/1 | **1**/1 |
| xz | snap-10 snap1 | **1**/1 | **1**/1 | **1**/1 |
| xz | snap-10 snap2 | **1**/1 | **1**/1 | **1**/1 |
| zstd | snap-9 snap0 | **1**/1 | **1**/1 | **1**/1 |
| zstd | snap-9 snap1 | **1**/1 | **1**/1 | **1**/1 |
| zstd | snap-9 snap2 | **1**/1 | **1**/1 | **1**/1 |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| bash_loop | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 366403 |
| bash_loop | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 496170 |
| ffmpeg_av1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 7549 |
| ffmpeg_av1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 7019 |
| go_hash | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 72741 |
| go_hash | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 115309 |
| gzip | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 3607 |
| gzip | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 4162 |
| java | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 85575 |
| java | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 104710 |
| llama | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| llama | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 68 |
| llama_avx512 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| llama_avx512 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 114 |
| node_json | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 87074 |
| node_json | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 117437 |
| np_blas | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 28288 |
| np_blas_mt | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas_mt | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 1088 |
| np_sort | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 15650 |
| np_sort | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 8525 |
| np_ufunc | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_ufunc | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 34857 |
| openssl | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 15604 |
| openssl | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 37029 |
| perl_text | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 148061 |
| perl_text | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 248790 |
| py_idle | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 320 |
| py_idle | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 320 |
| py_json | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 34328 |
| py_json | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 51184 |
| py_sqlite | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 69091 |
| py_sqlite | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 79131 |
| redis | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 131210 |
| redis | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 264053 |
| sqlite_cli | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 52594 |
| sqlite_cli | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 77551 |
| throw | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 89412 |
| throw | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 129949 |
| torch_conv | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_conv | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 2527 |
| torch_mlp | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_mlp | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 112047 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 1620 |
| x264 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 3463 |
| x264 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 4260 |
| x265 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| x265 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/1, first difference at line 0 | 0 |
| xz | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 7043 |
| xz | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 7738 |
| zstd | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 5197 |
| zstd | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 8448 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| ffmpeg_av1 | Intel | AMD, no AVX-512 | 6 | **75** (75 to 75) | **15,544** (15,544 to 15,544) | **136** (133 to 139) | - | 0 |
| go_hash | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **0** (0 to 0) | **2.5** (2 to 4) | - | 0 |
| gzip | Intel | AMD, no AVX-512 | 6 | **78** (78 to 78) | **1,576** (1,576 to 1,576) | **45** (43 to 55) | - | 0 |
| in_handler | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **1** (1 to 1) | **5** (4 to 7) | - | 0 |
| llama_avx512 | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **1** (1 to 1) | **13** (12 to 14) | - | 0 |
| node_json | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **187** (187 to 187) | **42** (42 to 44) | - | 0 |
| np_blas_mt | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **812** (812 to 812) | **41** (39 to 48) | - | 0 |
| np_sort | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **812** (812 to 812) | **46.5** (43 to 51) | - | 0 |
| np_ufunc | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **812** (812 to 812) | **42.5** (41 to 43) | - | 0 |
| py_idle | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **787** (787 to 787) | **18.5** (18 to 19) | - | 0 |
| py_sqlite | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **792** (792 to 792) | **20** (19 to 22) | - | 0 |
| redis | Intel | AMD, no AVX-512 | 6 | **78** (78 to 78) | **820** (820 to 820) | **35** (34 to 35) | - | 0 |
| regs | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **1** (1 to 1) | **5** (5 to 5) | - | 0 |
| sqlite_cli | Intel | AMD, no AVX-512 | 6 | **78** (78 to 78) | **789** (789 to 789) | **33** (32 to 34) | - | 0 |
| torch_tf | Intel | AMD, no AVX-512 | 6 | **946** (946 to 946) | **1,293** (1,293 to 1,293) | **202** (184 to 203) | - | 0 |
| x264 | Intel | AMD, no AVX-512 | 6 | **151** (151 to 151) | **17,127** (17,127 to 17,127) | **158** (157 to 160) | - | 0 |
| zstd | Intel | AMD, no AVX-512 | 6 | **78** (78 to 78) | **1,576** (1,576 to 1,576) | **47.5** (47 to 49) | - | 0 |

## Failures of transplant (first and second wakes, third ones): none



## Failures of the older version that is woken for comparison: none



## Failures of the control with the software model outside the program (`transplant+trap`): none



## Failures of the software-only control (`transplant+soft`), which is not the normal mode: none



## Failures of plain CRIU between machines that both have AVX-512: 2

- `criu`: **in_handler** `snap-11/in_handler/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-2`): wrong line, 17741 good lines; first bad: {"line": 0, "got": "m 2098 9d15926cfce10469", "want": "m 2098 0796e8761444edc2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-2`): wrong line, 17731 good lines; first bad: {"line": 0, "got": "m 5150 78627ca1bf12a53d", "want": "m 5150 913dc1343ed7cbff", "stream": "m"}

## How the other tools failed (most common last words)

- criu: 4 x ('restore_failed', (), 'None', '')
- criu: 3 x ('dead', ('traps: regs[1542384] trap invalid opcode ip:563b2211527c sp:7ffc626b2070 error:0 in regs[127c,563b22115000+100',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1187548] trap invalid opcode ip:7f3c25fa1e84 sp:7fff01e8a598 error:0 in libc.so.6[1a1e84,7f3',), 'None', '')
- criu: 3 x ('different', (), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1080354] trap invalid opcode ip:7f3c94ba164d sp:7ffdf6218648 error:0 in libc.so.6[1a164d,7f3',), 'None', '')
- criu: 3 x ('dead', (), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 683164 | 30.03 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 684814 | 30.03 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 682327 | 30.03 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 227305 | 10.02 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 227686 | 10.02 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 682815 | 30.03 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 684639 | 30.04 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 224899 | 10.02 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 228581 | 10.02 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.02 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 679936 | 30.04 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 681582 | 30.04 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 228762 | 10.02 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 228683 | 10.03 |  |
| ffmpeg_av1 | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 11205 | 30.0 |  |
| ffmpeg_av1 | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11419 | 30.0 |  |
| ffmpeg_av1 | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 11488 | 30.0 |  |
| ffmpeg_av1 | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 3396 | 10.0 |  |
| ffmpeg_av1 | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 3784 | 10.0 |  |
| ffmpeg_av1 | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| ffmpeg_av1 | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 11041 | 30.0 |  |
| ffmpeg_av1 | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11395 | 30.01 |  |
| ffmpeg_av1 | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 3467 | 10.0 |  |
| ffmpeg_av1 | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 3769 | 10.0 |  |
| ffmpeg_av1 | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| ffmpeg_av1 | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 11150 | 30.0 |  |
| ffmpeg_av1 | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11497 | 30.01 |  |
| ffmpeg_av1 | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 3456 | 10.0 |  |
| ffmpeg_av1 | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 3734 | 10.01 |  |
| go_hash | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| go_hash | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 133552 | 30.0 |  |
| go_hash | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 133592 | 30.0 |  |
| go_hash | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 133495 | 30.0 |  |
| go_hash | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 44385 | 10.01 |  |
| go_hash | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 44253 | 10.0 |  |
| go_hash | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| go_hash | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 132642 | 30.0 |  |
| go_hash | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 133018 | 30.0 |  |
| go_hash | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 43990 | 10.0 |  |
| go_hash | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 44308 | 10.0 |  |
| go_hash | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| go_hash | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 133441 | 30.0 |  |
| go_hash | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 132826 | 30.0 |  |
| go_hash | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 44110 | 10.0 |  |
| go_hash | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 44187 | 10.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 6836 | 30.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6857 | 30.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 6863 | 30.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 2259 | 10.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 2291 | 10.01 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 6795 | 30.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6879 | 30.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 2271 | 10.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 2281 | 10.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 6848 | 30.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6853 | 30.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 2250 | 10.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 2265 | 10.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 40295 | 30.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 39575 | 30.01 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 39793 | 30.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 13561 | 10.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 13122 | 10.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 40975 | 30.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 40182 | 30.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 13630 | 10.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 13442 | 10.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 40496 | 30.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 39584 | 30.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 13346 | 10.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 13414 | 10.0 |  |
| java | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 105565 | 30.01 |  |
| java | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 106420 | 30.01 |  |
| java | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 106259 | 30.01 |  |
| java | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 34775 | 10.0 |  |
| java | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 35348 | 10.0 |  |
| java | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 105864 | 30.0 |  |
| java | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 106403 | 30.0 |  |
| java | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 34991 | 10.01 |  |
| java | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 35018 | 10.01 |  |
| java | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 105821 | 30.0 |  |
| java | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 105953 | 30.0 |  |
| java | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 34817 | 10.0 |  |
| java | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 35372 | 10.0 |  |
| llama | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 114 | 30.0 |  |
| llama | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 116 | 30.0 |  |
| llama | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 114 | 30.0 |  |
| llama | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 38 | 10.0 |  |
| llama | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 38 | 10.0 |  |
| llama | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 113 | 30.0 |  |
| llama | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 112 | 30.0 |  |
| llama | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 37 | 10.0 |  |
| llama | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 38 | 10.0 |  |
| llama | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 115 | 30.01 |  |
| llama | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 114 | 30.0 |  |
| llama | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 38 | 10.0 |  |
| llama | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 38 | 10.0 |  |
| llama_avx512 | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 108 | 30.0 |  |
| llama_avx512 | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 108 | 30.0 |  |
| llama_avx512 | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 108 | 30.0 |  |
| llama_avx512 | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 36 | 10.0 |  |
| llama_avx512 | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 36 | 10.0 |  |
| llama_avx512 | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 107 | 30.0 |  |
| llama_avx512 | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 106 | 30.0 |  |
| llama_avx512 | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 36 | 10.0 |  |
| llama_avx512 | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 36 | 10.0 |  |
| llama_avx512 | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 105 | 30.0 |  |
| llama_avx512 | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 109 | 30.0 |  |
| llama_avx512 | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 36 | 10.0 |  |
| llama_avx512 | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 36 | 10.0 |  |
| node_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 130134 | 30.0 |  |
| node_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 129059 | 30.0 |  |
| node_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 129974 | 30.0 |  |
| node_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 42883 | 10.0 |  |
| node_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 43599 | 10.0 |  |
| node_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 129029 | 30.0 |  |
| node_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 129096 | 30.0 |  |
| node_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 43090 | 10.0 |  |
| node_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 42745 | 10.01 |  |
| node_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 129675 | 30.01 |  |
| node_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 129852 | 30.0 |  |
| node_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 42757 | 10.0 |  |
| node_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 43252 | 10.0 |  |
| np_blas | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30293 | 30.0 |  |
| np_blas | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30656 | 30.0 |  |
| np_blas | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 30708 | 30.0 |  |
| np_blas | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 10058 | 10.0 |  |
| np_blas | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 10200 | 10.0 |  |
| np_blas | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30595 | 30.0 |  |
| np_blas | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30422 | 30.0 |  |
| np_blas | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 10051 | 10.0 |  |
| np_blas | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 10203 | 10.0 |  |
| np_blas | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30441 | 30.01 |  |
| np_blas | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30541 | 30.0 |  |
| np_blas | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 10127 | 10.01 |  |
| np_blas | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 10160 | 10.0 |  |
| np_blas_mt | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 818 | 30.0 |  |
| np_blas_mt | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 834 | 30.0 |  |
| np_blas_mt | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 848 | 30.0 |  |
| np_blas_mt | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 279 | 10.0 |  |
| np_blas_mt | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 278 | 10.0 |  |
| np_blas_mt | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 842 | 30.0 |  |
| np_blas_mt | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 853 | 30.0 |  |
| np_blas_mt | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 274 | 10.0 |  |
| np_blas_mt | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 278 | 10.0 |  |
| np_blas_mt | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 840 | 30.0 |  |
| np_blas_mt | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 850 | 30.0 |  |
| np_blas_mt | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 276 | 10.0 |  |
| np_blas_mt | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 282 | 10.0 |  |
| np_sort | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7168 | 30.0 |  |
| np_sort | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7365 | 30.0 |  |
| np_sort | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 7363 | 30.0 |  |
| np_sort | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 2287 | 10.0 |  |
| np_sort | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 2446 | 10.0 |  |
| np_sort | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7169 | 30.0 |  |
| np_sort | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7333 | 30.0 |  |
| np_sort | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 2263 | 10.0 |  |
| np_sort | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 2403 | 10.0 |  |
| np_sort | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7143 | 30.0 |  |
| np_sort | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7333 | 30.0 |  |
| np_sort | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 2215 | 10.0 |  |
| np_sort | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 2417 | 10.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13728 | 30.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13822 | 30.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 13814 | 30.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 4486 | 10.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 4575 | 10.0 |  |
| np_ufunc | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13872 | 30.0 |  |
| np_ufunc | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13994 | 30.0 |  |
| np_ufunc | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 4592 | 10.0 |  |
| np_ufunc | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 4648 | 10.0 |  |
| np_ufunc | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13828 | 30.0 |  |
| np_ufunc | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13900 | 30.0 |  |
| np_ufunc | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 4546 | 10.0 |  |
| np_ufunc | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 4621 | 10.0 |  |
| openssl | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15990 | 30.0 |  |
| openssl | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 16154 | 30.0 |  |
| openssl | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 16145 | 30.0 |  |
| openssl | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 5271 | 10.0 |  |
| openssl | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 5374 | 10.0 |  |
| openssl | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 16083 | 30.0 |  |
| openssl | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 16153 | 30.0 |  |
| openssl | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 5241 | 10.0 |  |
| openssl | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 5364 | 10.0 |  |
| openssl | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 16010 | 30.0 |  |
| openssl | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 16132 | 30.0 |  |
| openssl | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 5250 | 10.0 |  |
| openssl | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 5373 | 10.0 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 271264 | 30.0 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 268351 | 30.0 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 270543 | 30.01 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 90002 | 10.0 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 89818 | 10.0 |  |
| perl_text | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 270258 | 30.01 |  |
| perl_text | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 268914 | 30.0 |  |
| perl_text | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 90004 | 10.01 |  |
| perl_text | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 89630 | 10.0 |  |
| perl_text | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 270802 | 30.0 |  |
| perl_text | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 269814 | 30.0 |  |
| perl_text | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 89555 | 10.01 |  |
| perl_text | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 90158 | 10.0 |  |
| py_idle | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 30.01 |  |
| py_idle | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_idle | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 599 | 30.0 |  |
| py_idle | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 199 | 10.0 |  |
| py_idle | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 200 | 10.0 |  |
| py_idle | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_idle | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 199 | 10.0 |  |
| py_idle | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 200 | 10.01 |  |
| py_idle | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.02 | 0.02 |
| py_idle | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_idle | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 199 | 10.0 |  |
| py_idle | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 200 | 10.0 |  |
| py_json | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 61807 | 30.0 |  |
| py_json | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 62130 | 30.0 |  |
| py_json | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 62403 | 30.0 |  |
| py_json | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 20649 | 10.0 |  |
| py_json | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 20666 | 10.0 |  |
| py_json | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 61932 | 30.0 |  |
| py_json | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 61786 | 30.0 |  |
| py_json | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 20622 | 10.0 |  |
| py_json | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 20670 | 10.0 |  |
| py_json | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 62215 | 30.0 |  |
| py_json | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 61809 | 30.01 |  |
| py_json | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 20602 | 10.0 |  |
| py_json | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 20652 | 10.0 |  |
| py_sqlite | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 81340 | 30.0 |  |
| py_sqlite | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 81244 | 30.0 |  |
| py_sqlite | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 81079 | 30.0 |  |
| py_sqlite | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 26396 | 10.0 |  |
| py_sqlite | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 26510 | 10.0 |  |
| py_sqlite | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 81360 | 30.0 |  |
| py_sqlite | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 81606 | 30.0 |  |
| py_sqlite | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 22551 | 10.0 |  |
| py_sqlite | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 22947 | 10.0 |  |
| py_sqlite | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 88006 | 30.0 |  |
| py_sqlite | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 87970 | 30.0 |  |
| py_sqlite | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 28839 | 10.0 |  |
| py_sqlite | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 28816 | 10.0 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 244443 | 30.0 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 247288 | 30.0 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 249679 | 30.0 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 80440 | 10.0 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 80429 | 10.0 |  |
| redis | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 245023 | 30.01 |  |
| redis | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 250679 | 30.0 |  |
| redis | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 81321 | 10.0 |  |
| redis | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 86316 | 10.0 |  |
| redis | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 245660 | 30.0 |  |
| redis | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 247009 | 30.0 |  |
| redis | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 81678 | 10.0 |  |
| redis | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 80258 | 10.0 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15618 | 30.0 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15701 | 30.0 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 15670 | 30.0 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 5198 | 10.0 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 5266 | 10.01 |  |
| regs | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15704 | 30.0 |  |
| regs | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15740 | 30.0 |  |
| regs | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 5217 | 10.0 |  |
| regs | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 5254 | 10.0 |  |
| regs | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15635 | 30.0 |  |
| regs | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15625 | 30.0 |  |
| regs | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 5209 | 10.0 |  |
| regs | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 5202 | 10.0 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 31360 | 30.0 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31269 | 30.01 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 31223 | 30.0 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 10323 | 10.0 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 10371 | 10.0 |  |
| regs_vex | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 31293 | 30.0 |  |
| regs_vex | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31234 | 30.01 |  |
| regs_vex | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 10444 | 10.0 |  |
| regs_vex | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 10359 | 10.0 |  |
| regs_vex | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 31311 | 30.0 |  |
| regs_vex | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31330 | 30.0 |  |
| regs_vex | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 10348 | 10.0 |  |
| regs_vex | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 10392 | 10.0 |  |
| sqlite_cli | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 94391 | 30.03 |  |
| sqlite_cli | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 93586 | 30.03 |  |
| sqlite_cli | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 92943 | 30.03 |  |
| sqlite_cli | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 30952 | 10.0 |  |
| sqlite_cli | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 31132 | 10.02 |  |
| sqlite_cli | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| sqlite_cli | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 94473 | 30.03 |  |
| sqlite_cli | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 93809 | 30.03 |  |
| sqlite_cli | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 30542 | 10.02 |  |
| sqlite_cli | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 31024 | 10.01 |  |
| sqlite_cli | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 94016 | 30.04 |  |
| sqlite_cli | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 93868 | 30.04 |  |
| sqlite_cli | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 31816 | 10.01 |  |
| sqlite_cli | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 31705 | 10.03 |  |
| throw | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 111785 | 30.0 |  |
| throw | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 110792 | 30.0 |  |
| throw | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 112923 | 30.0 |  |
| throw | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 37774 | 10.0 |  |
| throw | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 37625 | 10.0 |  |
| throw | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 112486 | 30.01 |  |
| throw | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 112919 | 30.0 |  |
| throw | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 38119 | 10.0 |  |
| throw | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 38169 | 10.0 |  |
| throw | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 112193 | 30.0 |  |
| throw | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 112980 | 30.0 |  |
| throw | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 38054 | 10.0 |  |
| throw | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 38054 | 10.0 |  |
| torch_conv | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1715 | 30.0 |  |
| torch_conv | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1731 | 30.0 |  |
| torch_conv | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 1725 | 30.0 |  |
| torch_conv | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 558 | 10.0 |  |
| torch_conv | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 521 | 10.0 |  |
| torch_conv | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1700 | 30.0 |  |
| torch_conv | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1732 | 30.0 |  |
| torch_conv | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 560 | 10.0 |  |
| torch_conv | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 576 | 10.0 |  |
| torch_conv | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1722 | 30.0 |  |
| torch_conv | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1732 | 30.0 |  |
| torch_conv | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 565 | 10.0 |  |
| torch_conv | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 567 | 10.0 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 87505 | 30.0 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 87878 | 30.0 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 89888 | 30.0 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 29138 | 10.0 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 29164 | 10.01 |  |
| torch_mlp | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 87478 | 30.0 |  |
| torch_mlp | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 89653 | 30.0 |  |
| torch_mlp | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 28827 | 10.0 |  |
| torch_mlp | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 28859 | 10.0 |  |
| torch_mlp | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 89789 | 30.0 |  |
| torch_mlp | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 87754 | 30.0 |  |
| torch_mlp | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 29154 | 10.0 |  |
| torch_mlp | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 29760 | 10.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 753 | 30.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 784 | 30.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 783 | 30.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 232 | 10.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 259 | 10.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 750 | 30.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 777 | 30.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 235 | 10.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 257 | 10.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 752 | 30.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 775 | 30.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 235 | 10.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 254 | 10.0 |  |
| x264 | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3360 | 30.0 |  |
| x264 | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3400 | 30.0 |  |
| x264 | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 3363 | 30.0 |  |
| x264 | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 1075 | 10.0 |  |
| x264 | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 1117 | 10.0 |  |
| x264 | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3338 | 30.0 |  |
| x264 | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3364 | 30.0 |  |
| x264 | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 1064 | 10.0 |  |
| x264 | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 1116 | 10.0 |  |
| x264 | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3365 | 30.0 |  |
| x264 | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3381 | 30.0 |  |
| x264 | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 1093 | 10.0 |  |
| x264 | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 1122 | 10.01 |  |
| x265 | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| x265 | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1620 | 30.0 |  |
| x265 | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1636 | 30.0 |  |
| x265 | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 1636 | 30.0 |  |
| x265 | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 514 | 10.0 |  |
| x265 | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 536 | 10.01 |  |
| x265 | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1605 | 30.0 |  |
| x265 | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1619 | 30.0 |  |
| x265 | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 509 | 10.0 |  |
| x265 | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 530 | 10.0 |  |
| x265 | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1603 | 30.0 |  |
| x265 | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1620 | 30.0 |  |
| x265 | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 516 | 10.0 |  |
| x265 | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 538 | 10.0 |  |
| xz | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| xz | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 10457 | 30.0 |  |
| xz | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10472 | 30.0 |  |
| xz | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 10472 | 30.0 |  |
| xz | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 3463 | 10.0 |  |
| xz | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 3490 | 10.0 |  |
| xz | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 10346 | 30.0 |  |
| xz | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10482 | 30.0 |  |
| xz | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 3479 | 10.0 |  |
| xz | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 3492 | 10.0 |  |
| xz | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 10445 | 30.0 |  |
| xz | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10009 | 30.0 |  |
| xz | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 3450 | 10.0 |  |
| xz | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 3478 | 10.0 |  |
| zstd | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 9777 | 30.0 |  |
| zstd | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9734 | 30.0 |  |
| zstd | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 9741 | 30.0 |  |
| zstd | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 3235 | 10.0 |  |
| zstd | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 3292 | 10.0 |  |
| zstd | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 9673 | 30.0 |  |
| zstd | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9812 | 30.0 |  |
| zstd | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 3269 | 10.0 |  |
| zstd | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 3241 | 10.0 |  |
| zstd | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 9660 | 30.0 |  |
| zstd | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9756 | 30.0 |  |
| zstd | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b | identical | 3268 | 10.0 |  |
| zstd | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@e36101c4bd8b+cached | identical | 3262 | 10.0 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 922381 | 30.04 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 916673 | 30.03 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 910707 | 30.04 |  |
| ffmpeg_av1 | snap-3 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 12465 | 30.01 |  |
| ffmpeg_av1 | snap-3 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 12461 | 30.0 |  |
| ffmpeg_av1 | snap-3 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 12441 | 30.0 |  |
| go_hash | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 213463 | 30.01 |  |
| go_hash | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 210102 | 30.0 |  |
| go_hash | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 206543 | 30.01 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 7822 | 30.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 7812 | 30.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 7812 | 30.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 17741 | 30.01 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 50700 | 30.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 17731 | 30.0 |  |
| java | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 158152 | 30.0 |  |
| java | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 158310 | 30.0 |  |
| java | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 158220 | 30.0 |  |
| llama | snap-5 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 114 | 30.0 |  |
| llama | snap-5 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 113 | 30.0 |  |
| llama | snap-5 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 112 | 30.0 |  |
| llama_avx512 | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 186 | 30.0 |  |
| llama_avx512 | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 175 | 30.0 |  |
| llama_avx512 | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 168 | 30.01 |  |
| node_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 218363 | 30.01 |  |
| node_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 216832 | 30.01 |  |
| node_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 217896 | 30.01 |  |
| np_blas | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 52725 | 30.0 |  |
| np_blas | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 51512 | 30.0 |  |
| np_blas | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 51339 | 30.0 |  |
| np_blas_mt | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 2086 | 30.0 |  |
| np_blas_mt | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 2049 | 30.01 |  |
| np_blas_mt | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 2083 | 30.01 |  |
| np_sort | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 15904 | 30.0 |  |
| np_sort | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 15948 | 30.0 |  |
| np_sort | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 16005 | 30.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 65803 | 30.0 |  |
| np_ufunc | snap-9 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 65329 | 30.0 |  |
| np_ufunc | snap-9 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 65899 | 30.0 |  |
| openssl | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 69520 | 30.0 |  |
| openssl | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 68577 | 30.0 |  |
| openssl | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 67450 | 30.0 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 460256 | 30.0 |  |
| perl_text | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 459045 | 30.0 |  |
| perl_text | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 459001 | 30.01 |  |
| py_idle | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 599 | 30.0 |  |
| py_idle | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 599 | 30.0 |  |
| py_idle | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 599 | 30.0 |  |
| py_json | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 95786 | 30.0 |  |
| py_json | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 95399 | 30.01 |  |
| py_json | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 96039 | 30.0 |  |
| py_sqlite | snap-3 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 145239 | 30.0 |  |
| py_sqlite | snap-3 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 145895 | 30.0 |  |
| py_sqlite | snap-3 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 148776 | 30.0 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 514638 | 30.01 |  |
| redis | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 499814 | 30.01 |  |
| redis | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 514042 | 30.02 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 36059 | 30.0 |  |
| regs | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 36185 | 30.0 |  |
| regs | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 36105 | 30.0 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 38380 | 30.01 |  |
| regs_vex | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 38417 | 30.0 |  |
| regs_vex | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 38133 | 30.0 |  |
| sqlite_cli | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 146075 | 30.03 |  |
| sqlite_cli | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 145312 | 30.04 |  |
| sqlite_cli | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 141430 | 30.04 |  |
| throw | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 258852 | 30.01 |  |
| throw | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 260367 | 30.01 |  |
| throw | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 259752 | 30.01 |  |
| torch_conv | snap-5 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 4194 | 30.0 |  |
| torch_conv | snap-5 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 4400 | 30.0 |  |
| torch_conv | snap-5 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 4220 | 30.0 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 173924 | 30.0 |  |
| torch_mlp | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 170075 | 30.0 |  |
| torch_mlp | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 172318 | 30.01 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 2579 | 30.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 2572 | 30.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 2524 | 30.0 |  |
| x264 | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 7576 | 30.0 |  |
| x264 | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 7577 | 30.0 |  |
| x264 | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 7597 | 30.0 |  |
| x265 | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 4894 | 30.0 |  |
| x265 | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 4892 | 30.0 |  |
| x265 | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 4925 | 30.0 |  |
| xz | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 14383 | 30.0 |  |
| xz | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 14337 | 30.0 |  |
| xz | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 14423 | 30.0 |  |
| zstd | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 15831 | 30.0 |  |
| zstd | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 15950 | 30.0 |  |
| zstd | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 16198 | 30.0 |  |

</details>

## Not captured, not woken

- {"prog": "llama", "exit_code": -4, "original_alive_at_end": false, "truth_lines": 73, "snapshots": 1, "err": "..\nllama_context: non-unified KV cache requires ggml_set_rows() - forcing unified KV cache\nllama_context: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n"}
- {"prog": "llama", "snap": 1, "pid": 1460943, "ok": false, "after_start": 12.61, "random_wait": 3.324, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1460943: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}
- {"prog": "llama", "snap": 2, "pid": 1460943, "ok": false, "after_start": 13.75, "random_wait": 1.073, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1460943: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}

Machines: INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x2; AMD EPYC 9V45 96-Core Processor (AVX-512) x2; Intel(R) Xeon(R) 6975P-C (AVX-512) x2; AMD EPYC 9V74 80-Core Processor (AVX-512) x4; Intel(R) Xeon(R) 6973P-C (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x4
