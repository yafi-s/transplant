Tool: 18f6a0c, src/ as in main at 18f6a0c. Woken on: AMD EPYC 7763 64-Core Processor, AMD EPYC 9V74 80-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | transplant+cached | transplant+trap | transplant+soft | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|---|---|---|
| bash_loop | 6 | 1 / 0 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 | **2**/2 | **2**/2 | **6**/6 |
| torch_conv | 6 | 5 / 0 of 24 | **0**/6, 6 dead | **6**/6 | **6**/6 | - | - | **6**/6 |
| in_handler (constructed) | 6 | 0 / 6 of 6 | **0**/6, 6 dead | **6**/6 | **6**/6 | - | - | **4**/6, 2 different |

## Totals

| | criu | transplant | transplant+cached | transplant+trap | transplant+soft | control |
|---|---|---|---|---|---|---|
| All real programs | 0/12 (0-24 %) | 12/12 (76-100 %) | 12/12 (76-100 %) | 2/2 (34-100 %) | 2/2 (34-100 %) | 12/12 (76-100 %) |
| Only snapshots whose control was identical | 0/12 (0-24 %) | 12/12 (76-100 %) | 12/12 (76-100 %) | 2/2 (34-100 %) | 2/2 (34-100 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/5 (0-43 %) | 5/5 (57-100 %) | 5/5 (57-100 %) | - | - | |
| Constructed programs | 0/6 (0-39 %) | 6/6 (61-100 %) | 6/6 (61-100 %) | - | - | 4/6 (30-90 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| bash_loop | 264970, 271000 | **0.769** (0.743 to 0.789) | 6 | **18,055** (17,625 to 18,545) | **23,492** (23,360 to 23,731) | 11 | 0 | 0/6 | 0 | yes |
| torch_conv | 426, 450 | **0.285** (0.23 to 0.309) | 6 | **31.4** (28.6 to 31.6) | **110** (102 to 124) | 18 | 0 | 1/6 | 0 | no, from line 0 |
| in_handler | 16400, 17632 | - | 0 | - | - | 3 | 0 | 6/6 | 0 | - |

Geometric mean of the medians of 2 real programs: **0.47**, on AMD EPYC 7763 64-Core Processor and AMD EPYC 9V74 80-Core Processor. 

### Second wakes

The same snapshot again, with the translations of the first wake beside it.

| Program | Wakes | Outcome | Lines checked (fewest) | Traps, first wake | Traps, second wake | Speed, second divided by first |
|---|---:|---|---:|---:|---:|---:|
| bash_loop | 6 | **6**/6 | 264950 | **11** (10 to 11) | **0** (0 to 0) | **1** (0.994 to 1.01) |
| torch_conv | 6 | **6**/6 | 469 | **18** (16 to 20) | **0** (0 to 1) | **1** (0.993 to 1.1) |
| in_handler | 6 | **6**/6 | 16361 | **3** (3 to 4) | **0** (0 to 0) | **1** (0.989 to 1.01) |

### Cold start

Seconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. "Woken again": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).

| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |
|---|---:|---:|---:|---:|---:|---:|---:|
| bash_loop | 6 | **0.083** (0.08 to 0.092) | **0.057** (0.054 to 0.06) | **0.005** (0.005 to 0.005) | **0.083** (0.08 to 0.092) | **0.057** (0.054 to 0.06) | **0.005** (0.005 to 0.005) |
| torch_conv | 6 | **0.776** (0.469 to 1.09) | **0.22** (0.201 to 0.232) | **1.16** (1.13 to 1.18) | **0.853** (0.479 to 1.62) | **0.22** (0.201 to 0.232) | **1.16** (1.13 to 1.18) |

### What translation and running the model inside the program contribute

Speed against the same fresh starts. trap: the software model stays outside the program. soft: nothing is translated.

| Program | transplant | trap | soft |
|---|---:|---:|---:|
| bash_loop | **0.769** (0.743 to 0.789) | **0.764** (0.742 to 0.786) | **0.000186** (0.000185 to 0.000187) |
| torch_conv | **0.285** (0.23 to 0.309) | - | - |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| bash_loop | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor (no AVX-512) | 3/3 | 375260 |
| bash_loop | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 1/1 | 599795 |
| bash_loop | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | AMD EPYC 9V74 80-Core Processor (no AVX-512) | 3/3 | 375803 |
| bash_loop | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | Intel(R) Xeon(R) 6975P-C | 1/1 | 601130 |
| torch_conv | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_conv | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | 1/1 | 2184 |
| torch_conv | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_conv | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 1/1 | 3623 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| bash_loop | Intel | AMD, no AVX-512 | 5 | **0** (0 to 0) | **0** (0 to 0) | **14** (13 to 15) | - | 0 |
| in_handler | Intel | AMD, no AVX-512 | 3 | **0** (0 to 0) | **0** (0 to 0) | **8** (8 to 8) | - | 0 |
| torch_conv | Intel | AMD, no AVX-512 | 3 | **946** (946 to 946) | **0** (0 to 0) | **623** (615 to 627) | - | 0 |

## Failures of transplant (first and second wakes): none



## Failures of the control with the software model outside the program (`transplant+trap`): none



## Failures of the software-only control (`transplant+soft`), which is not the normal mode: none



## Failures of plain CRIU between machines that both have AVX-512: 2

- `criu`: **in_handler** `snap-3/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): wrong line, 6889 good lines; first bad: {"line": 0, "got": "m 3575 a4b6081cd0209748", "want": "m 3575 a63216858ef493d8", "stream": "m"}
- `criu`: **in_handler** `snap-3/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): wrong line, 6895 good lines; first bad: {"line": 0, "got": "m 12021 5af6f6a19cb168be", "want": "m 12021 b6266e7bf42bb1b1", "stream": "m"}

## How the other tools failed (most common last words)

- criu: 2 x ('dead', ('traps: in_handler[1568347] trap invalid opcode ip:55a6e71f15e9 sp:7fff76d938e8 error:0 in in_handler[15e9,55a6',), 'None', '')
- criu: 2 x ('dead', ('traps: in_handler[1566993] trap invalid opcode ip:56087b2085e9 sp:7ffd44af06e8 error:0 in in_handler[15e9,5608',), 'None', '')
- criu: 1 x ('dead', ('traps: bash[1001674] trap invalid opcode ip:7fed6479b436 sp:7ffe20f2d9f8 error:0 in libc.so.6[19b436,7fed64628',), 'None', '')
- criu: 1 x ('dead', ('traps: bash[1001674] trap invalid opcode ip:7fed6479bc46 sp:7ffe20f2dba8 error:0 in libc.so.6[19bc46,7fed64628',), 'None', '')
- criu: 1 x ('dead', ('traps: bash[1001674] trap invalid opcode ip:7fed6479bc46 sp:7ffe20f2d968 error:0 in libc.so.6[19bc46,7fed64628',), 'None', '')
- criu: 1 x ('dead', ('traps: in_handler[1568347] trap invalid opcode ip:55a6e71f14c0 sp:7fff76d94028 error:0 in in_handler[14c0,55a6',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 264970 | 15.03 |  |
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 265597 | 15.01 |  |
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+soft | identical | 65 | 15.0 |  |
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+trap | identical | 265509 | 15.05 |  |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 266585 | 15.01 |  |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 265158 | 15.01 |  |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 265303 | 15.01 |  |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 264950 | 15.01 |  |
| bash_loop | snap-12 0 | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-12 0 | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | AMD EPYC 9V74 80-Core Processor | transplant | identical | 277299 | 15.02 |  |
| bash_loop | snap-12 0 | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 277307 | 15.01 |  |
| bash_loop | snap-12 0 | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | AMD EPYC 9V74 80-Core Processor | transplant+soft | identical | 65 | 15.0 |  |
| bash_loop | snap-12 0 | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | AMD EPYC 9V74 80-Core Processor | transplant+trap | identical | 276985 | 15.03 |  |
| bash_loop | snap-12 1 | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| bash_loop | snap-12 1 | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | AMD EPYC 9V74 80-Core Processor | transplant | identical | 278469 | 15.01 |  |
| bash_loop | snap-12 1 | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 277172 | 15.01 |  |
| bash_loop | snap-12 2 | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.01 |  |
| bash_loop | snap-12 2 | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | AMD EPYC 9V74 80-Core Processor | transplant | identical | 275416 | 15.01 |  |
| bash_loop | snap-12 2 | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 278091 | 15.01 |  |
| in_handler | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 18876 | 15.0 |  |
| in_handler | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 18981 | 15.0 |  |
| in_handler | snap-3 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-3 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 18719 | 15.0 |  |
| in_handler | snap-3 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 18782 | 15.0 |  |
| in_handler | snap-3 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-3 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 18786 | 15.0 |  |
| in_handler | snap-3 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 18737 | 15.0 |  |
| in_handler | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 16400 | 15.0 |  |
| in_handler | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 16507 | 15.0 |  |
| in_handler | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 16526 | 15.01 |  |
| in_handler | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 16361 | 15.0 |  |
| in_handler | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 16545 | 15.0 |  |
| in_handler | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 16439 | 15.01 |  |
| torch_conv | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 457 | 15.0 |  |
| torch_conv | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 477 | 15.0 |  |
| torch_conv | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 462 | 15.0 |  |
| torch_conv | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 472 | 15.0 |  |
| torch_conv | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 459 | 15.0 |  |
| torch_conv | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant+cached | identical | 475 | 15.0 |  |
| torch_conv | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 426 | 15.0 |  |
| torch_conv | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 472 | 15.01 |  |
| torch_conv | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 432 | 15.0 |  |
| torch_conv | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 473 | 15.0 |  |
| torch_conv | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_conv | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 442 | 15.0 |  |
| torch_conv | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant+cached | identical | 469 | 15.0 |  |
| bash_loop | snap-1 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 560896 | 15.02 |  |
| bash_loop | snap-1 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 561439 | 15.04 |  |
| bash_loop | snap-1 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 561996 | 15.03 |  |
| bash_loop | snap-12 0 | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | Intel(R) Xeon(R) 6975P-C | control | identical | 565049 | 15.02 |  |
| bash_loop | snap-12 1 | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | Intel(R) Xeon(R) 6975P-C | control | identical | 564874 | 15.02 |  |
| bash_loop | snap-12 2 | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | Intel(R) Xeon(R) 6975P-C | control | identical | 564081 | 15.02 |  |
| in_handler | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6889 | 15.0 |  |
| in_handler | snap-3 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 20005 | 15.0 |  |
| in_handler | snap-3 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6895 | 15.0 |  |
| in_handler | snap-8 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 28029 | 15.0 |  |
| in_handler | snap-8 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27942 | 15.0 |  |
| in_handler | snap-8 2 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 28015 | 15.0 |  |
| torch_conv | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 1795 | 15.0 |  |
| torch_conv | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 1794 | 15.0 |  |
| torch_conv | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 1792 | 15.0 |  |
| torch_conv | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 2830 | 15.0 |  |
| torch_conv | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 2798 | 15.0 |  |
| torch_conv | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 2732 | 15.0 |  |

</details>

## Not captured, not woken


Machines: Intel(R) Xeon(R) 6975P-C (AVX-512) x3; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x1; Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz (AVX-512) x1; AMD EPYC 9V45 96-Core Processor (AVX-512) x1; AMD EPYC 9V74 80-Core Processor (no AVX-512) x2; AMD EPYC 7763 64-Core Processor (no AVX-512) x1
