Tool: e36101c. Woken on: AMD EPYC 7763 64-Core Processor, AMD EPYC 9V74 80-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | transplant+cached | transplant+third | transplant@de3feb8e4961 | transplant@de3feb8e4961+cached | control: CRIU, AVX-512 host |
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
| ffmpeg_av1 | 6 | 0 / 1 of 84 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| llama | 4 | 2 / 0 of 8 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| llama_avx512 | 6 | 3 / 5 of 12 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| go_hash | 6 | 0 / 0 of 39 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| regs (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| regs_vex (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| in_handler (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| throw (constructed) | 6 | 1 / 0 of 8 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |

## Totals

| | criu | transplant | transplant+cached | transplant+third | transplant@de3feb8e4961 | transplant@de3feb8e4961+cached | control |
|---|---|---|---|---|---|---|---|
| All real programs | 0/78 (0-5 %) | 78/78 (95-100 %) | 78/78 (95-100 %) | 26/26 (87-100 %) | 78/78 (95-100 %) | 78/78 (95-100 %) | 78/78 (95-100 %) |
| Only snapshots whose control was identical | 0/78 (0-5 %) | 78/78 (95-100 %) | 78/78 (95-100 %) | 26/26 (87-100 %) | 78/78 (95-100 %) | 78/78 (95-100 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/20 (0-16 %) | 20/20 (84-100 %) | 20/20 (84-100 %) | 7/7 (65-100 %) | 20/20 (84-100 %) | 20/20 (84-100 %) | |
| Constructed programs | 0/12 (0-24 %) | 12/12 (76-100 %) | 12/12 (76-100 %) | 4/4 (51-100 %) | 12/12 (76-100 %) | 12/12 (76-100 %) | 12/12 (76-100 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| bash_loop | 679636, 682107 | **0.982** (0.977 to 0.984) | 3 | **22,715** (22,710 to 22,786) | **23,142** (23,069 to 23,326) | 0 | 0 | 0/3 | 0 | yes |
| perl_text | 274131, 274536 | **0.993** (0.989 to 0.994) | 3 | **9,161** (9,161 to 9,166) | **9,229** (9,220 to 9,263) | 0 | 0 | 0/3 | 0 | yes |
| py_idle | 598, 598 | **1** (1 to 1) | 3 | **19.9** (19.9 to 19.9) | **19.9** (19.9 to 19.9) | 0 | 0 | 0/3 | 0 | yes |
| py_json | 61642, 62141 | **0.956** (0.952 to 0.983) | 3 | **2,063** (2,054 to 2,070) | **2,148** (2,105 to 2,168) | 1 | 0 | 0/3 | 0 | yes |
| py_sqlite | 80605, 81186 | **0.696** (0.691 to 0.698) | 3 | **2,941** (2,920 to 2,958) | **4,228** (4,222 to 4,238) | 1 | 0 | 0/3 | 0 | yes |
| np_blas | 30277, 30381 | **0.79** (0.789 to 0.792) | 3 | **1,021** (1,016 to 1,022) | **1,291** (1,285 to 1,294) | 6 | 0 | 0/3 | 0 | no, from line 0 |
| np_blas_mt | 830, 850 | **0.459** (0.458 to 0.461) | 3 | **28.5** (28.4 to 28.6) | **62.1** (62.1 to 62.1) | 12 | 0 | 0/3 | 0 | no, from line 0 |
| np_sort | 7201, 7233 | **0.245** (0.241 to 0.246) | 3 | **246** (244 to 247) | **1,008** (1,006 to 1,015) | 58 | 0 | 3/3 | 0 | yes |
| np_ufunc | 13731, 13787 | **0.351** (0.349 to 0.357) | 3 | **463** (459 to 469) | **1,317** (1,313 to 1,320) | 18 | 0 | 3/3 | 0 | no, from line 0 |
| torch_mlp | 89183, 89301 | **0.952** (0.938 to 0.961) | 3 | **2,990** (2,982 to 3,013) | **3,140** (3,136 to 3,179) | 3 | 0 | 0/3 | 0 | no, from line 0 |
| torch_tf | 709, 721 | **0.597** (0.574 to 0.61) | 3 | **24.7** (24.6 to 24.9) | **41.7** (40.5 to 42.8) | 181 | 0 | 3/3 | 0 | no, from line 0 |
| torch_conv | 1862, 1864 | **0.632** (0.603 to 0.643) | 3 | **62.9** (62.9 to 63) | **99.4** (97.9 to 104) | 11 | 0 | 1/3 | 0 | no, from line 0 |
| node_json | 129461, 129549 | **0.778** (0.774 to 0.785) | 3 | **4,346** (4,318 to 4,352) | **5,575** (5,539 to 5,593) | 2 | 0 | 0/3 | 0 | yes |
| java | 105385, 105535 | **0.812** (0.807 to 0.824) | 3 | **3,537** (3,537 to 3,541) | **4,356** (4,300 to 4,382) | 56 | 0 | 0/3 | 0 | yes |
| redis | 250359, 251251 | **0.962** (0.935 to 0.972) | 3 | **8,378** (8,329 to 8,525) | **8,858** (8,620 to 8,909) | 2 | 0 | 0/3 | 0 | yes |
| sqlite_cli | 92981, 94083 | **0.941** (0.931 to 0.968) | 3 | **3,138** (3,096 to 3,192) | **3,297** (3,290 to 3,369) | 1 | 0 | 0/3 | 0 | yes |
| gzip | 5803, 5830 | **1** (0.989 to 1) | 3 | **195** (194 to 195) | **195** (195 to 197) | 0 | 0 | 0/3 | 0 | yes |
| zstd | 9546, 9672 | **1** (0.981 to 1.02) | 3 | **321** (315 to 326) | **321** (320 to 322) | 0 | 0 | 0/3 | 0 | yes |
| xz | 10455, 10527 | **0.789** (0.788 to 0.79) | 3 | **352** (349 to 353) | **445** (442 to 447) | 1 | 0 | 0/3 | 0 | yes |
| openssl | 16003, 16017 | **0.544** (0.542 to 0.544) | 3 | **537** (537 to 537) | **988** (987 to 990) | 44 | 0 | 3/3 | 0 | yes |
| x264 | 3381, 3390 | **0.555** (0.553 to 0.558) | 3 | **115** (114 to 115) | **207** (206 to 207) | 70 | 0 | 0/3 | 0 | yes |
| x265 | 2138, 2140 | **0.627** (0.625 to 0.645) | 3 | **73.1** (71.7 to 73.3) | **115** (113 to 117) | 97 | 0 | 0/3 | 0 | no, from line 0 |
| ffmpeg_av1 | 10984, 11025 | **0.858** (0.845 to 0.862) | 3 | **380** (375 to 382) | **443** (442 to 443) | 279 | 0 | 3/3 | 0 | yes |
| llama | 115, 116 | **0.709** (0.709 to 0.713) | 3 | **3.9** (3.8 to 3.9) | **5.5** (5.33 to 5.5) | 48 | 0 | 0/3 | 0 | no, from line 0 |
| llama_avx512 | 107, 107 | **0.72** (0.72 to 0.8) | 3 | **3.6** (3.6 to 3.6) | **5** (4.5 to 5) | 52 | 0 | 0/3 | 0 | no, from line 0 |
| go_hash | 132491, 132787 | **0.971** (0.966 to 0.974) | 3 | **4,431** (4,426 to 4,462) | **4,582** (4,565 to 4,583) | 15 | 0 | 3/3 | 0 | yes |
| regs | 13894, 13895 | - | 0 | - | - | 0 | 0 | 0/3 | 0 | - |
| regs_vex | 31276, 31299 | - | 0 | - | - | 0 | 0 | 0/3 | 0 | - |
| in_handler | 40804, 41277 | - | 0 | - | - | 1 | 0 | 3/3 | 0 | - |
| throw | 116132, 116176 | **0.634** (0.627 to 0.636) | 3 | **3,888** (3,878 to 3,894) | **6,144** (6,112 to 6,181) | 2 | 0 | 0/3 | 0 | yes |

Geometric mean of the medians of 26 real programs: **0.73**, on AMD EPYC 7763 64-Core Processor and AMD EPYC 9V74 80-Core Processor. 

### Second wakes

The same snapshot again, with the translations of the first wake beside it.

| Program | Wakes | Outcome | Lines checked (fewest) | Traps, first wake | Traps, second wake | Speed, second divided by first |
|---|---:|---|---:|---:|---:|---:|
| bash_loop | 3 | **3**/3 | 681067 | **0** (0 to 0) | **0** (0 to 0) | **1** (0.999 to 1) |
| perl_text | 3 | **3**/3 | 274174 | **0** (0 to 0) | **0** (0 to 0) | **1** (0.998 to 1) |
| py_idle | 3 | **3**/3 | 599 | **0** (0 to 0) | **0** (0 to 0) | **1.01** (1.01 to 1.01) |
| py_json | 3 | **3**/3 | 62012 | **1** (1 to 1) | **0** (0 to 0) | **1.01** (0.998 to 1.01) |
| py_sqlite | 3 | **3**/3 | 80696 | **1** (1 to 1) | **0** (0 to 0) | **0.996** (0.993 to 1) |
| np_blas | 3 | **3**/3 | 30416 | **6** (4 to 6) | **0** (0 to 0) | **0.995** (0.994 to 1.01) |
| np_blas_mt | 3 | **3**/3 | 847 | **12** (11 to 16) | **0** (0 to 0) | **1** (0.996 to 1) |
| np_sort | 3 | **3**/3 | 7348 | **58** (56 to 60) | **0** (0 to 0) | **0.998** (0.994 to 1.01) |
| np_ufunc | 3 | **3**/3 | 13944 | **18** (17 to 18) | **0** (0 to 0) | **1.01** (0.997 to 1.01) |
| torch_mlp | 3 | **3**/3 | 89363 | **3** (3 to 3) | **0** (0 to 0) | **0.998** (0.99 to 1.01) |
| torch_tf | 3 | **3**/3 | 749 | **181** (143 to 184) | **0** (0 to 0) | **1.02** (1.02 to 1.03) |
| torch_conv | 3 | **3**/3 | 1862 | **11** (11 to 13) | **0** (0 to 1) | **0.989** (0.975 to 1.01) |
| node_json | 3 | **3**/3 | 129394 | **2** (2 to 2) | **0** (0 to 0) | **0.997** (0.99 to 1) |
| java | 3 | **3**/3 | 105991 | **56** (44 to 56) | **0** (0 to 0) | **1** (1 to 1) |
| redis | 3 | **3**/3 | 240380 | **2** (2 to 2) | **0** (0 to 1) | **1.02** (0.955 to 1.02) |
| sqlite_cli | 3 | **3**/3 | 93247 | **1** (1 to 1) | **0** (0 to 0) | **1.01** (0.978 to 1.02) |
| gzip | 3 | **3**/3 | 5841 | **0** (0 to 0) | **0** (0 to 0) | **1** (0.997 to 1.01) |
| zstd | 3 | **3**/3 | 9536 | **0** (0 to 0) | **0** (0 to 0) | **1.01** (0.972 to 1.02) |
| xz | 3 | **3**/3 | 10404 | **1** (1 to 1) | **0** (0 to 0) | **0.996** (0.988 to 1) |
| openssl | 3 | **3**/3 | 16069 | **44** (44 to 45) | **0** (0 to 0) | **1** (1 to 1) |
| x264 | 3 | **3**/3 | 3408 | **70** (67 to 75) | **0** (0 to 0) | **1** (0.988 to 1) |
| x265 | 3 | **3**/3 | 2162 | **97** (96 to 98) | **0** (0 to 0) | **1.01** (0.989 to 1.01) |
| ffmpeg_av1 | 3 | **3**/3 | 11278 | **279** (274 to 298) | **0** (0 to 0) | **1** (0.993 to 1.01) |
| llama | 3 | **3**/3 | 115 | **48** (47 to 51) | **0** (0 to 0) | **0.974** (0.974 to 1) |
| llama_avx512 | 3 | **3**/3 | 108 | **52** (48 to 53) | **0** (0 to 0) | **1** (1 to 1) |
| go_hash | 3 | **3**/3 | 132758 | **15** (15 to 17) | **0** (0 to 0) | **0.997** (0.997 to 1) |
| regs | 3 | **3**/3 | 13888 | **0** (0 to 0) | **0** (0 to 0) | **0.999** (0.999 to 1) |
| regs_vex | 3 | **3**/3 | 31208 | **0** (0 to 0) | **0** (0 to 0) | **1** (0.997 to 1.01) |
| in_handler | 3 | **3**/3 | 40038 | **1** (1 to 2) | **0** (0 to 0) | **0.975** (0.969 to 0.996) |
| throw | 3 | **3**/3 | 112755 | **2** (2 to 5) | **0** (0 to 0) | **0.971** (0.968 to 0.993) |

### Cold start

Seconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. "Woken again": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).

| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |
|---|---:|---:|---:|---:|---:|---:|---:|
| bash_loop | 3 | **0.032** (0.03 to 0.036) | **0.019** (0.019 to 0.025) | **0.002** (0.002 to 0.002) | **0.032** (0.03 to 0.036) | **0.019** (0.019 to 0.025) | **0.002** (0.002 to 0.002) |
| perl_text | 3 | **0.033** (0.031 to 0.033) | **0.02** (0.019 to 0.021) | **0.002** (0.002 to 0.002) | **0.033** (0.031 to 0.033) | **0.02** (0.019 to 0.021) | **0.002** (0.002 to 0.002) |
| py_idle | 3 | **0.062** (0.06 to 0.066) | **0.026** (0.025 to 0.038) | **0.015** (0.013 to 0.017) | **0.062** (0.06 to 0.066) | **0.026** (0.025 to 0.038) | **0.015** (0.013 to 0.017) |
| py_json | 3 | **0.044** (0.043 to 0.044) | **0.037** (0.036 to 0.039) | **0.021** (0.021 to 0.021) | **0.044** (0.043 to 0.044) | **0.037** (0.036 to 0.039) | **0.021** (0.021 to 0.021) |
| py_sqlite | 3 | **0.069** (0.067 to 0.07) | **0.038** (0.037 to 0.039) | **0.017** (0.017 to 0.019) | **0.069** (0.067 to 0.217) | **0.038** (0.037 to 0.194) | **0.017** (0.017 to 0.019) |
| np_blas | 3 | **0.089** (0.066 to 0.137) | **0.066** (0.064 to 0.066) | **0.078** (0.077 to 0.082) | **0.089** (0.066 to 0.137) | **0.066** (0.064 to 0.066) | **0.078** (0.077 to 0.082) |
| np_blas_mt | 3 | **0.198** (0.187 to 0.2) | **0.102** (0.092 to 0.103) | **0.124** (0.122 to 0.125) | **0.198** (0.187 to 0.2) | **0.102** (0.092 to 0.103) | **0.124** (0.122 to 0.125) |
| np_sort | 3 | **0.552** (0.384 to 0.676) | **0.111** (0.1 to 0.111) | **0.08** (0.08 to 0.087) | **0.676** (0.66 to 0.677) | **0.111** (0.1 to 0.111) | **0.08** (0.08 to 0.087) |
| np_ufunc | 3 | **0.112** (0.106 to 0.161) | **0.069** (0.068 to 0.07) | **0.076** (0.075 to 0.076) | **0.112** (0.106 to 0.161) | **0.069** (0.068 to 0.07) | **0.076** (0.075 to 0.076) |
| torch_mlp | 3 | **0.25** (0.249 to 0.254) | **0.134** (0.132 to 0.137) | **1.08** (1.06 to 1.08) | **0.25** (0.249 to 0.254) | **0.134** (0.132 to 0.137) | **1.08** (1.06 to 1.08) |
| torch_tf | 3 | **1.09** (0.609 to 1.16) | **0.29** (0.275 to 0.308) | **4.27** (4.24 to 4.3) | **1.19** (1.16 to 1.21) | **0.29** (0.275 to 0.308) | **4.27** (4.24 to 4.3) |
| torch_conv | 3 | **0.368** (0.164 to 0.504) | **0.172** (0.164 to 0.19) | **1.13** (1.12 to 1.15) | **0.502** (0.374 to 0.504) | **0.172** (0.164 to 0.19) | **1.13** (1.12 to 1.15) |
| node_json | 3 | **0.117** (0.115 to 0.119) | **0.063** (0.061 to 0.064) | **0.023** (0.023 to 0.023) | **0.117** (0.115 to 0.119) | **0.063** (0.061 to 0.064) | **0.023** (0.023 to 0.023) |
| java | 3 | **0.149** (0.148 to 0.254) | **0.135** (0.135 to 0.136) | **0.105** (0.103 to 0.113) | **0.255** (0.254 to 0.258) | **0.135** (0.135 to 0.136) | **0.274** (0.27 to 0.342) |
| redis | 3 | **0.109** (0.103 to 0.113) | **0.063** (0.06 to 0.071) | **0.127** (0.127 to 0.127) | **0.109** (0.103 to 0.113) | **0.063** (0.06 to 0.071) | **0.596** (0.127 to 1.11) |
| sqlite_cli | 3 | **0.1** (0.099 to 0.101) | **0.036** (0.035 to 0.037) | **0.013** (0.013 to 0.013) | **0.1** (0.099 to 0.101) | **0.036** (0.035 to 0.037) | **0.013** (0.013 to 0.013) |
| gzip | 3 | **0.141** (0.14 to 0.143) | **0.049** (0.041 to 0.054) | **0.075** (0.074 to 0.076) | **0.141** (0.14 to 0.143) | **0.049** (0.041 to 0.054) | **0.075** (0.074 to 0.076) |
| zstd | 3 | **0.157** (0.154 to 0.157) | **0.059** (0.058 to 0.06) | **0.063** (0.061 to 0.063) | **0.157** (0.154 to 0.157) | **0.059** (0.058 to 0.06) | **0.063** (0.061 to 0.063) |
| xz | 3 | **0.106** (0.104 to 0.119) | **0.053** (0.051 to 0.063) | **0.117** (0.111 to 0.119) | **0.106** (0.104 to 0.119) | **0.053** (0.051 to 0.063) | **0.117** (0.111 to 0.119) |
| openssl | 3 | **0.049** (0.048 to 0.059) | **0.042** (0.042 to 0.048) | **0.007** (0.007 to 0.007) | **0.173** (0.172 to 0.174) | **0.042** (0.042 to 0.048) | **0.007** (0.007 to 0.007) |
| x264 | 3 | **0.496** (0.485 to 0.517) | **0.195** (0.191 to 0.195) | **0.192** (0.188 to 0.196) | **0.496** (0.485 to 0.517) | **0.195** (0.191 to 0.195) | **0.192** (0.188 to 0.196) |
| x265 | 3 | **0.641** (0.52 to 0.652) | **0.213** (0.188 to 0.219) | **0.236** (0.225 to 0.238) | **0.821** (0.71 to 0.929) | **0.219** (0.213 to 0.454) | **0.236** (0.225 to 0.238) |
| ffmpeg_av1 | 3 | **0.335** (0.332 to 0.336) | **0.216** (0.213 to 0.217) | **0.055** (0.055 to 0.057) | **1.04** (1.02 to 1.09) | **0.216** (0.213 to 0.217) | **0.055** (0.055 to 0.057) |
| llama | 3 | **0.195** (0.129 to 0.381) | **0.129** (0.064 to 0.285) | **0.279** (0.277 to 0.28) | **0.162** (0.129 to 0.195), never in 1 | **0.129** (0.064 to 0.285) | **0.279** (0.277 to 0.28) |
| llama_avx512 | 3 | **0.411** (0.408 to 0.445) | **0.313** (0.297 to 0.326) | **0.319** (0.31 to 0.325) | **0.411** (0.408 to 0.445) | **0.313** (0.297 to 0.326) | **0.319** (0.31 to 0.325) |
| go_hash | 3 | **0.044** (0.042 to 0.044) | **0.04** (0.037 to 0.04) | **0.002** (0.002 to 0.003) | **0.044** (0.042 to 0.044) | **0.04** (0.037 to 0.04) | **0.002** (0.002 to 0.003) |
| throw | 3 | **0.042** (0.029 to 0.045) | **0.028** (0.027 to 0.029) | **0.002** (0.002 to 0.002) | **0.042** (0.029 to 0.045) | **0.028** (0.027 to 0.029) | **0.002** (0.002 to 0.002) |

## Builds compared, same snapshots

| Program | Snapshot | transplant | transplant@de3feb8e4961 | transplant@de3feb8e4961+cached |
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
| bash_loop | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 368178 |
| bash_loop | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 713172 |
| ffmpeg_av1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 7516 |
| ffmpeg_av1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 8615 |
| go_hash | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 73008 |
| go_hash | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 93835 |
| gzip | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor (no AVX-512) | 3/3 | 3109 |
| gzip | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6973P-C | 1/1 | 4231 |
| java | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 84346 |
| java | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 99994 |
| llama | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| llama | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/1, first difference at line 0 | 0 |
| llama_avx512 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| llama_avx512 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | 1/1 | 67 |
| node_json | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 87938 |
| node_json | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 145856 |
| np_blas | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 22696 |
| np_blas_mt | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas_mt | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 1674 |
| np_sort | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor (no AVX-512) | 3/3 | 15942 |
| np_sort | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 8600 |
| np_ufunc | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_ufunc | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 34615 |
| openssl | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 15763 |
| openssl | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 28688 |
| perl_text | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 150929 |
| perl_text | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 253291 |
| py_idle | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor (no AVX-512) | 3/3 | 319 |
| py_idle | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 319 |
| py_json | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 33567 |
| py_json | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 51107 |
| py_sqlite | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 68221 |
| py_sqlite | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | 1/1 | 107615 |
| redis | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 135998 |
| redis | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 245830 |
| sqlite_cli | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 53026 |
| sqlite_cli | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 76792 |
| throw | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 91316 |
| throw | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 131729 |
| torch_conv | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_conv | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 3269 |
| torch_mlp | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_mlp | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/1, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 0/1, first difference at line 0 | 0 |
| x264 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 3484 |
| x264 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 4334 |
| x265 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| x265 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 0/1, first difference at line 0 | 0 |
| xz | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 7056 |
| xz | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 9680 |
| zstd | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 5072 |
| zstd | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 5676 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| ffmpeg_av1 | Intel | AMD, no AVX-512 | 6 | **75** (75 to 75) | **0** (0 to 0) | **142** (136 to 145) | - | 0 |
| go_hash | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **0** (0 to 0) | **2** (2 to 3) | - | 0 |
| gzip | Intel | AMD, no AVX-512 | 6 | **78** (78 to 78) | **0** (0 to 0) | **49.5** (45 to 52) | - | 0 |
| in_handler | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **0** (0 to 0) | **4.5** (4 to 6) | - | 0 |
| llama_avx512 | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **13.5** (12 to 17) | - | 0 |
| node_json | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **42** (41 to 44) | - | 0 |
| np_blas_mt | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **39.5** (39 to 46) | - | 0 |
| np_sort | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **48.5** (45 to 50) | - | 0 |
| np_ufunc | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **43.5** (41 to 49) | - | 0 |
| py_idle | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **18** (18 to 21) | - | 0 |
| py_sqlite | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **19** (18 to 21) | - | 0 |
| redis | Intel | AMD, no AVX-512 | 6 | **78** (78 to 78) | **0** (0 to 0) | **33** (32 to 35) | - | 0 |
| regs | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **0** (0 to 0) | **4** (4 to 5) | - | 0 |
| sqlite_cli | Intel | AMD, no AVX-512 | 6 | **78** (78 to 78) | **0** (0 to 0) | **33.5** (32 to 36) | - | 0 |
| torch_tf | Intel | AMD, no AVX-512 | 6 | **946** (946 to 946) | **0** (0 to 0) | **198** (189 to 213) | - | 0 |
| x264 | Intel | AMD, no AVX-512 | 6 | **151** (151 to 151) | **0** (0 to 0) | **159** (156 to 165) | - | 0 |
| zstd | Intel | AMD, no AVX-512 | 6 | **78** (78 to 78) | **0** (0 to 0) | **49.5** (49 to 52) | - | 0 |

## Failures of transplant (first and second wakes, third ones): none



## Failures of the older version that is woken for comparison: none



## Failures of the control with the software model outside the program (`transplant+trap`): none



## Failures of the software-only control (`transplant+soft`), which is not the normal mode: none



## Failures of plain CRIU between machines that both have AVX-512: none



## How the other tools failed (most common last words)

- criu: 3 x ('dead', ('traps: regs[1542384] trap invalid opcode ip:563b2211527c sp:7ffc626b2070 error:0 in regs[127c,563b22115000+100',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1187548] trap invalid opcode ip:7f3c25fa1e84 sp:7fff01e8a598 error:0 in libc.so.6[1a1e84,7f3',), 'None', '')
- criu: 3 x ('different', (), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1080354] trap invalid opcode ip:7f3c94ba164d sp:7ffdf6218648 error:0 in libc.so.6[1a164d,7f3',), 'None', '')
- criu: 3 x ('dead', (), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1322295] trap invalid opcode ip:7f9fb0da164d sp:7fff8fb4e768 error:0 in libc.so.6[1a164d,7f9',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 682209 | 30.03 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 684437 | 30.03 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 683381 | 30.03 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 227144 | 10.02 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 225353 | 10.02 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 682107 | 30.04 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 681720 | 30.04 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 224644 | 10.02 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 226916 | 10.02 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.02 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 679636 | 30.04 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 681067 | 30.04 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 227382 | 10.03 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 225631 | 10.03 |  |
| ffmpeg_av1 | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10984 | 30.0 |  |
| ffmpeg_av1 | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11387 | 30.0 |  |
| ffmpeg_av1 | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 11424 | 30.01 |  |
| ffmpeg_av1 | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 3381 | 10.0 |  |
| ffmpeg_av1 | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 3770 | 10.0 |  |
| ffmpeg_av1 | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 11025 | 30.0 |  |
| ffmpeg_av1 | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11369 | 30.0 |  |
| ffmpeg_av1 | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 3373 | 10.0 |  |
| ffmpeg_av1 | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 3712 | 10.0 |  |
| ffmpeg_av1 | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 11048 | 30.0 |  |
| ffmpeg_av1 | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11278 | 30.0 |  |
| ffmpeg_av1 | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 3412 | 10.0 |  |
| ffmpeg_av1 | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 3767 | 10.0 |  |
| go_hash | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| go_hash | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 132850 | 30.0 |  |
| go_hash | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 132953 | 30.0 |  |
| go_hash | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 133324 | 30.01 |  |
| go_hash | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 44411 | 10.0 |  |
| go_hash | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 44405 | 10.0 |  |
| go_hash | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| go_hash | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 132787 | 30.0 |  |
| go_hash | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 132758 | 30.0 |  |
| go_hash | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 44296 | 10.0 |  |
| go_hash | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 44297 | 10.0 |  |
| go_hash | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| go_hash | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 132491 | 30.01 |  |
| go_hash | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 133318 | 30.0 |  |
| go_hash | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 43995 | 10.0 |  |
| go_hash | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 44501 | 10.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 5803 | 30.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 5851 | 30.01 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant+third | identical | 5837 | 30.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 1924 | 10.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 1919 | 10.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 5830 | 30.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 5862 | 30.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 1914 | 10.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 1925 | 10.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 5851 | 30.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 5841 | 30.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 1909 | 10.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 1924 | 10.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 40804 | 30.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 40338 | 30.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 39995 | 30.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 13487 | 10.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 13624 | 10.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 41438 | 30.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 40324 | 30.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 13742 | 10.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 13400 | 10.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 41277 | 30.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 40038 | 30.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 13711 | 10.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 13600 | 10.0 |  |
| java | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 105385 | 30.0 |  |
| java | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 105991 | 30.0 |  |
| java | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 105346 | 30.01 |  |
| java | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 34803 | 10.0 |  |
| java | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 35127 | 10.0 |  |
| java | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 105535 | 30.01 |  |
| java | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 106356 | 30.0 |  |
| java | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 34619 | 10.0 |  |
| java | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 35067 | 10.0 |  |
| java | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 105535 | 30.0 |  |
| java | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 106245 | 30.0 |  |
| java | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 34669 | 10.0 |  |
| java | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 35181 | 10.0 |  |
| llama | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 116 | 30.0 |  |
| llama | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 115 | 30.0 |  |
| llama | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 117 | 30.0 |  |
| llama | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 39 | 10.0 |  |
| llama | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 39 | 10.0 |  |
| llama | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 115 | 30.0 |  |
| llama | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 115 | 30.0 |  |
| llama | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 37 | 10.0 |  |
| llama | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 38 | 10.0 |  |
| llama | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 116 | 30.0 |  |
| llama | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 117 | 30.0 |  |
| llama | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 38 | 10.0 |  |
| llama | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 39 | 10.0 |  |
| llama_avx512 | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 107 | 30.0 |  |
| llama_avx512 | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 108 | 30.0 |  |
| llama_avx512 | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant+third | identical | 108 | 30.0 |  |
| llama_avx512 | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 35 | 10.0 |  |
| llama_avx512 | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 36 | 10.0 |  |
| llama_avx512 | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 107 | 30.0 |  |
| llama_avx512 | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 108 | 30.0 |  |
| llama_avx512 | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 35 | 10.0 |  |
| llama_avx512 | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 36 | 10.0 |  |
| llama_avx512 | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 108 | 30.0 |  |
| llama_avx512 | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 109 | 30.0 |  |
| llama_avx512 | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 36 | 10.0 |  |
| llama_avx512 | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 36 | 10.0 |  |
| node_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 129753 | 30.0 |  |
| node_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 129510 | 30.0 |  |
| node_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 130072 | 30.0 |  |
| node_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 42983 | 10.0 |  |
| node_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 42420 | 10.0 |  |
| node_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 129461 | 30.0 |  |
| node_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 129394 | 30.0 |  |
| node_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 42692 | 10.0 |  |
| node_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 42743 | 10.0 |  |
| node_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 129549 | 30.0 |  |
| node_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 130151 | 30.0 |  |
| node_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 42829 | 10.0 |  |
| node_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 43181 | 10.0 |  |
| np_blas | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30277 | 30.0 |  |
| np_blas | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30498 | 30.01 |  |
| np_blas | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 30641 | 30.0 |  |
| np_blas | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 9803 | 10.0 |  |
| np_blas | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 10056 | 10.0 |  |
| np_blas | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30459 | 30.0 |  |
| np_blas | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30452 | 30.0 |  |
| np_blas | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 10129 | 10.0 |  |
| np_blas | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 10119 | 10.0 |  |
| np_blas | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30381 | 30.0 |  |
| np_blas | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30416 | 30.0 |  |
| np_blas | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 9986 | 10.0 |  |
| np_blas | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 10061 | 10.0 |  |
| np_blas_mt | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 830 | 30.0 |  |
| np_blas_mt | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 847 | 30.0 |  |
| np_blas_mt | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 857 | 30.0 |  |
| np_blas_mt | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 278 | 10.0 |  |
| np_blas_mt | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 284 | 10.0 |  |
| np_blas_mt | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 850 | 30.0 |  |
| np_blas_mt | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 852 | 30.0 |  |
| np_blas_mt | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 280 | 10.0 |  |
| np_blas_mt | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 280 | 10.0 |  |
| np_blas_mt | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 854 | 30.0 |  |
| np_blas_mt | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 854 | 30.0 |  |
| np_blas_mt | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 277 | 10.0 |  |
| np_blas_mt | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 281 | 10.0 |  |
| np_sort | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 7201 | 30.0 |  |
| np_sort | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 7445 | 30.0 |  |
| np_sort | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant+third | identical | 7319 | 30.0 |  |
| np_sort | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 2266 | 10.0 |  |
| np_sort | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 2427 | 10.0 |  |
| np_sort | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 7267 | 30.0 |  |
| np_sort | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 7373 | 30.0 |  |
| np_sort | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 2297 | 10.0 |  |
| np_sort | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 2444 | 10.0 |  |
| np_sort | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 7233 | 30.01 |  |
| np_sort | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 7348 | 30.0 |  |
| np_sort | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 2299 | 10.0 |  |
| np_sort | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 2435 | 10.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13731 | 30.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13944 | 30.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 13864 | 30.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 4530 | 10.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 4612 | 10.0 |  |
| np_ufunc | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 14010 | 30.0 |  |
| np_ufunc | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13994 | 30.0 |  |
| np_ufunc | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 4562 | 10.0 |  |
| np_ufunc | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 4669 | 10.0 |  |
| np_ufunc | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13787 | 30.0 |  |
| np_ufunc | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 14030 | 30.0 |  |
| np_ufunc | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 4566 | 10.0 |  |
| np_ufunc | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 4651 | 10.0 |  |
| openssl | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 16032 | 30.0 |  |
| openssl | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 16069 | 30.0 |  |
| openssl | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 16055 | 30.01 |  |
| openssl | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 5224 | 10.0 |  |
| openssl | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 5303 | 10.0 |  |
| openssl | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 16017 | 30.0 |  |
| openssl | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 16129 | 30.0 |  |
| openssl | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 5250 | 10.0 |  |
| openssl | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 5339 | 10.0 |  |
| openssl | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 16003 | 30.0 |  |
| openssl | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 16109 | 30.0 |  |
| openssl | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 5222 | 10.0 |  |
| openssl | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 5341 | 10.0 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 274941 | 30.0 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 274174 | 30.01 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 274780 | 30.01 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 91919 | 10.0 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 90494 | 10.0 |  |
| perl_text | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 274131 | 30.0 |  |
| perl_text | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 275129 | 30.0 |  |
| perl_text | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 91584 | 10.01 |  |
| perl_text | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 90916 | 10.0 |  |
| perl_text | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 274536 | 30.0 |  |
| perl_text | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 274928 | 30.0 |  |
| perl_text | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 91373 | 10.0 |  |
| perl_text | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 91373 | 10.0 |  |
| py_idle | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_idle | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant+third | identical | 599 | 30.0 |  |
| py_idle | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 199 | 10.0 |  |
| py_idle | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 199 | 10.0 |  |
| py_idle | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_idle | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 199 | 10.0 |  |
| py_idle | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 199 | 10.0 |  |
| py_idle | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.02 | 0.02 |
| py_idle | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 598 | 30.0 |  |
| py_idle | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 599 | 30.01 |  |
| py_idle | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 199 | 10.0 |  |
| py_idle | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 199 | 10.0 |  |
| py_json | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 62318 | 30.0 |  |
| py_json | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 62012 | 30.0 |  |
| py_json | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 62051 | 30.01 |  |
| py_json | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 20680 | 10.0 |  |
| py_json | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 20671 | 10.0 |  |
| py_json | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 61642 | 30.0 |  |
| py_json | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 62320 | 30.0 |  |
| py_json | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 20443 | 10.0 |  |
| py_json | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 20714 | 10.0 |  |
| py_json | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 62141 | 30.0 |  |
| py_json | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 62351 | 30.0 |  |
| py_json | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 20521 | 10.0 |  |
| py_json | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 20634 | 10.0 |  |
| py_sqlite | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 80605 | 30.0 |  |
| py_sqlite | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 80771 | 30.01 |  |
| py_sqlite | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 81322 | 30.0 |  |
| py_sqlite | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 26383 | 10.0 |  |
| py_sqlite | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 26402 | 10.0 |  |
| py_sqlite | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 81186 | 30.0 |  |
| py_sqlite | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 80696 | 30.0 |  |
| py_sqlite | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 22389 | 10.0 |  |
| py_sqlite | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 22356 | 10.0 |  |
| py_sqlite | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 87648 | 30.0 |  |
| py_sqlite | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 87605 | 30.0 |  |
| py_sqlite | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 28666 | 10.0 |  |
| py_sqlite | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 28650 | 10.0 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 251251 | 30.01 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 253660 | 30.0 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 248986 | 30.0 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 82697 | 10.0 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 82621 | 10.0 |  |
| redis | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 250359 | 30.0 |  |
| redis | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 251308 | 30.0 |  |
| redis | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 85623 | 10.0 |  |
| redis | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 82896 | 10.0 |  |
| redis | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 254576 | 30.01 |  |
| redis | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 240380 | 30.01 |  |
| redis | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 83244 | 10.0 |  |
| redis | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 84863 | 10.0 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 13894 | 30.0 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 13888 | 30.0 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant+third | identical | 13905 | 30.0 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 4605 | 10.0 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 4630 | 10.0 |  |
| regs | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 13895 | 30.0 |  |
| regs | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 13923 | 30.0 |  |
| regs | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 4611 | 10.0 |  |
| regs | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 4628 | 10.0 |  |
| regs | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 13913 | 30.0 |  |
| regs | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 13895 | 30.0 |  |
| regs | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 4611 | 10.0 |  |
| regs | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 4611 | 10.0 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 31299 | 30.01 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31392 | 30.0 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 31379 | 30.0 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 10369 | 10.01 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 10393 | 10.0 |  |
| regs_vex | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 31276 | 30.0 |  |
| regs_vex | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31471 | 30.0 |  |
| regs_vex | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 10403 | 10.0 |  |
| regs_vex | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 10378 | 10.0 |  |
| regs_vex | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 31318 | 30.0 |  |
| regs_vex | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31208 | 30.0 |  |
| regs_vex | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 10426 | 10.0 |  |
| regs_vex | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 10452 | 10.0 |  |
| sqlite_cli | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 94083 | 30.04 |  |
| sqlite_cli | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 93329 | 30.03 |  |
| sqlite_cli | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 93739 | 30.03 |  |
| sqlite_cli | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 30879 | 10.01 |  |
| sqlite_cli | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 30205 | 10.02 |  |
| sqlite_cli | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| sqlite_cli | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 94695 | 30.03 |  |
| sqlite_cli | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 93247 | 30.04 |  |
| sqlite_cli | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 30617 | 10.02 |  |
| sqlite_cli | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 30257 | 10.01 |  |
| sqlite_cli | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 92981 | 30.04 |  |
| sqlite_cli | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 93996 | 30.05 |  |
| sqlite_cli | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 30724 | 10.0 |  |
| sqlite_cli | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 30118 | 10.03 |  |
| throw | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 116132 | 30.0 |  |
| throw | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 116022 | 30.0 |  |
| throw | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 115485 | 30.0 |  |
| throw | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 38889 | 10.0 |  |
| throw | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 35143 | 10.0 |  |
| throw | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 116176 | 30.0 |  |
| throw | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 114094 | 30.0 |  |
| throw | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 38640 | 10.0 |  |
| throw | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 35300 | 10.0 |  |
| throw | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 116246 | 30.0 |  |
| throw | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 112755 | 30.0 |  |
| throw | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 38795 | 10.01 |  |
| throw | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 35417 | 10.0 |  |
| torch_conv | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 1868 | 30.0 |  |
| torch_conv | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 1862 | 30.0 |  |
| torch_conv | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+third | identical | 1886 | 30.0 |  |
| torch_conv | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 599 | 10.0 |  |
| torch_conv | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 625 | 10.0 |  |
| torch_conv | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 1862 | 30.0 |  |
| torch_conv | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 1887 | 30.0 |  |
| torch_conv | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 591 | 10.0 |  |
| torch_conv | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 617 | 10.0 |  |
| torch_conv | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 1864 | 30.0 |  |
| torch_conv | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 1868 | 30.0 |  |
| torch_conv | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 606 | 10.0 |  |
| torch_conv | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 619 | 10.0 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 89340 | 30.0 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 89363 | 30.0 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 89360 | 30.01 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 29022 | 10.0 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 29530 | 10.0 |  |
| torch_mlp | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 89183 | 30.0 |  |
| torch_mlp | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 89518 | 30.0 |  |
| torch_mlp | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 28963 | 10.01 |  |
| torch_mlp | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 29528 | 10.01 |  |
| torch_mlp | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 89301 | 30.0 |  |
| torch_mlp | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 89793 | 30.0 |  |
| torch_mlp | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 29034 | 10.0 |  |
| torch_mlp | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 29799 | 10.01 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 726 | 30.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 759 | 30.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 760 | 30.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 224 | 10.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 250 | 10.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 709 | 30.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 749 | 30.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 227 | 10.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 248 | 10.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 721 | 30.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 756 | 30.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 214 | 10.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 245 | 10.0 |  |
| x264 | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3393 | 30.0 |  |
| x264 | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3423 | 30.0 |  |
| x264 | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 3400 | 30.0 |  |
| x264 | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 1075 | 10.0 |  |
| x264 | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 1117 | 10.0 |  |
| x264 | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3390 | 30.0 |  |
| x264 | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3408 | 30.0 |  |
| x264 | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 1071 | 10.01 |  |
| x264 | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 1124 | 10.0 |  |
| x264 | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3381 | 30.0 |  |
| x264 | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3442 | 30.0 |  |
| x264 | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 1096 | 10.0 |  |
| x264 | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 1138 | 10.0 |  |
| x265 | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 2140 | 30.0 |  |
| x265 | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 2165 | 30.0 |  |
| x265 | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+third | identical | 2142 | 30.0 |  |
| x265 | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 676 | 10.0 |  |
| x265 | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 702 | 10.0 |  |
| x265 | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | restore_failed | 0 | 0 |  |
| x265 | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 2146 | 30.01 |  |
| x265 | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 2162 | 30.0 |  |
| x265 | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 675 | 10.0 |  |
| x265 | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 702 | 10.0 |  |
| x265 | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 2138 | 30.0 |  |
| x265 | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 2171 | 30.0 |  |
| x265 | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961 | identical | 680 | 10.0 |  |
| x265 | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant@de3feb8e4961+cached | identical | 710 | 10.0 |  |
| xz | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| xz | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 10554 | 30.0 |  |
| xz | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10472 | 30.0 |  |
| xz | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 10527 | 30.0 |  |
| xz | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 3435 | 10.0 |  |
| xz | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 3463 | 10.0 |  |
| xz | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 10455 | 30.0 |  |
| xz | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10509 | 30.0 |  |
| xz | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 3465 | 10.0 |  |
| xz | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 3479 | 10.0 |  |
| xz | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 10527 | 30.0 |  |
| xz | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10404 | 30.0 |  |
| xz | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 3450 | 10.0 |  |
| xz | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 3437 | 10.0 |  |
| zstd | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 9546 | 30.0 |  |
| zstd | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9725 | 30.0 |  |
| zstd | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 9536 | 30.0 |  |
| zstd | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 3181 | 10.0 |  |
| zstd | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 3187 | 10.0 |  |
| zstd | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 9672 | 30.0 |  |
| zstd | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9707 | 30.0 |  |
| zstd | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 3263 | 10.0 |  |
| zstd | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 3242 | 10.0 |  |
| zstd | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 9678 | 30.0 |  |
| zstd | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9536 | 30.0 |  |
| zstd | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 3211 | 10.0 |  |
| zstd | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 3125 | 10.0 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1367505 | 30.04 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1386205 | 30.04 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1393821 | 30.05 |  |
| ffmpeg_av1 | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 15219 | 30.0 |  |
| ffmpeg_av1 | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 15205 | 30.0 |  |
| ffmpeg_av1 | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 15249 | 30.0 |  |
| go_hash | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 175939 | 30.0 |  |
| go_hash | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 176360 | 30.0 |  |
| go_hash | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 175966 | 30.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 7513 | 30.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 7791 | 30.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 7880 | 30.0 |  |
| in_handler | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 54069 | 30.0 |  |
| in_handler | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 51926 | 30.0 |  |
| in_handler | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 50460 | 30.0 |  |
| java | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 155890 | 30.01 |  |
| java | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 155631 | 30.0 |  |
| java | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 155664 | 30.01 |  |
| llama | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 111 | 30.0 |  |
| llama | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 109 | 30.0 |  |
| llama | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 108 | 30.0 |  |
| llama_avx512 | snap-7 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 114 | 30.0 |  |
| llama_avx512 | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 105 | 30.0 |  |
| llama_avx512 | snap-7 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 108 | 30.0 |  |
| node_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 271444 | 30.01 |  |
| node_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 271657 | 30.0 |  |
| node_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 272111 | 30.01 |  |
| np_blas | snap-5 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 42318 | 30.0 |  |
| np_blas | snap-5 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 42689 | 30.0 |  |
| np_blas | snap-5 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 42635 | 30.01 |  |
| np_blas_mt | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 3194 | 30.0 |  |
| np_blas_mt | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 3232 | 30.0 |  |
| np_blas_mt | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 3165 | 30.0 |  |
| np_sort | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 16018 | 30.0 |  |
| np_sort | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 15998 | 30.0 |  |
| np_sort | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 16088 | 30.0 |  |
| np_ufunc | snap-9 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 64408 | 30.0 |  |
| np_ufunc | snap-9 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 64989 | 30.0 |  |
| np_ufunc | snap-9 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 64930 | 30.0 |  |
| openssl | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 54121 | 30.01 |  |
| openssl | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 56147 | 30.01 |  |
| openssl | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 55684 | 30.0 |  |
| perl_text | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 461257 | 30.0 |  |
| perl_text | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 460801 | 30.01 |  |
| perl_text | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 460736 | 30.01 |  |
| py_idle | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 599 | 30.0 |  |
| py_idle | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 599 | 30.0 |  |
| py_idle | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 599 | 30.01 |  |
| py_json | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 95123 | 30.0 |  |
| py_json | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 95280 | 30.0 |  |
| py_json | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 95537 | 30.0 |  |
| py_sqlite | snap-3 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 205379 | 30.0 |  |
| py_sqlite | snap-3 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 205629 | 30.0 |  |
| py_sqlite | snap-3 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 206205 | 30.01 |  |
| redis | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 486142 | 30.01 |  |
| redis | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 489397 | 30.01 |  |
| redis | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 493524 | 30.01 |  |
| regs | snap-9 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 25370 | 30.0 |  |
| regs | snap-9 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 24896 | 30.0 |  |
| regs | snap-9 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 24789 | 30.0 |  |
| regs_vex | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 43911 | 30.0 |  |
| regs_vex | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 43948 | 30.0 |  |
| regs_vex | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 43661 | 30.0 |  |
| sqlite_cli | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 145255 | 30.03 |  |
| sqlite_cli | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 146589 | 30.04 |  |
| sqlite_cli | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 143749 | 30.04 |  |
| throw | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 259895 | 30.01 |  |
| throw | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 258767 | 30.01 |  |
| throw | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 258926 | 30.01 |  |
| torch_conv | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 4781 | 30.0 |  |
| torch_conv | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 5211 | 30.0 |  |
| torch_conv | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 4814 | 30.0 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 123143 | 30.0 |  |
| torch_mlp | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 119946 | 30.0 |  |
| torch_mlp | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 123508 | 30.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1972 | 30.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1897 | 30.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1908 | 30.0 |  |
| x264 | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 7715 | 30.0 |  |
| x264 | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 7703 | 30.0 |  |
| x264 | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 7686 | 30.0 |  |
| x265 | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 4841 | 30.0 |  |
| x265 | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 4755 | 30.0 |  |
| x265 | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 4823 | 30.0 |  |
| xz | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 18048 | 30.0 |  |
| xz | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 18112 | 30.0 |  |
| xz | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 18184 | 30.0 |  |
| zstd | snap-9 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 10860 | 30.0 |  |
| zstd | snap-9 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 10968 | 30.0 |  |
| zstd | snap-9 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 10695 | 30.0 |  |

</details>

## Not captured, not woken

- {"prog": "llama", "exit_code": -4, "original_alive_at_end": false, "truth_lines": 73, "snapshots": 1, "err": "..\nllama_context: non-unified KV cache requires ggml_set_rows() - forcing unified KV cache\nllama_context: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n"}
- {"prog": "llama", "snap": 1, "pid": 1460943, "ok": false, "after_start": 12.61, "random_wait": 3.324, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1460943: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}
- {"prog": "llama", "snap": 2, "pid": 1460943, "ok": false, "after_start": 13.75, "random_wait": 1.073, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1460943: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}

Machines: AMD EPYC 9V74 80-Core Processor (AVX-512) x3; Intel(R) Xeon(R) 6973P-C (AVX-512) x2; Intel(R) Xeon(R) 6975P-C (AVX-512) x3; AMD EPYC 9V45 96-Core Processor (AVX-512) x1; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x3; AMD EPYC 9V74 80-Core Processor (no AVX-512) x1
