Tool: a598065, src/ as in main at ba9832f. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant+source | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|
| torch_tf | 6 | 0 / 0 of 48 | **0**/18, 18 dead | **18**/18 | **16**/24, 8 different |

## Totals

| | criu | transplant+source | control |
|---|---|---|---|
| All real programs | 0/18 (0-18 %) | 18/18 (82-100 %) | 16/24 (47-82 %) |
| Only snapshots whose control was identical | 0/18 (0-18 %) | 18/18 (82-100 %) | |
| Only snapshots with a thread at or near AVX-512 | - | - | |
| Constructed programs | 0/18 (0-18 %) | 18/18 (82-100 %) | 16/24 (47-82 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| torch_ops | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 3 | 3 |
| torch_ops | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 171957 |
| torch_ops | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 145161 |
| torch_ops | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 0/1, first difference at line 12 | 12 |
| torch_ops | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/1, first difference at line 12 | 12 |
| torch_ops | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/9, first difference at line 3 | 3 |
| torch_ops | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 3/3 | 179738 |
| torch_ops | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 3/3 | 147420 |
| torch_ops | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | 0/3, first difference at line 12 | 12 |
| torch_ops | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/3, first difference at line 12 | 12 |
| torch_ops | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 3 | 3 |
| torch_ops | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 0/1, first difference at line 12 | 12 |
| torch_ops | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 0/1, first difference at line 12 | 12 |
| torch_ops | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 180864 |
| torch_ops | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 179984 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 3 | 3 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 0/1, first difference at line 12 | 12 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 0/1, first difference at line 12 | 12 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | 1/1 | 183664 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 180177 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 1375 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 1/1 | 1154 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 0/1, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/1, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/9, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 3/3 | 1301 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 3/3 | 1166 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | 0/3, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/3, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 0/1, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 0/1, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 1947 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 1/1 | 1962 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 0/1, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 0/1, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | 1/1 | 1818 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 1/1 | 1933 |

## Between machines that both have AVX-512

| Program | From | To | criu | transplant+source |
|---|---|---|---|---|
| torch_ops | AMD | AMD | **8**/8 | **8**/8 |
| torch_ops | AMD | Intel | **0**/8, 8 different | **8**/8 |
| torch_ops | Intel | AMD | **4**/4 | **4**/4 |
| torch_ops | Intel | Intel | **4**/4 | **4**/4 |
| torch_tf | AMD | AMD | **8**/8 | **8**/8 |
| torch_tf | AMD | Intel | **0**/8, 8 different | **8**/8 |
| torch_tf | Intel | AMD | **4**/4 | **4**/4 |
| torch_tf | Intel | Intel | **4**/4 | **4**/4 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| torch_ops | AMD | Intel | 8 | **946** (946 to 946) | **7,026** (7,026 to 7,026) | **1,385** (1,354 to 1,441) | **0.875** (0.856 to 0.877) | 0 |
| torch_ops | Intel | AMD | 4 | **946** (946 to 946) | **7,026** (7,026 to 7,026) | **1,746** (1,502 to 1,890) | **0.991** (0.982 to 1.03) | 0 |
| torch_ops | Intel | AMD, no AVX-512 | 6 | **946** (946 to 946) | **7,026** (7,026 to 7,026) | **2,407** (2,361 to 2,420) | - | 0 |
| torch_tf | AMD | Intel | 8 | **946** (946 to 946) | **7,026** (7,026 to 7,026) | **1,389** (1,353 to 1,443) | **0.764** (0.742 to 0.81) | 0 |
| torch_tf | Intel | AMD | 4 | **946** (946 to 946) | **7,026** (7,026 to 7,026) | **1,732** (1,545 to 1,898) | **1.04** (1.03 to 1.05) | 0 |
| torch_tf | Intel | AMD, no AVX-512 | 6 | **946** (946 to 946) | **7,026** (7,026 to 7,026) | **2,380** (2,364 to 2,396) | - | 0 |

## Every failure of transplant


## How the other tools failed (most common last words)

- criu: 3 x ('dead', ('traps: python3.12[1541700] trap invalid opcode ip:7f83af1a16d5 sp:7ffec9e177f8 error:0 in libc.so.6[1a16d5,7f8',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1544729] trap invalid opcode ip:7f2de7da1e84 sp:7ffec2a476e8 error:0 in libc.so.6[1a1e84,7f2',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1540507] trap invalid opcode ip:7fb7223a1e84 sp:7ffcd3309018 error:0 in libc.so.6[1a1e84,7fb',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1547316] trap invalid opcode ip:7f46023996c4 sp:7ffdae4ab738 error:0 in libc.so.6[1996c4,7f4',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1548767] trap invalid opcode ip:7f57fcba1e84 sp:7ffdd643c8d8 error:0 in libc.so.6[1a1e84,7f5',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1544872] trap invalid opcode ip:7f96979a1e84 sp:7fffdf3988e8 error:0 in libc.so.6[1a1e84,7f9',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 56504 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 56923 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 56940 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 56546 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 58043 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 54870 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 55509 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 57147 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 55673 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 27783 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 28782 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 27058 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 27900 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 28394 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 28321 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 57205 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 58650 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 59714 | 15.01 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 606 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 624 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 606 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 574 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 589 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 606 | 15.01 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 604 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 584 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 579 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 607 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 610 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 620 | 15.01 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 107 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 115 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 116 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 118 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 115 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+source | identical | 118 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 113387 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 131934 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 2 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+source, AVX-512 host | identical | 116181 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant+source, AVX-512 host | identical | 129670 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant+source, AVX-512 host | identical | 97459 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant+source, AVX-512 host | identical | 93902 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 109283 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 130563 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 2 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+source, AVX-512 host | identical | 110319 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant+source, AVX-512 host | identical | 137330 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant+source, AVX-512 host | identical | 96307 | 15.01 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant+source, AVX-512 host | identical | 93714 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 110853 | 15.01 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 137352 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 13 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 13 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+source, AVX-512 host | identical | 107973 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant+source, AVX-512 host | identical | 137152 | 15.01 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant+source, AVX-512 host | identical | 97717 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant+source, AVX-512 host | identical | 93279 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 127215 | 15.01 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 173778 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 134006 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 135154 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+source, AVX-512 host | identical | 112012 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant+source, AVX-512 host | identical | 151072 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | transplant+source, AVX-512 host | identical | 137545 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant+source, AVX-512 host | identical | 132974 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 125724 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 172099 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 134568 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 135844 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant+source, AVX-512 host | identical | 114683 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant+source, AVX-512 host | identical | 148216 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant+source, AVX-512 host | identical | 135086 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant+source, AVX-512 host | identical | 134981 | 15.01 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 114353 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 145237 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 4 | 15.01 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 4 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+source, AVX-512 host | identical | 115275 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant+source, AVX-512 host | identical | 147729 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant+source, AVX-512 host | identical | 97173 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant+source, AVX-512 host | identical | 94083 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 784 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 966 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+source, AVX-512 host | identical | 835 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant+source, AVX-512 host | identical | 944 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant+source, AVX-512 host | identical | 596 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant+source, AVX-512 host | identical | 593 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 827 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 953 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+source, AVX-512 host | identical | 785 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant+source, AVX-512 host | identical | 886 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant+source, AVX-512 host | identical | 596 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant+source, AVX-512 host | identical | 594 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 782 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 849 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+source, AVX-512 host | identical | 822 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant+source, AVX-512 host | identical | 875 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant+source, AVX-512 host | identical | 593 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant+source, AVX-512 host | identical | 555 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 840 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 919 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+source, AVX-512 host | identical | 779 | 15.01 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant+source, AVX-512 host | identical | 949 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant+source, AVX-512 host | identical | 583 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant+source, AVX-512 host | identical | 589 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 970 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1725 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 1296 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1299 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+source, AVX-512 host | identical | 888 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant+source, AVX-512 host | identical | 1597 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | transplant+source, AVX-512 host | identical | 1307 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant+source, AVX-512 host | identical | 1305 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 955 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1698 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1298 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1306 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant+source, AVX-512 host | identical | 846 | 15.01 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant+source, AVX-512 host | identical | 1426 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant+source, AVX-512 host | identical | 1278 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant+source, AVX-512 host | identical | 1292 | 15.0 |  |

</details>

## Not captured, not woken


Machines: AMD EPYC 9V74 80-Core Processor (AVX-512) x1; AMD EPYC 9V45 96-Core Processor (AVX-512) x1; Intel(R) Xeon(R) 6973P-C (AVX-512) x1; Intel(R) Xeon(R) 6975P-C (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x3
