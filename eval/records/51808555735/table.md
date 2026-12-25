Tool: 18f6a0c, src/ as in main at 18f6a0c. Woken on: AMD EPYC 7763 64-Core Processor, AMD EPYC 9V74 80-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | transplant+soft | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|
| bash_loop | 6 | 1 / 1 of 6 | - | - |
| perl_text | 6 | 0 / 0 of 6 | - | - |
| py_idle | 6 | 0 / 0 of 6 | - | - |
| py_json | 6 | 0 / 0 of 6 | - | - |
| py_sqlite | 6 | 0 / 0 of 6 | - | - |
| np_blas | 6 | 0 / 0 of 12 | - | - |
| np_blas_mt | 6 | 5 / 1 of 24 | **0**/2, 2 stalled | **2**/2 |
| np_sort | 6 | 2 / 2 of 12 | **0**/2, 2 stalled | **2**/2 |
| np_ufunc | 6 | 0 / 1 of 12 | - | - |
| torch_mlp | 6 | 0 / 0 of 24 | - | - |
| torch_tf | 6 | 2 / 0 of 48 | **0**/2, 2 stalled | **2**/2 |
| torch_conv | 6 | 1 / 0 of 24 | **0**/2, 2 stalled | **2**/2 |
| node_json | 6 | 0 / 1 of 42 | - | - |
| java | 6 | 1 / 0 of 78 | - | - |
| redis | 6 | 0 / 0 of 36 | - | - |
| sqlite_cli | 6 | 0 / 0 of 18 | - | - |
| gzip | 6 | 0 / 0 of 24 | - | - |
| zstd | 6 | 0 / 0 of 36 | - | - |
| xz | 6 | 0 / 0 of 36 | - | - |
| openssl | 6 | 3 / 1 of 6 | **0**/2, 2 stalled | **2**/2 |
| x264 | 6 | 2 / 2 of 54 | **0**/2, 2 stalled | **2**/2 |
| x265 | 6 | 5 / 0 of 72 | **0**/2, 2 stalled | **2**/2 |
| ffmpeg_av1 | 6 | 1 / 0 of 84 | - | - |
| llama | 6 | 3 / 0 of 12 | **0**/2, 2 stalled | **2**/2 |
| llama_avx512 | 6 | 0 / 2 of 12 | **0**/2, 2 stalled | **2**/2 |
| go_hash | 6 | 0 / 0 of 39 | - | - |
| regs (constructed) | 6 | 0 / 6 of 6 | - | - |
| regs_vex (constructed) | 6 | 0 / 6 of 6 | - | - |
| in_handler (constructed) | 6 | 0 / 6 of 6 | - | - |
| throw (constructed) | 6 | 0 / 2 of 10 | - | - |

## Totals

| | transplant+soft | control |
|---|---|---|
| All real programs | 0/18 (0-18 %) | 18/18 (82-100 %) |
| Only snapshots whose control was identical | 0/18 (0-18 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/8 (0-32 %) | |
| Constructed programs | - | - |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|

### What translation and running the model inside the program contribute

Speed against the same fresh starts. trap: the software model stays outside the program. soft: nothing is translated.

| Program | transplant | soft |
|---|---:|---:|

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| llama | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/1, first difference at line 0 | 0 |
| llama | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 102 |
| llama_avx512 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 65 |
| llama_avx512 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 97 |
| np_blas_mt | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 1203 |
| np_blas_mt | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 1209 |
| np_sort | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 28553 |
| np_sort | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 27986 |
| openssl | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 1/1 | 30489 |
| openssl | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 30673 |
| torch_conv | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 2/2 | 3341 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 1013 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 1569 |
| x264 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 1/1 | 4276 |
| x264 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 4384 |
| x265 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 0/1, first difference at line 0 | 0 |
| x265 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 0/1, first difference at line 0 | 0 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| np_blas_mt | Intel | AMD, no AVX-512 | 1 | **39** (39 to 39) | **0** (0 to 0) | **142** (142 to 142) | - | 0 |
| openssl | Intel | AMD, no AVX-512 | 2 | **0** (0 to 0) | **0** (0 to 0) | **23.5** (23 to 24) | - | 0 |
| torch_conv | Intel | AMD, no AVX-512 | 2 | **946** (946 to 946) | **0** (0 to 0) | **628** (623 to 634) | - | 0 |
| torch_tf | Intel | AMD, no AVX-512 | 1 | **946** (946 to 946) | **0** (0 to 0) | **655** (655 to 655) | - | 0 |
| x264 | Intel | AMD, no AVX-512 | 2 | **151** (151 to 151) | **0** (0 to 0) | **531** (530 to 532) | - | 0 |
| x265 | Intel | AMD, no AVX-512 | 2 | **117** (117 to 117) | **0** (0 to 0) | **244** (239 to 250) | - | 0 |

## Failures of transplant (first and second wakes): none



## Failures of the control with the software model outside the program (`transplant+trap`): none



## Failures of the software-only control (`transplant+soft`), which is not the normal mode: 18

- `transplant+soft`: **llama_avx512** `snap-10/llama_avx512/0`, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-13`): stalled (fewer than 3 lines), 0 good lines; first bad: null; stats {"traps": 881631, "executed": 2416741, "cleared": 5827, "ambiguous": 136712, "rewound": 0} tool: `'ubps_zmm_k1z_zmm_zmmm512b32_er\n         234 VEX_Kortestw_kr_kr\n          20 EVEX_Vmovdqa64_xmm_k1z_xmmm128\n           2 EVEX_Vcvttsd2usi_r32_xmmm64_sae\n           2 EVEX_Vcvtusi2sd_xmm_xmm_rm32_er\n           2 EVEX_Vcvtusi2ss_xmm_xmm_rm32_er\n           2 EVEX_Vrndscalesd_xmm_k1z_xmm_xmmm64_imm8_sae\n'` stderr: `'text: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n'`
- `transplant+soft`: **np_blas_mt** `snap-8/np_blas_mt/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-13`): stalled (fewer than 3 lines), 1 good lines; first bad: null; stats {"traps": 658108, "executed": 4681229, "cleared": 1502, "ambiguous": 8858338, "rewound": 0} tool: `'peqb_kr_k1_ymm_ymmm256\n           6 EVEX_Vptestmb_kr_k1_ymm_ymmm256\n           1 EVEX_Vmovdqu8_ymm_k1z_ymmm256\n           1 EVEX_Vpcmpub_kr_k1_ymm_ymmm256_imm8\n           1 EVEX_Vpminub_ymm_k1z_ymm_ymmm256\n           1 EVEX_Vptestnmb_kr_k1_ymm_ymmm256\n           1 EVEX_Vpxorq_ymm_k1z_ymm_ymmm256b64\n'` stderr: `''`
- `transplant+soft`: **torch_tf** `snap-11/torch_tf/0`, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-13`): stalled (fewer than 3 lines), 2 good lines; first bad: null; stats {"traps": 648435, "executed": 3516546, "cleared": 134061, "ambiguous": 2202185, "rewound": 0} tool: `'r32\n          44 EVEX_Vpminub_ymm_k1z_ymm_ymmm256\n          44 EVEX_Vptestnmb_kr_k1_ymm_ymmm256\n          44 EVEX_Vpxorq_ymm_k1z_ymm_ymmm256b64\n          18 EVEX_Vmovdqu64_xmmm128_k1z_xmm\n           6 EVEX_Vpminsq_xmm_k1z_xmm_xmmm128b64\n           5 EVEX_Vmovq_rm64_xmm\n           4 VEX_Kmovb_kr_r32\n'` stderr: `''`
- `transplant+soft`: **x265** `snap-8/x265/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-13`): stalled (fewer than 3 lines), 0 good lines; first bad: null; stats {"traps": 388699, "executed": 7184182, "cleared": 63451, "ambiguous": 548579, "rewound": 0} tool: `'21600 EVEX_Vpandd_zmm_k1z_zmm_zmmm512b32\n       21600 EVEX_Vpcmpgtd_kr_k1_zmm_zmmm512b32\n       21600 EVEX_Vpmovm2d_zmm_kr\n       21600 VEX_Kmovw_kr_r32\n       20880 EVEX_Vbroadcasti32x4_ymm_k1z_m128\n       20736 EVEX_Vextracti32x4_xmmm128_k1z_zmm_imm8\n       19752 EVEX_Vpord_zmm_k1z_zmm_zmmm512b32\n'` stderr: `''`
- `transplant+soft`: **np_blas_mt** `snap-9/np_blas_mt/0`, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-14`): stalled (fewer than 3 lines), 0 good lines; first bad: null; stats {"traps": 667435, "executed": 3560986, "cleared": 21541, "ambiguous": 7271752, "rewound": 0} tool: `'r\n        6194 EVEX_Vpermpd_zmm_k1z_zmm_zmmm512b64\n        5946 EVEX_Vbroadcastf64x4_zmm_k1z_m256\n        1248 EVEX_Vextractf64x2_xmmm128_k1z_zmm_imm8\n         936 EVEX_Vaddpd_xmm_k1z_xmm_xmmm128b64\n         240 EVEX_Vaddpd_ymm_k1z_ymm_ymmm256b64\n         240 EVEX_Vextractf64x4_ymmm256_k1z_zmm_imm8\n'` stderr: `''`
- `transplant+soft`: **openssl** `snap-4/openssl/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-14`): stalled (fewer than 3 lines), 2 good lines; first bad: null; stats {"traps": 463328, "executed": 3738463, "cleared": 70, "ambiguous": 59268, "rewound": 0} tool: `'kr_k1_ymm_ymmm256\n         175 EVEX_Vpternlogq_xmm_k1z_xmm_xmmm128b64_imm8\n         174 EVEX_Vmovdqa64_xmm_k1z_xmmm128\n         160 EVEX_Vmovdqa64_ymmm256_k1z_ymm\n         160 EVEX_Vptestmb_kr_k1_ymm_ymmm256\n         110 EVEX_Vpbroadcastb_ymm_k1z_r32\n          52 EVEX_Vpermq_ymm_k1z_ymmm256b64_imm8\n'` stderr: `''`
- `transplant+soft`: **torch_conv** `snap-4/torch_conv/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-14`): stalled (fewer than 3 lines), 0 good lines; first bad: null; stats {"traps": 275797, "executed": 7254944, "cleared": 0, "ambiguous": 0, "rewound": 0} tool: `'_ymmm256_imm8\n          19 EVEX_Vpcmpeqb_kr_k1_ymm_ymmm256\n          18 EVEX_Vmovdqu8_ymm_k1z_ymmm256\n           9 EVEX_Vptestmb_kr_k1_ymm_ymmm256\n           9 EVEX_Vpxorq_ymm_k1z_ymm_ymmm256b64\n           7 EVEX_Vpxorq_xmm_k1z_xmm_xmmm128b64\n           6 EVEX_Vpternlogd_ymm_k1z_ymm_ymmm256b32_imm8\n'` stderr: `''`
- `transplant+soft`: **torch_tf** `snap-4/torch_tf/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-14`): stalled (fewer than 3 lines), 0 good lines; first bad: null; stats {"traps": 381195, "executed": 5740627, "cleared": 67203, "ambiguous": 4282617, "rewound": 0} tool: `'VEX_Kmovb_r32_kr\n         120 EVEX_Vmovdqu8_ymmm256_k1z_ymm\n          82 EVEX_Vmovdqu64_ymm_k1z_ymmm256\n          13 EVEX_Vmovdqu8_ymm_k1z_ymmm256\n          13 EVEX_Vpcmpub_kr_k1_ymm_ymmm256_imm8\n          13 VEX_Kmovd_r32_kr\n           2 EVEX_Vmovdqu64_xmmm128_k1z_xmm\n           1 VEX_Kmovb_kr_r32\n'` stderr: `''`
- `transplant+soft`: **llama** `snap-1/llama/0`, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-3`): stalled (fewer than 3 lines), 0 good lines; first bad: null; stats {"traps": 1031206, "executed": 1074096, "cleared": 7110, "ambiguous": 33160, "rewound": 0} tool: `'zmmm512b32_er\n          55 EVEX_Vmovaps_zmmm512_k1z_zmm\n          45 EVEX_Vblendmps_zmm_k1z_zmm_zmmm512b32\n          10 EVEX_Vcvttsd2usi_r32_xmmm64_sae\n          10 EVEX_Vcvtusi2sd_xmm_xmm_rm32_er\n          10 EVEX_Vcvtusi2ss_xmm_xmm_rm32_er\n          10 EVEX_Vrndscalesd_xmm_k1z_xmm_xmmm64_imm8_sae\n'` stderr: `'text: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n'`
- `transplant+soft`: **np_sort** `snap-1/np_sort/0`, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-3`): stalled (fewer than 3 lines), 2 good lines; first bad: null; stats {"traps": 562819, "executed": 2890077, "cleared": 71003, "ambiguous": 8110239, "rewound": 0} tool: `'extractf32x4_xmmm128_k1z_ymm_imm8\n         112 EVEX_Vextractf32x8_ymmm256_k1z_zmm_imm8\n         112 EVEX_Vmaxps_xmm_k1z_xmm_xmmm128b32\n         112 EVEX_Vmaxps_ymm_k1z_ymm_ymmm256b32\n          98 EVEX_Vmovdqu64_ymm_k1z_ymmm256\n          96 EVEX_Vmovdqu8_zmmm512_k1z_zmm\n          96 VEX_Kmovq_kr_r64\n'` stderr: `''`
- `transplant+soft`: **openssl** `snap-6/openssl/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-3`): stalled (fewer than 3 lines), 2 good lines; first bad: null; stats {"traps": 476263, "executed": 3836489, "cleared": 70, "ambiguous": 59256, "rewound": 0} tool: `'zmm_zmmm512_imm8\n         190 EVEX_Vpcmpeqb_kr_k1_ymm_ymmm256\n         176 EVEX_Vpternlogq_xmm_k1z_xmm_xmmm128b64_imm8\n         174 EVEX_Vmovdqa64_xmm_k1z_xmmm128\n         160 EVEX_Vptestmb_kr_k1_ymm_ymmm256\n          73 EVEX_Vpbroadcastb_zmm_k1z_r32\n          52 EVEX_Vpermq_ymm_k1z_ymmm256b64_imm8\n'` stderr: `''`
- `transplant+soft`: **torch_conv** `snap-6/torch_conv/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-3`): stalled (fewer than 3 lines), 1 good lines; first bad: null; stats {"traps": 224404, "executed": 7593599, "cleared": 4118, "ambiguous": 163542, "rewound": 0} tool: `'EVEX_Vmovq_rm64_xmm\n           2 EVEX_Vmovdqa64_zmm_k1z_zmmm512\n           2 EVEX_Vmovdqu64_xmmm128_k1z_xmm\n           2 EVEX_Vpternlogq_zmm_k1z_zmm_zmmm512b64_imm8\n           1 EVEX_Vpbroadcastb_ymm_k1z_r32\n           1 EVEX_Vpminub_ymm_k1z_ymm_ymmm256\n           1 EVEX_Vptestnmb_kr_k1_ymm_ymmm256\n'` stderr: `''`
- `transplant+soft`: **x264** `snap-6/x264/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-3`): stalled (fewer than 3 lines), 1 good lines; first bad: null; stats {"traps": 556786, "executed": 4123222, "cleared": 0, "ambiguous": 0, "rewound": 0} tool: `'9 EVEX_Vmovdqu32_zmm_k1z_zmmm512\n        9792 EVEX_Vpmaddubsw_ymm_k1z_ymm_ymmm256\n        8816 EVEX_Vpsubw_ymm_k1z_ymm_ymmm256\n        7776 EVEX_Vbroadcasti64x2_zmm_k1z_m128\n        7360 EVEX_Vbroadcasti64x2_ymm_k1z_m128\n        7350 EVEX_Vpermt2d_zmm_k1z_zmm_zmmm512b32\n        7316 VEX_Knotw_kr_kr\n'` stderr: `''`
- `transplant+soft`: **llama** `snap-9/llama/0`, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 9V74 80-Core Processor (`res-tgt-5`): stalled (fewer than 3 lines), 0 good lines; first bad: null; stats {"traps": 962442, "executed": 1065686, "cleared": 12750, "ambiguous": 47874, "rewound": 0} tool: `'mm512_k1z_zmm\n          90 EVEX_Vblendmps_zmm_k1z_zmm_zmmm512b32\n          53 EVEX_Vmovaps_zmmm512_k1z_zmm\n          10 EVEX_Vcvttsd2usi_r32_xmmm64_sae\n          10 EVEX_Vcvtusi2sd_xmm_xmm_rm32_er\n          10 EVEX_Vcvtusi2ss_xmm_xmm_rm32_er\n          10 EVEX_Vrndscalesd_xmm_k1z_xmm_xmmm64_imm8_sae\n'` stderr: `'text: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n'`
- `transplant+soft`: **np_sort** `snap-9/np_sort/0`, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 9V74 80-Core Processor (`res-tgt-5`): stalled (fewer than 3 lines), 2 good lines; first bad: null; stats {"traps": 555516, "executed": 2792820, "cleared": 77635, "ambiguous": 7940915, "rewound": 0} tool: `'EVEX_Vmovdqu64_ymm_k1z_ymmm256\n          68 EVEX_Vmovdqu8_zmmm512_k1z_zmm\n          68 VEX_Kmovq_kr_r64\n          64 EVEX_Vpcmpeqb_kr_k1_ymm_ymmm256\n          60 EVEX_Vptestmb_kr_k1_ymm_ymmm256\n          56 EVEX_Vextractf32x4_xmmm128_k1z_ymm_imm8\n          56 EVEX_Vextractf32x8_ymmm256_k1z_zmm_imm8\n'` stderr: `''`
- `transplant+soft`: **x264** `snap-7/x264/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor (`res-tgt-5`): stalled (fewer than 3 lines), 1 good lines; first bad: null; stats {"traps": 517954, "executed": 4348339, "cleared": 8, "ambiguous": 66236, "rewound": 0} tool: `'  10317 EVEX_Vpabsw_ymm_k1z_ymmm256\n       10080 EVEX_Vpxord_xmm_k1z_xmm_xmmm128b32\n        9714 EVEX_Vpermt2d_zmm_k1z_zmm_zmmm512b32\n        8480 EVEX_Vmovdqa64_ymmm256_k1z_ymm\n        8284 EVEX_Vbroadcasti64x2_zmm_k1z_m128\n        8281 EVEX_Vptestmw_kr_k1_ymm_ymmm256\n        8281 VEX_Kmovw_r32_kr\n'` stderr: `''`
- `transplant+soft`: **llama_avx512** `snap-1/llama_avx512/0`, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-7`): stalled (fewer than 3 lines), 0 good lines; first bad: null; stats {"traps": 1074942, "executed": 1132481, "cleared": 5873, "ambiguous": 27658, "rewound": 0} tool: `'   10 EVEX_Vcvtusi2sd_xmm_xmm_rm32_er\n          10 EVEX_Vcvtusi2ss_xmm_xmm_rm32_er\n          10 EVEX_Vrndscalesd_xmm_k1z_xmm_xmmm64_imm8_sae\n           1 EVEX_Vmovdqu8_ymmm256_k1z_ymm\n           1 EVEX_Vmovdqu8_zmmm512_k1z_zmm\n           1 EVEX_Vpbroadcastb_zmm_k1z_r32\n           1 VEX_Kmovq_kr_r64\n'` stderr: `'text: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n'`
- `transplant+soft`: **x265** `snap-7/x265/0`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-7`): stalled (fewer than 3 lines), 0 good lines; first bad: null; stats {"traps": 362410, "executed": 7962338, "cleared": 88408, "ambiguous": 393390, "rewound": 0} tool: `'dcastq_zmm_k1z_xmmm64\n       19108 EVEX_Vpabsd_zmm_k1z_zmmm512b32\n       19108 EVEX_Vpmovsxwd_zmm_k1z_ymmm256\n       19108 EVEX_Vpmulld_zmm_k1z_zmm_zmmm512b32\n       18368 EVEX_Vpbroadcastq_ymm_k1z_xmmm64\n       17942 EVEX_Vbroadcasti32x8_zmm_k1z_m256\n       15168 EVEX_Vpsubd_xmm_k1z_xmm_xmmm128b32\n'` stderr: `''`

## Failures of plain CRIU between machines that both have AVX-512: none



## How the other tools failed (most common last words)


## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| llama | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 30.0 |  |
| llama | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+soft | stalled | 0 | 30.0 |  |
| llama_avx512 | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 30.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 30.0 |  |
| np_blas_mt | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 1 | 30.0 |  |
| np_blas_mt | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 30.0 |  |
| np_sort | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 2 | 30.0 |  |
| np_sort | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+soft | stalled | 2 | 30.0 |  |
| openssl | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 2 | 30.0 |  |
| openssl | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 2 | 30.0 |  |
| torch_conv | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 30.0 |  |
| torch_conv | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 1 | 30.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 2 | 30.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 30.0 |  |
| x264 | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 1 | 30.0 |  |
| x264 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+soft | stalled | 1 | 30.0 |  |
| x265 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 30.0 |  |
| x265 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | stalled | 0 | 30.0 |  |
| llama | snap-1 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 111 | 30.0 |  |
| llama | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 172 | 30.0 |  |
| llama_avx512 | snap-1 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 106 | 30.0 |  |
| llama_avx512 | snap-10 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 167 | 30.0 |  |
| np_blas_mt | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 2320 | 30.0 |  |
| np_blas_mt | snap-9 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 2363 | 30.0 |  |
| np_sort | snap-1 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 53883 | 30.0 |  |
| np_sort | snap-9 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 25019 | 30.0 |  |
| openssl | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 57227 | 30.0 |  |
| openssl | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 57902 | 30.0 |  |
| torch_conv | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 4882 | 30.0 |  |
| torch_conv | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 5599 | 30.0 |  |
| torch_tf | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 1720 | 30.0 |  |
| torch_tf | snap-4 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 2637 | 30.0 |  |
| x264 | snap-6 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 7596 | 30.0 |  |
| x264 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 7813 | 30.0 |  |
| x265 | snap-7 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 4542 | 30.0 |  |
| x265 | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 4743 | 30.0 |  |

</details>

## Not captured, not woken


Machines: Intel(R) Xeon(R) 6975P-C (AVX-512) x4; AMD EPYC 9V74 80-Core Processor (AVX-512) x3; Intel(R) Xeon(R) 6973P-C (AVX-512) x2; AMD EPYC 9V45 96-Core Processor (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x4; AMD EPYC 9V74 80-Core Processor (no AVX-512) x1
