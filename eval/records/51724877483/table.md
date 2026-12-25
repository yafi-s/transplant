Tool: 3702cbd, src/ as in main at 4ab3543. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|
| torch_tf | 6 | 0 / 0 of 48 | **0**/36, 36 dead | **36**/36 | **52**/72, 20 different |

## Totals

| | criu | transplant | control |
|---|---|---|---|
| All real programs | 0/36 (0-10 %) | 36/36 (90-100 %) | 52/72 (61-81 %) |
| Only snapshots whose control was identical | 0/36 (0-10 %) | 36/36 (90-100 %) | |
| Only snapshots with a thread at or near AVX-512 | - | - | |
| Constructed programs | 0/36 (0-10 %) | 36/36 (90-100 %) | 52/72 (61-81 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| torch_tf | 12, 217 | - | 0 | - | - | 382316 | 37734 | 36/36 | 0 | no, from line 0 |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| torch_ops | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/6, first difference at line 3 | 3 |
| torch_ops | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 3/3 | 167280 |
| torch_ops | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 4/4 | 124581 |
| torch_ops | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 0/2, first difference at line 12 | 12 |
| torch_ops | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/3, first difference at line 12 | 12 |
| torch_ops | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/18, first difference at line 3 | 3 |
| torch_ops | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 9/9 | 169396 |
| torch_ops | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 12/12 | 115768 |
| torch_ops | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 0/6, first difference at line 12 | 12 |
| torch_ops | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/9, first difference at line 12 | 12 |
| torch_ops | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/6, first difference at line 3 | 3 |
| torch_ops | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 0/3, first difference at line 12 | 12 |
| torch_ops | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 0/4, first difference at line 12 | 12 |
| torch_ops | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 2/2 | 130293 |
| torch_ops | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 3/3 | 179599 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/6, first difference at line 3 | 3 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 0/3, first difference at line 12 | 12 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 0/4, first difference at line 12 | 12 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 2/2 | 130824 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 3/3 | 179367 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/6, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 3/3 | 1490 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 4/4 | 1098 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 0/2, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/3, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/18, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 9/9 | 1350 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 12/12 | 1018 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 0/6, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/9, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/6, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 0/3, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 0/4, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 2/2 | 1406 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 2/3, first difference at line 1 | 1 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/6, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 0/3, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 0/4, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 2/2 | 1441 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 3/3 | 1929 |

## Every failure of transplant


## How the other tools failed (most common last words)

- criu: 6 x ('dead', ('traps: python3.12[1541700] trap invalid opcode ip:7f83af1a16d5 sp:7ffec9e177f8 error:0 in libc.so.6[1a16d5,7f8',), 'None', '')
- criu: 6 x ('dead', ('traps: python3.12[1544729] trap invalid opcode ip:7f2de7da1e84 sp:7ffec2a476e8 error:0 in libc.so.6[1a1e84,7f2',), 'None', '')
- criu: 6 x ('dead', ('traps: python3.12[1540507] trap invalid opcode ip:7fb7223a1e84 sp:7ffcd3309018 error:0 in libc.so.6[1a1e84,7fb',), 'None', '')
- criu: 6 x ('dead', ('traps: python3.12[1547316] trap invalid opcode ip:7f46023996c4 sp:7ffdae4ab738 error:0 in libc.so.6[1996c4,7f4',), 'None', '')
- criu: 6 x ('dead', ('traps: python3.12[1548767] trap invalid opcode ip:7f57fcba1e84 sp:7ffdd643c8d8 error:0 in libc.so.6[1a1e84,7f5',), 'None', '')
- criu: 6 x ('dead', ('traps: python3.12[1544872] trap invalid opcode ip:7f96979a1e84 sp:7fffdf3988e8 error:0 in libc.so.6[1a1e84,7f9',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7548 | 15.02 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7576 | 15.02 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7548 | 15.02 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7576 | 15.03 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7744 | 15.02 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7827 | 15.02 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7856 | 15.02 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7667 | 15.02 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7772 | 15.02 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7548 | 15.02 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7828 | 15.02 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7575 | 15.02 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7624 | 15.02 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7559 | 15.02 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7782 | 15.02 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7699 | 15.02 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7783 | 15.02 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7783 | 15.01 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1972 | 15.02 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1999 | 15.02 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2016 | 15.02 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1946 | 15.02 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1974 | 15.02 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1946 | 15.02 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2001 | 15.02 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1982 | 15.01 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1990 | 15.02 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1962 | 15.02 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 2033 | 15.01 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 1976 | 15.01 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7690 | 15.02 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7606 | 15.02 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7774 | 15.03 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7354 | 15.02 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7858 | 15.02 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 7746 | 15.02 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.75 | 1.75 |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 223 | 15.02 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 217 | 15.02 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 224 | 15.02 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 216 | 15.03 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 225 | 15.03 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 230 | 15.02 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 221 | 15.02 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 219 | 15.03 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 225 | 15.02 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 217 | 15.03 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 226 | 15.02 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 226 | 15.02 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 215 | 15.02 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 211 | 15.03 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 217 | 15.02 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 217 | 15.03 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 224 | 15.03 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 224 | 15.02 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 224 | 15.02 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 218 | 15.02 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 224 | 15.02 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 222 | 15.02 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 225 | 15.03 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 227 | 15.02 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.0 | 2.0 |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.01 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.01 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.25 | 2.25 |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.01 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.01 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 2 | 15.02 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.02 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 112778 | 15.03 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 164469 | 15.02 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 2 | 15.02 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 110264 | 15.02 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 97160 | 15.03 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 162023 | 15.02 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.02 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 110627 | 15.03 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.02 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 141751 | 15.03 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 2 | 15.03 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.02 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 112309 | 15.02 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 163311 | 15.02 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 2 | 15.02 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 112057 | 15.03 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 86607 | 15.03 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 157850 | 15.02 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.02 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 112669 | 15.02 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.02 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 127891 | 15.03 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 13 | 15.02 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 13 | 15.02 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 112113 | 15.03 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 164261 | 15.02 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 13 | 15.02 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 113072 | 15.03 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 95605 | 15.02 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 160158 | 15.02 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 13 | 15.02 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 111861 | 15.02 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 13 | 15.03 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 125506 | 15.03 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 104102 | 15.02 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 136958 | 15.02 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 130127 | 15.02 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 189544 | 15.01 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 114215 | 15.02 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 130547 | 15.03 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 114111 | 15.03 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 189231 | 15.02 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 135926 | 15.03 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 129761 | 15.02 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 136894 | 15.02 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 164110 | 15.02 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 104468 | 15.02 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 137313 | 15.02 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 129208 | 15.03 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 190709 | 15.02 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 113589 | 15.02 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 130352 | 15.02 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 117865 | 15.02 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 182070 | 15.02 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 134272 | 15.03 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 128534 | 15.03 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 136948 | 15.02 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 158543 | 15.02 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 4 | 15.03 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 4 | 15.03 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 112652 | 15.03 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 161505 | 15.02 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 4 | 15.02 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 113641 | 15.02 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 100797 | 15.03 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 157796 | 15.02 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 4 | 15.03 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 112664 | 15.02 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 4 | 15.02 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 132407 | 15.03 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.03 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.03 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 792 | 15.02 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1112 | 15.02 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.02 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 796 | 15.03 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 768 | 15.03 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1052 | 15.02 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.03 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 758 | 15.03 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.02 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1015 | 15.03 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.03 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.02 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 824 | 15.02 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1123 | 15.02 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.03 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 850 | 15.02 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 769 | 15.03 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 918 | 15.04 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.03 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 809 | 15.03 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.03 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1021 | 15.03 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.03 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.02 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 817 | 15.03 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1103 | 15.02 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.02 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 787 | 15.02 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 761 | 15.02 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1003 | 15.03 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.03 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 786 | 15.02 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.03 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 975 | 15.03 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.03 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.02 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 791 | 15.02 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1091 | 15.02 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.03 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 872 | 15.03 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 779 | 15.03 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1085 | 15.02 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.03 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 765 | 15.03 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.03 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 980 | 15.02 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1026 | 15.02 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1341 | 15.02 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1047 | 15.02 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1804 | 15.02 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1157 | 15.03 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1068 | 15.02 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 947 | 15.03 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1740 | 15.03 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1274 | 15.03 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1014 | 15.02 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1305 | 15.02 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1457 | 15.03 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 998 | 15.03 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1303 | 15.03 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1033 | 15.02 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1694 | 15.03 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1133 | 15.02 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1055 | 15.02 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 942 | 15.02 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1793 | 15.02 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1259 | 15.02 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 971 | 15.02 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1288 | 15.03 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1439 | 15.03 |  |

</details>

## Not captured, not woken


Machines: INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x2; Intel(R) Xeon(R) 6975P-C (AVX-512) x3; AMD EPYC 9V74 80-Core Processor (AVX-512) x4; AMD EPYC 9V45 96-Core Processor (AVX-512) x3; AMD EPYC 7763 64-Core Processor (no AVX-512) x6
