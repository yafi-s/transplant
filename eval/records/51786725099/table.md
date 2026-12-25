Tool: 1ca9731, src/ as in main at f622d90; 3a82c9e. Woken on: AMD EPYC 7763 64-Core Processor, AMD EPYC 9V74 80-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | transplant+cached | transplant+trap | transplant+soft | dravx | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|---|---|---|---|
| bash_loop | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 | **2**/2 | **2**/2 | **0**/6, 6 dead | **6**/6 |
| perl_text | 6 | 0 / 0 of 6 | - | - | - | - | - | - | - |
| py_idle | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 | **2**/2 | **2**/2 | **0**/6, 6 dead | **6**/6 |
| py_json | 6 | 0 / 0 of 6 | - | - | - | - | - | - | - |
| py_sqlite | 6 | 0 / 0 of 6 | - | - | - | - | - | - | - |
| np_blas | 6 | 0 / 0 of 12 | **0**/6, 6 dead | **6**/6 | **6**/6 | **2**/2 | **2**/2 | **0**/6, 6 dead | **6**/6 |
| np_blas_mt | 6 | 2 / 3 of 24 | - | - | - | - | - | - | - |
| np_sort | 6 | 2 / 0 of 12 | - | - | - | - | - | - | - |
| np_ufunc | 6 | 1 / 1 of 12 | - | - | - | - | - | - | - |
| torch_mlp | 6 | 0 / 0 of 24 | - | - | - | - | - | - | - |
| torch_tf | 6 | 0 / 0 of 48 | - | - | - | - | - | - | - |
| torch_conv | 6 | 3 / 0 of 24 | - | - | - | - | - | - | - |

## Totals

| | criu | transplant | transplant+cached | transplant+trap | transplant+soft | dravx | control |
|---|---|---|---|---|---|---|---|
| All real programs | 0/18 (0-18 %) | 18/18 (82-100 %) | 18/18 (82-100 %) | 6/6 (61-100 %) | 6/6 (61-100 %) | 0/18 (0-18 %) | 18/18 (82-100 %) |
| Only snapshots whose control was identical | 0/18 (0-18 %) | 18/18 (82-100 %) | 18/18 (82-100 %) | 6/6 (61-100 %) | 6/6 (61-100 %) | 0/18 (0-18 %) | |
| Only snapshots with a thread at or near AVX-512 | - | - | - | - | - | - | |
| Constructed programs | - | - | - | - | - | - | - |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| bash_loop | 211117, 215028 | **0.62** (0.592 to 0.741) | 6 | **14,341** (14,028 to 17,431) | **23,459** (22,557 to 23,712) | 11 | 0 | 0/6 | 0 | yes |
| py_idle | 300, 300 | **1** (0.997 to 1.01) | 6 | **20** (20 to 20) | **20** (19.9 to 20.1) | 1 | 0 | 0/6 | 0 | yes |
| np_blas | 7618, 7670 | **0.405** (0.404 to 0.411) | 6 | **514** (512 to 517) | **1,266** (1,252 to 1,274) | 11 | 0 | 0/6 | 0 | no, from line 0 |

Geometric mean of the medians of 3 real programs: **0.63**, on AMD EPYC 7763 64-Core Processor and AMD EPYC 9V74 80-Core Processor. 

### Second wakes

The same snapshot again, with the translations of the first wake beside it.

| Program | Wakes | Outcome | Lines checked (fewest) | Traps, first wake | Traps, second wake | Speed, second divided by first |
|---|---:|---|---:|---:|---:|---:|
| bash_loop | 6 | **6**/6 | 213021 | **11** (10 to 11) | **0** (0 to 0) | **1.01** (1 to 1.19) |
| py_idle | 6 | **6**/6 | 300 | **1** (1 to 1) | **0** (0 to 0) | **1** (0.999 to 1) |
| np_blas | 6 | **6**/6 | 7599 | **11** (9 to 11) | **0** (0 to 0) | **0.999** (0.996 to 1) |

### Cold start

Seconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. "Woken again": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).

| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |
|---|---:|---:|---:|---:|---:|---:|---:|
| bash_loop | 6 | **0.071** (0.07 to 0.075) | **0.055** (0.054 to 0.056) | **0.005** (0.005 to 0.005) | **0.071** (0.07 to 0.075) | **0.055** (0.054 to 0.056) | **0.005** (0.005 to 0.005) |
| py_idle | 6 | **0.065** (0.064 to 0.066) | **0.054** (0.054 to 0.054) | **0.015** (0.015 to 0.015) | **0.065** (0.064 to 0.066) | **0.054** (0.054 to 0.054) | **0.015** (0.015 to 0.015) |
| np_blas | 6 | **0.082** (0.08 to 0.183) | **0.071** (0.07 to 0.081) | **0.082** (0.081 to 0.083) | **0.082** (0.08 to 0.183) | **0.071** (0.07 to 0.081) | **0.082** (0.081 to 0.083) |

### What translation and running the model inside the program contribute

Speed against the same fresh starts. trap: the software model stays outside the program. soft: nothing is translated.

| Program | transplant | trap | soft |
|---|---:|---:|---:|
| bash_loop | **0.62** (0.592 to 0.741) | **0.688** (0.633 to 0.742) | **0.000183** (0.000179 to 0.000186) |
| py_idle | **1** (0.997 to 1.01) | **1** (0.997 to 1.01) | **0.992** (0.987 to 0.996) |
| np_blas | **0.405** (0.404 to 0.411) | **0.407** (0.405 to 0.41) | **0.000158** (0.000158 to 0.000159) |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| bash_loop | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 699716 |
| bash_loop | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor (no AVX-512) | 3/3 | 374405 |
| bash_loop | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 361197 |
| bash_loop | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 441855 |
| np_blas | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 33829 |
| np_blas | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| np_blas | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 1/1 | 21819 |
| py_idle | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 320 |
| py_idle | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 1/1 | 320 |
| py_idle | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 3/3 | 320 |
| py_idle | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | 1/1 | 319 |

## Every failure of transplant


## How the other tools failed (most common last words)

- criu: 3 x ('dead', ('traps: python3.12[1048718] trap invalid opcode ip:7f30fed996c4 sp:7fffeeabb888 error:0 in libc.so.6[7f30fec280',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1045175] trap invalid opcode ip:7f15bfda1e84 sp:7ffee4bb9298 error:0 in libc.so.6[7f15bfc280',), 'None', '')
- criu: 2 x ('dead', ('traps: python3.12[1105982] trap invalid opcode ip:7ffa8f7a1e84 sp:7fffaf3c1ad8 error:0 in libc.so.6[7ffa8f6280',), 'None', '')
- criu: 2 x ('dead', ('traps: python3.12[1100475] trap invalid opcode ip:7f79ceba1e84 sp:7fff81e2cef8 error:0 in libc.so.6[7f79cea280',), 'None', '')
- criu: 1 x ('dead', ('traps: bash[1001799] trap invalid opcode ip:7f6022f9bc46 sp:7ffc0a644cb8 error:0 in libc.so.6[7f6022e28000+189',), 'None', '')
- criu: 1 x ('dead', ('traps: bash[1001799] trap invalid opcode ip:7f6022f9d40d sp:7ffc0a644a58 error:0 in libc.so.6[7f6022e28000+189',), 'None', '')
- dravx: 16 x ('dead', (), '[0]', 'allation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nINFO: waiting forever for app to exit...')
- dravx: 1 x ('dead', ('traps: python3.12[1105983] trap invalid opcode ip:7ffa8da94de4 sp:7ffa881fec50 error:0 in libscipy_openblas64_',), '[1]', 'rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions')
- dravx: 1 x ('dead', (), '[0]', '/.. does not appear to be a valid DynamoRIO root\nWARNING: overriding existing registration\nINFO: using ptrace to inject\nINFO: waiting forever for app to exit...')

## Programs started from scratch by the other tools

Speed: steady lines per second divided by those of the same program woken by transplant on the same machine.

| Program | Tool | Runs | Alive | Prints what the original printed | Lines compared | Lines/s | Speed against transplant |
|---|---|---:|---:|---:|---:|---:|---:|
| bash_loop | dravx | 2 | 2 | 2 | 249139 | **8,825** (8,332 to 9,317) | **0.571** (0.479 to 0.664) |
| np_blas | dravx | 2 | 2 | 0 | 0 | **1,104** (1,095 to 1,113) | **2.15** (2.14 to 2.16) |
| py_idle | dravx | 2 | 2 | 2 | 588 | **19.9** (19.9 to 19.9) | **0.995** (0.995 to 0.995) |

## Self-test of the other tools on these machines

- 1 x {"method": "dravx", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": " 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007f50f9a90080 0x00007f53399fc0c0\n0x00007f53399fc0c0 0x2a337357ae2cc59b>\n"}
- 5 x {"method": "transplant", "test": "starts regs", "alive": true, "first_line": "0 d472fc4504171c1b", "line_100": "100 bd2b9202d33f9f49", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 5 x {"method": "no tool", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": ""}
- 1 x {"method": "dravx", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": "nopnop", "line_100": null, "attach_exit": null, "tool_mapped": null, "output": true, "said": "api -stack_size 56K -signal_stack_size 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007f62ac298080 0x0000000000000000>\n"}
- 5 x {"method": "transplant", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": true, "first_line": "0 a2642ab9a8131c17", "line_100": "100 b909884215d8c5c6", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 5 x {"method": "no tool", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": ""}
- 5 x {"method": "dravx", "test": "starts bash", "alive": true, "first_line": "0 bseed0x", "line_100": "100 bbbbbbabbbbbbbbbbbbbbbbabbbbbbbbbbbbbbbbb58797x", "attach_exit": null, "tool_mapped": null, "output": true, "said": "se/libdynamorio.so: is this an incomplete installation?\nWARNING: cannot find /opt/rivals/dravx/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\n"}
- 5 x {"method": "transplant", "test": "starts bash", "alive": true, "first_line": "0 bseed0x", "line_100": "100 bbbbbbabbbbbbbbbbbbbbbbabbbbbbbbbbbbbbbbb58797x", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 5 x {"method": "no tool", "test": "starts bash", "alive": true, "first_line": "0 bseed0x", "line_100": "100 bbbbbbabbbbbbbbbbbbbbbbabbbbbbbbbbbbbbbbb58797x", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 5 x {"method": "dravx", "test": "attaches to bash, running", "alive": true, "first_line": null, "line_100": null, "attach_exit": [null], "tool_mapped": ["/opt/rivals/dravx/lib64/release/libdynamorio.so"], "output": true, "said": "t find /opt/rivals/dravx/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nINFO: waiting forever for app to exit...\n"}
- 5 x {"method": "dravx", "test": "attaches to bash, stopped", "alive": false, "first_line": null, "line_100": null, "attach_exit": [1], "tool_mapped": [], "output": false, "said": "/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions\n"}
- 5 x {"method": "dravx", "test": "attaches to bash, frozen", "alive": true, "first_line": null, "line_100": null, "attach_exit": [null], "tool_mapped": ["/opt/rivals/dravx/lib64/release/libdynamorio.so"], "output": true, "said": "t find /opt/rivals/dravx/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nINFO: waiting forever for app to exit...\n"}
- 1 x {"method": "dravx", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": " 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007f415528a080 0x00007f43951f60c0\n0x00007f43951f60c0 0x2a337357ae2cc59b>\n"}
- 1 x {"method": "dravx", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": "nopnop", "line_100": null, "attach_exit": null, "tool_mapped": null, "output": true, "said": "api -stack_size 56K -signal_stack_size 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007fd1d4098080 0x0000000000000000>\n"}
- 1 x {"method": "dravx", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": " 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007ff1e6290080 0x00007ff4261fc0c0\n0x00007ff4261fc0c0 0x2a337357ae2cc59b>\n"}
- 1 x {"method": "dravx", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": "nopnop", "line_100": null, "attach_exit": null, "tool_mapped": null, "output": true, "said": "api -stack_size 56K -signal_stack_size 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007fed05a98080 0x0000000000000000>\n"}
- 1 x {"method": "dravx", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": " 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007f28bcc90080 0x00007f2afcbfc0c0\n0x00007f2afcbfc0c0 0x2a337357ae2cc59b>\n"}
- 1 x {"method": "dravx", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": "nopnop", "line_100": null, "attach_exit": null, "tool_mapped": null, "output": true, "said": "api -stack_size 56K -signal_stack_size 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007fcfeb498080 0x0000000000000000>\n"}
- 1 x {"method": "dravx", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": " 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007f6991c90080 0x00007f6bd1bfc0c0\n0x00007f6bd1bfc0c0 0x2a337357ae2cc59b>\n"}
- 1 x {"method": "dravx", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": "nopnop", "line_100": null, "attach_exit": null, "tool_mapped": null, "output": true, "said": "api -stack_size 56K -signal_stack_size 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007f55e7698080 0x0000000000000000>\n"}

## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 216825 | 15.02 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 257626 | 15.0 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant+soft | identical | 64 | 15.0 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant+trap | identical | 261214 | 15.02 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 260968 | 15.0 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 260433 | 15.02 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 260988 | 15.02 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 262586 | 15.0 |  |
| bash_loop | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 211415 | 15.01 |  |
| bash_loop | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 214164 | 15.0 |  |
| bash_loop | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 66 | 15.01 |  |
| bash_loop | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 214215 | 15.02 |  |
| bash_loop | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 211117 | 15.01 |  |
| bash_loop | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 214703 | 15.01 |  |
| bash_loop | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 213230 | 15.02 |  |
| bash_loop | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 213021 | 15.01 |  |
| np_blas | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7654 | 15.0 |  |
| np_blas | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7692 | 15.0 |  |
| np_blas | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 3 | 15.0 |  |
| np_blas | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 7664 | 15.0 |  |
| np_blas | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7618 | 15.01 |  |
| np_blas | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7599 | 15.0 |  |
| np_blas | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7670 | 15.0 |  |
| np_blas | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7696 | 15.0 |  |
| np_blas | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7708 | 15.0 |  |
| np_blas | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7728 | 15.0 |  |
| np_blas | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 3 | 15.0 |  |
| np_blas | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 7716 | 15.0 |  |
| np_blas | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7669 | 15.0 |  |
| np_blas | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7722 | 15.0 |  |
| np_blas | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 7687 | 15.0 |  |
| np_blas | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 7730 | 15.0 |  |
| py_idle | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 300 | 15.0 |  |
| py_idle | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 300 | 15.0 |  |
| py_idle | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 298 | 15.0 |  |
| py_idle | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 300 | 15.0 |  |
| py_idle | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 300 | 15.0 |  |
| py_idle | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 300 | 15.0 |  |
| py_idle | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 300 | 15.0 |  |
| py_idle | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 300 | 15.0 |  |
| py_idle | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 300 | 15.0 |  |
| py_idle | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 300 | 15.0 |  |
| py_idle | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+soft | identical | 298 | 15.0 |  |
| py_idle | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+trap | identical | 300 | 15.0 |  |
| py_idle | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.02 | 0.02 |
| py_idle | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 300 | 15.0 |  |
| py_idle | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 300 | 15.0 |  |
| py_idle | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| py_idle | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 300 | 15.0 |  |
| py_idle | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 300 | 15.0 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 676307 | 15.02 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 685367 | 15.02 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 679938 | 15.02 |  |
| bash_loop | snap-2 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 415646 | 15.02 |  |
| bash_loop | snap-2 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 414454 | 15.01 |  |
| bash_loop | snap-2 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 414822 | 15.02 |  |
| np_blas | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 31994 | 15.0 |  |
| np_blas | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 32077 | 15.0 |  |
| np_blas | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 31835 | 15.0 |  |
| np_blas | snap-8 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 20711 | 15.0 |  |
| np_blas | snap-8 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 20681 | 15.0 |  |
| np_blas | snap-8 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 20693 | 15.0 |  |
| py_idle | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 300 | 15.0 |  |
| py_idle | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 300 | 15.0 |  |
| py_idle | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 300 | 15.0 |  |
| py_idle | snap-5 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 299 | 15.0 |  |
| py_idle | snap-5 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 299 | 15.0 |  |
| py_idle | snap-5 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 299 | 15.01 |  |

</details>

## Not captured, not woken


Machines: INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x2; AMD EPYC 9V45 96-Core Processor (AVX-512) x2; AMD EPYC 9V74 80-Core Processor (AVX-512) x1; Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz (AVX-512) x1; AMD EPYC 9V74 80-Core Processor (no AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x4
