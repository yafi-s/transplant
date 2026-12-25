Tool: f8dd06a, src/ as in main at 679d187. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | dravx | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|---|
| bash_loop | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| perl_text | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| py_idle | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| py_json | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| py_sqlite | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| np_blas | 6 | 0 / 0 of 12 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| np_blas_mt | 6 | 2 / 3 of 24 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| np_sort | 6 | 2 / 0 of 12 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| np_ufunc | 6 | 1 / 1 of 12 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| torch_mlp | 6 | 0 / 0 of 24 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| torch_tf | 6 | 0 / 0 of 48 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |
| torch_conv | 6 | 3 / 0 of 24 | **0**/6, 6 dead | **6**/6 | **0**/6, 6 dead | **6**/6 |

## Totals

| | criu | transplant | dravx | control |
|---|---|---|---|---|
| All real programs | 0/72 (0-5 %) | 72/72 (95-100 %) | 0/72 (0-5 %) | 72/72 (95-100 %) |
| Only snapshots whose control was identical | 0/72 (0-5 %) | 72/72 (95-100 %) | 0/72 (0-5 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/8 (0-32 %) | 8/8 (68-100 %) | 0/8 (0-32 %) | |
| Constructed programs | - | - | - | - |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| bash_loop | 213424, 215380 | **0.618** (0.611 to 0.635) | 6 | **14,313** (14,202 to 14,483) | **23,144** (22,822 to 23,301) | 11 | 0 | 0/6 | 0 | yes |
| perl_text | 84644, 85730 | **0.636** (0.623 to 0.65) | 6 | **5,698** (5,619 to 5,798) | **8,973** (8,849 to 9,075) | 1 | 0 | 0/6 | 0 | yes |
| py_idle | 300, 300 | **0.987** (0.987 to 0.997) | 6 | **19.8** (19.8 to 20) | **20.1** (20.1 to 20.1) | 1 | 0 | 0/6 | 0 | yes |
| py_json | 16365, 16682 | **0.515** (0.506 to 0.517) | 6 | **1,110** (1,090 to 1,121) | **2,158** (2,148 to 2,176) | 7 | 0 | 0/6 | 0 | yes |
| py_sqlite | 25343, 26986 | **0.431** (0.418 to 0.442) | 6 | **1,850** (1,792 to 1,874) | **4,280** (4,241 to 4,330) | 4 | 0 | 0/6 | 0 | yes |
| np_blas | 7701, 7734 | **0.401** (0.4 to 0.403) | 6 | **517** (514 to 517) | **1,286** (1,281 to 1,292) | 11 | 0 | 0/6 | 0 | no, from line 0 |
| np_blas_mt | 216, 217 | **0.237** (0.234 to 0.239) | 6 | **14.6** (14.4 to 14.8) | **61.9** (60.9 to 62.4) | 18 | 0 | 2/6 | 0 | no, from line 0 |
| np_sort | 2254, 2267 | **0.158** (0.157 to 0.159) | 6 | **154** (153 to 155) | **975** (970 to 977) | 64 | 0 | 6/6 | 0 | yes |
| np_ufunc | 3703, 3713 | **0.196** (0.195 to 0.2) | 6 | **248** (247 to 251) | **1,266** (1,256 to 1,272) | 23 | 0 | 6/6 | 0 | no, from line 0 |
| torch_mlp | 9381, 24247 | **0.527** (0.206 to 0.904) | 6 | **1,617** (639 to 2,801) | **3,085** (3,060 to 3,101) | 22 | 0 | 3/6 | 0 | no, from line 0 |
| torch_tf | 176, 388 | **0.617** (0.297 to 1.01) | 6 | **26.4** (12.4 to 42.8) | **42.1** (41.7 to 45.8) | 121 | 0 | 6/6 | 0 | no, from line 0 |
| torch_conv | 444, 446 | **0.262** (0.247 to 0.275) | 6 | **30.2** (30 to 30.2) | **115** (110 to 122) | 18 | 0 | 2/6 | 0 | no, from line 0 |

Geometric mean of the medians of 12 real programs: **0.41**, on AMD EPYC 7763 64-Core Processor. 

### Cold start

Seconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. "Woken again": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).

| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |
|---|---:|---:|---:|---:|---:|---:|---:|
| bash_loop | 6 | **0.055** (0.054 to 0.057) | - | **0.005** (0.005 to 0.005) | **0.055** (0.054 to 0.057) | - | **0.005** (0.005 to 0.005) |
| perl_text | 6 | **0.054** (0.054 to 0.056) | - | **0.005** (0.005 to 0.005) | **0.054** (0.054 to 0.056) | - | **0.005** (0.005 to 0.005) |
| py_idle | 6 | **0.054** (0.054 to 0.055) | - | **0.015** (0.015 to 0.015) | **0.054** (0.054 to 0.055) | - | **0.015** (0.015 to 0.015) |
| py_json | 6 | **0.054** (0.054 to 0.056) | - | **0.02** (0.02 to 0.02) | **0.054** (0.054 to 0.056) | - | **0.02** (0.02 to 0.02) |
| py_sqlite | 6 | **0.054** (0.054 to 0.056) | - | **0.02** (0.02 to 0.02) | **0.056** (0.054 to 4.4) | - | **0.02** (0.02 to 0.02) |
| np_blas | 6 | **0.055** (0.054 to 0.081) | - | **0.082** (0.081 to 0.083) | **0.055** (0.054 to 0.081) | - | **0.082** (0.081 to 0.083) |
| np_blas_mt | 6 | **0.136** (0.065 to 0.187) | - | **0.128** (0.128 to 0.129) | **0.14** (0.122 to 0.187) | - | **0.128** (0.128 to 0.129) |
| np_sort | 6 | **0.343** (0.208 to 0.349) | - | **0.076** (0.076 to 0.086) | **0.347** (0.34 to 0.351) | - | **0.076** (0.076 to 0.086) |
| np_ufunc | 6 | **0.055** (0.055 to 0.085) | - | **0.076** (0.076 to 0.082) | **0.055** (0.055 to 0.085) | - | **0.076** (0.076 to 0.082) |
| torch_mlp | 6 | **0.144** (0.122 to 0.316) | - | **1.08** (1.07 to 1.09) | **0.229** (0.122 to 0.342) | - | **1.08** (1.07 to 1.09) |
| torch_tf | 6 | **0.396** (0.323 to 0.913) | - | **4.08** (4.05 to 4.11) | **0.655** (0.341 to 0.973) | - | **4.08** (4.05 to 4.11) |
| torch_conv | 6 | **0.344** (0.106 to 0.375) | - | **1.11** (1.1 to 1.13) | **0.361** (0.308 to 0.388) | - | **1.11** (1.1 to 1.13) |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| bash_loop | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 366984 |
| bash_loop | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 774000 |
| bash_loop | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 365630 |
| bash_loop | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 440506 |
| np_blas | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 24411 |
| np_blas | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | 1/1 | 29381 |
| np_blas_mt | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas_mt | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 1729 |
| np_blas_mt | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas_mt | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 955 |
| np_sort | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 15464 |
| np_sort | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 31025 |
| np_sort | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 15432 |
| np_sort | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 8560 |
| np_ufunc | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_ufunc | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 66220 |
| np_ufunc | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_ufunc | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 37693 |
| perl_text | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 147395 |
| perl_text | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 262535 |
| perl_text | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 148823 |
| perl_text | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 206848 |
| py_idle | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 320 |
| py_idle | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 1/1 | 320 |
| py_idle | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 320 |
| py_idle | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 320 |
| py_json | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 34319 |
| py_json | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 1/1 | 53226 |
| py_json | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 34315 |
| py_json | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 45496 |
| py_sqlite | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 69444 |
| py_sqlite | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 139444 |
| py_sqlite | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 69140 |
| py_sqlite | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 80308 |
| torch_conv | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_conv | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 2623 |
| torch_conv | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_conv | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | 1/1 | 3133 |
| torch_mlp | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_mlp | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 0/1, first difference at line 0 | 0 |
| torch_mlp | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_mlp | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 0/1, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 1007 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | 1/1 | 1467 |

## Every failure of transplant


## How the other tools failed (most common last words)

- criu: 3 x ('dead', ('traps: perl[1025084] trap invalid opcode ip:7f8a095a164d sp:7fffe21e9bc8 error:0 in libc.so.6[7f8a09428000+189',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1048718] trap invalid opcode ip:7f30fed996c4 sp:7fffeeabb888 error:0 in libc.so.6[7f30fec280',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1085138] trap invalid opcode ip:7fb21bf98694 sp:7ffd18cd0988 error:0 in libc.so.6[7fb21be280',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1045175] trap invalid opcode ip:7f15bfda1e84 sp:7ffee4bb9298 error:0 in libc.so.6[7f15bfc280',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1187586] trap invalid opcode ip:7fcc4bfa1e84 sp:7ffdedf44bf8 error:0 in libc.so.6[7fcc4be280',), 'None', '')
- criu: 2 x ('dead', ('traps: python3.12[1105982] trap invalid opcode ip:7ffa8f7a1e84 sp:7fffaf3c1ad8 error:0 in libc.so.6[7ffa8f6280',), 'None', '')
- dravx: 20 x ('dead', (), '[1]', 'e a valid DynamoRIO root\nWARNING: overriding existing registration\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions')
- dravx: 9 x ('dead', (), '[1]', 'rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions')
- dravx: 1 x ('dead', ('traps: bash[1001799] trap int3 ip:563bb5fb2060 sp:7ffc0a644c58 error:0 in bash[563bb5f5b000+ef000]',), '[1]', 'rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions')
- dravx: 1 x ('dead', ('traps: bash[1001799] trap int3 ip:563bb5f9a060 sp:7ffc0a644998 error:0 in bash[563bb5f5b000+ef000]',), '[1]', 'e a valid DynamoRIO root\nWARNING: overriding existing registration\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions')
- dravx: 1 x ('dead', ('traps: bash[1001799] trap int3 ip:563bb5f76060 sp:7ffc0a645308 error:0 in bash[563bb5f5b000+ef000]',), '[1]', 'e a valid DynamoRIO root\nWARNING: overriding existing registration\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions')
- dravx: 1 x ('dead', ('traps: python3.12[1105982] trap int3 ip:1049060 sp:7fffaf3c1a70 error:0 in python3.12[e00000+666000]',), '[1]', 'rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions')

## Self-test of the other tools on these machines

- 1 x {"method": "dravx", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": " 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007f73c2c90080 0x00007f7602bfc0c0\n0x00007f7602bfc0c0 0x2a337357ae2cc59b>\n"}
- 2 x {"method": "transplant", "test": "starts regs", "alive": true, "first_line": "0 d472fc4504171c1b", "line_100": "100 bd2b9202d33f9f49", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 2 x {"method": "no tool", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": ""}
- 1 x {"method": "dravx", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": "nopnop", "line_100": null, "attach_exit": null, "tool_mapped": null, "output": true, "said": "api -stack_size 56K -signal_stack_size 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007f49b2298080 0x0000000000000000>\n"}
- 2 x {"method": "transplant", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": true, "first_line": "0 a2642ab9a8131c17", "line_100": "100 b909884215d8c5c6", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 2 x {"method": "no tool", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": ""}
- 2 x {"method": "dravx", "test": "starts bash", "alive": true, "first_line": "0 bseed0x", "line_100": "100 bbbbbbabbbbbbbbbbbbbbbbabbbbbbbbbbbbbbbbb58797x", "attach_exit": null, "tool_mapped": null, "output": true, "said": "se/libdynamorio.so: is this an incomplete installation?\nWARNING: cannot find /opt/rivals/dravx/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\n"}
- 2 x {"method": "transplant", "test": "starts bash", "alive": true, "first_line": "0 bseed0x", "line_100": "100 bbbbbbabbbbbbbbbbbbbbbbabbbbbbbbbbbbbbbbb58797x", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 2 x {"method": "no tool", "test": "starts bash", "alive": true, "first_line": "0 bseed0x", "line_100": "100 bbbbbbabbbbbbbbbbbbbbbbabbbbbbbbbbbbbbbbb58797x", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 2 x {"method": "dravx", "test": "attaches to bash, running", "alive": true, "first_line": null, "line_100": null, "attach_exit": [null], "tool_mapped": ["/opt/rivals/dravx/lib64/release/libdynamorio.so"], "output": true, "said": "t find /opt/rivals/dravx/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nINFO: waiting forever for app to exit...\n"}
- 2 x {"method": "dravx", "test": "attaches to bash, stopped", "alive": false, "first_line": null, "line_100": null, "attach_exit": [1], "tool_mapped": [], "output": false, "said": "/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions\n"}
- 1 x {"method": "dravx", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": " 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007ff569e90080 0x00007ff7a9dfc0c0\n0x00007ff7a9dfc0c0 0x2a337357ae2cc59b>\n"}
- 1 x {"method": "dravx", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": "nopnop", "line_100": null, "attach_exit": null, "tool_mapped": null, "output": true, "said": "api -stack_size 56K -signal_stack_size 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007fd63d85d080 0x0000000000000000>\n"}

## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 216553 | 15.02 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 217218 | 15.02 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 216199 | 15.02 |  |
| bash_loop | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 214562 | 15.02 |  |
| bash_loop | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 214151 | 15.0 |  |
| bash_loop | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 213424 | 15.02 |  |
| np_blas | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7745 | 15.0 |  |
| np_blas | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7734 | 15.0 |  |
| np_blas | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7733 | 15.0 |  |
| np_blas | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7736 | 15.0 |  |
| np_blas | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7701 | 15.0 |  |
| np_blas | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7710 | 15.0 |  |
| np_blas_mt | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas_mt | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 217 | 15.0 |  |
| np_blas_mt | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas_mt | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 217 | 15.0 |  |
| np_blas_mt | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas_mt | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 217 | 15.0 |  |
| np_blas_mt | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas_mt | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 216 | 15.0 |  |
| np_blas_mt | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas_mt | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 217 | 15.0 |  |
| np_blas_mt | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas_mt | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas_mt | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 219 | 15.01 |  |
| np_sort | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_sort | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2281 | 15.0 |  |
| np_sort | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_sort | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2268 | 15.0 |  |
| np_sort | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_sort | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2254 | 15.0 |  |
| np_sort | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_sort | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2289 | 15.0 |  |
| np_sort | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_sort | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2266 | 15.0 |  |
| np_sort | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_sort | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_sort | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2264 | 15.0 |  |
| np_ufunc | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_ufunc | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3704 | 15.0 |  |
| np_ufunc | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_ufunc | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3746 | 15.01 |  |
| np_ufunc | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_ufunc | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3719 | 15.0 |  |
| np_ufunc | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_ufunc | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3751 | 15.0 |  |
| np_ufunc | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_ufunc | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3707 | 15.0 |  |
| np_ufunc | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_ufunc | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_ufunc | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3703 | 15.0 |  |
| perl_text | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| perl_text | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 84949 | 15.01 |  |
| perl_text | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| perl_text | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 84946 | 15.0 |  |
| perl_text | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| perl_text | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 84644 | 15.01 |  |
| perl_text | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| perl_text | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| perl_text | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 88019 | 15.0 |  |
| perl_text | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| perl_text | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| perl_text | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 87054 | 15.01 |  |
| perl_text | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 1 | 0.0 |  |
| perl_text | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| perl_text | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 86511 | 15.01 |  |
| py_idle | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 300 | 15.0 |  |
| py_idle | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 300 | 15.0 |  |
| py_idle | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 300 | 15.0 |  |
| py_idle | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.03 | 0.03 |
| py_idle | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 300 | 15.0 |  |
| py_idle | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.02 | 0.02 |
| py_idle | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 300 | 15.0 |  |
| py_idle | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| py_idle | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 300 | 15.0 |  |
| py_json | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_json | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 16798 | 15.0 |  |
| py_json | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_json | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 16698 | 15.0 |  |
| py_json | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_json | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 16665 | 15.0 |  |
| py_json | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_json | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 16365 | 15.0 |  |
| py_json | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_json | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 16539 | 15.0 |  |
| py_json | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_json | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_json | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 16704 | 15.0 |  |
| py_sqlite | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_sqlite | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 25343 | 15.0 |  |
| py_sqlite | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_sqlite | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 26146 | 15.0 |  |
| py_sqlite | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_sqlite | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 27826 | 15.0 |  |
| py_sqlite | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_sqlite | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 27825 | 15.0 |  |
| py_sqlite | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_sqlite | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 27844 | 15.0 |  |
| py_sqlite | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_sqlite | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_sqlite | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 25737 | 15.0 |  |
| torch_conv | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_conv | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 447 | 15.0 |  |
| torch_conv | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_conv | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 449 | 15.0 |  |
| torch_conv | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_conv | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 444 | 15.0 |  |
| torch_conv | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_conv | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 447 | 15.0 |  |
| torch_conv | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_conv | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 446 | 15.0 |  |
| torch_conv | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_conv | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 446 | 15.0 |  |
| torch_mlp | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_mlp | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 9450 | 15.0 |  |
| torch_mlp | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_mlp | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 9495 | 15.0 |  |
| torch_mlp | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_mlp | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 9381 | 15.0 |  |
| torch_mlp | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_mlp | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 38999 | 15.0 |  |
| torch_mlp | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_mlp | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 41400 | 15.0 |  |
| torch_mlp | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_mlp | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_mlp | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 41897 | 15.0 |  |
| torch_tf | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_tf | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 597 | 15.0 |  |
| torch_tf | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.02 | 0.02 |
| torch_tf | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 627 | 15.0 |  |
| torch_tf | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_tf | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 617 | 15.0 |  |
| torch_tf | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_tf | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 176 | 15.0 |  |
| torch_tf | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| torch_tf | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 178 | 15.0 |  |
| torch_tf | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.02 | 0.02 |
| torch_tf | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 179 | 15.0 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 748614 | 15.02 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 744154 | 15.01 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 745057 | 15.02 |  |
| bash_loop | snap-2 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 414105 | 15.02 |  |
| bash_loop | snap-2 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 414909 | 15.01 |  |
| bash_loop | snap-2 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 412791 | 15.02 |  |
| np_blas | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 23153 | 15.0 |  |
| np_blas | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 22884 | 15.0 |  |
| np_blas | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 23052 | 15.0 |  |
| np_blas | snap-8 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 27072 | 15.0 |  |
| np_blas | snap-8 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 27510 | 15.0 |  |
| np_blas | snap-8 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 27648 | 15.0 |  |
| np_blas_mt | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1671 | 15.0 |  |
| np_blas_mt | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1678 | 15.0 |  |
| np_blas_mt | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1625 | 15.0 |  |
| np_blas_mt | snap-2 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 869 | 15.0 |  |
| np_blas_mt | snap-2 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 952 | 15.0 |  |
| np_blas_mt | snap-2 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 953 | 15.0 |  |
| np_sort | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 7990 | 15.0 |  |
| np_sort | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 7973 | 15.0 |  |
| np_sort | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 7961 | 15.0 |  |
| np_sort | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 29397 | 15.0 |  |
| np_sort | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 30061 | 15.0 |  |
| np_sort | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 30233 | 15.0 |  |
| np_ufunc | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 62426 | 15.0 |  |
| np_ufunc | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 62288 | 15.0 |  |
| np_ufunc | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 62265 | 15.0 |  |
| np_ufunc | snap-5 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 35622 | 15.0 |  |
| np_ufunc | snap-5 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 35782 | 15.0 |  |
| np_ufunc | snap-5 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 35321 | 15.0 |  |
| perl_text | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 187817 | 15.0 |  |
| perl_text | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 187055 | 15.0 |  |
| perl_text | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 187004 | 15.01 |  |
| perl_text | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 231706 | 15.01 |  |
| perl_text | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 238325 | 15.0 |  |
| perl_text | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 238005 | 15.0 |  |
| py_idle | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 300 | 15.0 |  |
| py_idle | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 300 | 15.0 |  |
| py_idle | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 300 | 15.0 |  |
| py_idle | snap-5 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 299 | 15.0 |  |
| py_idle | snap-5 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 300 | 15.0 |  |
| py_idle | snap-5 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 300 | 15.0 |  |
| py_json | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 42275 | 15.0 |  |
| py_json | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 42206 | 15.0 |  |
| py_json | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 42375 | 15.0 |  |
| py_json | snap-6 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 49829 | 15.0 |  |
| py_json | snap-6 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 49230 | 15.0 |  |
| py_json | snap-6 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 49047 | 15.0 |  |
| py_sqlite | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 126424 | 15.0 |  |
| py_sqlite | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 127501 | 15.0 |  |
| py_sqlite | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 129732 | 15.0 |  |
| py_sqlite | snap-8 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 73834 | 15.0 |  |
| py_sqlite | snap-8 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 74289 | 15.0 |  |
| py_sqlite | snap-8 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 74187 | 15.0 |  |
| torch_conv | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 2084 | 15.0 |  |
| torch_conv | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 2053 | 15.0 |  |
| torch_conv | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 2050 | 15.0 |  |
| torch_conv | snap-8 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 2560 | 15.0 |  |
| torch_conv | snap-8 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 2541 | 15.0 |  |
| torch_conv | snap-8 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 2739 | 15.0 |  |
| torch_mlp | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 104450 | 15.0 |  |
| torch_mlp | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 105178 | 15.0 |  |
| torch_mlp | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 103250 | 15.0 |  |
| torch_mlp | snap-6 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 50449 | 15.01 |  |
| torch_mlp | snap-6 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 51752 | 15.01 |  |
| torch_mlp | snap-6 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 51694 | 15.0 |  |
| torch_tf | snap-6 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 801 | 15.0 |  |
| torch_tf | snap-6 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 770 | 15.0 |  |
| torch_tf | snap-6 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 774 | 15.0 |  |
| torch_tf | snap-8 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1206 | 15.01 |  |
| torch_tf | snap-8 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1245 | 15.0 |  |
| torch_tf | snap-8 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1218 | 15.0 |  |

</details>

## Not captured, not woken


Machines: AMD EPYC 9V45 96-Core Processor (AVX-512) x1; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x1; AMD EPYC 9V74 80-Core Processor (AVX-512) x1; Intel(R) Xeon(R) 6973P-C (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x2
