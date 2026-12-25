Tool: 5a9129d, src/ as in main at 7a430af. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|
| bash_loop | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| perl_text | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| py_idle | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| py_json | 6 | 1 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| py_sqlite | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| np_blas | 6 | 2 / 0 of 12 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| np_blas_mt | 6 | 7 / 0 of 24 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| np_sort | 6 | 2 / 4 of 12 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| np_ufunc | 6 | 2 / 0 of 12 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| torch_mlp | 6 | 1 / 0 of 24 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| torch_tf | 6 | 1 / 0 of 48 | **0**/6, 6 dead | **5**/6, 1 stalled | **3**/6, 3 different |
| torch_conv | 6 | 0 / 0 of 24 | **0**/6, 6 dead | **6**/6 | **6**/6 |

## Totals

| | criu | transplant | control |
|---|---|---|---|
| All real programs | 0/72 (0-5 %) | 71/72 (93-100 %) | 69/72 (88-99 %) |
| Only snapshots whose control was identical | 0/69 (0-5 %) | 68/69 (92-100 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/14 (0-22 %) | 13/14 (69-99 %) | |
| Constructed programs | - | - | - |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| bash_loop | 229677, 232895 | - | 0 | - | - | 11 | 0 | 0/6 | 0 | yes |
| perl_text | 86995, 87888 | - | 0 | - | - | 1 | 0 | 0/6 | 0 | yes |
| py_idle | 300, 300 | - | 0 | - | - | 1 | 0 | 0/6 | 0 | yes |
| py_json | 17153, 17316 | - | 0 | - | - | 7 | 0 | 0/6 | 0 | yes |
| py_sqlite | 26839, 27556 | - | 0 | - | - | 4 | 0 | 0/6 | 0 | yes |
| np_blas | 7641, 7673 | - | 0 | - | - | 11 | 0 | 1/6 | 0 | no, from line 0 |
| np_blas_mt | 181, 189 | - | 0 | - | - | 18 | 0 | 2/6 | 0 | no, from line 0 |
| np_sort | 38, 38 | - | 0 | - | - | 355426 | 355404 | 6/6 | 0 | yes |
| np_ufunc | 54, 56 | - | 0 | - | - | 366094 | 450532 | 6/6 | 0 | no, from line 0 |
| torch_mlp | 948, 20872 | - | 0 | - | - | 242849 | 485658 | 1/6 | 0 | no, from line 0 |
| torch_tf | 0, 120 | - | 0 | - | - | 391771 | 38658 | 6/6 | 0 | no, from line 0 |
| torch_conv | 110, 193 | - | 0 | - | - | 243302 | 337920 | 0/6 | 0 | no, from line 0 |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| bash_loop | None | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 0 |
| np_blas | None | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/2, first difference at line 0 | 0 |
| np_blas_mt | None | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/2, first difference at line 0 | 0 |
| np_sort | None | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 0 |
| np_ufunc | None | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/2, first difference at line 0 | 0 |
| perl_text | None | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 0 |
| py_idle | None | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 0 |
| py_json | None | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 0 |
| py_sqlite | None | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 0 |
| torch_conv | None | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/2, first difference at line 0 | 0 |
| torch_mlp | None | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/2, first difference at line 0 | 0 |
| torch_tf | None | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/2, first difference at line 0 | 0 |

## Every failure of transplant

- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-7`): stalled, 0 good lines; first bad: null; stats {"traps": 33, "executed": 4, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'289\n           4 enter at 0x7feb121d51bc\n           4 enter at 0x7feb133a001d\n           1 enter at 0x7feb0f2b826b\n           1 enter at 0x7feb13718271\n           1 enter at 0x7feb14c04538\n           1 enter at 0x7feb1d998694\n           1 enter at 0x7feb1d9a16d5\n           1 enter at 0x7feb1d9a1e84\n'` stderr: `''`

## How the other tools failed (most common last words)

- criu: 3 x ('dead', ('traps: python3.12[1085468] trap invalid opcode ip:7f1322d98694 sp:7ffe3a283cf8 error:0 in libc.so.6[198694,7f1',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1041324] trap invalid opcode ip:7fd62e1a1e84 sp:7ffe66c1a178 error:0 in libc.so.6[1a1e84,7fd',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1040121] trap invalid opcode ip:7f19671a1e84 sp:7ffda3f03f98 error:0 in libc.so.6[1a1e84,7f1',), 'None', '')
- criu: 2 x ('dead', ('traps: perl[1020133] trap invalid opcode ip:7f5e961a164d sp:7ffe5be033f8 error:0 in libc.so.6[1a164d,7f5e96028',), 'None', '')
- criu: 2 x ('dead', ('traps: python3.12[1064208] trap invalid opcode ip:7f3ef3fa1e84 sp:7ffdeb4a9f28 error:0 in libc.so.6[1a1e84,7f3',), 'None', '')
- criu: 2 x ('dead', ('traps: python3.12[1183318] trap invalid opcode ip:7fa7a65a1e84 sp:7ffe40420b78 error:0 in libc.so.6[1a1e84,7fa',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 234654 | 15.01 |  |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 233597 | 15.01 |  |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 236260 | 15.01 |  |
| bash_loop | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| bash_loop | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 230087 | 15.01 |  |
| bash_loop | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| bash_loop | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 229677 | 15.01 |  |
| bash_loop | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| bash_loop | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 232193 | 15.01 |  |
| np_blas | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_blas | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7678 | 15.01 |  |
| np_blas | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_blas | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7682 | 15.01 |  |
| np_blas | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_blas | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7686 | 15.01 |  |
| np_blas | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_blas | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7641 | 15.01 |  |
| np_blas | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_blas | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7641 | 15.01 |  |
| np_blas | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_blas | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7668 | 15.01 |  |
| np_blas_mt | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.75 | 0.75 |
| np_blas_mt | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 187 | 15.03 |  |
| np_blas_mt | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.75 | 0.75 |
| np_blas_mt | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 191 | 15.02 |  |
| np_blas_mt | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.75 | 0.75 |
| np_blas_mt | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 188 | 15.02 |  |
| np_blas_mt | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.75 | 0.75 |
| np_blas_mt | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 181 | 15.03 |  |
| np_blas_mt | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.75 | 0.75 |
| np_blas_mt | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 190 | 15.02 |  |
| np_blas_mt | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.75 | 0.75 |
| np_blas_mt | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 191 | 15.03 |  |
| np_sort | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_sort | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 38 | 15.01 |  |
| np_sort | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_sort | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 39 | 15.01 |  |
| np_sort | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_sort | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 38 | 15.01 |  |
| np_sort | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_sort | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 39 | 15.01 |  |
| np_sort | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_sort | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 39 | 15.01 |  |
| np_sort | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_sort | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 38 | 15.01 |  |
| np_ufunc | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_ufunc | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 55 | 15.01 |  |
| np_ufunc | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_ufunc | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 55 | 15.01 |  |
| np_ufunc | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_ufunc | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 56 | 15.01 |  |
| np_ufunc | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_ufunc | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 56 | 15.01 |  |
| np_ufunc | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_ufunc | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 54 | 15.01 |  |
| np_ufunc | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_ufunc | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 56 | 15.01 |  |
| perl_text | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.25 | 0.25 |
| perl_text | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 88722 | 15.01 |  |
| perl_text | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| perl_text | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 88218 | 15.01 |  |
| perl_text | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| perl_text | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 88288 | 15.01 |  |
| perl_text | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.25 | 0.25 |
| perl_text | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 87557 | 15.01 |  |
| perl_text | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| perl_text | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 86995 | 15.01 |  |
| perl_text | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| perl_text | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 87124 | 15.01 |  |
| py_idle | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_idle | snap-3 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 300 | 15.01 |  |
| py_idle | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_idle | snap-3 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 300 | 15.01 |  |
| py_idle | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_idle | snap-3 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 300 | 15.01 |  |
| py_idle | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_idle | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 300 | 15.01 |  |
| py_idle | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_idle | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 300 | 15.01 |  |
| py_idle | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_idle | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 300 | 15.01 |  |
| py_json | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_json | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 17308 | 15.01 |  |
| py_json | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_json | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 17183 | 15.01 |  |
| py_json | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_json | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 17323 | 15.01 |  |
| py_json | snap-5 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_json | snap-5 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 17153 | 15.01 |  |
| py_json | snap-5 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_json | snap-5 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 17334 | 15.01 |  |
| py_json | snap-5 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_json | snap-5 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 17335 | 15.01 |  |
| py_sqlite | snap-5 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_sqlite | snap-5 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 28125 | 15.01 |  |
| py_sqlite | snap-5 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_sqlite | snap-5 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 26987 | 15.01 |  |
| py_sqlite | snap-5 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_sqlite | snap-5 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 26839 | 15.01 |  |
| py_sqlite | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_sqlite | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 28763 | 15.01 |  |
| py_sqlite | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_sqlite | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 28752 | 15.01 |  |
| py_sqlite | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_sqlite | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 26931 | 15.01 |  |
| torch_conv | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.25 | 1.25 |
| torch_conv | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 277 | 15.01 |  |
| torch_conv | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.5 | 1.5 |
| torch_conv | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 275 | 15.01 |  |
| torch_conv | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.25 | 1.25 |
| torch_conv | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 277 | 15.01 |  |
| torch_conv | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.5 | 1.5 |
| torch_conv | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 111 | 15.01 |  |
| torch_conv | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_conv | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 110 | 15.01 |  |
| torch_conv | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.25 | 1.25 |
| torch_conv | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 111 | 15.01 |  |
| torch_mlp | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.25 | 1.25 |
| torch_mlp | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 948 | 15.01 |  |
| torch_mlp | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.25 | 1.25 |
| torch_mlp | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 969 | 15.01 |  |
| torch_mlp | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.5 | 1.5 |
| torch_mlp | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 959 | 15.01 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.25 | 1.25 |
| torch_mlp | snap-5 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 41534 | 15.01 |  |
| torch_mlp | snap-5 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.25 | 1.25 |
| torch_mlp | snap-5 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 41156 | 15.01 |  |
| torch_mlp | snap-5 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.5 | 1.5 |
| torch_mlp | snap-5 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 40776 | 15.01 |  |
| torch_tf | snap-5 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-5 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 230 | 15.02 |  |
| torch_tf | snap-5 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-5 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 230 | 15.02 |  |
| torch_tf | snap-5 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-5 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 228 | 15.02 |  |
| torch_tf | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 568433 | 15.01 |  |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 568001 | 15.01 |  |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 566867 | 15.02 |  |
| bash_loop | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 567437 | 15.02 |  |
| bash_loop | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 564614 | 15.01 |  |
| bash_loop | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 565336 | 15.01 |  |
| np_blas | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30158 | 15.01 |  |
| np_blas | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 29612 | 15.01 |  |
| np_blas | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 29735 | 15.01 |  |
| np_blas | snap-7 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 24548 | 15.02 |  |
| np_blas | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 24544 | 15.02 |  |
| np_blas | snap-7 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 24382 | 15.02 |  |
| np_blas_mt | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1411 | 15.03 |  |
| np_blas_mt | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1472 | 15.02 |  |
| np_blas_mt | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1469 | 15.02 |  |
| np_blas_mt | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 1011 | 15.03 |  |
| np_blas_mt | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 1050 | 15.02 |  |
| np_blas_mt | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 1049 | 15.02 |  |
| np_sort | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 8143 | 15.01 |  |
| np_sort | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 8117 | 15.01 |  |
| np_sort | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 8106 | 15.01 |  |
| np_sort | snap-3 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 22503 | 15.01 |  |
| np_sort | snap-3 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 22440 | 15.01 |  |
| np_sort | snap-3 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 22581 | 15.01 |  |
| np_ufunc | snap-3 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 34327 | 15.01 |  |
| np_ufunc | snap-3 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 34260 | 15.01 |  |
| np_ufunc | snap-3 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 34409 | 15.02 |  |
| np_ufunc | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 46582 | 15.01 |  |
| np_ufunc | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 46197 | 15.01 |  |
| np_ufunc | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 46176 | 15.01 |  |
| perl_text | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 170171 | 15.01 |  |
| perl_text | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 169630 | 15.01 |  |
| perl_text | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 169361 | 15.01 |  |
| perl_text | snap-3 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 231764 | 15.01 |  |
| perl_text | snap-3 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 230226 | 15.01 |  |
| perl_text | snap-3 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 230684 | 15.01 |  |
| py_idle | snap-3 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 300 | 15.01 |  |
| py_idle | snap-3 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 300 | 15.02 |  |
| py_idle | snap-3 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 300 | 15.01 |  |
| py_idle | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 299 | 15.02 |  |
| py_idle | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 300 | 15.02 |  |
| py_idle | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 299 | 15.02 |  |
| py_json | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 48723 | 15.02 |  |
| py_json | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 48813 | 15.02 |  |
| py_json | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 48833 | 15.02 |  |
| py_json | snap-5 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 58949 | 15.01 |  |
| py_json | snap-5 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 58223 | 15.01 |  |
| py_json | snap-5 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 58675 | 15.01 |  |
| py_sqlite | snap-5 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 88823 | 15.01 |  |
| py_sqlite | snap-5 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 89301 | 15.01 |  |
| py_sqlite | snap-5 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 92184 | 15.01 |  |
| py_sqlite | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 114245 | 15.01 |  |
| py_sqlite | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 117321 | 15.01 |  |
| py_sqlite | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 115882 | 15.01 |  |
| torch_conv | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 2206 | 15.01 |  |
| torch_conv | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 2171 | 15.01 |  |
| torch_conv | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 2169 | 15.01 |  |
| torch_conv | snap-7 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 2093 | 15.01 |  |
| torch_conv | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 2102 | 15.01 |  |
| torch_conv | snap-7 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 2052 | 15.01 |  |
| torch_mlp | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 68746 | 15.02 |  |
| torch_mlp | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 68314 | 15.01 |  |
| torch_mlp | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 69063 | 15.01 |  |
| torch_mlp | snap-5 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 51287 | 15.02 |  |
| torch_mlp | snap-5 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 51307 | 15.02 |  |
| torch_mlp | snap-5 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 51802 | 15.01 |  |
| torch_tf | snap-5 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.03 |  |
| torch_tf | snap-5 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.03 |  |
| torch_tf | snap-5 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.03 |  |
| torch_tf | snap-7 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1032 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1095 | 15.02 |  |
| torch_tf | snap-7 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1088 | 15.02 |  |

</details>

## Not captured, not woken


Machines: Intel(R) Xeon(R) 6975P-C (AVX-512) x4; AMD EPYC 9V45 96-Core Processor (AVX-512) x2; Intel(R) Xeon(R) 6973P-C (AVX-512) x1; AMD EPYC 9V74 80-Core Processor (AVX-512) x2; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x4; AMD EPYC 7763 64-Core Processor (no AVX-512) x5
