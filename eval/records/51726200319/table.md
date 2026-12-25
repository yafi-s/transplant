Tool: 24940dd, src/ as in main at 7f13458. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|
| bash_loop | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| perl_text | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| py_idle | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| py_json | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| py_sqlite | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| np_blas | 6 | 0 / 0 of 12 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| np_blas_mt | 6 | 2 / 3 of 24 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| np_sort | 6 | 2 / 0 of 12 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| np_ufunc | 6 | 1 / 1 of 12 | **0**/6, 6 dead | **6**/6 | **6**/6 |
| torch_mlp | 6 | 0 / 0 of 24 | **0**/6, 6 dead | **5**/6, 1 dead | **6**/6 |
| torch_tf | 6 | 0 / 0 of 48 | **0**/6, 5 dead, 1 restore failed | **6**/6 | **3**/6, 3 different |
| torch_conv | 6 | 3 / 0 of 24 | **0**/6, 6 dead | **4**/6, 2 dead | **6**/6 |

## Totals

| | criu | transplant | control |
|---|---|---|---|
| All real programs | 0/72 (0-5 %) | 69/72 (88-99 %) | 69/72 (88-99 %) |
| Only snapshots whose control was identical | 0/69 (0-5 %) | 66/69 (88-99 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/8 (0-32 %) | 6/8 (41-93 %) | |
| Constructed programs | - | - | - |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| bash_loop | 449546, 452286 | **0.643** (0.635 to 0.655) | 6 | **15,051** (14,963 to 15,079) | **23,353** (22,994 to 23,686) | 11 | 0 | 0/6 | 0 | yes |
| perl_text | 173949, 174926 | **0.641** (0.627 to 0.649) | 6 | **5,825** (5,772 to 5,853) | **9,072** (9,015 to 9,215) | 1 | 0 | 0/6 | 0 | yes |
| py_idle | 599, 599 | **1** (1 to 1) | 6 | **19.9** (19.9 to 20) | **19.9** (19.9 to 19.9) | 1 | 0 | 0/6 | 0 | yes |
| py_json | 34018, 34092 | **0.525** (0.52 to 0.529) | 6 | **1,136** (1,133 to 1,139) | **2,160** (2,141 to 2,186) | 7 | 0 | 0/6 | 0 | yes |
| py_sqlite | 50362, 55742 | **0.461** (0.429 to 0.479) | 6 | **1,845** (1,716 to 1,920) | **4,006** (3,998 to 4,025) | 4 | 0 | 0/6 | 0 | yes |
| np_blas | 15002, 15108 | **0.389** (0.384 to 0.392) | 6 | **504** (499 to 507) | **1,298** (1,288 to 1,300) | 11 | 0 | 0/6 | 0 | no, from line 0 |
| np_blas_mt | 364, 368 | **0.201** (0.2 to 0.204) | 6 | **12.3** (12.1 to 12.3) | **61** (60 to 61.7) | 18 | 0 | 2/6 | 0 | no, from line 0 |
| np_sort | 958, 3038 | **0.104** (0.0327 to 0.106) | 6 | **102** (32.1 to 104) | **980** (972 to 987) | 3016 | 2993 | 6/6 | 0 | yes |
| np_ufunc | 4722, 4804 | **0.122** (0.12 to 0.123) | 6 | **160** (158 to 161) | **1,317** (1,309 to 1,321) | 19 | 0 | 6/6 | 0 | no, from line 0 |
| torch_mlp | 0, 47428 | **0.866** (0.141 to 0.883) | 5 | **2,721** (448 to 2,784) | **3,154** (3,143 to 3,171) | 12 | 0 | 0/5 | 0 | no, from line 0 |
| torch_tf | 198, 328 | **0.249** (0.154 to 0.356) | 6 | **11** (6.98 to 15.3) | **44.5** (41.9 to 46) | 504621 | 0 | 6/6 | 0 | no, from line 0 |
| torch_conv | 0, 519 | **0.15** (0.137 to 0.157) | 4 | **17.4** (17.4 to 17.5) | **116** (110 to 128) | 200038 | 0 | 0/4 | 0 | no, from line 0 |

Geometric mean of the medians of 12 real programs: **0.35**, on AMD EPYC 7763 64-Core Processor. 

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| bash_loop | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 437390 |
| bash_loop | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 802094 |
| bash_loop | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 442681 |
| bash_loop | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 828941 |
| np_blas | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 34414 |
| np_blas | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 39170 |
| np_blas_mt | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas_mt | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 1685 |
| np_blas_mt | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas_mt | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 1798 |
| np_sort | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 18456 |
| np_sort | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 49191 |
| np_sort | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 18541 |
| np_sort | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 37688 |
| np_ufunc | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_ufunc | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 49856 |
| np_ufunc | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_ufunc | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 51238 |
| perl_text | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 173547 |
| perl_text | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 350648 |
| perl_text | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 177563 |
| perl_text | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 295364 |
| py_idle | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 379 |
| py_idle | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 379 |
| py_idle | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 379 |
| py_idle | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 379 |
| py_json | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 41014 |
| py_json | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 76672 |
| py_json | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 40648 |
| py_json | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 61634 |
| py_sqlite | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 78810 |
| py_sqlite | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 154693 |
| py_sqlite | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 78979 |
| py_sqlite | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 147472 |
| torch_conv | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_conv | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 4190 |
| torch_conv | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_conv | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 4443 |
| torch_mlp | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_mlp | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 132975 |
| torch_mlp | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_mlp | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 0/1, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/1, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 0/1, first difference at line 0 | 0 |

## Every failure of transplant

- **torch_conv** `snap-1/torch_conv.tar.zst` snap1, from Intel(R) Xeon(R) 6973P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-6`): dead after 0.0 s, 0 good lines; first bad: null; stats null; kernel [];  ["thread 'main' (4144) panicked at src/trace.rs:150:35:"] tool: `"transplant: woke 1 process(es), 4 thread(s) with AVX-512 state in use\n\nthread 'main' (4144) panicked at src/trace.rs:150:35:\nno entry found for key\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n"` stderr: `''`
- **torch_mlp** `snap-5/torch_mlp.tar.zst` snap2, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-6`): dead after 0.25 s, 0 good lines; first bad: null; stats null; kernel [];  ["thread 'main' (4310) panicked at src/trace.rs:150:35:"] tool: `"transplant: woke 1 process(es), 4 thread(s) with AVX-512 state in use\n\nthread 'main' (4310) panicked at src/trace.rs:150:35:\nno entry found for key\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n"` stderr: `''`
- **torch_conv** `snap-8/torch_conv.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-7`): dead after 0.0 s, 0 good lines; first bad: null; stats null; kernel [];  ["thread 'main' (4038) panicked at src/trace.rs:150:35:"] tool: `"transplant: woke 1 process(es), 4 thread(s) with AVX-512 state in use\n\nthread 'main' (4038) panicked at src/trace.rs:150:35:\nno entry found for key\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n"` stderr: `''`

## How the other tools failed (most common last words)

- criu: 3 x ('dead', ('traps: perl[1025084] trap invalid opcode ip:7f8a095a164d sp:7fffe21e9bc8 error:0 in libc.so.6[1a164d,7f8a09428',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1048718] trap invalid opcode ip:7f30fed996c4 sp:7fffeeabb888 error:0 in libc.so.6[1996c4,7f3',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1085138] trap invalid opcode ip:7fb21bf98694 sp:7ffd18cd0988 error:0 in libc.so.6[198694,7fb',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1045175] trap invalid opcode ip:7f15bfda1e84 sp:7ffee4bb9298 error:0 in libc.so.6[1a1e84,7f1',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1187586] trap invalid opcode ip:7fcc4bfa1e84 sp:7ffdedf44bf8 error:0 in libc.so.6[1a1e84,7fc',), 'None', '')
- criu: 2 x ('dead', ('traps: python3.12[1105982] trap invalid opcode ip:7ffa8f7a1e84 sp:7fffaf3c1ad8 error:0 in libc.so.6[1a1e84,7ff',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 453235 | 30.03 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 453322 | 30.03 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 452862 | 30.03 |  |
| bash_loop | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| bash_loop | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 449546 | 30.03 |  |
| bash_loop | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| bash_loop | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 449814 | 30.03 |  |
| bash_loop | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| bash_loop | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 451710 | 30.03 |  |
| np_blas | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_blas | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15002 | 30.03 |  |
| np_blas | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_blas | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15148 | 30.03 |  |
| np_blas | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_blas | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15169 | 30.03 |  |
| np_blas | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_blas | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15058 | 30.03 |  |
| np_blas | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_blas | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15201 | 30.03 |  |
| np_blas | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_blas | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15068 | 30.03 |  |
| np_blas_mt | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.75 | 0.75 |
| np_blas_mt | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 364 | 30.05 |  |
| np_blas_mt | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.75 | 0.75 |
| np_blas_mt | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 368 | 30.05 |  |
| np_blas_mt | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.75 | 0.75 |
| np_blas_mt | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 367 | 30.04 |  |
| np_blas_mt | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.75 | 0.75 |
| np_blas_mt | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 368 | 30.04 |  |
| np_blas_mt | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.75 | 0.75 |
| np_blas_mt | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 368 | 30.04 |  |
| np_blas_mt | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.75 | 0.75 |
| np_blas_mt | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 370 | 30.04 |  |
| np_sort | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_sort | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3085 | 30.03 |  |
| np_sort | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_sort | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2992 | 30.03 |  |
| np_sort | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_sort | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 958 | 30.03 |  |
| np_sort | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_sort | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3107 | 30.03 |  |
| np_sort | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_sort | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3088 | 30.03 |  |
| np_sort | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_sort | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1202 | 30.03 |  |
| np_ufunc | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_ufunc | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 4804 | 30.03 |  |
| np_ufunc | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_ufunc | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 4809 | 30.03 |  |
| np_ufunc | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_ufunc | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 4783 | 30.03 |  |
| np_ufunc | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_ufunc | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 4811 | 30.03 |  |
| np_ufunc | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_ufunc | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 4805 | 30.03 |  |
| np_ufunc | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.5 | 0.5 |
| np_ufunc | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 4722 | 30.03 |  |
| perl_text | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| perl_text | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 173949 | 30.03 |  |
| perl_text | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| perl_text | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 174140 | 30.03 |  |
| perl_text | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| perl_text | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 174498 | 30.03 |  |
| perl_text | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.25 | 0.25 |
| perl_text | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 176779 | 30.03 |  |
| perl_text | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| perl_text | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 175570 | 30.03 |  |
| perl_text | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.25 | 0.25 |
| perl_text | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 175354 | 30.03 |  |
| py_idle | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_idle | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 30.03 |  |
| py_idle | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_idle | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 30.03 |  |
| py_idle | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_idle | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 30.03 |  |
| py_idle | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_idle | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 30.03 |  |
| py_idle | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_idle | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 30.03 |  |
| py_idle | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_idle | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 600 | 30.03 |  |
| py_json | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_json | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 34040 | 30.03 |  |
| py_json | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_json | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 34059 | 30.03 |  |
| py_json | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_json | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 34018 | 30.03 |  |
| py_json | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_json | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 34139 | 30.03 |  |
| py_json | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_json | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 34124 | 30.03 |  |
| py_json | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_json | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 34216 | 30.03 |  |
| py_sqlite | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_sqlite | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 50362 | 30.03 |  |
| py_sqlite | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_sqlite | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 55958 | 30.03 |  |
| py_sqlite | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_sqlite | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 57715 | 30.03 |  |
| py_sqlite | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_sqlite | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 55505 | 30.03 |  |
| py_sqlite | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_sqlite | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 55745 | 30.03 |  |
| py_sqlite | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.25 | 0.25 |
| py_sqlite | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 55738 | 30.03 |  |
| torch_conv | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.25 | 1.25 |
| torch_conv | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 520 | 30.03 |  |
| torch_conv | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.25 | 1.25 |
| torch_conv | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | dead | 0 | 0.0 |  |
| torch_conv | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_conv | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 518 | 30.03 |  |
| torch_conv | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.0 | 1.0 |
| torch_conv | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | dead | 0 | 0.0 |  |
| torch_conv | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.5 | 1.5 |
| torch_conv | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 522 | 30.03 |  |
| torch_conv | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.25 | 1.25 |
| torch_conv | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 521 | 30.03 |  |
| torch_mlp | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.5 | 1.5 |
| torch_mlp | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13355 | 30.03 |  |
| torch_mlp | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.5 | 1.5 |
| torch_mlp | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 13346 | 30.03 |  |
| torch_mlp | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.0 | 1.0 |
| torch_mlp | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | dead | 0 | 0.25 | 0.25 |
| torch_mlp | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.25 | 1.25 |
| torch_mlp | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 83127 | 30.03 |  |
| torch_mlp | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.25 | 1.25 |
| torch_mlp | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 81500 | 30.03 |  |
| torch_mlp | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.25 | 1.25 |
| torch_mlp | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 82286 | 30.03 |  |
| torch_tf | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 450 | 30.05 |  |
| torch_tf | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 451 | 30.05 |  |
| torch_tf | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 458 | 30.05 |  |
| torch_tf | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 203 | 30.05 |  |
| torch_tf | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 206 | 30.06 |  |
| torch_tf | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| torch_tf | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 198 | 30.06 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1275443 | 30.03 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1278911 | 30.03 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1286281 | 30.03 |  |
| bash_loop | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1306161 | 30.03 |  |
| bash_loop | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1322566 | 30.03 |  |
| bash_loop | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1324030 | 30.03 |  |
| np_blas | snap-1 0 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 55008 | 30.03 |  |
| np_blas | snap-1 1 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 54880 | 30.03 |  |
| np_blas | snap-1 2 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 54937 | 30.03 |  |
| np_blas | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 62368 | 30.01 |  |
| np_blas | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 62217 | 30.01 |  |
| np_blas | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 62489 | 30.02 |  |
| np_blas_mt | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 2753 | 30.05 |  |
| np_blas_mt | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 2784 | 30.05 |  |
| np_blas_mt | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 2738 | 30.05 |  |
| np_blas_mt | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 2943 | 30.05 |  |
| np_blas_mt | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 2901 | 30.04 |  |
| np_blas_mt | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 2896 | 30.05 |  |
| np_sort | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 59805 | 30.03 |  |
| np_sort | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 59874 | 30.03 |  |
| np_sort | snap-2 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 59728 | 30.02 |  |
| np_sort | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 63646 | 30.02 |  |
| np_sort | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 59694 | 30.02 |  |
| np_sort | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 58704 | 30.02 |  |
| np_ufunc | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 80368 | 30.02 |  |
| np_ufunc | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 80372 | 30.02 |  |
| np_ufunc | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 80210 | 30.02 |  |
| np_ufunc | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 81059 | 30.03 |  |
| np_ufunc | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 80067 | 30.03 |  |
| np_ufunc | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 80396 | 30.03 |  |
| perl_text | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 465283 | 30.02 |  |
| perl_text | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 464356 | 30.02 |  |
| perl_text | snap-2 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 464450 | 30.02 |  |
| perl_text | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 523905 | 30.03 |  |
| perl_text | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 486515 | 30.03 |  |
| perl_text | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 457015 | 30.03 |  |
| py_idle | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 599 | 30.03 |  |
| py_idle | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 600 | 30.03 |  |
| py_idle | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 600 | 30.03 |  |
| py_idle | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 599 | 30.03 |  |
| py_idle | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 599 | 30.03 |  |
| py_idle | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 599 | 30.03 |  |
| py_json | snap-5 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 97025 | 30.03 |  |
| py_json | snap-5 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 97029 | 30.03 |  |
| py_json | snap-5 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 96557 | 30.02 |  |
| py_json | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 120059 | 30.02 |  |
| py_json | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 120842 | 30.02 |  |
| py_json | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 121144 | 30.02 |  |
| py_sqlite | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 239668 | 30.02 |  |
| py_sqlite | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 236092 | 30.03 |  |
| py_sqlite | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 240318 | 30.03 |  |
| py_sqlite | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 237233 | 30.03 |  |
| py_sqlite | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 236681 | 30.03 |  |
| py_sqlite | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 234626 | 30.03 |  |
| torch_conv | snap-1 0 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 5744 | 30.02 |  |
| torch_conv | snap-1 1 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 5831 | 30.02 |  |
| torch_conv | snap-1 2 | Intel(R) Xeon(R) 6973P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 5661 | 30.03 |  |
| torch_conv | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 6195 | 30.03 |  |
| torch_conv | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 6217 | 30.03 |  |
| torch_conv | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 6083 | 30.03 |  |
| torch_mlp | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 186237 | 30.03 |  |
| torch_mlp | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 184946 | 30.03 |  |
| torch_mlp | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 185286 | 30.03 |  |
| torch_mlp | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 180092 | 30.03 |  |
| torch_mlp | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 183679 | 30.03 |  |
| torch_mlp | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 183518 | 30.03 |  |
| torch_tf | snap-6 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 30.04 |  |
| torch_tf | snap-6 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 30.04 |  |
| torch_tf | snap-6 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 30.04 |  |
| torch_tf | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 3774 | 30.05 |  |
| torch_tf | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 3690 | 30.05 |  |
| torch_tf | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 3514 | 30.05 |  |

</details>

## Not captured, not woken


Machines: AMD EPYC 9V45 96-Core Processor (AVX-512) x3; Intel(R) Xeon(R) 6975P-C (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x2
