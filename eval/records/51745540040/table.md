Tool: 44a8528, src/ as in main at 20c38aa. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | transplant+cached | transplant+trap | transplant+soft | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|---|---|---|
| llama_avx512 | 12 | 4 / 1 of 24 | **0**/12, 12 dead | **12**/12 | **12**/12 | **4**/4 | **0**/4, 4 stalled | **12**/12 |
| in_handler (constructed) | 12 | 0 / 12 of 12 | **0**/12, 12 dead | **11**/12, 1 different | **11**/12, 1 different | **3**/4, 1 different | **0**/4, 4 stalled | **7**/12, 5 different |
| throw (constructed) | 12 | 2 / 3 of 17 | **0**/12, 12 dead | **12**/12 | **12**/12 | **4**/4 | **4**/4 | **12**/12 |

## Totals

| | criu | transplant | transplant+cached | transplant+trap | transplant+soft | control |
|---|---|---|---|---|---|---|
| All real programs | 0/12 (0-24 %) | 12/12 (76-100 %) | 12/12 (76-100 %) | 4/4 (51-100 %) | 0/4 (0-49 %) | 12/12 (76-100 %) |
| Only snapshots whose control was identical | 0/12 (0-24 %) | 12/12 (76-100 %) | 12/12 (76-100 %) | 4/4 (51-100 %) | 0/4 (0-49 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/5 (0-43 %) | 5/5 (57-100 %) | 5/5 (57-100 %) | 2/2 (34-100 %) | 0/2 (0-66 %) | |
| Constructed programs | 0/24 (0-14 %) | 23/24 (80-99 %) | 23/24 (80-99 %) | 7/8 (53-98 %) | 4/8 (22-78 %) | 19/24 (60-91 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| llama_avx512 | 30, 31 | **0.381** (0.375 to 0.413) | 12 | **2** (2 to 2.2) | **5.33** (5.17 to 5.33) | 56 | 0 | 0/12 | 0 | no, from line 0 |
| in_handler | 6440, 19626 | - | 0 | - | - | 5 | 0 | 11/12 | 0 | - |
| throw | 34649, 35454 | **0.393** (0.378 to 0.397) | 12 | **2,363** (2,304 to 2,402) | **6,051** (5,944 to 6,161) | 10 | 0 | 5/12 | 0 | yes |

Geometric mean of the medians of 1 real programs: **0.38**, on AMD EPYC 7763 64-Core Processor. 

### Second wakes

The same snapshot again, with the translations of the first wake beside it.

| Program | Wakes | Outcome | Lines checked (fewest) | Traps, first wake | Traps, second wake | Speed, second divided by first |
|---|---:|---|---:|---:|---:|---:|
| llama_avx512 | 12 | **12**/12 | 30 | **56** (55 to 63) | **1** (0 to 1) | **1** (0.909 to 1.1) |
| in_handler | 12 | **11**/12, 1 different | 6445 | **5** (5 to 5) | **2** (1 to 2) | **0.993** (0.984 to 1.01) |
| throw | 12 | **12**/12 | 35117 | **10** (10 to 17) | **0** (0 to 1) | **0.997** (0.989 to 1.03) |

### Cold start

Seconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. "Woken again": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).

| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |
|---|---:|---:|---:|---:|---:|---:|---:|
| llama_avx512 | 12 | **0.294** (0.133 to 0.46) | **0.285** (0.105 to 0.444) | **0.282** (0.275 to 0.296) | **0.259** (0.133 to 0.46), never in 2 | **0.286** (0.105 to 0.444), never in 1 | **0.282** (0.275 to 3.8) |
| throw | 12 | **0.055** (0.054 to 0.072) | **0.069** (0.064 to 0.07) | **0.005** (0.005 to 0.005) | **0.055** (0.054 to 0.072) | **0.069** (0.064 to 0.07) | **0.005** (0.005 to 0.005) |

### What translation and running the model inside the program contribute

Speed against the same fresh starts. trap: the software model stays outside the program. soft: nothing is translated.

| Program | transplant | trap | soft |
|---|---:|---:|---:|
| llama_avx512 | **0.381** (0.375 to 0.413) | **0.188** (0.188 to 0.188) | **0** (0 to 0) |
| throw | **0.393** (0.378 to 0.397) | **0.39** (0.0798 to 0.393) | **9.86e-05** (6.73e-05 to 0.0001) |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| llama_avx512 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/9, first difference at line 0 | 0 |
| llama_avx512 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 2/2 | 124 |
| llama_avx512 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 59 |
| llama_avx512 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| llama_avx512 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 94 |
| throw | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 9/9 | 89259 |
| throw | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 180302 |
| throw | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 123011 |
| throw | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 113674 |
| throw | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 90131 |
| throw | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 112999 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| in_handler | Intel | AMD, no AVX-512 | 5 | **0** (0 to 0) | **1** (1 to 1) | **8** (8 to 9) | - | 0 |
| llama_avx512 | Intel | AMD, no AVX-512 | 5 | **39** (39 to 39) | **1** (1 to 1) | **38** (38 to 39) | - | 0 |
| throw | Intel | AMD, no AVX-512 | 5 | **39** (39 to 39) | **1** (1 to 1) | **21** (21 to 23) | - | 0 |

## Every failure of transplant

- **in_handler** `snap-10/in_handler.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-10`): stalled, 0 good lines; first bad: null; stats {"traps": 305362, "executed": 2187192, "cleared": 14272, "ambiguous": 4778864, "rewound": 0}; kernel [];   tool: `'        1188 EVEX_Vpcmpub_kr_k1_ymm_ymmm256_imm8\n          72 EVEX_Vpbroadcastb_ymm_k1z_r32\n          72 EVEX_Vpminub_ymm_k1z_ymm_ymmm256\n          72 EVEX_Vptestnmb_kr_k1_ymm_ymmm256\n           2 EVEX_Vmovdqu8_zmmm512_k1z_zmm\n           2 EVEX_Vpbroadcastb_zmm_k1z_r32\n           2 VEX_Kmovq_kr_r64\n'` stderr: `''`
- **in_handler** `snap-3/in_handler.tar.zst` snap0, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-10`): stalled, 0 good lines; first bad: null; stats {"traps": 307352, "executed": 2201451, "cleared": 14368, "ambiguous": 4809936, "rewound": 0}; kernel [];   tool: `'vd_r32_kr\n        4784 EVEX_Vptestmb_kr_k1_ymm_ymmm256\n        4193 VEX_Kmovq_kr_km64\n        4193 VEX_Kmovq_m64_kr\n        1196 EVEX_Vpcmpub_kr_k1_ymm_ymmm256_imm8\n          76 EVEX_Vpbroadcastb_ymm_k1z_r32\n          76 EVEX_Vpminub_ymm_k1z_ymm_ymmm256\n          76 EVEX_Vptestnmb_kr_k1_ymm_ymmm256\n'` stderr: `''`
- **llama_avx512** `snap-11/llama_avx512.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-10`): stalled, 0 good lines; first bad: null; stats {"traps": 705377, "executed": 731921, "cleared": 4922, "ambiguous": 21329, "rewound": 0}; kernel [];   tool: `'zmmm512b32_er\n          33 EVEX_Vmovaps_zmmm512_k1z_zmm\n          27 EVEX_Vblendmps_zmm_k1z_zmm_zmmm512b32\n           6 EVEX_Vcvttsd2usi_r32_xmmm64_sae\n           6 EVEX_Vcvtusi2sd_xmm_xmm_rm32_er\n           6 EVEX_Vcvtusi2ss_xmm_xmm_rm32_er\n           6 EVEX_Vrndscalesd_xmm_k1z_xmm_xmmm64_imm8_sae\n'` stderr: `'text: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n'`
- **in_handler** `snap-11/in_handler.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-15`): different, 6440 good lines; first bad: {"line": 0, "got": "m 6034 015954635868d1a7", "want": "m 6034 ce79ed35c388406b", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' 1 x 5 us", "translate: 4 x 861 us"]\ntransplant: 4 functions translated; instructions left to software in them: {}\n           1 enter at 0x556bc076c4c0\n           1 enter at 0x556bc076c5e9\n           1 enter at 0x7fb93eb986c0\n           1 enter at 0x7fb93eb9b244\n           1 enter at 0x7fb93eba1e84\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-15`): different, 6445 good lines; first bad: {"line": 0, "got": "m 6034 987f797b4639df65", "want": "m 6034 ce79ed35c388406b", "stream": "m"}; stats {"traps": 1, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'\ntransplant: events ["signal 14 event 0: 1501 x 53 us", "signal 18 event 0: 1 x 60 us", "signal 4 event 0: 1 x 53 us", "signal 5 event 0: 3002 x 14 us", "signal 5 event 128: 1 x 5 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n           1 enter at 0x556bc076c5e9\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-15`): different, 6438 good lines; first bad: {"line": 0, "got": "m 6034 01cc314bc02ddac0", "want": "m 6034 ce79ed35c388406b", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' 1 x 6 us", "translate: 4 x 858 us"]\ntransplant: 4 functions translated; instructions left to software in them: {}\n           1 enter at 0x556bc076c4c0\n           1 enter at 0x556bc076c5e9\n           1 enter at 0x7fb93eb986c0\n           1 enter at 0x7fb93eb9b244\n           1 enter at 0x7fb93eba1e84\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-15`): stalled, 0 good lines; first bad: null; stats {"traps": 299728, "executed": 2146867, "cleared": 9360, "ambiguous": 4685776, "rewound": 0}; kernel [];   tool: `'        1168 EVEX_Vpcmpub_kr_k1_ymm_ymmm256_imm8\n          72 EVEX_Vpbroadcastb_ymm_k1z_r32\n          72 EVEX_Vpminub_ymm_k1z_ymm_ymmm256\n          72 EVEX_Vptestnmb_kr_k1_ymm_ymmm256\n           3 EVEX_Vmovdqu8_zmmm512_k1z_zmm\n           3 EVEX_Vpbroadcastb_zmm_k1z_r32\n           3 VEX_Kmovq_kr_r64\n'` stderr: `''`
- **llama_avx512** `snap-1/llama_avx512.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-15`): stalled, 0 good lines; first bad: null; stats {"traps": 686971, "executed": 751300, "cleared": 7925, "ambiguous": 31087, "rewound": 0}; kernel [];   tool: `'zmmm512b32_er\n          54 EVEX_Vblendmps_zmm_k1z_zmm_zmmm512b32\n          33 EVEX_Vmovaps_zmmm512_k1z_zmm\n           6 EVEX_Vcvttsd2usi_r32_xmmm64_sae\n           6 EVEX_Vcvtusi2sd_xmm_xmm_rm32_er\n           6 EVEX_Vcvtusi2ss_xmm_xmm_rm32_er\n           6 EVEX_Vrndscalesd_xmm_k1z_xmm_xmmm64_imm8_sae\n'` stderr: `'text: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n'`
- **llama_avx512** `snap-2/llama_avx512.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-15`): stalled, 0 good lines; first bad: null; stats {"traps": 716062, "executed": 718540, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' 21 us", "signal 5 event 128: 2 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n      356793 EVEX_Vmovdqu8_ymm_k1z_ymmm256\n      356791 EVEX_Vpdpbusd_ymm_k1z_ymm_ymmm256b32\n        2478 EVEX_Vmovdqu64_zmm_k1z_zmmm512\n        2478 EVEX_Vmovdqu64_zmmm512_k1z_zmm\n'` stderr: `'text: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n'`
- **in_handler** `snap-2/in_handler.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-16`): stalled, 0 good lines; first bad: null; stats {"traps": 304544, "executed": 2181266, "cleared": 14224, "ambiguous": 4766000, "rewound": 0}; kernel [];   tool: `'        1184 EVEX_Vpcmpub_kr_k1_ymm_ymmm256_imm8\n          76 EVEX_Vpbroadcastb_ymm_k1z_r32\n          76 EVEX_Vpminub_ymm_k1z_ymm_ymmm256\n          76 EVEX_Vptestnmb_kr_k1_ymm_ymmm256\n           2 EVEX_Vmovdqu8_zmmm512_k1z_zmm\n           2 EVEX_Vpbroadcastb_zmm_k1z_r32\n           2 VEX_Kmovq_kr_r64\n'` stderr: `''`
- **llama_avx512** `snap-10/llama_avx512.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-16`): stalled, 0 good lines; first bad: null; stats {"traps": 676976, "executed": 703000, "cleared": 3534, "ambiguous": 18406, "rewound": 0}; kernel [];   tool: `'zmmm512b32_er\n          33 EVEX_Vmovaps_zmmm512_k1z_zmm\n          27 EVEX_Vblendmps_zmm_k1z_zmm_zmmm512b32\n           6 EVEX_Vcvttsd2usi_r32_xmmm64_sae\n           6 EVEX_Vcvtusi2sd_xmm_xmm_rm32_er\n           6 EVEX_Vcvtusi2ss_xmm_xmm_rm32_er\n           6 EVEX_Vrndscalesd_xmm_k1z_xmm_xmmm64_imm8_sae\n'` stderr: `'text: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n'`

## How the other tools failed (most common last words)

- criu: 3 x ('dead', ('traps: in_handler[1565736] trap invalid opcode ip:563a0a76f5e9 sp:7ffca65a6568 error:0 in in_handler[15e9,563a',), 'None', '')
- criu: 3 x ('dead', ('traps: in_handler[1563748] trap invalid opcode ip:55c5a84b45e9 sp:7ffd9a2a35a8 error:0 in in_handler[15e9,55c5',), 'None', '')
- criu: 3 x ('dead', ('traps: llm[1481734] trap invalid opcode ip:7f3ae5f4df96 sp:7ffce1112228 error:0 in libggml-cpu-icelake.so[aef9',), 'None', '')
- criu: 3 x ('dead', ('traps: in_handler[1560469] trap invalid opcode ip:562650ccb5e9 sp:7fffe5e622e8 error:0 in in_handler[15e9,5626',), 'None', '')
- criu: 2 x ('dead', ('traps: in_handler[1566196] trap invalid opcode ip:556bc076c5e9 sp:7fff2c714728 error:0 in in_handler[15e9,556b',), 'None', '')
- criu: 2 x ('dead', ('traps: llm[1483524] trap invalid opcode ip:7f15f854df96 sp:7fff1787ab98 error:0 in libggml-cpu-icelake.so[aef9',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19718 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 19586 | 15.01 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 15.01 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 19678 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19647 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 19552 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19639 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 19148 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | different | 6440 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | different | 6445 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | different | 6438 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19585 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 19650 | 15.0 |  |
| in_handler | snap-11 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19317 | 15.0 |  |
| in_handler | snap-11 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 19548 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19655 | 15.01 |  |
| in_handler | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 19639 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 19642 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19612 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 19752 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19605 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 19444 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19659 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 19711 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 19792 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19551 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 19574 | 15.0 |  |
| in_handler | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19695 | 15.0 |  |
| in_handler | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 19656 | 15.0 |  |
| llama_avx512 | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 31 | 15.0 |  |
| llama_avx512 | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31 | 15.0 |  |
| llama_avx512 | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 15.0 |  |
| llama_avx512 | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 14 | 15.0 |  |
| llama_avx512 | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 31 | 15.0 |  |
| llama_avx512 | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31 | 15.0 |  |
| llama_avx512 | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 30 | 15.0 |  |
| llama_avx512 | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31 | 15.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 31 | 15.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30 | 15.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 15.01 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 14 | 15.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30 | 15.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30 | 15.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30 | 15.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30 | 15.0 |  |
| llama_avx512 | snap-11 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-11 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 31 | 15.0 |  |
| llama_avx512 | snap-11 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31 | 15.01 |  |
| llama_avx512 | snap-11 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 15.0 |  |
| llama_avx512 | snap-11 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 14 | 15.0 |  |
| llama_avx512 | snap-11 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-11 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 31 | 15.0 |  |
| llama_avx512 | snap-11 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31 | 15.0 |  |
| llama_avx512 | snap-11 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-11 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 31 | 15.0 |  |
| llama_avx512 | snap-11 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31 | 15.0 |  |
| llama_avx512 | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 31 | 15.0 |  |
| llama_avx512 | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31 | 15.0 |  |
| llama_avx512 | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 15.0 |  |
| llama_avx512 | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 14 | 15.0 |  |
| llama_avx512 | snap-2 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-2 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 31 | 15.0 |  |
| llama_avx512 | snap-2 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 31 | 15.0 |  |
| llama_avx512 | snap-2 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| llama_avx512 | snap-2 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 30 | 15.0 |  |
| llama_avx512 | snap-2 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 30 | 15.0 |  |
| throw | snap-11 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-11 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 35483 | 15.0 |  |
| throw | snap-11 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 35117 | 15.0 |  |
| throw | snap-11 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 8 | 15.0 |  |
| throw | snap-11 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 35225 | 15.0 |  |
| throw | snap-11 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-11 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 35681 | 15.0 |  |
| throw | snap-11 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 35363 | 15.0 |  |
| throw | snap-11 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-11 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 35285 | 15.0 |  |
| throw | snap-11 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 35269 | 15.0 |  |
| throw | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 35912 | 15.0 |  |
| throw | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 35950 | 15.0 |  |
| throw | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 8 | 15.0 |  |
| throw | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 35719 | 15.0 |  |
| throw | snap-2 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-2 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 34847 | 15.0 |  |
| throw | snap-2 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 35477 | 15.0 |  |
| throw | snap-2 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-2 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 35732 | 15.0 |  |
| throw | snap-2 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 35692 | 15.0 |  |
| throw | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 35146 | 15.0 |  |
| throw | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 35498 | 15.0 |  |
| throw | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 8 | 15.0 |  |
| throw | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 35523 | 15.0 |  |
| throw | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 34649 | 15.0 |  |
| throw | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 35581 | 15.0 |  |
| throw | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 35542 | 15.0 |  |
| throw | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 35472 | 15.0 |  |
| throw | snap-4 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-4 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 35217 | 15.0 |  |
| throw | snap-4 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 35434 | 15.0 |  |
| throw | snap-4 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 7 | 15.01 |  |
| throw | snap-4 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 7154 | 15.0 |  |
| throw | snap-4 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-4 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 35424 | 15.0 |  |
| throw | snap-4 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 35650 | 15.0 |  |
| throw | snap-4 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| throw | snap-4 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 35574 | 15.0 |  |
| throw | snap-4 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 35496 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 32553 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 32315 | 15.01 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 32471 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27930 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9348 | 15.0 |  |
| in_handler | snap-11 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9355 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9472 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9467 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9467 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27853 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27902 | 15.0 |  |
| in_handler | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27973 | 15.0 |  |
| llama_avx512 | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 78 | 15.0 |  |
| llama_avx512 | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 78 | 15.0 |  |
| llama_avx512 | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 79 | 15.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 51 | 15.0 |  |
| llama_avx512 | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 49 | 15.0 |  |
| llama_avx512 | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 50 | 15.0 |  |
| llama_avx512 | snap-11 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 108 | 15.0 |  |
| llama_avx512 | snap-11 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 106 | 15.0 |  |
| llama_avx512 | snap-11 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 108 | 15.0 |  |
| llama_avx512 | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 105 | 15.0 |  |
| llama_avx512 | snap-2 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 103 | 15.0 |  |
| llama_avx512 | snap-2 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 101 | 15.0 |  |
| throw | snap-11 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 131426 | 15.0 |  |
| throw | snap-11 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 131479 | 15.0 |  |
| throw | snap-11 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 111009 | 15.0 |  |
| throw | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 179763 | 15.01 |  |
| throw | snap-2 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 178075 | 15.0 |  |
| throw | snap-2 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 177548 | 15.0 |  |
| throw | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 112630 | 15.01 |  |
| throw | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 112584 | 15.0 |  |
| throw | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 113483 | 15.0 |  |
| throw | snap-4 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 113941 | 15.01 |  |
| throw | snap-4 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 113588 | 15.0 |  |
| throw | snap-4 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 113497 | 15.01 |  |

</details>

## Not captured, not woken


Machines: AMD EPYC 9V45 96-Core Processor (AVX-512) x3; Intel(R) Xeon(R) 6975P-C (AVX-512) x4; AMD EPYC 9V74 80-Core Processor (AVX-512) x2; AMD EPYC 7763 64-Core Processor (no AVX-512) x3
