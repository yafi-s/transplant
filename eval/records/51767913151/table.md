Tool: 3a82c9e. Woken on: AMD EPYC 7763 64-Core Processor, AMD EPYC 9V74 80-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|
| torch_tf | 18 | 0 / 0 of 144 | **0**/90, 89 dead, 1 restore failed | **90**/90 | **192**/234, 42 different |
| in_handler (constructed) | 18 | 1 / 17 of 18 | **0**/90, 90 dead | **80**/90, 10 different | **114**/234, 120 different |

## Totals

| | criu | transplant | control |
|---|---|---|---|
| All real programs | 0/90 (0-4 %) | 90/90 (96-100 %) | 192/234 (77-86 %) |
| Only snapshots whose control was identical | 0/90 (0-4 %) | 90/90 (96-100 %) | |
| Only snapshots with a thread at or near AVX-512 | - | - | |
| Constructed programs | 0/180 (0-2 %) | 170/180 (90-97 %) | 285/468 (56-65 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| torch_tf | 150, 167 | - | 0 | - | - | 174 | 0 | 90/90 | 0 | - |
| in_handler | 3017, 3286 | - | 0 | - | - | 4 | 0 | 83/90 | 0 | - |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|

## Between machines that both have AVX-512

| Program | From | To | criu | transplant |
|---|---|---|---|---|
| in_handler | AMD | AMD | **54**/54 | **54**/54 |
| in_handler | AMD | Intel | **7**/63, 56 different | **63**/63 |
| in_handler | Intel | AMD | **6**/54, 48 different | **54**/54 |
| in_handler | Intel | Intel | **47**/63, 16 different | **63**/63 |
| torch_ops | AMD | AMD | **54**/54 | **54**/54 |
| torch_ops | AMD | Intel | **0**/63, 63 different | **63**/63 |
| torch_ops | Intel | AMD | **54**/54 | **54**/54 |
| torch_ops | Intel | Intel | **63**/63 | **63**/63 |
| torch_tf | AMD | AMD | **36**/36 | **36**/36 |
| torch_tf | AMD | Intel | **0**/42, 42 different | **42**/42 |
| torch_tf | Intel | AMD | **72**/72 | **72**/72 |
| torch_tf | Intel | Intel | **84**/84 | **84**/84 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| in_handler | AMD | Intel | 63 | **0** (0 to 0) | **0** (0 to 0) | **5** (5 to 7) | **0.945** (0.884 to 1.04) | 0 |
| in_handler | Intel | AMD | 54 | **0** (0 to 0) | **0** (0 to 0) | **6** (5 to 7) | **0.967** (0.958 to 1.01) | 0 |
| in_handler | Intel | AMD, no AVX-512 | 45 | **0** (0 to 0) | **0** (0 to 0) | **8** (8 to 11) | - | 0 |
| torch_ops | AMD | Intel | 63 | **946** (946 to 946) | **0** (0 to 0) | **431** (408 to 582) | **0.87** (0.821 to 0.957) | 0 |
| torch_ops | Intel | AMD | 54 | **946** (946 to 946) | **0** (0 to 0) | **500** (434 to 538) | **0.994** (0.892 to 1.06) | 0 |
| torch_ops | Intel | AMD, no AVX-512 | 45 | **946** (946 to 946) | **0** (0 to 0) | **639** (623 to 734) | - | 0 |
| torch_tf | AMD | Intel | 42 | **946** (946 to 946) | **0** (0 to 0) | **435** (410 to 591) | **0.779** (0.706 to 1.02) | 0 |
| torch_tf | Intel | AMD | 72 | **946** (946 to 946) | **0** (0 to 0) | **508** (424 to 540) | **1** (0.908 to 1.35) | 0 |
| torch_tf | Intel | AMD, no AVX-512 | 60 | **946** (946 to 946) | **0** (0 to 0) | **644** (624 to 698) | - | 0 |

## Every failure of transplant

- **in_handler** `snap-10/in_handler.tar.zst` snap1, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different, 3585 good lines; first bad: {"line": 0, "got": "m 8790 79044d75d70f9e7a", "want": "m 8790 48244183b42be760", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 32, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 9000 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x56377a81e4c0\n           1 enter at 0x56377a81e5e9\n           1 enter at 0x7f05709986c0\n           1 enter at 0x7f057099b244\n           1 enter at 0x7f05709a1e84\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different, 3570 good lines; first bad: {"line": 0, "got": "m 5454 cefaef75c5d4b9ba", "want": "m 5454 4bd0985d621a9412", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 7243 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x55e70b5414c0\n           1 enter at 0x55e70b5415e9\n           1 enter at 0x7f776dd986c0\n           1 enter at 0x7f776dd9b244\n           1 enter at 0x7f776dda1e84\n'` stderr: `''`
- **in_handler** `snap-10/in_handler.tar.zst` snap1, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 9V74 80-Core Processor (`res-tgt-16`): different, 3164 good lines; first bad: {"line": 0, "got": "m 8790 79044d75d70f9e7a", "want": "m 8790 48244183b42be760", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 9503 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x56377a81e4c0\n           1 enter at 0x56377a81e5e9\n           1 enter at 0x7f05709986c0\n           1 enter at 0x7f057099b244\n           1 enter at 0x7f05709a1e84\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor (`res-tgt-16`): different, 3171 good lines; first bad: {"line": 0, "got": "m 5454 91d4ddd1bd9ecb99", "want": "m 5454 4bd0985d621a9412", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 8445 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x55e70b5414c0\n           1 enter at 0x55e70b5415e9\n           1 enter at 0x7f776dd986c0\n           1 enter at 0x7f776dd9b244\n           1 enter at 0x7f776dda1e84\n'` stderr: `''`
- **in_handler** `snap-10/in_handler.tar.zst` snap1, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-2`): different, 3483 good lines; first bad: {"line": 0, "got": "m 8790 79044d75d70f9e7a", "want": "m 8790 48244183b42be760", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 9066 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x56377a81e4c0\n           1 enter at 0x56377a81e5e9\n           1 enter at 0x7f05709986c0\n           1 enter at 0x7f057099b244\n           1 enter at 0x7f05709a1e84\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-2`): different, 3558 good lines; first bad: {"line": 0, "got": "m 5454 7066500df4a7260d", "want": "m 5454 4bd0985d621a9412", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 8527 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x55e70b5414c0\n           1 enter at 0x55e70b5415e9\n           1 enter at 0x7f776dd986c0\n           1 enter at 0x7f776dd9b244\n           1 enter at 0x7f776dda1e84\n'` stderr: `''`
- **in_handler** `snap-10/in_handler.tar.zst` snap1, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-4`): different, 3213 good lines; first bad: {"line": 0, "got": "m 8790 79044d75d70f9e7a", "want": "m 8790 48244183b42be760", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 9106 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x56377a81e4c0\n           1 enter at 0x56377a81e5e9\n           1 enter at 0x7f05709986c0\n           1 enter at 0x7f057099b244\n           1 enter at 0x7f05709a1e84\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-4`): different, 3296 good lines; first bad: {"line": 0, "got": "m 5454 744ebec1fb7daa3e", "want": "m 5454 4bd0985d621a9412", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 48, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 7342 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x55e70b5414c0\n           1 enter at 0x55e70b5415e9\n           1 enter at 0x7f776dd986c0\n           1 enter at 0x7f776dd9b244\n           1 enter at 0x7f776dda1e84\n'` stderr: `''`
- **in_handler** `snap-10/in_handler.tar.zst` snap1, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-7`): different, 3103 good lines; first bad: {"line": 0, "got": "m 8790 79044d75d70f9e7a", "want": "m 8790 48244183b42be760", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 9267 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x56377a81e4c0\n           1 enter at 0x56377a81e5e9\n           1 enter at 0x7f05709986c0\n           1 enter at 0x7f057099b244\n           1 enter at 0x7f05709a1e84\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-7`): different, 3017 good lines; first bad: {"line": 0, "got": "m 5454 8d5d1c9e26c2e61d", "want": "m 5454 4bd0985d621a9412", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 7155 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x55e70b5414c0\n           1 enter at 0x55e70b5415e9\n           1 enter at 0x7f776dd986c0\n           1 enter at 0x7f776dd9b244\n           1 enter at 0x7f776dda1e84\n'` stderr: `''`

## How the other tools failed (most common last words)

- criu: 15 x ('dead', ('traps: in_handler[1565724] trap invalid opcode ip:55e1f0eb85e9 sp:7fffdaf92fe8 error:0 in in_handler[15e9,55e1',), 'None', '')
- criu: 15 x ('dead', ('traps: in_handler[1563820] trap invalid opcode ip:5596451b25e9 sp:7fffd1d0f268 error:0 in in_handler[15e9,5596',), 'None', '')
- criu: 15 x ('dead', ('traps: in_handler[1567705] trap invalid opcode ip:56179eddc5e9 sp:7ffef92d6228 error:0 in in_handler[15e9,5617',), 'None', '')
- criu: 15 x ('dead', ('traps: python3.12[1202457] trap invalid opcode ip:7f43f83a1e84 sp:7ffc171725a8 error:0 in libc.so.6[1a1e84,7f4',), 'None', '')
- criu: 10 x ('dead', ('traps: in_handler[1566329] trap invalid opcode ip:56377a81e5e9 sp:7ffc5e68e428 error:0 in in_handler[15e9,5637',), 'None', '')
- criu: 10 x ('dead', ('traps: in_handler[1568975] trap invalid opcode ip:55ca363b25e9 sp:7fffcfbd6f68 error:0 in in_handler[15e9,55ca',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3580 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 3111 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3502 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3331 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3078 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | different | 3585 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | different | 3164 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | different | 3483 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | different | 3213 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | different | 3103 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3575 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 3131 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3584 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3174 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3143 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3512 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 3145 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3552 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3246 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3084 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3550 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 3153 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3512 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3307 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3089 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3551 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 3146 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3560 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3280 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3135 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3519 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 3125 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3513 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3246 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3108 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3555 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 3117 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3516 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3270 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3088 | 15.01 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3557 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 3126 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3492 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3291 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3094 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3569 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 3132 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3518 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3382 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3160 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3603 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 3130 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3558 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3413 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3111 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3557 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 3108 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3493 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3281 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3129 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 3570 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | different | 3171 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 3558 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 3296 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 3017 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3517 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 3120 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3468 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3389 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3085 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3574 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 3138 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3489 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3370 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3108 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3575 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 3138 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3551 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3337 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3109 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3550 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 3149 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3529 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3262 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3116 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3576 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 3139 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3481 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3245 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3077 | 15.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 42112 | 15.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 35903 | 15.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 39860 | 15.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 38836 | 15.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 42460 | 15.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 42449 | 15.01 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 38516 | 15.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 40325 | 15.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 44606 | 15.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 43668 | 15.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 44272 | 15.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 41144 | 15.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 42320 | 15.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 44315 | 15.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 44644 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 45276 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 40046 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 42415 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 44582 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 44415 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 44910 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 41075 | 15.01 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 43330 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 43123 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 44760 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 44344 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 38839 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 42537 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 44632 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 43322 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 73986 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 65552 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 70990 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 71889 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 72595 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 74804 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 67397 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 73359 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 69345 | 15.01 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 72179 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 74791 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 65226 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 73456 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 73192 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 71792 | 15.01 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 45040 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 39520 | 15.01 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 44516 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 45164 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 44676 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 44739 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 40572 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 43947 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 43788 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 41835 | 15.01 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 44728 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 44643 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 44416 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 44544 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 43817 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 76040 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 71281 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 72528 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 72429 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 70764 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 75628 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 67020 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 72966 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 71053 | 15.01 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 71443 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 74870 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 69775 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 73807 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 71218 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 73294 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 74981 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 66217 | 15.01 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 74306 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 71606 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 72364 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 76189 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 66542 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 74880 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 73669 | 15.01 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 71399 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 75658 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 66488 | 15.01 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 75208 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 71475 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 69573 | 15.01 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 167 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 152 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 169 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 164 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 166 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | restore_failed | 0 | 0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 167 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 150 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 164 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 162 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 163 | 15.01 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 168 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 154 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 166 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 165 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 163 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 599 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 542 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 586 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 605 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 621 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 608 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 570 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 603 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 605 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 577 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 586 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 570 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 593 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 590 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 618 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 170 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 155 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 169 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 164 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 167 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 164 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 152 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 165 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 164 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 167 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 168 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 153 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 166 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 163 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 166 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 167 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 152 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 169 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 161 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 167 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 165 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 156 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 166 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 164 | 15.01 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 164 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 166 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 151 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 167 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 161 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 164 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 632 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 600 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 639 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 621 | 15.01 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 620 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 617 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 585 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 597 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 575 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 613 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 629 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant | identical | 576 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 601 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 604 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 615 | 15.01 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 169 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 155 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 165 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 166 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 166 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 166 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 153 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 167 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 166 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 166 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 167 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant | identical | 152 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 168 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 168 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 163 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9392 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6894 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8196 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31380 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 25979 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31163 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9436 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9402 | 15.01 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26068 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26101 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26098 | 15.01 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9354 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9393 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26049 | 15.01 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19929 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23334 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29705 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25260 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30549 | 15.01 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25487 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26230 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25025 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25312 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25173 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25331 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25532 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27856 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 20517 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24195 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31075 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26151 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31659 | 15.01 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27991 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 28054 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26103 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26209 | 15.01 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26126 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27874 | 15.01 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27959 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26930 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19794 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23328 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30064 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25287 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31169 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 24928 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25638 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25232 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25315 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25385 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27306 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25113 | 15.01 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9410 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6911 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8203 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30951 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26109 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31672 | 15.01 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9420 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9414 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26153 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26186 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26130 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9400 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9378 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26201 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 20010 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23281 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30311 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25181 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30920 | 15.01 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26265 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26556 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25348 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25167 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25397 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25261 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25930 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27928 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6903 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8200 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10480 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8832 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10521 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 28021 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27938 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8845 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8825 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8840 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27922 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27867 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25301 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19267 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23322 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30315 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25190 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31051 | 15.01 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25205 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25969 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25222 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25267 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25373 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26264 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 24974 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27972 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6893 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8201 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10541 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8842 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10653 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 28030 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 28018 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8837 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8872 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8831 | 15.01 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27932 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27846 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26046 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19162 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23289 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30321 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25251 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30953 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26073 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25684 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25143 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25203 | 15.01 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25228 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25809 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25140 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 28029 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6932 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8205 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10639 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8851 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10684 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27943 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 28020 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8871 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8863 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8790 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27890 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27771 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25303 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19067 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23322 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31145 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25163 | 15.01 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30662 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26314 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26827 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25183 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25238 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25261 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26703 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26297 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27938 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6887 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8194 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10571 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8828 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10634 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27939 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27999 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8857 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8823 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8862 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 28006 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27881 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25938 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19316 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23341 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30988 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25269 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31098 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25605 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27080 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25233 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25199 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25257 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25131 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25644 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27954 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6925 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8219 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10645 | 15.01 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8813 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10674 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27877 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27921 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8841 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8811 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8819 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27916 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27703 | 15.01 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25438 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 18853 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23332 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30767 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25310 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31367 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26121 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26392 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25105 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25205 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25367 | 15.01 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25240 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25796 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27941 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6914 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8211 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10508 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8871 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10770 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27835 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27945 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8857 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8876 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8805 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27914 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27739 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25170 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19025 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23315 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30733 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25228 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31310 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26563 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26805 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25190 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25282 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25331 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27087 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25083 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9375 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6929 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8210 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30810 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26147 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31813 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9408 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9352 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26101 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26172 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26171 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9344 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9380 | 15.01 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25740 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19298 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23330 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29925 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25512 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31114 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25224 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26260 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25289 | 15.01 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25139 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25152 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26803 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25758 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9394 | 15.01 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6916 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8182 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31193 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26168 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 32168 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9415 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9421 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26111 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26137 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26092 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9391 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9370 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25879 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19637 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23281 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30583 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25140 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31519 | 15.01 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25434 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26634 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25240 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25206 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25284 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26399 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25884 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9380 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6869 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8187 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31074 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26179 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31862 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9400 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9375 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26099 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26098 | 15.01 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26166 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9370 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9401 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25965 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 18866 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23323 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30361 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25258 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30139 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26532 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26732 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25113 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25047 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25375 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26602 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26650 | 15.01 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27970 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 20591 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24176 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 30813 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 26143 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 30825 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27927 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27939 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 26084 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 26161 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 26073 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27793 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 28001 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25419 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19575 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23322 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30244 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25303 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30099 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26155 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25396 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25166 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25200 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25316 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25844 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25585 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27903 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7094 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8196 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10335 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8881 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10550 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 28046 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27972 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8841 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8840 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8872 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27827 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27994 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26056 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19559 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23371 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29901 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25207 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30121 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26325 | 15.01 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25035 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25264 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25181 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25172 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25567 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25923 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27826 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7169 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8207 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10274 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8863 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10557 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27955 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27845 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8873 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8860 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8841 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27761 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27755 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25613 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19826 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23287 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30073 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25212 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30959 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 24528 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25805 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25322 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25083 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25254 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25628 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25295 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9393 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6868 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8197 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31309 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26146 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31498 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9400 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9417 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26140 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26119 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26034 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9379 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9378 | 15.01 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27165 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19034 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23311 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30294 | 15.01 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25259 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30476 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26114 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26450 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25286 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25127 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25332 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 24606 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25522 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9410 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6869 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8184 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31010 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26090 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31301 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9402 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9372 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26111 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26100 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26181 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9405 | 15.01 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9409 | 15.01 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26893 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19074 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23280 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30363 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25222 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30588 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25911 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25664 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25413 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25237 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25275 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25672 | 15.01 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25818 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9408 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6924 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8197 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31709 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26217 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31462 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9419 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9371 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26106 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26126 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26133 | 15.01 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9427 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9386 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25847 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 18958 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23303 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30357 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25398 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31059 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25538 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25708 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25117 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25214 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25269 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25230 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25475 | 15.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 130074 | 15.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 99747 | 15.01 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 70539 | 15.01 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 171780 | 15.01 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 121662 | 15.01 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 176684 | 15.01 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 131673 | 15.01 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 130253 | 15.01 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 123972 | 15.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 110980 | 15.01 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 127237 | 15.01 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 128786 | 15.01 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 131331 | 15.01 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 137900 | 15.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 105992 | 15.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 76681 | 15.01 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 165987 | 15.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 116661 | 15.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 173951 | 15.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 133764 | 15.01 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 135888 | 15.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 125580 | 15.01 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 110800 | 15.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 125454 | 15.01 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 134806 | 15.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 136360 | 15.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 135197 | 15.01 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 104230 | 15.01 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 77812 | 15.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 174871 | 15.01 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 130492 | 15.01 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 184673 | 15.01 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 134582 | 15.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 137885 | 15.01 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 126812 | 15.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 122616 | 15.01 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 130281 | 15.01 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 135309 | 15.01 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 134792 | 15.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 135688 | 15.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 105321 | 15.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 73690 | 15.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 173165 | 15.01 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 125024 | 15.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 177676 | 15.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 136369 | 15.01 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 134281 | 15.01 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 125425 | 15.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 110724 | 15.01 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 127149 | 15.01 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 133044 | 15.01 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 135309 | 15.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 138292 | 15.01 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 106258 | 15.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 75028 | 15.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 177634 | 15.01 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 126248 | 15.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 181464 | 15.01 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 133704 | 15.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 135085 | 15.02 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 130785 | 15.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 121676 | 15.01 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 129248 | 15.01 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 135284 | 15.02 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 137496 | 15.01 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 136778 | 15.01 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 105880 | 15.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 74101 | 15.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 171887 | 15.01 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 123833 | 15.01 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 171920 | 15.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 136797 | 15.01 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 135448 | 15.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 126587 | 15.01 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 115777 | 15.01 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 126976 | 15.01 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 135237 | 15.01 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 137576 | 15.02 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 136397 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 105764 | 15.01 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 75739 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 174106 | 15.01 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 128333 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 183199 | 15.01 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 136831 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 138147 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 129228 | 15.01 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 119052 | 15.01 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 129477 | 15.01 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 136145 | 15.01 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 136984 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 134801 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 104627 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 75652 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 169129 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 126715 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 170522 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 136338 | 15.01 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 137518 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 120760 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 111362 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 124991 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 133471 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 135753 | 15.01 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 135954 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 103033 | 15.01 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 72702 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 177506 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 130298 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 179722 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 137226 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 136346 | 15.01 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 128814 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 113754 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 128702 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 134751 | 15.01 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 136263 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 136444 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 105491 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 73751 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 168952 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 127906 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 169434 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 136191 | 15.01 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 138069 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 124067 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 113334 | 15.01 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 122581 | 15.01 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 133022 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 138207 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 134966 | 15.01 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 106179 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 74820 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 171393 | 15.01 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 131043 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 180491 | 15.01 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 139139 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 135455 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 130472 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 118809 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 129753 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 135682 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 136298 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 135482 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 104603 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 74610 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 169491 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 126174 | 15.01 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 173842 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 135735 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 135778 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 121578 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 105970 | 15.01 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 124243 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 134537 | 15.01 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 137222 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 16 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 16 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 16 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 151241 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 114520 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 155581 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 16 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 16 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 106848 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 112155 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 112684 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 16 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 16 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 100764 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 76622 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 63268 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 152940 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 113413 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 156440 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 100616 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 101540 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 107634 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 113943 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 115204 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 99624 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 101231 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 4 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 4 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 4 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 151005 | 15.01 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 114848 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 155656 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 4 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 4 | 15.01 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 105589 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 113933 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 115368 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 4 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 4 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 101784 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 77191 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 62569 | 15.01 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 153022 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 112924 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 153188 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102895 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102304 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 107944 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 112448 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 115166 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 101164 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 101880 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 2 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 2 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 153230 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 114891 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 158897 | 15.01 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.01 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 105314 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 111930 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 114692 | 15.01 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102271 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 75235 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 63812 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 152458 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 113842 | 15.01 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 161357 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 103727 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102703 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 107743 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 113010 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 114118 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 100786 | 15.01 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 101699 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 138432 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 106678 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 75731 | 15.01 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 179212 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 127541 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 189408 | 15.01 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 136540 | 15.01 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 134531 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 121631 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 124252 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 127789 | 15.01 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 133105 | 15.01 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 137387 | 15.01 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 137188 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 106221 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 76015 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 173784 | 15.01 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 123282 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 179272 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 135293 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 136432 | 15.01 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 111528 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 120621 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 122264 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 133751 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 136008 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 132348 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 105123 | 15.01 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 75219 | 15.01 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 176019 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 128743 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 184447 | 15.01 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 136835 | 15.01 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 135559 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 118259 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 125791 | 15.01 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 127915 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 134060 | 15.01 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 137519 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 135210 | 15.01 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 104819 | 15.01 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 74492 | 15.01 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 165759 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 123996 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 179072 | 15.01 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 135383 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 136795 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 117864 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 124279 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 123363 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 132743 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 136851 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 138208 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 105261 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 74984 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 184320 | 15.01 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 131680 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 185049 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 135249 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 137536 | 15.01 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 123141 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 130224 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 128416 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 134344 | 15.01 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 135608 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 137056 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 106381 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 74617 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 175444 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 126560 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 180272 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 135791 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 136133 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 114500 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 122513 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 126148 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 135213 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 135670 | 15.01 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 24 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 24 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 24 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 157508 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 111937 | 15.01 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 160099 | 15.01 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 24 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 24 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 106868 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 111981 | 15.01 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 115536 | 15.01 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 24 | 15.01 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 24 | 15.01 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102197 | 15.01 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 77024 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 62992 | 15.01 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 156808 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 113944 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 161208 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 103761 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102364 | 15.01 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 103972 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 106845 | 15.01 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 113504 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 100512 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102672 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 3 | 15.01 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 3 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 3 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 147895 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 111191 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 156759 | 15.01 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 3 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 3 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 104903 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 106807 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 111683 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 3 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 3 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102075 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 76695 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 62343 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 149580 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 115308 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 159936 | 15.01 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102340 | 15.01 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102311 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 100884 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 104679 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 110495 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102831 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 101687 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 2 | 15.01 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 2 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 149071 | 15.01 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 115777 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 162646 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 103434 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 107002 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 113106 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 101973 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 77029 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 63467 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 152710 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 113146 | 15.01 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 159830 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 100898 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102130 | 15.01 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 104402 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 106930 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 112093 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102170 | 15.01 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 101822 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 24 | 15.01 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 24 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 24 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 153452 | 15.01 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 116474 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 154720 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 24 | 15.01 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 24 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 101997 | 15.01 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 107080 | 15.01 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 112049 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 24 | 15.01 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 24 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 103008 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 77889 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 63188 | 15.01 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 153980 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 115185 | 15.01 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 156640 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102336 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 97330 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 105624 | 15.01 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 112429 | 15.01 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 112750 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 97713 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 100976 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 13 | 15.01 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 13 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 13 | 15.01 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 148768 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 114717 | 15.01 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 159184 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 13 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 13 | 15.01 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 100613 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 104357 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 111590 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 13 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 13 | 15.01 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102229 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 77066 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 63961 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 151982 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 113441 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 162691 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102089 | 15.01 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102461 | 15.01 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 108669 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 109185 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 112038 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102533 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102830 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 3 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 3 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 3 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 143557 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 114143 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 160805 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 3 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 3 | 15.01 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 113111 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 98956 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 110935 | 15.01 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 3 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 3 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 100931 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 77647 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 62747 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 152657 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 113895 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 159952 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 101130 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102455 | 15.01 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 109620 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 99547 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 113904 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 102479 | 15.01 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 101936 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1303 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1055 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 818 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1522 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 993 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1752 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1274 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1345 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 986 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 911 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1020 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1319 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1318 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1299 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1050 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 811 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1446 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 991 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1764 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1305 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1353 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 910 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 879 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 984 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1319 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1341 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1320 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1029 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 800 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1505 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1004 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1833 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1305 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1324 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 955 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 935 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1013 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1335 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1304 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1301 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1044 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 809 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1443 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 983 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1839 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1316 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1312 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 920 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 903 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 961 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1339 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1341 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1333 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1040 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 811 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1549 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1033 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1880 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1274 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1359 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 963 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 953 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1004 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1314 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1344 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1343 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1057 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 792 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1486 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1011 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1850 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1280 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1359 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 927 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 907 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 965 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1334 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1348 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 922 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 845 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1046 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 753 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 752 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 809 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 591 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 454 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 544 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 903 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 818 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1137 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 624 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 649 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 783 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 749 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 802 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 636 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 593 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 885 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 784 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1118 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 744 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 708 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 734 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 583 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 479 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 522 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 898 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 796 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1039 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 587 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 608 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 775 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 749 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 821 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 634 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 636 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 918 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 821 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1101 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.01 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 773 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 697 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 802 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 639 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 458 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 555 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 935 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 806 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1168 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 571 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 631 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 783 | 15.01 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 770 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 805 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 635 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 590 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1315 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1027 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 822 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1507 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1018 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1849 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1260 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1337 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 954 | 15.01 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 935 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1018 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1298 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1287 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1322 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1034 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 828 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1476 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 982 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1821 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1274 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1340 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 947 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 899 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1000 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1320 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1279 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1319 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1015 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 823 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1537 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 993 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1836 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1230 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1320 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 972 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 950 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1027 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1289 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1296 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1322 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1044 | 15.01 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 823 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1485 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 959 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1832 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1232 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1346 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 971 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 917 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 950 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1318 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1293 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1331 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1047 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 799 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1495 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1010 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1888 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1257 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1363 | 15.01 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 986 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 938 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1019 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1307 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1283 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1332 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1038 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 821 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1434 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 949 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1672 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1281 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1347 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 960 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 917 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 991 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1313 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1300 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1299 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1032 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 813 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1494 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 979 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1758 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1244 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1314 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 988 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 999 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1016 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1304 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1260 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1322 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1019 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 819 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1478 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 936 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1608 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1235 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1319 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 908 | 15.01 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 952 | 15.01 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 962 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1277 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1268 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1297 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1020 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 808 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1442 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 966 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1648 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1227 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1293 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 958 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 966 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 992 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1266 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1250 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1290 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1030 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 799 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1415 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 955 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1658 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1282 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1301 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 917 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 953 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 961 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1269 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1271 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1310 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1029 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 814 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1663 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 992 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1750 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1277 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1295 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 946 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1001 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1003 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1273 | 15.01 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1282 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1306 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1015 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 815 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1771 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 956 | 15.01 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1712 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1290 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1286 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 907 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 939 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 960 | 15.01 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1265 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1241 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1129 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 773 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1118 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 774 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 818 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 823 | 15.01 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.01 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 639 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 481 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 547 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1048 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 825 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1172 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 628 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 632 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 772 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 774 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 809 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 615 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 619 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 951 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 803 | 15.01 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1041 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 770 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 780 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 764 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 642 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 477 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 552 | 15.01 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 959 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 808 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1161 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 609 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 648 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 781 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 794 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 778 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 611 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 581 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 0 | 15.01 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 939 | 15.01 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 824 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1170 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 714 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 842 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 830 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 638 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 449 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 552 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1048 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 833 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1154 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 620 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 622 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 727 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 827 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 789 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 589 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 581 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1317 | 15.01 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1037 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 826 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1800 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1018 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1743 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1308 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1340 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 687 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 982 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1032 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1249 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1262 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1282 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1033 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 823 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1735 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 985 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1785 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1306 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1318 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 915 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 971 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1019 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1295 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1293 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1345 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1033 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 827 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1702 | 15.01 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 999 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1783 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1298 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1305 | 15.01 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 962 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 949 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1056 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1292 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1278 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1343 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1035 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 826 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1600 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 968 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1625 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1298 | 15.01 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1325 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 912 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 936 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 997 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1317 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1277 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1333 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1050 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 824 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1677 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 990 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1861 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1298 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1312 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 961 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 995 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1050 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1323 | 15.01 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1281 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1317 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1035 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 822 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1608 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 958 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1733 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1303 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1301 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 913 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1002 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1030 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1304 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1296 | 15.0 |  |

</details>

## Not captured, not woken


Machines: Intel(R) Xeon(R) 6975P-C (AVX-512) x5; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x1; Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz (AVX-512) x1; AMD EPYC 9V45 96-Core Processor (AVX-512) x2; AMD EPYC 9V74 80-Core Processor (AVX-512) x4; AMD EPYC 7763 64-Core Processor (no AVX-512) x4; AMD EPYC 9V74 80-Core Processor (no AVX-512) x1
