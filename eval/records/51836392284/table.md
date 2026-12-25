Tool: de3feb8, src/ as in main at de3feb8. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | transplant+cached | transplant+third | transplant@de3feb8e4961 | transplant@de3feb8e4961+cached | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|---|---|---|---|
| bash_loop | 6 | 1 / 1 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 | **2**/2 | **6**/6 | **6**/6 | **6**/6 |
| perl_text | 6 | 0 / 0 of 6 | - | - | - | - | - | - | - |
| py_idle | 6 | 0 / 0 of 6 | - | - | - | - | - | - | - |
| py_json | 6 | 0 / 0 of 6 | - | - | - | - | - | - | - |
| py_sqlite | 6 | 0 / 0 of 6 | - | - | - | - | - | - | - |
| np_blas | 6 | 3 / 0 of 12 | - | - | - | - | - | - | - |
| np_blas_mt | 6 | 4 / 1 of 24 | - | - | - | - | - | - | - |
| np_sort | 6 | 2 / 1 of 12 | - | - | - | - | - | - | - |
| np_ufunc | 6 | 1 / 1 of 12 | - | - | - | - | - | - | - |
| torch_mlp | 6 | 0 / 1 of 24 | - | - | - | - | - | - | - |
| torch_tf | 6 | 0 / 0 of 48 | **0**/6, 5 dead, 1 restore failed | **6**/6 | **6**/6 | **2**/2 | **6**/6 | **6**/6 | **6**/6 |
| torch_conv | 6 | 3 / 0 of 24 | - | - | - | - | - | - | - |
| node_json | 6 | 1 / 0 of 42 | - | - | - | - | - | - | - |
| java | 6 | 0 / 0 of 78 | - | - | - | - | - | - | - |
| redis | 6 | 0 / 0 of 36 | - | - | - | - | - | - | - |
| sqlite_cli | 6 | 0 / 0 of 18 | - | - | - | - | - | - | - |
| gzip | 6 | 0 / 0 of 24 | **0**/6, 6 dead | **6**/6 | **6**/6 | **2**/2 | **6**/6 | **6**/6 | **6**/6 |
| zstd | 6 | 0 / 0 of 36 | - | - | - | - | - | - | - |
| xz | 6 | 0 / 0 of 36 | - | - | - | - | - | - | - |
| openssl | 6 | 3 / 0 of 6 | - | - | - | - | - | - | - |
| x264 | 6 | 2 / 0 of 54 | - | - | - | - | - | - | - |
| x265 | 6 | 3 / 1 of 72 | - | - | - | - | - | - | - |
| ffmpeg_av1 | 6 | 0 / 1 of 84 | - | - | - | - | - | - | - |
| llama | 4 | 2 / 0 of 8 | - | - | - | - | - | - | - |
| llama_avx512 | 6 | 3 / 5 of 12 | - | - | - | - | - | - | - |
| go_hash | 6 | 0 / 0 of 39 | - | - | - | - | - | - | - |
| regs (constructed) | 6 | 0 / 6 of 6 | - | - | - | - | - | - | - |
| regs_vex (constructed) | 6 | 0 / 6 of 6 | - | - | - | - | - | - | - |
| in_handler (constructed) | 6 | 0 / 6 of 6 | - | - | - | - | - | - | - |
| throw (constructed) | 6 | 1 / 0 of 8 | - | - | - | - | - | - | - |

## Totals

| | criu | transplant | transplant+cached | transplant+third | transplant@de3feb8e4961 | transplant@de3feb8e4961+cached | control |
|---|---|---|---|---|---|---|---|
| All real programs | 0/18 (0-18 %) | 18/18 (82-100 %) | 18/18 (82-100 %) | 6/6 (61-100 %) | 18/18 (82-100 %) | 18/18 (82-100 %) | 18/18 (82-100 %) |
| Only snapshots whose control was identical | 0/18 (0-18 %) | 18/18 (82-100 %) | 18/18 (82-100 %) | 6/6 (61-100 %) | 18/18 (82-100 %) | 18/18 (82-100 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/2 (0-66 %) | 2/2 (34-100 %) | 2/2 (34-100 %) | - | 2/2 (34-100 %) | 2/2 (34-100 %) | |
| Constructed programs | - | - | - | - | - | - | - |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| bash_loop | 678412, 684005 | **0.978** (0.966 to 0.999) | 6 | **22,798** (22,695 to 22,890) | **23,360** (22,782 to 23,519) | 0 | 0 | 0/6 | 0 | yes |
| torch_tf | 736, 1030 | **0.751** (0.56 to 1.07) | 6 | **34.8** (25.8 to 46.3) | **45.3** (42.4 to 48.1) | 112 | 0 | 6/6 | 0 | no, from line 0 |
| gzip | 6879, 6886 | **1** (0.995 to 1.01) | 6 | **231** (230 to 232) | **230** (229 to 232) | 0 | 0 | 0/6 | 0 | yes |

Geometric mean of the medians of 3 real programs: **0.90**, on AMD EPYC 7763 64-Core Processor. 

### Second wakes

The same snapshot again, with the translations of the first wake beside it.

| Program | Wakes | Outcome | Lines checked (fewest) | Traps, first wake | Traps, second wake | Speed, second divided by first |
|---|---:|---|---:|---:|---:|---:|
| bash_loop | 6 | **6**/6 | 682043 | **0** (0 to 0) | **0** (0 to 0) | **1** (0.997 to 1) |
| torch_tf | 6 | **6**/6 | 775 | **112** (80 to 185) | **0** (0 to 0) | **1.01** (0.993 to 1.05) |
| gzip | 6 | **6**/6 | 6853 | **0** (0 to 0) | **0** (0 to 0) | **0.998** (0.993 to 1) |

### Cold start

Seconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. "Woken again": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).

| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |
|---|---:|---:|---:|---:|---:|---:|---:|
| bash_loop | 6 | **0.0635** (0.061 to 0.073) | **0.062** (0.061 to 0.067) | **0.002** (0.002 to 0.003) | **0.0635** (0.061 to 0.073) | **0.062** (0.061 to 0.067) | **0.002** (0.002 to 0.003) |
| torch_tf | 6 | **0.555** (0.454 to 1.13) | **0.297** (0.25 to 0.359) | **4.03** (4 to 4.1) | **0.77** (0.454 to 1.16) | **0.297** (0.25 to 0.359) | **4.03** (4 to 4.1) |
| gzip | 6 | **0.154** (0.145 to 0.177) | **0.148** (0.141 to 0.154) | **0.067** (0.067 to 0.067) | **0.154** (0.145 to 0.177) | **0.148** (0.141 to 0.154) | **0.067** (0.067 to 0.067) |

## Builds compared, same snapshots

| Program | Snapshot | transplant | transplant@de3feb8e4961 | transplant@de3feb8e4961+cached |
|---|---|---|---|---|
| bash_loop | snap-1 snap0 | **1**/1 | **1**/1 | **1**/1 |
| bash_loop | snap-1 snap1 | **1**/1 | **1**/1 | **1**/1 |
| bash_loop | snap-1 snap2 | **1**/1 | **1**/1 | **1**/1 |
| bash_loop | snap-10 snap0 | **1**/1 | **1**/1 | **1**/1 |
| bash_loop | snap-10 snap1 | **1**/1 | **1**/1 | **1**/1 |
| bash_loop | snap-10 snap2 | **1**/1 | **1**/1 | **1**/1 |
| gzip | snap-10 snap0 | **1**/1 | **1**/1 | **1**/1 |
| gzip | snap-10 snap1 | **1**/1 | **1**/1 | **1**/1 |
| gzip | snap-10 snap2 | **1**/1 | **1**/1 | **1**/1 |
| gzip | snap-8 snap0 | **1**/1 | **1**/1 | **1**/1 |
| gzip | snap-8 snap1 | **1**/1 | **1**/1 | **1**/1 |
| gzip | snap-8 snap2 | **1**/1 | **1**/1 | **1**/1 |
| torch_tf | snap-10 snap0 | **1**/1 | **1**/1 | **1**/1 |
| torch_tf | snap-10 snap1 | **1**/1 | **1**/1 | **1**/1 |
| torch_tf | snap-10 snap2 | **1**/1 | **1**/1 | **1**/1 |
| torch_tf | snap-11 snap0 | **1**/1 | **1**/1 | **1**/1 |
| torch_tf | snap-11 snap1 | **1**/1 | **1**/1 | **1**/1 |
| torch_tf | snap-11 snap2 | **1**/1 | **1**/1 | **1**/1 |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| bash_loop | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 364129 |
| bash_loop | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 498101 |
| bash_loop | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 373961 |
| bash_loop | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | 1/1 | 619847 |
| gzip | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 3659 |
| gzip | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 4833 |
| gzip | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 3664 |
| gzip | Intel(R) Xeon(R) 6973P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 3111 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 1109 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 0/1, first difference at line 0 | 0 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| bash_loop | Intel | AMD, no AVX-512 | 6 | **0** (0 to 0) | **0** (0 to 0) | **6.5** (6 to 7) | - | 0 |
| gzip | Intel | AMD, no AVX-512 | 6 | **78** (78 to 78) | **0** (0 to 0) | **43** (42 to 43) | - | 0 |
| torch_tf | Intel | AMD, no AVX-512 | 6 | **946** (946 to 946) | **0** (0 to 0) | **184** (181 to 199) | - | 0 |

## Failures of transplant (first and second wakes, third ones): none



## Failures of the older version that is woken for comparison: none



## Failures of the control with the software model outside the program (`transplant+trap`): none



## Failures of the software-only control (`transplant+soft`), which is not the normal mode: none



## Failures of plain CRIU between machines that both have AVX-512: none



## How the other tools failed (most common last words)

- criu: 3 x ('dead', ('traps: python3.12[1324008] trap invalid opcode ip:7f0258da164d sp:7fffac654b88 error:0 in libc.so.6[1a164d,7f0',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1322295] trap invalid opcode ip:7f9fb0da164d sp:7fff8fb4e768 error:0 in libc.so.6[1a164d,7f9',), 'None', '')
- criu: 2 x ('dead', ('traps: bash[1001190] trap invalid opcode ip:7f343359bc46 sp:7ffe099863e8 error:0 in libc.so.6[19bc46,7f3433428',), 'None', '')
- criu: 1 x ('dead', ('traps: bash[1000737] trap invalid opcode ip:7f49d899b044 sp:7ffd2cdae618 error:0 in libc.so.6[19b044,7f49d8828',), 'None', '')
- criu: 1 x ('dead', ('traps: bash[1000737] trap invalid opcode ip:7f49d899bc62 sp:7ffd2cdae8e8 error:0 in libc.so.6[19bc62,7f49d8828',), 'None', '')
- criu: 1 x ('dead', ('traps: bash[1000737] trap invalid opcode ip:7f49d899b436 sp:7ffd2cdae5f8 error:0 in libc.so.6[19b436,7f49d8828',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 679328 | 30.03 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 682043 | 30.03 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 682885 | 30.03 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 226897 | 10.02 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 227226 | 10.02 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 678412 | 30.04 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 682046 | 30.07 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 226492 | 10.02 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 227238 | 10.02 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 685593 | 30.04 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 684094 | 30.04 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 225640 | 10.02 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 225101 | 10.02 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 684172 | 30.03 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 685482 | 30.03 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 682597 | 30.04 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 226983 | 10.02 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 227654 | 10.02 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 687310 | 30.04 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 685106 | 30.04 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 227623 | 10.0 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 226929 | 10.0 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.02 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 683838 | 30.04 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 684571 | 30.04 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 229076 | 10.03 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 226332 | 10.03 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6889 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6884 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 6900 | 30.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 2286 | 10.0 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 2286 | 10.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6904 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6889 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 2275 | 10.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 2291 | 10.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 6879 | 30.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6895 | 30.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 2281 | 10.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 2276 | 10.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 6889 | 30.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6915 | 30.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 6920 | 30.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 2286 | 10.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 2275 | 10.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 6883 | 30.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6853 | 30.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 2265 | 10.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 2276 | 10.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 6879 | 30.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 6905 | 30.01 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 2286 | 10.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 2276 | 10.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1301 | 30.01 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1358 | 30.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 1360 | 30.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 411 | 10.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 458 | 10.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1318 | 30.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1316 | 30.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 446 | 10.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 457 | 10.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 1353 | 30.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 1383 | 30.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 439 | 10.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 451 | 10.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 736 | 30.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 783 | 30.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+third | identical | 781 | 30.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 233 | 10.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 255 | 10.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 755 | 30.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 782 | 30.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 235 | 10.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 258 | 10.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 759 | 30.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 775 | 30.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961 | identical | 227 | 10.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant@de3feb8e4961+cached | identical | 258 | 10.0 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1113200 | 30.04 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1139722 | 30.04 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1133592 | 30.04 |  |
| bash_loop | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 925869 | 30.03 |  |
| bash_loop | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 922656 | 30.03 |  |
| bash_loop | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 916968 | 30.04 |  |
| gzip | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 9102 | 30.0 |  |
| gzip | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 9127 | 30.0 |  |
| gzip | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 9097 | 30.0 |  |
| gzip | snap-8 0 | Intel(R) Xeon(R) 6973P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5838 | 30.0 |  |
| gzip | snap-8 1 | Intel(R) Xeon(R) 6973P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5851 | 30.0 |  |
| gzip | snap-8 2 | Intel(R) Xeon(R) 6973P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 5851 | 30.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1981 | 30.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1845 | 30.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1910 | 30.0 |  |
| torch_tf | snap-11 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1964 | 30.0 |  |
| torch_tf | snap-11 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1943 | 30.0 |  |
| torch_tf | snap-11 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1968 | 30.0 |  |

</details>

## Not captured, not woken

- {"prog": "llama", "exit_code": -4, "original_alive_at_end": false, "truth_lines": 73, "snapshots": 1, "err": "..\nllama_context: non-unified KV cache requires ggml_set_rows() - forcing unified KV cache\nllama_context: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n"}
- {"prog": "llama", "snap": 1, "pid": 1460943, "ok": false, "after_start": 12.61, "random_wait": 3.324, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1460943: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}
- {"prog": "llama", "snap": 2, "pid": 1460943, "ok": false, "after_start": 13.75, "random_wait": 1.073, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1460943: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}

Machines: AMD EPYC 9V74 80-Core Processor (AVX-512) x2; AMD EPYC 9V45 96-Core Processor (AVX-512) x2; Intel(R) Xeon(R) 6973P-C (AVX-512) x1; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x4
