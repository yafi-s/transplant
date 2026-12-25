Tool: e36101c. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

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
| torch_tf | 6 | 0 / 0 of 48 | **0**/3, 2 dead, 1 restore failed | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **0**/3, 3 different |
| torch_conv | 6 | 3 / 0 of 24 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| node_json | 6 | 1 / 0 of 42 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| java | 6 | 0 / 0 of 78 | **0**/3, 3 different | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| redis | 6 | 0 / 0 of 36 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| sqlite_cli | 6 | 0 / 0 of 18 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| gzip | 6 | 0 / 0 of 24 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| zstd | 6 | 0 / 0 of 36 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| xz | 6 | 0 / 0 of 36 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| openssl | 6 | 3 / 0 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| x264 | 6 | 2 / 0 of 54 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| x265 | 6 | 3 / 1 of 72 | **0**/3, 2 dead, 1 restore failed | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| ffmpeg_av1 | 6 | 0 / 1 of 84 | **0**/3, 2 dead, 1 restore failed | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| llama | 4 | 2 / 0 of 8 | **0**/1, 1 dead | **0**/1, 1 dead | **0**/1, 1 dead | **0**/1, 1 dead | **0**/1, 1 dead | **0**/1, 1 dead | **0**/1, 1 dead |
| llama_avx512 | 6 | 3 / 5 of 12 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| go_hash | 6 | 0 / 0 of 39 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| regs (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| regs_vex (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| in_handler (constructed) | 6 | 0 / 6 of 6 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |
| throw (constructed) | 6 | 1 / 0 of 8 | **0**/3, 3 dead | **3**/3 | **3**/3 | **1**/1 | **3**/3 | **3**/3 | **3**/3 |

## Totals

| | criu | transplant | transplant+cached | transplant+third | transplant@de3feb8e4961 | transplant@de3feb8e4961+cached | control |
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
| bash_loop | 683184, 683754 | **0.983** (0.968 to 0.989) | 3 | **22,794** (22,739 to 22,826) | **23,131** (23,037 to 23,572) | 0 | 0 | 0/3 | 0 | yes |
| perl_text | 265520, 265990 | **0.981** (0.979 to 0.985) | 3 | **8,868** (8,840 to 8,869) | **9,012** (9,007 to 9,061) | 0 | 0 | 0/3 | 0 | yes |
| py_idle | 599, 599 | **0.997** (0.997 to 1.01) | 3 | **20** (20 to 20) | **20.1** (19.9 to 20.1) | 0 | 0 | 0/3 | 0 | yes |
| py_json | 61132, 61402 | **0.971** (0.961 to 0.972) | 3 | **2,057** (2,042 to 2,063) | **2,125** (2,116 to 2,126) | 1 | 0 | 0/3 | 0 | yes |
| py_sqlite | 81774, 87194 | **0.692** (0.689 to 0.705) | 3 | **2,959** (2,952 to 2,976) | **4,295** (4,186 to 4,301) | 1 | 0 | 0/3 | 0 | yes |
| np_blas | 30183, 30575 | **0.792** (0.787 to 0.793) | 3 | **1,024** (1,021 to 1,027) | **1,296** (1,293 to 1,298) | 6 | 0 | 0/3 | 0 | no, from line 0 |
| np_blas_mt | 829, 843 | **0.464** (0.459 to 0.474) | 3 | **27.9** (27.9 to 28.2) | **60.2** (58.9 to 61.5) | 12 | 0 | 0/3 | 0 | no, from line 0 |
| np_sort | 7234, 7314 | **0.252** (0.249 to 0.254) | 3 | **247** (246 to 249) | **986** (972 to 988) | 56 | 0 | 3/3 | 0 | yes |
| np_ufunc | 13797, 13816 | **0.355** (0.353 to 0.357) | 3 | **462** (462 to 463) | **1,301** (1,298 to 1,309) | 18 | 0 | 3/3 | 0 | no, from line 0 |
| torch_mlp | 30174, 31040 | **0.332** (0.32 to 0.335) | 3 | **1,052** (1,023 to 1,059) | **3,191** (3,140 to 3,192) | 32 | 0 | 3/3 | 0 | no, from line 0 |
| torch_tf | 1198, 1259 | **0.93** (0.923 to 1.03) | 3 | **42.8** (41.1 to 45.5) | **44.2** (44 to 46.4) | 80 | 0 | 3/3 | 0 | no, from line 0 |
| torch_conv | 1609, 1638 | **0.434** (0.433 to 0.447) | 3 | **55.6** (55.1 to 55.9) | **127** (125 to 128) | 13 | 0 | 0/3 | 0 | no, from line 0 |
| node_json | 129695, 130036 | **0.779** (0.776 to 0.785) | 3 | **4,343** (4,326 to 4,344) | **5,554** (5,533 to 5,600) | 2 | 0 | 0/3 | 0 | yes |
| java | 102769, 103336 | **0.796** (0.792 to 0.803) | 3 | **3,483** (3,446 to 3,484) | **4,350** (4,341 to 4,376) | 93 | 0 | 0/3 | 0 | yes |
| redis | 247472, 249570 | **0.993** (0.97 to 0.994) | 3 | **8,386** (8,370 to 8,427) | **8,486** (8,441 to 8,630) | 2 | 0 | 0/3 | 0 | yes |
| sqlite_cli | 93192, 94218 | **0.957** (0.937 to 0.974) | 3 | **3,167** (3,138 to 3,189) | **3,309** (3,274 to 3,347) | 1 | 0 | 0/3 | 0 | yes |
| gzip | 6847, 6878 | **0.998** (0.991 to 1) | 3 | **230** (229 to 230) | **230** (229 to 231) | 0 | 0 | 0/3 | 0 | yes |
| zstd | 9770, 9783 | **1.01** (0.982 to 1.03) | 3 | **328** (323 to 331) | **324** (323 to 329) | 0 | 0 | 0/3 | 0 | yes |
| xz | 10343, 10415 | **0.784** (0.783 to 0.787) | 3 | **348** (346 to 349) | **442** (442 to 445) | 1 | 0 | 0/3 | 0 | yes |
| openssl | 15963, 16049 | **0.545** (0.543 to 0.547) | 3 | **539** (539 to 539) | **990** (984 to 992) | 45 | 0 | 3/3 | 0 | yes |
| x264 | 3323, 3366 | **0.563** (0.555 to 0.565) | 3 | **115** (112 to 115) | **204** (201 to 204) | 70 | 0 | 0/3 | 0 | yes |
| x265 | 1614, 1618 | **0.457** (0.454 to 0.467) | 3 | **54.7** (54.5 to 55.7) | **119** (119 to 120) | 94 | 0 | 2/3 | 0 | no, from line 0 |
| ffmpeg_av1 | 11105, 11141 | **0.863** (0.853 to 0.864) | 3 | **383** (380 to 385) | **446** (444 to 446) | 295 | 0 | 3/3 | 0 | yes |
| llama | 0, 0 | - | 0 | - | - | 27 | 0 | 0/1 | 0 | no, from line 0 |
| llama_avx512 | 112, 112 | **0.735** (0.716 to 0.735) | 3 | **3.8** (3.7 to 3.8) | **5.17** (5.17 to 5.17) | 48 | 0 | 0/3 | 0 | no, from line 0 |
| go_hash | 122712, 125721 | **0.966** (0.924 to 0.976) | 3 | **4,145** (4,061 to 4,329) | **4,397** (4,291 to 4,435) | 16 | 0 | 3/3 | 0 | yes |
| regs | 15735, 15771 | - | 0 | - | - | 0 | 0 | 0/3 | 0 | - |
| regs_vex | 31227, 31368 | - | 0 | - | - | 0 | 0 | 0/3 | 0 | - |
| in_handler | 40910, 41074 | - | 0 | - | - | 1 | 0 | 3/3 | 0 | - |
| throw | 102334, 114098 | **0.614** (0.541 to 0.636) | 3 | **3,771** (3,340 to 3,916) | **6,153** (6,142 to 6,171) | 2 | 0 | 0/3 | 0 | yes |

Geometric mean of the medians of 25 real programs: **0.70**, on AMD EPYC 7763 64-Core Processor. Without a speed, because no wake passed: llama.

### Second wakes

The same snapshot again, with the translations of the first wake beside it.

| Program | Wakes | Outcome | Lines checked (fewest) | Traps, first wake | Traps, second wake | Speed, second divided by first |
|---|---:|---|---:|---:|---:|---:|
| bash_loop | 3 | **3**/3 | 681919 | **0** (0 to 0) | **0** (0 to 0) | **0.998** (0.998 to 1) |
| perl_text | 3 | **3**/3 | 264905 | **0** (0 to 0) | **0** (0 to 0) | **0.997** (0.995 to 1) |
| py_idle | 3 | **3**/3 | 599 | **0** (0 to 0) | **0** (0 to 0) | **0.995** (0.995 to 1) |
| py_json | 3 | **3**/3 | 60996 | **1** (1 to 1) | **0** (0 to 0) | **0.999** (0.984 to 1.01) |
| py_sqlite | 3 | **3**/3 | 82071 | **1** (1 to 1) | **0** (0 to 0) | **1** (0.999 to 1) |
| np_blas | 3 | **3**/3 | 30666 | **6** (4 to 6) | **0** (0 to 0) | **0.999** (0.997 to 1) |
| np_blas_mt | 3 | **3**/3 | 830 | **12** (8 to 14) | **0** (0 to 0) | **1** (0.989 to 1.01) |
| np_sort | 3 | **3**/3 | 7340 | **56** (55 to 60) | **0** (0 to 0) | **0.997** (0.996 to 1) |
| np_ufunc | 3 | **3**/3 | 13825 | **18** (18 to 18) | **0** (0 to 0) | **1** (0.995 to 1.01) |
| torch_mlp | 3 | **3**/3 | 31524 | **32** (32 to 33) | **0** (0 to 0) | **1.01** (1 to 1.04) |
| torch_tf | 3 | **3**/3 | 1264 | **80** (79 to 82) | **0** (0 to 0) | **1** (0.934 to 1.04) |
| torch_conv | 3 | **3**/3 | 1655 | **13** (13 to 13) | **0** (0 to 0) | **1** (0.998 to 1.01) |
| node_json | 3 | **3**/3 | 130072 | **2** (2 to 2) | **0** (0 to 0) | **1** (0.999 to 1) |
| java | 3 | **3**/3 | 103953 | **93** (93 to 93) | **61** (61 to 61) | **0.999** (0.999 to 1.01) |
| redis | 3 | **3**/3 | 247196 | **2** (2 to 2) | **0** (0 to 0) | **0.992** (0.982 to 0.996) |
| sqlite_cli | 3 | **3**/3 | 94009 | **1** (1 to 1) | **0** (0 to 0) | **1** (0.992 to 1) |
| gzip | 3 | **3**/3 | 6852 | **0** (0 to 0) | **0** (0 to 0) | **0.998** (0.993 to 1) |
| zstd | 3 | **3**/3 | 9739 | **0** (0 to 0) | **0** (0 to 0) | **0.986** (0.959 to 1) |
| xz | 3 | **3**/3 | 10384 | **1** (1 to 1) | **0** (0 to 0) | **1** (0.999 to 1) |
| openssl | 3 | **3**/3 | 16126 | **45** (44 to 45) | **0** (0 to 0) | **0.999** (0.997 to 0.999) |
| x264 | 3 | **3**/3 | 3331 | **70** (70 to 78) | **0** (0 to 0) | **0.985** (0.983 to 0.998) |
| x265 | 3 | **3**/3 | 1649 | **94** (91 to 114) | **0** (0 to 0) | **1.01** (1 to 1.02) |
| ffmpeg_av1 | 3 | **3**/3 | 11307 | **295** (293 to 298) | **0** (0 to 0) | **0.999** (0.977 to 1) |
| llama | 1 | **0**/1, 1 dead | 0 | **27** (27 to 27) | **2** (2 to 2) | - |
| llama_avx512 | 3 | **3**/3 | 112 | **48** (46 to 48) | **0** (0 to 0) | **1** (0.974 to 1.03) |
| go_hash | 3 | **3**/3 | 124506 | **16** (11 to 17) | **0** (0 to 0) | **1.01** (0.98 to 1.02) |
| regs | 3 | **3**/3 | 15755 | **0** (0 to 0) | **0** (0 to 0) | **1** (0.994 to 1) |
| regs_vex | 3 | **3**/3 | 31271 | **0** (0 to 0) | **0** (0 to 0) | **1** (0.994 to 1) |
| in_handler | 3 | **3**/3 | 39992 | **1** (1 to 2) | **0** (0 to 0) | **0.982** (0.971 to 0.986) |
| throw | 3 | **3**/3 | 116457 | **2** (1 to 3) | **0** (0 to 0) | **1.03** (0.985 to 1.16) |

### Cold start

Seconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. "Woken again": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).

| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |
|---|---:|---:|---:|---:|---:|---:|---:|
| bash_loop | 3 | **0.038** (0.035 to 0.041) | **0.02** (0.019 to 0.026) | **0.002** (0.002 to 0.002) | **0.038** (0.035 to 0.041) | **0.02** (0.019 to 0.026) | **0.002** (0.002 to 0.002) |
| perl_text | 3 | **0.041** (0.04 to 0.041) | **0.02** (0.019 to 0.02) | **0.002** (0.002 to 0.002) | **0.041** (0.04 to 0.041) | **0.02** (0.019 to 0.02) | **0.002** (0.002 to 0.002) |
| py_idle | 3 | **0.043** (0.041 to 0.047) | **0.023** (0.021 to 0.025) | **0.013** (0.013 to 0.015) | **0.043** (0.041 to 0.047) | **0.023** (0.021 to 0.025) | **0.013** (0.013 to 0.015) |
| py_json | 3 | **0.06** (0.058 to 0.06) | **0.038** (0.036 to 0.039) | **0.021** (0.021 to 0.021) | **0.06** (0.058 to 0.06) | **0.038** (0.036 to 0.039) | **0.021** (0.021 to 0.021) |
| py_sqlite | 3 | **0.054** (0.053 to 0.055) | **0.039** (0.036 to 0.042) | **0.019** (0.018 to 0.019) | **0.289** (0.053 to 1.46) | **0.22** (0.036 to 1.49) | **0.019** (0.018 to 0.019) |
| np_blas | 3 | **0.129** (0.126 to 0.166) | **0.067** (0.066 to 0.071) | **0.08** (0.077 to 0.08) | **0.129** (0.126 to 0.166) | **0.067** (0.066 to 0.071) | **0.08** (0.077 to 0.08) |
| np_blas_mt | 3 | **0.168** (0.079 to 0.203) | **0.103** (0.079 to 0.111) | **0.133** (0.126 to 0.139) | **0.198** (0.168 to 0.203) | **0.111** (0.103 to 0.512) | **0.133** (0.126 to 0.139) |
| np_sort | 3 | **0.31** (0.271 to 0.581) | **0.092** (0.09 to 0.1) | **0.076** (0.075 to 0.076) | **0.57** (0.539 to 0.581) | **0.092** (0.09 to 0.1) | **0.076** (0.075 to 0.076) |
| np_ufunc | 3 | **0.071** (0.068 to 0.073) | **0.066** (0.065 to 0.07) | **0.078** (0.078 to 0.078) | **0.071** (0.068 to 0.073) | **0.066** (0.065 to 0.07) | **0.078** (0.078 to 0.078) |
| torch_mlp | 3 | **0.498** (0.497 to 0.511) | **0.162** (0.159 to 0.162) | **1.11** (1.07 to 1.18) | **0.498** (0.497 to 0.511) | **0.162** (0.159 to 0.162) | **1.11** (1.07 to 1.18) |
| torch_tf | 3 | **0.418** (0.4 to 0.469) | **0.219** (0.216 to 0.222) | **4.08** (4.06 to 4.09) | **0.469** (0.4 to 1.12) | **0.219** (0.216 to 0.222) | **4.08** (4.06 to 4.09) |
| torch_conv | 3 | **0.559** (0.501 to 0.611) | **0.184** (0.174 to 0.195) | **1.11** (1.1 to 1.11) | **0.621** (0.611 to 1.71) | **0.184** (0.174 to 0.195) | **1.11** (1.1 to 1.11) |
| node_json | 3 | **0.114** (0.108 to 0.12) | **0.059** (0.054 to 0.06) | **0.023** (0.023 to 0.029) | **0.114** (0.108 to 0.12) | **0.059** (0.054 to 0.06) | **0.023** (0.023 to 0.034) |
| java | 3 | **0.32** (0.293 to 0.378) | **0.169** (0.168 to 0.186) | **0.114** (0.106 to 0.125) | **0.32** (0.293 to 0.378) | **0.169** (0.168 to 0.186) | **0.37** (0.316 to 0.37) |
| redis | 3 | **0.078** (0.078 to 0.083) | **0.064** (0.063 to 0.065) | **0.127** (0.127 to 0.127) | **0.078** (0.078 to 0.083) | **0.064** (0.063 to 0.065) | **0.127** (0.127 to 0.376) |
| sqlite_cli | 3 | **0.071** (0.068 to 0.072) | **0.034** (0.033 to 0.037) | **0.013** (0.013 to 0.013) | **0.071** (0.068 to 0.072) | **0.034** (0.033 to 0.037) | **0.013** (0.013 to 0.013) |
| gzip | 3 | **0.093** (0.089 to 0.096) | **0.043** (0.041 to 0.046) | **0.067** (0.065 to 0.067) | **0.093** (0.089 to 0.096) | **0.043** (0.041 to 0.046) | **0.067** (0.065 to 0.067) |
| zstd | 3 | **0.106** (0.104 to 0.107) | **0.057** (0.056 to 0.059) | **0.063** (0.063 to 0.063) | **0.106** (0.104 to 0.107) | **0.057** (0.056 to 0.059) | **0.063** (0.063 to 0.063) |
| xz | 3 | **0.17** (0.155 to 0.172) | **0.078** (0.064 to 0.078) | **0.115** (0.115 to 0.119) | **0.17** (0.155 to 0.172) | **0.078** (0.064 to 0.078) | **0.115** (0.115 to 0.119) |
| openssl | 3 | **0.057** (0.052 to 0.06) | **0.041** (0.04 to 0.042) | **0.007** (0.007 to 0.007) | **0.176** (0.168 to 0.184) | **0.041** (0.04 to 0.042) | **0.007** (0.007 to 0.007) |
| x264 | 3 | **0.336** (0.32 to 0.365) | **0.192** (0.189 to 0.199) | **0.196** (0.187 to 0.203) | **0.336** (0.32 to 0.447) | **0.192** (0.189 to 0.293) | **0.196** (0.187 to 0.203) |
| x265 | 3 | **0.688** (0.668 to 0.723) | **0.201** (0.172 to 0.221) | **0.221** (0.217 to 0.222) | **0.848** (0.688 to 1.08) | **0.322** (0.221 to 0.553) | **0.221** (0.217 to 0.222) |
| ffmpeg_av1 | 3 | **0.2** (0.197 to 0.202) | **0.21** (0.209 to 0.213) | **0.055** (0.054 to 0.056) | **0.941** (0.915 to 0.949) | **0.21** (0.209 to 0.213) | **0.055** (0.054 to 0.056) |
| llama_avx512 | 3 | **0.319** (0.291 to 0.389) | **0.261** (0.225 to 0.311) | **0.286** (0.286 to 0.289) | **0.319** (0.291 to 0.389) | **0.261** (0.225 to 0.311) | **0.286** (0.286 to 0.289) |
| go_hash | 3 | **0.047** (0.042 to 0.048) | **0.041** (0.041 to 0.046) | **0.002** (0.002 to 0.003) | **0.047** (0.042 to 0.048) | **0.041** (0.041 to 0.046) | **0.002** (0.002 to 0.003) |
| throw | 3 | **0.051** (0.05 to 0.053) | **0.029** (0.029 to 0.03) | **0.002** (0.002 to 0.002) | **0.051** (0.05 to 0.053) | **0.029** (0.029 to 0.03) | **0.002** (0.002 to 0.002) |

## Builds compared, same snapshots

| Program | Snapshot | transplant | transplant@de3feb8e4961 | transplant@de3feb8e4961+cached |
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
| bash_loop | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 370507 |
| bash_loop | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 724270 |
| ffmpeg_av1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 7547 |
| ffmpeg_av1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 7230 |
| go_hash | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 68787 |
| go_hash | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 109193 |
| gzip | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 3664 |
| gzip | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 4309 |
| java | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 85174 |
| java | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 94125 |
| llama | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/1, first difference at line 0 | 0 |
| llama | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 73 |
| llama_avx512 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| llama_avx512 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 74 |
| node_json | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 87649 |
| node_json | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 171493 |
| np_blas | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 28812 |
| np_blas_mt | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas_mt | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 1485 |
| np_sort | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 15586 |
| np_sort | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 40399 |
| np_ufunc | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_ufunc | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 37483 |
| openssl | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 15768 |
| openssl | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 36493 |
| perl_text | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 147133 |
| perl_text | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 257558 |
| py_idle | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 320 |
| py_idle | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 320 |
| py_json | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 33694 |
| py_json | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 45378 |
| py_sqlite | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 68092 |
| py_sqlite | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 104317 |
| redis | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 132062 |
| redis | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 255953 |
| sqlite_cli | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 52332 |
| sqlite_cli | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 113613 |
| throw | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 91846 |
| throw | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 163425 |
| torch_conv | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_conv | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 2606 |
| torch_mlp | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_mlp | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 0/1, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 0/1, first difference at line 0 | 0 |
| x264 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 3379 |
| x264 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 4150 |
| x265 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| x265 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 0/1, first difference at line 0 | 0 |
| xz | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 7016 |
| xz | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 9802 |
| zstd | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 5141 |
| zstd | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 7726 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| bash_loop | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **0** (0 to 0) | **7** (6 to 7) | - | 0 |
| java | Intel | AMD, no AVX-512 | 6 | **161** (161 to 161) | **0** (0 to 0) | **24** (23 to 25) | - | 0 |
| llama | Intel | AMD, no AVX-512 | 2 | **39** (39 to 39) | **0** (0 to 0) | **12** (12 to 12) | - | 0 |
| np_blas | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **46** (41 to 51) | - | 0 |
| openssl | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **0** (0 to 0) | **7** (7 to 8) | - | 0 |
| perl_text | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **9.5** (9 to 10) | - | 0 |
| py_json | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **17** (16 to 18) | - | 0 |
| regs_vex | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **0** (0 to 0) | **4** (4 to 5) | - | 0 |
| throw | Intel | AMD, no AVX-512 | 6 | **39** (39 to 39) | **0** (0 to 0) | **8** (8 to 9) | - | 0 |
| torch_conv | Intel | AMD, no AVX-512 | 6 | **946** (946 to 946) | **0** (0 to 0) | **182** (178 to 183) | - | 0 |
| torch_mlp | Intel | AMD, no AVX-512 | 6 | **946** (946 to 946) | **0** (0 to 0) | **181** (179 to 183) | - | 0 |
| x265 | Intel | AMD, no AVX-512 | 6 | **117** (117 to 117) | **0** (0 to 0) | **76.5** (74 to 81) | - | 0 |
| xz | Intel | AMD, no AVX-512 | 6 | **78** (78 to 78) | **0** (0 to 0) | **45** (45 to 47) | - | 0 |

## Failures of transplant (first and second wakes, third ones): 3

- `transplant`: **llama** `snap-4/llama/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-9`): dead after 0.16 s, 0 good lines; first bad: null; stats {"traps": 27, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0} tool: `'92a\n           1 enter at 0x7f8cfdac8720\n           1 enter at 0x7f8cfdad0f90\n           1 enter at 0x7f8cfdaeb950\n           1 enter at 0x7f8cfdaebb94\n           1 enter at 0x7f8cfdb02f2e\n           1 enter at 0x7f8cfdb07d18\n           1 enter at 0x7f8cfdb4bcc2\n           1 enter at 0x7f8cfdb4c3e6\n'` stderr: `' is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\n'`
- `transplant+cached`: **llama** `snap-4/llama/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-9`): dead after 0.04 s, 0 good lines; first bad: null; stats {"traps": 2, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0} tool: `'0: 1 x 417 us", "signal 18 event 0: 1 x 57 us", "signal 4 event 0: 2 x 100 us", "signal 5 event 128: 1 x 10 us", "where threads stand: 1 x 811 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n           1 enter at 0x7f8cfdaa62d9\n           1 enter at 0x7f8cfdac592a\n'` stderr: `' is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\n'`
- `transplant+third`: **llama** `snap-4/llama/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-9`): dead after 0.04 s, 0 good lines; first bad: null; stats {"traps": 2, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0} tool: `'t 0: 1 x 517 us", "signal 18 event 0: 1 x 59 us", "signal 4 event 0: 2 x 89 us", "signal 5 event 128: 1 x 9 us", "where threads stand: 1 x 801 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n           1 enter at 0x7f8cfdaa62d9\n           1 enter at 0x7f8cfdac592a\n'` stderr: `' is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\n'`

## Failures of the older version that is woken for comparison: 2

- `transplant@de3feb8e4961`: **llama** `snap-4/llama/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-9`): dead after 0.18 s, 0 good lines; first bad: null; stats {"traps": 27, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0} tool: `'92a\n           1 enter at 0x7f8cfdac8720\n           1 enter at 0x7f8cfdad0f90\n           1 enter at 0x7f8cfdaeb950\n           1 enter at 0x7f8cfdaebb94\n           1 enter at 0x7f8cfdb02f2e\n           1 enter at 0x7f8cfdb07d18\n           1 enter at 0x7f8cfdb4bcc2\n           1 enter at 0x7f8cfdb4c3e6\n'` stderr: `' is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\n'`
- `transplant@de3feb8e4961+cached`: **llama** `snap-4/llama/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-9`): dead after 0.07 s, 0 good lines; first bad: null; stats {"traps": 2, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0} tool: `'0: 1 x 424 us", "signal 18 event 0: 1 x 73 us", "signal 4 event 0: 2 x 82 us", "signal 5 event 128: 1 x 6 us", "where threads stand: 1 x 11530 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n           1 enter at 0x7f8cfdaa62d9\n           1 enter at 0x7f8cfdac592a\n'` stderr: `' is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\n'`

## Failures of the control with the software model outside the program (`transplant+trap`): none



## Failures of the software-only control (`transplant+soft`), which is not the normal mode: none



## Failures of plain CRIU between machines that both have AVX-512: 4

- `criu`: **torch_tf** `snap-10/torch_tf/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6973P-C with AVX-512 (`res-ctl-15`): wrong line, 0 good lines; first bad: {"line": 0, "got": "683 c764504c40daf4af", "want": "683 ad5d749cf0bf8bd9"}
- `criu`: **torch_tf** `snap-10/torch_tf/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6973P-C with AVX-512 (`res-ctl-15`): wrong line, 0 good lines; first bad: {"line": 0, "got": "775 6793ba53e4831788", "want": "775 17e0f4815afeeff8"}
- `criu`: **torch_tf** `snap-10/torch_tf/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6973P-C with AVX-512 (`res-ctl-15`): wrong line, 0 good lines; first bad: {"line": 0, "got": "1034 7445a920b5bc6d31", "want": "1034 2c9d8060e5011a85"}
- `criu`: **llama** `snap-4/llama/0`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-2`): dead after 0.08 s, 1 good lines; first bad: null; kernel ['traps: llm[1460943] trap invalid opcode ip:7f8cfdab29c6 sp:7ffdb588ac40 error:0', 'traps: llm[1460944] trap invalid opcode ip:7f8cfdab29c6 sp:7f8ceafb0e80 error:0']

## How the other tools failed (most common last words)

- criu: 3 x ('restore_failed', (), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1046237] trap invalid opcode ip:7fc068fa1e84 sp:7ffca03e7068 error:0 in libc.so.6[1a1e84,7fc',), 'None', '')
- criu: 3 x ('dead', (), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1324008] trap invalid opcode ip:7f0258da164d sp:7fffac654b88 error:0 in libc.so.6[1a164d,7f0',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1088466] trap invalid opcode ip:7f0fb3f98694 sp:7ffebdb752f8 error:0 in libc.so.6[198694,7f0',), 'None', '')
- criu: 3 x ('different', (), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 684031 | 30.04 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 685037 | 30.04 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 682300 | 30.04 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 226849 | 10.02 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 227577 | 10.02 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 683754 | 30.04 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 682822 | 30.04 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 227811 | 10.02 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 226059 | 10.03 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 683184 | 30.04 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 681919 | 30.04 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 227639 | 10.02 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 227073 | 10.02 |  |
| ffmpeg_av1 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| ffmpeg_av1 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 11105 | 30.0 |  |
| ffmpeg_av1 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11307 | 30.0 |  |
| ffmpeg_av1 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 11367 | 30.0 |  |
| ffmpeg_av1 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 3473 | 10.0 |  |
| ffmpeg_av1 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 3724 | 10.0 |  |
| ffmpeg_av1 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 11231 | 30.01 |  |
| ffmpeg_av1 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11539 | 30.0 |  |
| ffmpeg_av1 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 3492 | 10.0 |  |
| ffmpeg_av1 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 3739 | 10.0 |  |
| ffmpeg_av1 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 11141 | 30.01 |  |
| ffmpeg_av1 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 11371 | 30.0 |  |
| ffmpeg_av1 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 3450 | 10.0 |  |
| ffmpeg_av1 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 3652 | 10.01 |  |
| go_hash | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| go_hash | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 125721 | 30.0 |  |
| go_hash | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 124506 | 30.0 |  |
| go_hash | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 124831 | 30.01 |  |
| go_hash | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 41258 | 10.0 |  |
| go_hash | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 42076 | 10.0 |  |
| go_hash | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| go_hash | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 122712 | 30.01 |  |
| go_hash | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 125032 | 30.01 |  |
| go_hash | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 41143 | 10.0 |  |
| go_hash | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 41035 | 10.0 |  |
| go_hash | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| go_hash | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 127135 | 30.0 |  |
| go_hash | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 127399 | 30.0 |  |
| go_hash | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 41244 | 10.0 |  |
| go_hash | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 41738 | 10.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6879 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6868 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 6905 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 2270 | 10.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 2270 | 10.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6878 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6852 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 2275 | 10.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 2264 | 10.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6847 | 30.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6884 | 30.01 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 2276 | 10.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 2260 | 10.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 40910 | 30.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 40066 | 30.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 40400 | 30.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 13558 | 10.01 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 13331 | 10.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 41511 | 30.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 40598 | 30.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 13677 | 10.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 13598 | 10.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 41074 | 30.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 39992 | 30.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 13586 | 10.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 13313 | 10.0 |  |
| java | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 102769 | 30.0 |  |
| java | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 104121 | 30.0 |  |
| java | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 104205 | 30.0 |  |
| java | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 33756 | 10.0 |  |
| java | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 34560 | 10.0 |  |
| java | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 103336 | 30.0 |  |
| java | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 104059 | 30.0 |  |
| java | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 33852 | 10.01 |  |
| java | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 34475 | 10.0 |  |
| java | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 103929 | 30.0 |  |
| java | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 103953 | 30.0 |  |
| java | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 33987 | 10.01 |  |
| java | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 34322 | 10.0 |  |
| llama | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | dead | 0 | 0.16 | 0.16 |
| llama | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | dead | 0 | 0.04 | 0.04 |
| llama | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | dead | 0 | 0.04 | 0.04 |
| llama | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | dead | 0 | 0.18 | 0.18 |
| llama | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | dead | 0 | 0.07 | 0.07 |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 114 | 30.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 114 | 30.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 113 | 30.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 37 | 10.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 37 | 10.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 112 | 30.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 113 | 30.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 37 | 10.01 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 37 | 10.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 112 | 30.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 112 | 30.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 36 | 10.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 37 | 10.0 |  |
| node_json | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 129695 | 30.0 |  |
| node_json | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 130348 | 30.0 |  |
| node_json | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 129994 | 30.0 |  |
| node_json | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 43107 | 10.0 |  |
| node_json | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 43209 | 10.0 |  |
| node_json | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 130268 | 30.0 |  |
| node_json | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 130072 | 30.01 |  |
| node_json | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 43037 | 10.0 |  |
| node_json | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 42985 | 10.0 |  |
| node_json | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 130036 | 30.0 |  |
| node_json | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 130379 | 30.0 |  |
| node_json | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 43189 | 10.0 |  |
| node_json | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 43385 | 10.0 |  |
| np_blas | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30183 | 30.0 |  |
| np_blas | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30668 | 30.0 |  |
| np_blas | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 30625 | 30.0 |  |
| np_blas | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 9982 | 10.0 |  |
| np_blas | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 10128 | 10.0 |  |
| np_blas | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30575 | 30.0 |  |
| np_blas | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30724 | 30.0 |  |
| np_blas | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 9981 | 10.0 |  |
| np_blas | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 10124 | 10.0 |  |
| np_blas | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30603 | 30.0 |  |
| np_blas | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30666 | 30.0 |  |
| np_blas | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 9971 | 10.0 |  |
| np_blas | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 10016 | 10.0 |  |
| np_blas_mt | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 844 | 30.0 |  |
| np_blas_mt | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 835 | 30.0 |  |
| np_blas_mt | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 845 | 30.0 |  |
| np_blas_mt | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 254 | 10.0 |  |
| np_blas_mt | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 275 | 10.0 |  |
| np_blas_mt | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 829 | 30.0 |  |
| np_blas_mt | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 831 | 30.0 |  |
| np_blas_mt | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 275 | 10.0 |  |
| np_blas_mt | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 281 | 10.0 |  |
| np_blas_mt | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 843 | 30.0 |  |
| np_blas_mt | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 830 | 30.0 |  |
| np_blas_mt | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 274 | 10.0 |  |
| np_blas_mt | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 281 | 10.0 |  |
| np_sort | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7359 | 30.0 |  |
| np_sort | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7489 | 30.0 |  |
| np_sort | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 7447 | 30.0 |  |
| np_sort | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 2351 | 10.0 |  |
| np_sort | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 2468 | 10.0 |  |
| np_sort | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7314 | 30.0 |  |
| np_sort | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7391 | 30.0 |  |
| np_sort | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 2318 | 10.0 |  |
| np_sort | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 2405 | 10.0 |  |
| np_sort | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7234 | 30.0 |  |
| np_sort | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7340 | 30.0 |  |
| np_sort | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 2302 | 10.0 |  |
| np_sort | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 2403 | 10.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 13832 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13827 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 13851 | 30.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 4530 | 10.0 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 4619 | 10.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 13797 | 30.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13930 | 30.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 4595 | 10.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 4587 | 10.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 13816 | 30.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 13825 | 30.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 4541 | 10.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 4575 | 10.0 |  |
| openssl | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15963 | 30.0 |  |
| openssl | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 16131 | 30.0 |  |
| openssl | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 16107 | 30.0 |  |
| openssl | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 5243 | 10.0 |  |
| openssl | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 5350 | 10.0 |  |
| openssl | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 16071 | 30.0 |  |
| openssl | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 16170 | 30.0 |  |
| openssl | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 5272 | 10.0 |  |
| openssl | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 5368 | 10.0 |  |
| openssl | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 16049 | 30.0 |  |
| openssl | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 16126 | 30.0 |  |
| openssl | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 5218 | 10.0 |  |
| openssl | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 5346 | 10.0 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 265990 | 30.01 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 266924 | 30.0 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 266078 | 30.0 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 88482 | 10.01 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 89037 | 10.0 |  |
| perl_text | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 266046 | 30.0 |  |
| perl_text | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 265213 | 30.0 |  |
| perl_text | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 88074 | 10.0 |  |
| perl_text | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 87912 | 10.01 |  |
| perl_text | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 265520 | 30.01 |  |
| perl_text | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 264905 | 30.0 |  |
| perl_text | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 87794 | 10.0 |  |
| perl_text | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 87773 | 10.0 |  |
| py_idle | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| py_idle | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 30.0 |  |
| py_idle | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_idle | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 599 | 30.0 |  |
| py_idle | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 199 | 10.0 |  |
| py_idle | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 199 | 10.0 |  |
| py_idle | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 30.0 |  |
| py_idle | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_idle | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 199 | 10.0 |  |
| py_idle | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 199 | 10.0 |  |
| py_idle | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 30.0 |  |
| py_idle | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 599 | 30.0 |  |
| py_idle | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 199 | 10.0 |  |
| py_idle | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 199 | 10.0 |  |
| py_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 61132 | 30.0 |  |
| py_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 61311 | 30.0 |  |
| py_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 61441 | 30.0 |  |
| py_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 20362 | 10.0 |  |
| py_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 20280 | 10.01 |  |
| py_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 61628 | 30.0 |  |
| py_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 61434 | 30.0 |  |
| py_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 20175 | 10.0 |  |
| py_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 20399 | 10.0 |  |
| py_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 61402 | 30.0 |  |
| py_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 60996 | 30.0 |  |
| py_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 20169 | 10.01 |  |
| py_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 20519 | 10.0 |  |
| py_sqlite | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 81774 | 30.0 |  |
| py_sqlite | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 82071 | 30.0 |  |
| py_sqlite | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 81484 | 30.0 |  |
| py_sqlite | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 24740 | 10.0 |  |
| py_sqlite | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 24776 | 10.0 |  |
| py_sqlite | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 87194 | 30.0 |  |
| py_sqlite | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 87122 | 30.0 |  |
| py_sqlite | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 27690 | 10.0 |  |
| py_sqlite | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 27787 | 10.0 |  |
| py_sqlite | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 88304 | 30.0 |  |
| py_sqlite | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 88327 | 30.01 |  |
| py_sqlite | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 28702 | 10.0 |  |
| py_sqlite | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 28766 | 10.0 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 249570 | 30.0 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 248240 | 30.0 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 249474 | 30.01 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 81221 | 10.0 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 82319 | 10.0 |  |
| redis | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 251121 | 30.0 |  |
| redis | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 247196 | 30.0 |  |
| redis | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 80441 | 10.0 |  |
| redis | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 81627 | 10.0 |  |
| redis | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 247472 | 30.01 |  |
| redis | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 251796 | 30.01 |  |
| redis | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 81111 | 10.0 |  |
| redis | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 83120 | 10.0 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15839 | 30.0 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15807 | 30.0 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 15799 | 30.0 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 5248 | 10.0 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 5228 | 10.0 |  |
| regs | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15735 | 30.01 |  |
| regs | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15772 | 30.0 |  |
| regs | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 5263 | 10.0 |  |
| regs | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 5239 | 10.0 |  |
| regs | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15771 | 30.0 |  |
| regs | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15755 | 30.0 |  |
| regs | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 5252 | 10.0 |  |
| regs | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 5244 | 10.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 31227 | 30.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31271 | 30.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 31347 | 30.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 10422 | 10.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 10442 | 10.0 |  |
| regs_vex | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 31406 | 30.0 |  |
| regs_vex | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31405 | 30.0 |  |
| regs_vex | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 10434 | 10.0 |  |
| regs_vex | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 10421 | 10.0 |  |
| regs_vex | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 31368 | 30.0 |  |
| regs_vex | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31312 | 30.0 |  |
| regs_vex | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 10394 | 10.0 |  |
| regs_vex | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 10369 | 10.0 |  |
| sqlite_cli | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 94218 | 30.04 |  |
| sqlite_cli | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 94746 | 30.04 |  |
| sqlite_cli | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 94167 | 30.04 |  |
| sqlite_cli | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 30982 | 10.01 |  |
| sqlite_cli | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 31010 | 10.0 |  |
| sqlite_cli | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 95257 | 30.04 |  |
| sqlite_cli | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 94728 | 30.04 |  |
| sqlite_cli | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 30749 | 10.0 |  |
| sqlite_cli | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 30521 | 10.02 |  |
| sqlite_cli | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.02 |  |
| sqlite_cli | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 93192 | 30.04 |  |
| sqlite_cli | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 94009 | 30.04 |  |
| sqlite_cli | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 31214 | 10.03 |  |
| sqlite_cli | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 31192 | 10.01 |  |
| throw | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 102334 | 30.0 |  |
| throw | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 116935 | 30.0 |  |
| throw | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 115323 | 30.0 |  |
| throw | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 38951 | 10.0 |  |
| throw | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 38959 | 10.0 |  |
| throw | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 117188 | 30.0 |  |
| throw | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 116517 | 30.0 |  |
| throw | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 38515 | 10.0 |  |
| throw | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 38195 | 10.0 |  |
| throw | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 114098 | 30.0 |  |
| throw | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 116457 | 30.0 |  |
| throw | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 38287 | 10.0 |  |
| throw | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 35280 | 10.0 |  |
| torch_conv | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1638 | 30.0 |  |
| torch_conv | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1685 | 30.0 |  |
| torch_conv | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 1691 | 30.0 |  |
| torch_conv | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 508 | 10.0 |  |
| torch_conv | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 555 | 10.0 |  |
| torch_conv | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1609 | 30.0 |  |
| torch_conv | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1659 | 30.0 |  |
| torch_conv | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 522 | 10.01 |  |
| torch_conv | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 551 | 10.0 |  |
| torch_conv | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1646 | 30.0 |  |
| torch_conv | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1655 | 30.0 |  |
| torch_conv | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 525 | 10.0 |  |
| torch_conv | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 555 | 10.0 |  |
| torch_mlp | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 31040 | 30.0 |  |
| torch_mlp | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31524 | 30.0 |  |
| torch_mlp | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 31712 | 30.0 |  |
| torch_mlp | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 9741 | 10.0 |  |
| torch_mlp | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 10442 | 10.0 |  |
| torch_mlp | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 31192 | 30.0 |  |
| torch_mlp | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31815 | 30.0 |  |
| torch_mlp | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 9928 | 10.0 |  |
| torch_mlp | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 10489 | 10.0 |  |
| torch_mlp | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30174 | 30.0 |  |
| torch_mlp | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31726 | 30.0 |  |
| torch_mlp | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 10097 | 10.0 |  |
| torch_mlp | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 10364 | 10.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1198 | 30.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1264 | 30.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 1342 | 30.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 422 | 10.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 416 | 10.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1259 | 30.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1282 | 30.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 434 | 10.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 444 | 10.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1333 | 30.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1311 | 30.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 432 | 10.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 451 | 10.0 |  |
| x264 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3323 | 30.0 |  |
| x264 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3331 | 30.0 |  |
| x264 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 3349 | 30.0 |  |
| x264 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 1082 | 10.0 |  |
| x264 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 1091 | 10.0 |  |
| x264 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3366 | 30.0 |  |
| x264 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3399 | 30.0 |  |
| x264 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 1090 | 10.0 |  |
| x264 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 1095 | 10.0 |  |
| x264 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3406 | 30.0 |  |
| x264 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3391 | 30.0 |  |
| x264 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 1110 | 10.0 |  |
| x264 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 1119 | 10.0 |  |
| x265 | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| x265 | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1618 | 30.0 |  |
| x265 | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1649 | 30.0 |  |
| x265 | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 1641 | 30.0 |  |
| x265 | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 508 | 10.0 |  |
| x265 | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 539 | 10.0 |  |
| x265 | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1622 | 30.0 |  |
| x265 | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1652 | 30.0 |  |
| x265 | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 512 | 10.0 |  |
| x265 | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 536 | 10.0 |  |
| x265 | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1614 | 30.0 |  |
| x265 | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1653 | 30.0 |  |
| x265 | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 514 | 10.0 |  |
| x265 | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 549 | 10.0 |  |
| xz | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10423 | 30.0 |  |
| xz | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10450 | 30.0 |  |
| xz | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 10384 | 30.0 |  |
| xz | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 3433 | 10.0 |  |
| xz | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 3447 | 10.0 |  |
| xz | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10415 | 30.0 |  |
| xz | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10439 | 30.0 |  |
| xz | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 3432 | 10.0 |  |
| xz | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 3446 | 10.0 |  |
| xz | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 10343 | 30.0 |  |
| xz | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 10384 | 30.0 |  |
| xz | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 3421 | 10.0 |  |
| xz | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 3448 | 10.0 |  |
| zstd | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9845 | 30.0 |  |
| zstd | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9739 | 30.0 |  |
| zstd | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 9846 | 30.0 |  |
| zstd | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 3186 | 10.0 |  |
| zstd | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 3236 | 10.0 |  |
| zstd | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9770 | 30.0 |  |
| zstd | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9807 | 30.0 |  |
| zstd | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 3198 | 10.01 |  |
| zstd | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 3294 | 10.0 |  |
| zstd | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 9783 | 30.0 |  |
| zstd | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 9750 | 30.0 |  |
| zstd | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 3253 | 10.01 |  |
| zstd | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 3243 | 10.0 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1392072 | 30.04 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1359573 | 30.04 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1363184 | 30.04 |  |
| ffmpeg_av1 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 12752 | 30.0 |  |
| ffmpeg_av1 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 12775 | 30.0 |  |
| ffmpeg_av1 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 12770 | 30.0 |  |
| go_hash | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 205570 | 30.01 |  |
| go_hash | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 204520 | 30.0 |  |
| go_hash | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 204929 | 30.01 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 8352 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 8199 | 30.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 8200 | 30.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 52387 | 30.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 52296 | 30.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 52180 | 30.0 |  |
| java | snap-3 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 139727 | 30.01 |  |
| java | snap-3 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 140711 | 30.0 |  |
| java | snap-3 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 140508 | 30.01 |  |
| llama | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | dead | 1 | 0.08 | 0.08 |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 122 | 30.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 133 | 30.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 119 | 30.0 |  |
| node_json | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 319335 | 30.01 |  |
| node_json | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 325856 | 30.01 |  |
| node_json | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 321977 | 30.01 |  |
| np_blas | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 54480 | 30.0 |  |
| np_blas | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 54658 | 30.0 |  |
| np_blas | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 54557 | 30.0 |  |
| np_blas_mt | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 3021 | 30.0 |  |
| np_blas_mt | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 3071 | 30.0 |  |
| np_blas_mt | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 3089 | 30.0 |  |
| np_sort | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 76490 | 30.0 |  |
| np_sort | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 76057 | 30.0 |  |
| np_sort | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 75762 | 30.01 |  |
| np_ufunc | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 70553 | 30.0 |  |
| np_ufunc | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 70457 | 30.0 |  |
| np_ufunc | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 70291 | 30.0 |  |
| openssl | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 64526 | 30.0 |  |
| openssl | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 60102 | 30.0 |  |
| openssl | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 58238 | 30.0 |  |
| perl_text | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 486607 | 30.01 |  |
| perl_text | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 478868 | 30.0 |  |
| perl_text | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 449426 | 30.0 |  |
| py_idle | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 599 | 30.0 |  |
| py_idle | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 599 | 30.0 |  |
| py_idle | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 599 | 30.0 |  |
| py_json | snap-2 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 85685 | 30.0 |  |
| py_json | snap-2 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 85215 | 30.0 |  |
| py_json | snap-2 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 85818 | 30.0 |  |
| py_sqlite | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 195119 | 30.01 |  |
| py_sqlite | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 195487 | 30.01 |  |
| py_sqlite | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 195492 | 30.0 |  |
| redis | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 479131 | 30.01 |  |
| redis | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 494405 | 30.01 |  |
| redis | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 483063 | 30.01 |  |
| regs | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 44267 | 30.0 |  |
| regs | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 44251 | 30.0 |  |
| regs | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 44280 | 30.0 |  |
| regs_vex | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 38428 | 30.01 |  |
| regs_vex | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 38271 | 30.0 |  |
| regs_vex | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 38233 | 30.0 |  |
| sqlite_cli | snap-5 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 213754 | 30.04 |  |
| sqlite_cli | snap-5 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 209804 | 30.05 |  |
| sqlite_cli | snap-5 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 212355 | 30.05 |  |
| throw | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 324815 | 30.0 |  |
| throw | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 328138 | 30.01 |  |
| throw | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 309702 | 30.0 |  |
| torch_conv | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 4557 | 30.0 |  |
| torch_conv | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 4565 | 30.0 |  |
| torch_conv | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 4224 | 30.0 |  |
| torch_mlp | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 186881 | 30.0 |  |
| torch_mlp | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 186913 | 30.0 |  |
| torch_mlp | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 186399 | 30.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 30.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 30.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 30.0 |  |
| x264 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 7399 | 30.0 |  |
| x264 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 7437 | 30.0 |  |
| x264 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 7407 | 30.0 |  |
| x265 | snap-2 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 4424 | 30.0 |  |
| x265 | snap-2 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 4464 | 30.0 |  |
| x265 | snap-2 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 4422 | 30.0 |  |
| xz | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 18421 | 30.0 |  |
| xz | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 18127 | 30.0 |  |
| xz | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 18272 | 30.0 |  |
| zstd | snap-5 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 14498 | 30.0 |  |
| zstd | snap-5 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 14661 | 30.0 |  |
| zstd | snap-5 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 14343 | 30.0 |  |

</details>

## Not captured, not woken

- {"prog": "llama", "exit_code": -4, "original_alive_at_end": false, "truth_lines": 73, "snapshots": 1, "err": "..\nllama_context: non-unified KV cache requires ggml_set_rows() - forcing unified KV cache\nllama_context: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n"}
- {"prog": "llama", "snap": 1, "pid": 1460943, "ok": false, "after_start": 12.61, "random_wait": 3.324, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1460943: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}
- {"prog": "llama", "snap": 2, "pid": 1460943, "ok": false, "after_start": 13.75, "random_wait": 1.073, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1460943: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}

Machines: AMD EPYC 9V45 96-Core Processor (AVX-512) x4; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x2; Intel(R) Xeon(R) 6973P-C (AVX-512) x1; AMD EPYC 9V74 80-Core Processor (AVX-512) x1; Intel(R) Xeon(R) 6975P-C (AVX-512) x3; AMD EPYC 7763 64-Core Processor (no AVX-512) x7
