Tool: cc370ff, src/ as in main at a344c11. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | transplant+cached | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|---|
| node_json | 2 | 0 / 0 of 14 | **0**/2, 2 dead | **0**/2, 2 dead | **0**/2, 2 dead | **2**/2 |
| java | 2 | 0 / 0 of 26 | **0**/2, 1 different, 1 restore failed | **0**/2, 2 different | **0**/2, 2 different | **0**/2, 2 different |
| redis | 2 | 0 / 0 of 12 | **0**/2, 2 dead | **2**/2 | **2**/2 | **2**/2 |
| sqlite_cli | 2 | 0 / 1 of 6 | **0**/2, 2 dead | **2**/2 | **2**/2 | **2**/2 |
| gzip | 2 | 0 / 0 of 8 | **0**/2, 2 dead | **2**/2 | **2**/2 | **2**/2 |
| zstd | 2 | 0 / 1 of 12 | **0**/2, 2 dead | **2**/2 | **2**/2 | **2**/2 |
| xz | 2 | 0 / 0 of 12 | **0**/2, 2 dead | **2**/2 | **2**/2 | **2**/2 |
| openssl | 2 | 2 / 0 of 2 | **0**/2, 2 dead | **2**/2 | **2**/2 | **2**/2 |
| x264 | 2 | 1 / 0 of 18 | **0**/2, 2 dead | **2**/2 | **2**/2 | **2**/2 |
| x265 | 2 | 1 / 0 of 24 | **0**/2, 2 dead | **2**/2 | **2**/2 | **2**/2 |
| ffmpeg_av1 | 2 | 0 / 0 of 28 | **0**/2, 1 dead, 1 restore failed | **2**/2 | **2**/2 | **2**/2 |
| llama | 1 | 0 / 0 of 2 | **0**/1, 1 dead | **0**/1, 1 dead | **0**/1, 1 dead | **0**/1, 1 dead |
| go_hash | 2 | 0 / 0 of 12 | **0**/2, 2 dead | **2**/2 | **2**/2 | **2**/2 |
| regs (constructed) | 2 | 0 / 2 of 2 | **0**/2, 2 dead | **2**/2 | **2**/2 | **2**/2 |
| regs_vex (constructed) | 2 | 0 / 2 of 2 | **0**/2, 2 dead | **0**/2, 2 different | **0**/2, 2 different | **2**/2 |
| throw (constructed) | 2 | 0 / 1 of 3 | **0**/2, 1 dead, 1 restore failed | **2**/2 | **2**/2 | **2**/2 |

## Totals

| | criu | transplant | transplant+cached | control |
|---|---|---|---|---|
| All real programs | 0/25 (0-13 %) | 20/25 (61-91 %) | 20/25 (61-91 %) | 22/25 (70-96 %) |
| Only snapshots whose control was identical | 0/22 (0-15 %) | 20/22 (72-97 %) | 20/22 (72-97 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/6 (0-39 %) | 6/6 (61-100 %) | 6/6 (61-100 %) | |
| Constructed programs | 0/6 (0-39 %) | 4/6 (30-90 %) | 4/6 (30-90 %) | 6/6 (61-100 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| node_json | 1, 2 | - | 0 | - | - | 6 | 0 | 0/2 | 0 | yes |
| java | 468, 912 | - | 0 | - | - | 52 | 0 | 0/2 | 0 | yes |
| redis | 86348, 87498 | **0.676** (0.673 to 0.68) | 2 | **5,822** (5,789 to 5,856) | **8,612** (8,607 to 8,618) | 16 | 0 | 0/2 | 0 | yes |
| sqlite_cli | 33604, 33934 | **0.675** (0.646 to 0.704) | 2 | **2,281** (2,239 to 2,324) | **3,382** (3,300 to 3,463) | 12 | 0 | 0/2 | 0 | yes |
| gzip | 3413, 3424 | **0.995** (0.99 to 0.999) | 2 | **230** (230 to 231) | **231** (231 to 232) | 7 | 0 | 0/2 | 0 | yes |
| zstd | 4884, 4895 | **0.989** (0.971 to 1.01) | 2 | **325** (322 to 327) | **328** (325 to 332) | 15 | 0 | 0/2 | 0 | yes |
| xz | 5270, 5296 | **0.798** (0.793 to 0.803) | 2 | **357** (356 to 359) | **447** (446 to 448) | 10 | 0 | 0/2 | 0 | yes |
| openssl | 48, 48 | **0.00326** (0.00323 to 0.00329) | 2 | **3.2** (3.2 to 3.2) | **983** (974 to 992) | 40 | 0 | 2/2 | 0 | yes |
| x264 | 1429, 1437 | **0.481** (0.481 to 0.481) | 2 | **99.7** (99.4 to 100) | **207** (206 to 208) | 84 | 0 | 0/2 | 0 | yes |
| x265 | 686, 687 | **0.404** (0.403 to 0.406) | 2 | **48.3** (48.2 to 48.4) | **119** (119 to 120) | 117 | 0 | 0/2 | 0 | no, from line 0 |
| ffmpeg_av1 | 1537, 1538 | **0.241** (0.24 to 0.241) | 2 | **107** (106 to 107) | **444** (443 to 444) | 278 | 0 | 2/2 | 0 | yes |
| llama | 0, 0 | - | 0 | - | - | 32 | 0 | 0/1 | 0 | no, from line 0 |
| go_hash | 4435, 4632 | **0.0707** (0.0707 to 0.0707) | 2 | **324** (323 to 324) | **4,581** (4,577 to 4,586) | 10 | 0 | 2/2 | 0 | yes |
| regs | 15135, 15172 | - | 0 | - | - | 3 | 0 | 2/2 | 0 | crashed |
| regs_vex | 0, 0 | - | 0 | - | - | 3 | 0 | 2/2 | 0 | crashed |
| throw | 35900, 35966 | **0.389** (0.387 to 0.391) | 2 | **2,407** (2,404 to 2,410) | **6,194** (6,168 to 6,220) | 10 | 0 | 1/2 | 0 | no, from line 62 |

Geometric mean of the medians of 10 real programs: **0.29**, on AMD EPYC 7763 64-Core Processor. Without a speed, because no wake passed: node_json, java, llama.

### Second wakes

The same snapshot again, with the translations of the first wake beside it.

| Program | Wakes | Outcome | Lines checked (fewest) | Traps, first wake | Traps, second wake | Speed, second divided by first |
|---|---:|---|---:|---:|---:|---:|
| node_json | 2 | **0**/2, 2 dead | 0 | **6** (6 to 6) | **0** (0 to 0) | - |
| java | 2 | **0**/2, 2 different | 529 | **51.5** (51 to 52) | **2.5** (1 to 4) | - |
| redis | 2 | **2**/2 | 86773 | **16** (16 to 16) | **0** (0 to 0) | **0.968** (0.966 to 0.969) |
| sqlite_cli | 2 | **2**/2 | 34006 | **12** (12 to 12) | **0** (0 to 0) | **0.998** (0.98 to 1.02) |
| gzip | 2 | **2**/2 | 3445 | **7** (7 to 7) | **0** (0 to 0) | **0.998** (0.995 to 1) |
| zstd | 2 | **2**/2 | 4862 | **15** (15 to 15) | **0.5** (0 to 1) | **0.998** (0.992 to 1) |
| xz | 2 | **2**/2 | 5294 | **10.5** (10 to 11) | **0** (0 to 0) | **0.992** (0.984 to 1) |
| openssl | 2 | **2**/2 | 48 | **39.5** (38 to 41) | **4.5** (3 to 6) | **1.03** (1 to 1.06) |
| x264 | 2 | **2**/2 | 1479 | **84** (84 to 84) | **0** (0 to 0) | **0.99** (0.986 to 0.994) |
| x265 | 2 | **2**/2 | 711 | **117** (107 to 127) | **0** (0 to 0) | **1.01** (1 to 1.01) |
| ffmpeg_av1 | 2 | **2**/2 | 1582 | **278** (276 to 280) | **0** (0 to 0) | **0.99** (0.978 to 1) |
| llama | 1 | **0**/1, 1 dead | 0 | **32** (32 to 32) | **0** (0 to 0) | - |
| go_hash | 2 | **2**/2 | 4689 | **10** (8 to 12) | **0** (0 to 0) | **0.996** (0.992 to 1) |
| regs | 2 | **2**/2 | 15158 | **3** (3 to 3) | **1** (1 to 1) | **1.01** (1 to 1.01) |
| regs_vex | 2 | **0**/2, 2 different | 0 | **3** (3 to 3) | **1** (1 to 1) | - |
| throw | 2 | **2**/2 | 35940 | **10** (10 to 10) | **0.5** (0 to 1) | **0.997** (0.994 to 1) |

### Cold start

Seconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. "Woken again": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).

| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |
|---|---:|---:|---:|---:|---:|---:|---:|
| redis | 2 | **0.08** (0.075 to 0.085) | **0.103** (0.1 to 0.105) | **0.127** (0.127 to 0.127) | **0.08** (0.075 to 0.085) | **0.103** (0.1 to 0.105) | **0.127** (0.127 to 0.127) |
| sqlite_cli | 2 | **0.137** (0.134 to 0.139) | **0.0805** (0.08 to 0.081) | **0.015** (0.015 to 0.015) | **0.137** (0.134 to 0.139) | **0.0805** (0.08 to 0.081) | **0.015** (0.015 to 0.015) |
| gzip | 2 | **0.185** (0.178 to 0.193) | **0.1** (0.095 to 0.105) | **0.066** (0.066 to 0.066) | **0.185** (0.178 to 0.193) | **0.1** (0.095 to 0.105) | **0.066** (0.066 to 0.066) |
| zstd | 2 | **0.106** (0.106 to 0.107) | **0.121** (0.121 to 0.122) | **0.061** (0.061 to 0.061) | **0.106** (0.106 to 0.107) | **0.121** (0.121 to 0.122) | **0.061** (0.061 to 0.061) |
| xz | 2 | **0.226** (0.225 to 0.226) | **0.129** (0.121 to 0.137) | **0.118** (0.112 to 0.124) | **0.226** (0.225 to 0.226) | **0.129** (0.121 to 0.137) | **0.118** (0.112 to 0.124) |
| openssl | 2 | **0.165** (0.09 to 0.24) | **0.2** (0.126 to 0.273) | **0.005** (0.005 to 0.005) | **0.165** (0.09 to 0.24) | **0.2** (0.126 to 0.273) | **0.005** (0.005 to 0.005) |
| x264 | 2 | **0.741** (0.74 to 0.742) | **0.194** (0.193 to 0.195) | **0.183** (0.183 to 0.184) | **0.741** (0.74 to 0.742) | **0.237** (0.195 to 0.278) | **0.183** (0.183 to 0.184) |
| x265 | 2 | **0.707** (0.702 to 0.712) | **0.236** (0.212 to 0.26) | **0.219** (0.219 to 0.219) | **1.32** (0.712 to 1.92) | **0.392** (0.212 to 0.573) | **0.219** (0.219 to 0.219) |
| ffmpeg_av1 | 2 | **0.184** (0.182 to 0.187) | **0.227** (0.223 to 0.23) | **0.056** (0.056 to 0.056) | **0.964** (0.961 to 0.966) | **0.227** (0.223 to 0.23) | **0.056** (0.056 to 0.056) |
| go_hash | 2 | **0.056** (0.055 to 0.057) | **0.073** (0.069 to 0.077) | **0.005** (0.005 to 0.005) | **0.056** (0.055 to 0.057) | **0.073** (0.069 to 0.077) | **0.005** (0.005 to 0.005) |
| throw | 2 | **0.054** (0.054 to 0.054) | **0.0665** (0.064 to 0.069) | **0.005** (0.005 to 0.005) | **0.054** (0.054 to 0.054) | **0.0665** (0.064 to 0.069) | **0.005** (0.005 to 0.005) |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| ffmpeg_av1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 8873 |
| ffmpeg_av1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 10519 |
| go_hash | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 87090 |
| go_hash | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 111425 |
| gzip | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 4377 |
| gzip | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 4949 |
| java | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 99243 |
| java | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 117741 |
| llama | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/1, first difference at line 0 | 0 |
| llama | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 53 |
| node_json | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 105112 |
| node_json | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 136651 |
| openssl | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 18533 |
| openssl | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 36670 |
| redis | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 161174 |
| redis | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 246683 |
| regs | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 0 |
| regs | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 21712 |
| regs_vex | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 0 |
| regs_vex | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 20531 |
| sqlite_cli | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 63885 |
| sqlite_cli | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 115779 |
| throw | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/2, first difference at line 62 | 62 |
| throw | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 145851 |
| x264 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 4109 |
| x264 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 5155 |
| x265 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/2, first difference at line 0 | 0 |
| x265 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | 0/1, first difference at line 0 | 0 |
| xz | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 8459 |
| xz | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 11676 |
| zstd | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 6085 |
| zstd | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 7839 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| gzip | Intel | AMD, no AVX-512 | 2 | **78** (78 to 78) | **1,576** (1,576 to 1,576) | **118** (118 to 119) | - | 0 |
| java | Intel | AMD, no AVX-512 | 2 | **161** (161 to 161) | **143** (143 to 143) | **54** (53 to 55) | - | 0 |
| llama | Intel | AMD, no AVX-512 | 1 | **39** (39 to 39) | **1** (1 to 1) | **37** (37 to 37) | - | 0 |
| regs | Intel | AMD, no AVX-512 | 2 | **0** (0 to 0) | **1** (1 to 1) | **8** (8 to 8) | - | 0 |
| regs_vex | Intel | AMD, no AVX-512 | 2 | **0** (0 to 0) | **1** (1 to 1) | **8** (8 to 8) | - | 0 |
| sqlite_cli | Intel | AMD, no AVX-512 | 2 | **78** (78 to 78) | **789** (789 to 789) | **84** (84 to 84) | - | 0 |
| x264 | Intel | AMD, no AVX-512 | 2 | **151** (151 to 151) | **17,127** (17,127 to 17,127) | **509** (507 to 511) | - | 0 |
| x265 | Intel | AMD, no AVX-512 | 2 | **117** (117 to 117) | **16,211** (16,211 to 16,211) | **235** (234 to 236) | - | 0 |
| xz | Intel | AMD, no AVX-512 | 2 | **78** (78 to 78) | **1,576** (1,576 to 1,576) | **122** (122 to 123) | - | 0 |

## Every failure of transplant

- **java** `snap-2/java.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different after 1.8 s, 1357 good lines; first bad: {"line": 1357, "got": "#", "want": "44636 17e74573b49762a9"}; stats {"traps": 51, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'996\n           1 enter at 0x7f529ab9bc46\n           1 enter at 0x7f529ab9cd9c\n           1 enter at 0x7f529ab9d40d\n           1 enter at 0x7f529ab9d98b\n           1 enter at 0x7f529ab9dbc6\n           1 enter at 0x7f529aba084b\n           1 enter at 0x7f529aba16d5\n           1 enter at 0x7f529aba1e84\n'` stderr: `''`
- **java** `snap-2/java.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different after 1.68 s, 1357 good lines; first bad: {"line": 1357, "got": "#", "want": "44636 17e74573b49762a9"}; stats {"traps": 1, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `', 0 rewound\ntransplant: events ["signal 11 event 0: 2 x 92 us", "signal 18 event 0: 1 x 48 us", "signal 4 event 0: 1 x 87 us", "signal 5 event 0: 5 x 17 us", "signal 5 event 128: 13 x 6 us", "signal 6 event 0: 1 x 65 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **java** `snap-2/java.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different after 0.73 s, 468 good lines; first bad: {"line": 468, "got": "#", "want": "57062 7bced06ac4195272"}; stats {"traps": 52, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'436\n           1 enter at 0x7f529ab9b996\n           1 enter at 0x7f529ab9bc46\n           1 enter at 0x7f529ab9cd9c\n           1 enter at 0x7f529ab9d40d\n           1 enter at 0x7f529ab9d98b\n           1 enter at 0x7f529ab9dbc6\n           1 enter at 0x7f529aba084b\n           1 enter at 0x7f529aba1e84\n'` stderr: `''`
- **java** `snap-2/java.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different after 0.69 s, 529 good lines; first bad: {"line": 529, "got": "#", "want": "57123 921eae5ef4acfc36"}; stats {"traps": 4, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'al 11 event 0: 4 x 80 us", "signal 18 event 0: 1 x 52 us", "signal 4 event 0: 4 x 65 us", "signal 5 event 0: 9 x 18 us", "signal 5 event 128: 12 x 6 us", "signal 6 event 0: 1 x 60 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n           3 enter at 0x7f529aba16d5\n'` stderr: `''`
- **llama** `snap-2/llama.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): dead after 0.08 s, 0 good lines; first bad: null; stats {"traps": 32, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'64d\n           1 enter at 0x7facce3a1e84\n           1 enter at 0x7facce4772f8\n           1 enter at 0x7facce4c8720\n           1 enter at 0x7facce4d0f90\n           1 enter at 0x7facce4eb950\n           1 enter at 0x7facce4ebb94\n           1 enter at 0x7facce502f2e\n           1 enter at 0x7facce507d18\n'` stderr: `' is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\n'`
- **llama** `snap-2/llama.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): dead after 0.05 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'fter 12.4 ms\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 1 x 70 us", "signal 18 event 0: 1 x 47 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `' is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\nAMX is not ready to be used!\n'`
- **node_json** `snap-1/node_json.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): dead after 0.06 s, 2 good lines; first bad: null; stats {"traps": 6, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ated; instructions left to software in them: {"EVEX_Vmovdqa64_zmm_k1z_zmmm512": 8}\n           1 enter at 0x260fcc7\n           1 enter at 0x7f00de398409\n           1 enter at 0x7f00de398694\n           1 enter at 0x7f00de39b436\n           1 enter at 0x7f00de3a164d\n           1 enter at 0x7f00de3a1e84\n'` stderr: `''`
- **node_json** `snap-1/node_json.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): dead after 0.0 s, 1 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'s, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 2 x 67 us", "signal 18 event 0: 1 x 71 us", "signal 5 event 0: 2 x 20 us", "signal 5 event 128: 4 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **node_json** `snap-1/node_json.tar.zst` snap1, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): dead after 0.06 s, 1 good lines; first bad: null; stats {"traps": 6, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ated; instructions left to software in them: {"EVEX_Vmovdqa64_zmm_k1z_zmmm512": 8}\n           1 enter at 0x260fcc7\n           1 enter at 0x7f00de398409\n           1 enter at 0x7f00de398694\n           1 enter at 0x7f00de39b436\n           1 enter at 0x7f00de3a164d\n           1 enter at 0x7f00de3a1e84\n'` stderr: `''`
- **node_json** `snap-1/node_json.tar.zst` snap1, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): dead after 0.05 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'s, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 2 x 73 us", "signal 18 event 0: 1 x 68 us", "signal 5 event 0: 2 x 24 us", "signal 5 event 128: 5 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **regs_vex** `snap-5/regs_vex.tar.zst` snap0, from Intel(R) Xeon(R) 6973P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different, 0 good lines; first bad: {"line": 0, "got": "6160 985da994ad0cf21d", "want": "6160 5946081d22e76dac"}; stats {"traps": 3, "executed": 0, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'ent 128: 1 x 6 us", "signal 4 event 0: 3 x 3063 us", "signal 5 event 128: 1 x 4 us", "translate: 3 x 1082 us"]\ntransplant: 3 functions translated; instructions left to software in them: {}\n           1 enter at 0x5614a156a27c\n           1 enter at 0x7fa2e319b244\n           1 enter at 0x7fa2e31a1e84\n'` stderr: `''`
- **regs_vex** `snap-5/regs_vex.tar.zst` snap0, from Intel(R) Xeon(R) 6973P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different, 0 good lines; first bad: {"line": 0, "got": "6160 985da994ad0cf21d", "want": "6160 5946081d22e76dac"}; stats {"traps": 1, "executed": 0, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'nstructions executed, 0 upper halves cleared, 16 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 41 us", "signal 4 event 0: 1 x 42 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n           1 enter at 0x5614a156a27c\n'` stderr: `''`
- **regs_vex** `snap-5/regs_vex.tar.zst` snap1, from Intel(R) Xeon(R) 6973P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different, 0 good lines; first bad: {"line": 0, "got": "9287 737eff59cefab9ba", "want": "9287 1c4ce97045113a34"}; stats {"traps": 3, "executed": 0, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'nt 128: 1 x 10 us", "signal 4 event 0: 3 x 3243 us", "signal 5 event 128: 1 x 4 us", "translate: 3 x 1105 us"]\ntransplant: 3 functions translated; instructions left to software in them: {}\n           1 enter at 0x5614a156a27c\n           1 enter at 0x7fa2e319b244\n           1 enter at 0x7fa2e31a1e84\n'` stderr: `''`
- **regs_vex** `snap-5/regs_vex.tar.zst` snap1, from Intel(R) Xeon(R) 6973P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different, 0 good lines; first bad: {"line": 0, "got": "9287 737eff59cefab9ba", "want": "9287 1c4ce97045113a34"}; stats {"traps": 1, "executed": 0, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'nstructions executed, 0 upper halves cleared, 16 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 43 us", "signal 4 event 0: 1 x 45 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n           1 enter at 0x5614a156a27c\n'` stderr: `''`

## How the other tools failed (most common last words)

- criu: 3 x ('restore_failed', (), 'None', '')
- criu: 2 x ('dead', (), 'None', '')
- criu: 2 x ('dead', ('traps: python3.12[1321323] trap invalid opcode ip:7f18a8da164d sp:7ffd5bd93f88 error:0 in libc.so.6[1a164d,7f1',), 'None', '')
- criu: 2 x ('dead', ('traps: regs[1507259] trap invalid opcode ip:5584d08e951c sp:7ffcd7348ad0 error:0 in regs[151c,5584d08e9000+100',), 'None', '')
- criu: 2 x ('dead', ('traps: regs[1520724] trap invalid opcode ip:5614a156a27c sp:7ffd80372100 error:0 in regs[127c,5614a156a000+100',), 'None', '')
- criu: 1 x ('dead', ('traps: dav1d-worker[1443224] trap invalid opcode ip:7f9253a8479f sp:7f924a27a878 error:0 in libdav1d.so.7[6079',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| ffmpeg_av1 | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| ffmpeg_av1 | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1540 | 15.0 |  |
| ffmpeg_av1 | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1595 | 15.0 |  |
| ffmpeg_av1 | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| ffmpeg_av1 | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1537 | 15.0 |  |
| ffmpeg_av1 | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1582 | 15.0 |  |
| go_hash | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| go_hash | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4829 | 15.01 |  |
| go_hash | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 4689 | 15.0 |  |
| go_hash | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| go_hash | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4435 | 15.0 |  |
| go_hash | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 4856 | 15.0 |  |
| gzip | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3413 | 15.0 |  |
| gzip | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3450 | 15.0 |  |
| gzip | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| gzip | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3434 | 15.0 |  |
| gzip | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 3445 | 15.0 |  |
| java | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| java | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 1357 | 1.8 | 1.8 |
| java | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | different | 1357 | 1.68 | 1.68 |
| java | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 468 | 0.73 | 0.73 |
| java | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | different | 529 | 0.69 | 0.69 |
| llama | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | dead | 0 | 0.08 | 0.08 |
| llama | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | dead | 0 | 0.05 | 0.05 |
| node_json | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | dead | 2 | 0.06 | 0.06 |
| node_json | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | dead | 1 | 0.0 |  |
| node_json | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| node_json | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | dead | 1 | 0.06 | 0.06 |
| node_json | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | dead | 0 | 0.05 | 0.05 |
| openssl | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 48 | 15.0 |  |
| openssl | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 49 | 15.0 |  |
| openssl | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| openssl | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 48 | 15.01 |  |
| openssl | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 48 | 15.0 |  |
| redis | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 86348 | 15.0 |  |
| redis | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 86901 | 15.0 |  |
| redis | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| redis | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 88648 | 15.0 |  |
| redis | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 86773 | 15.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15210 | 15.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15204 | 15.0 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15135 | 15.0 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 15158 | 15.0 |  |
| regs_vex | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 0 | 15.0 |  |
| regs_vex | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | different | 0 | 15.0 |  |
| regs_vex | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 0 | 15.0 |  |
| regs_vex | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | different | 0 | 15.0 |  |
| sqlite_cli | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| sqlite_cli | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 33604 | 15.02 |  |
| sqlite_cli | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 34338 | 15.02 |  |
| sqlite_cli | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| sqlite_cli | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 34265 | 15.01 |  |
| sqlite_cli | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 34006 | 15.02 |  |
| throw | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| throw | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 35900 | 15.01 |  |
| throw | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 35940 | 15.0 |  |
| throw | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 36031 | 15.0 |  |
| throw | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 36134 | 15.0 |  |
| x264 | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1429 | 15.0 |  |
| x264 | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1482 | 15.0 |  |
| x264 | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x264 | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1445 | 15.0 |  |
| x264 | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1479 | 15.0 |  |
| x265 | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 686 | 15.0 |  |
| x265 | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 711 | 15.0 |  |
| x265 | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| x265 | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 688 | 15.0 |  |
| x265 | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 711 | 15.0 |  |
| xz | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 5322 | 15.0 |  |
| xz | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 5294 | 15.0 |  |
| xz | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| xz | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 5270 | 15.0 |  |
| xz | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 5324 | 15.0 |  |
| zstd | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4906 | 15.0 |  |
| zstd | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 4923 | 15.0 |  |
| zstd | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| zstd | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 4884 | 15.0 |  |
| zstd | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 4862 | 15.0 |  |
| ffmpeg_av1 | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 7955 | 15.0 |  |
| ffmpeg_av1 | snap-1 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 7917 | 15.01 |  |
| go_hash | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 88381 | 15.0 |  |
| go_hash | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 88126 | 15.0 |  |
| gzip | snap-5 0 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 3906 | 15.0 |  |
| gzip | snap-5 1 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 3906 | 15.0 |  |
| java | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 1357 | 0.28 | 0.28 |
| java | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 863 | 0.25 | 0.25 |
| llama | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | dead | 1 | 0.0 |  |
| node_json | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 109064 | 15.0 |  |
| node_json | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 109602 | 15.0 |  |
| openssl | snap-3 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 28907 | 15.0 |  |
| openssl | snap-3 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 28919 | 15.0 |  |
| redis | snap-3 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 195813 | 15.0 |  |
| redis | snap-3 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 196211 | 15.0 |  |
| regs | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 19172 | 15.0 |  |
| regs | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 19141 | 15.0 |  |
| regs_vex | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 18091 | 15.01 |  |
| regs_vex | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 17953 | 15.0 |  |
| sqlite_cli | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 92088 | 15.02 |  |
| sqlite_cli | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 92795 | 15.02 |  |
| throw | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 130040 | 15.01 |  |
| throw | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 129799 | 15.0 |  |
| x264 | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 3887 | 15.0 |  |
| x264 | snap-4 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 3871 | 15.0 |  |
| x265 | snap-5 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 2228 | 15.01 |  |
| x265 | snap-5 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 2224 | 15.0 |  |
| xz | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 9113 | 15.0 |  |
| xz | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 9084 | 15.0 |  |
| zstd | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 6291 | 15.0 |  |
| zstd | snap-1 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 6361 | 15.0 |  |

</details>

## Not captured, not woken

- {"prog": "llama", "original_alive_at_end": false, "truth_lines": 53, "snapshots": 1, "err": "..\nllama_context: non-unified KV cache requires ggml_set_rows() - forcing unified KV cache\nllama_context: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n"}
- {"prog": "llama", "snap": 1, "pid": 1465796, "ok": false, "after_start": 10.64, "random_wait": 2.976, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1465796: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}

Machines: Intel(R) Xeon(R) 6975P-C (AVX-512) x1; AMD EPYC 9V74 80-Core Processor (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x1
