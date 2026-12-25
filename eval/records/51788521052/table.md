Tool: 3a82c9e; 94d117e, src/ as in main at f622d90. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | dravx | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|
| bash_loop | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **0**/6, 6 dead | **6**/6 |
| perl_text | 6 | 0 / 0 of 6 | - | - | - |
| py_idle | 6 | 0 / 0 of 6 | **0**/6, 6 dead | **0**/6, 6 dead | **6**/6 |
| py_json | 6 | 0 / 0 of 6 | - | - | - |
| py_sqlite | 6 | 0 / 0 of 6 | - | - | - |
| np_blas | 6 | 0 / 0 of 12 | **0**/6, 6 dead | **0**/6, 6 dead | **6**/6 |
| np_blas_mt | 6 | 2 / 3 of 24 | - | - | - |
| np_sort | 6 | 2 / 0 of 12 | - | - | - |
| np_ufunc | 6 | 1 / 1 of 12 | - | - | - |
| torch_mlp | 6 | 0 / 0 of 24 | - | - | - |
| torch_tf | 6 | 0 / 0 of 48 | - | - | - |
| torch_conv | 6 | 3 / 0 of 24 | - | - | - |

## Totals

| | criu | dravx | control |
|---|---|---|---|
| All real programs | 0/18 (0-18 %) | 0/18 (0-18 %) | 18/18 (82-100 %) |
| Only snapshots whose control was identical | 0/18 (0-18 %) | 0/18 (0-18 %) | |
| Only snapshots with a thread at or near AVX-512 | - | - | |
| Constructed programs | - | - | - |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| bash_loop | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 1/1 | 371302 |
| bash_loop | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 486302 |
| bash_loop | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 1/1 | 368751 |
| bash_loop | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | 1/1 | 426977 |
| np_blas | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/1, first difference at line 0 | 0 |
| np_blas | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | 1/1 | 24611 |
| np_blas | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/1, first difference at line 0 | 0 |
| np_blas | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | 1/1 | 29573 |
| py_idle | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 1/1 | 320 |
| py_idle | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 1/1 | 319 |
| py_idle | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 1/1 | 319 |
| py_idle | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | 1/1 | 320 |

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
| bash_loop | dravx | 2 | 2 | 2 | 269967 | **9,047** (9,017 to 9,077) | - |
| np_blas | dravx | 2 | 2 | 0 | 0 | **1,088** (1,085 to 1,091) | - |
| py_idle | dravx | 2 | 2 | 2 | 586 | **19.9** (19.9 to 20) | - |

## Self-test of the other tools on these machines

- 1 x {"method": "dravx", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": " 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007f5cca490080 0x00007f5f0a3fc0c0\n0x00007f5f0a3fc0c0 0x2a337357ae2cc59b>\n"}
- 4 x {"method": "transplant", "test": "starts regs", "alive": true, "first_line": "0 d472fc4504171c1b", "line_100": "100 bd2b9202d33f9f49", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 4 x {"method": "no tool", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": ""}
- 1 x {"method": "dravx", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": "nopnop", "line_100": null, "attach_exit": null, "tool_mapped": null, "output": true, "said": "api -stack_size 56K -signal_stack_size 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007f6edd298080 0x0000000000000000>\n"}
- 4 x {"method": "transplant", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": true, "first_line": "0 a2642ab9a8131c17", "line_100": "100 b909884215d8c5c6", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 4 x {"method": "no tool", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": ""}
- 4 x {"method": "dravx", "test": "starts bash", "alive": true, "first_line": "0 bseed0x", "line_100": "100 bbbbbbabbbbbbbbbbbbbbbbabbbbbbbbbbbbbbbbb58797x", "attach_exit": null, "tool_mapped": null, "output": true, "said": "se/libdynamorio.so: is this an incomplete installation?\nWARNING: cannot find /opt/rivals/dravx/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\n"}
- 4 x {"method": "transplant", "test": "starts bash", "alive": true, "first_line": "0 bseed0x", "line_100": "100 bbbbbbabbbbbbbbbbbbbbbbabbbbbbbbbbbbbbbbb58797x", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 4 x {"method": "no tool", "test": "starts bash", "alive": true, "first_line": "0 bseed0x", "line_100": "100 bbbbbbabbbbbbbbbbbbbbbbabbbbbbbbbbbbbbbbb58797x", "attach_exit": null, "tool_mapped": null, "output": true, "said": ""}
- 4 x {"method": "dravx", "test": "attaches to bash, running", "alive": true, "first_line": null, "line_100": null, "attach_exit": [null], "tool_mapped": ["/opt/rivals/dravx/lib64/release/libdynamorio.so"], "output": true, "said": "t find /opt/rivals/dravx/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nINFO: waiting forever for app to exit...\n"}
- 4 x {"method": "dravx", "test": "attaches to bash, stopped", "alive": false, "first_line": null, "line_100": null, "attach_exit": [1], "tool_mapped": [], "output": false, "said": "/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nERROR: unable to attach; check pid and system ptrace permissions\n"}
- 4 x {"method": "dravx", "test": "attaches to bash, frozen", "alive": true, "first_line": null, "line_100": null, "attach_exit": [null], "tool_mapped": ["/opt/rivals/dravx/lib64/release/libdynamorio.so"], "output": true, "said": "t find /opt/rivals/dravx/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nINFO: waiting forever for app to exit...\n"}
- 4 x {"method": "dravx", "test": "attaches to bash, restored here, frozen", "alive": true, "first_line": null, "line_100": null, "attach_exit": [null], "tool_mapped": ["/opt/rivals/dravx/lib64/release/libdynamorio.so"], "output": true, "said": "t find /opt/rivals/dravx/bin64/../lib64/debug/libdynamorio.so: is this an incomplete installation?\nWARNING: /opt/rivals/dravx/bin64/.. does not appear to be a valid DynamoRIO root\nINFO: using ptrace to inject\nINFO: waiting forever for app to exit...\n"}
- 1 x {"method": "dravx", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": " 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007f30c0690080 0x00007f33005fc0c0\n0x00007f33005fc0c0 0x2a337357ae2cc59b>\n"}
- 1 x {"method": "dravx", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": "nopnop", "line_100": null, "attach_exit": null, "tool_mapped": null, "output": true, "said": "api -stack_size 56K -signal_stack_size 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007fcaf8298080 0x0000000000000000>\n"}
- 1 x {"method": "dravx", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": " 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007fcb8f090080 0x00007fcdceffc0c0\n0x00007fcdceffc0c0 0x2a337357ae2cc59b>\n"}
- 1 x {"method": "dravx", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": "nopnop", "line_100": null, "attach_exit": null, "tool_mapped": null, "output": true, "said": "api -stack_size 56K -signal_stack_size 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007ff37dc98080 0x0000000000000000>\n"}
- 1 x {"method": "dravx", "test": "starts regs", "alive": false, "first_line": null, "line_100": null, "attach_exit": null, "tool_mapped": null, "output": false, "said": " 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007f6720e90080 0x00007f6960dfc0c0\n0x00007f6960dfc0c0 0x2a337357ae2cc59b>\n"}
- 1 x {"method": "dravx", "test": "starts numpy with OpenBLAS told to use AVX-512", "alive": false, "first_line": "nopnop", "line_100": null, "attach_exit": null, "tool_mapped": null, "output": true, "said": "api -stack_size 56K -signal_stack_size 32K -max_elide_jmp 0 -max_elide_call 0 -early_inject -emulate_brk -no_inline_ignored_syscalls -native_exec_default_list '' -no_native_exec_managed_code -no_indcall2direct \n0x00007f273e098080 0x0000000000000000>\n"}

## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.01 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.01 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.01 |  |
| bash_loop | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-2 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-8 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-8 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| np_blas | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| np_blas | snap-8 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| py_idle | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.03 | 0.03 |
| py_idle | snap-5 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.02 | 0.02 |
| py_idle | snap-5 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| py_idle | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.01 | 0.01 |
| py_idle | snap-5 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | dravx | dead | 0 | 0.0 |  |
| bash_loop | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 463880 | 15.02 |  |
| bash_loop | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 462152 | 15.03 |  |
| bash_loop | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 460338 | 15.02 |  |
| bash_loop | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 390479 | 15.02 |  |
| bash_loop | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 388029 | 15.01 |  |
| bash_loop | snap-2 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 380547 | 15.03 |  |
| np_blas | snap-1 0 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 22978 | 15.0 |  |
| np_blas | snap-1 1 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 22815 | 15.0 |  |
| np_blas | snap-1 2 | Intel(R) Xeon(R) 6973P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 23114 | 15.0 |  |
| np_blas | snap-8 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 27418 | 15.0 |  |
| np_blas | snap-8 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 27061 | 15.0 |  |
| np_blas | snap-8 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 27947 | 15.0 |  |
| py_idle | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 300 | 15.0 |  |
| py_idle | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 300 | 15.0 |  |
| py_idle | snap-3 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 300 | 15.0 |  |
| py_idle | snap-5 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 299 | 15.0 |  |
| py_idle | snap-5 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 300 | 15.0 |  |
| py_idle | snap-5 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 300 | 15.0 |  |

</details>

## Not captured, not woken


Machines: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz (AVX-512) x1; AMD EPYC 9V74 80-Core Processor (AVX-512) x2; Intel(R) Xeon(R) 6973P-C (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x4
