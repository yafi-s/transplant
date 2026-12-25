Tool: 5555492, src/ as in main at f622d90. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|
| torch_tf | 18 | 0 / 0 of 144 | **0**/18, 17 dead, 1 restore failed | **17**/18, 1 dead | **18**/18 |
| in_handler (constructed) | 18 | 1 / 17 of 18 | **0**/18, 18 dead | **16**/18, 2 different | **10**/18, 8 different |

## Totals

| | criu | transplant | control |
|---|---|---|---|
| All real programs | 0/18 (0-18 %) | 17/18 (74-99 %) | 18/18 (82-100 %) |
| Only snapshots whose control was identical | 0/18 (0-18 %) | 17/18 (74-99 %) | |
| Only snapshots with a thread at or near AVX-512 | - | - | |
| Constructed programs | 0/36 (0-10 %) | 32/36 (75-96 %) | 25/36 (53-82 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| torch_tf | 0, 170 | **0.284** (0.264 to 1) | 17 | **12.4** (12 to 43.2) | **43.9** (41.7 to 47) | 153 | 0 | 17/18 | 0 | no, from line 0 |
| in_handler | 6411, 19638 | - | 0 | - | - | 4 | 0 | 16/18 | 0 | - |

Geometric mean of the medians of 1 real programs: **0.28**, on AMD EPYC 7763 64-Core Processor. 

### Cold start

Seconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. "Woken again": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).

| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |
|---|---:|---:|---:|---:|---:|---:|---:|
| torch_tf | 17 | **0.956** (0.356 to 1.58) | - | **4.05** (3.98 to 4.4) | **1.61** (0.517 to 3.31) | - | **4.05** (3.98 to 4.4) |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| torch_ops | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 3 | 3 |
| torch_ops | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 0/3, first difference at line 12 | 12 |
| torch_ops | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/6, first difference at line 3 | 3 |
| torch_ops | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 6/6 | 127520 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/9, first difference at line 3 | 3 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 0/3, first difference at line 12 | 12 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 0/6, first difference at line 12 | 12 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 3/3 | 976 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/3, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 3/3 | 1260 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/12, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 0/6, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 0/3, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 3/3 | 1623 |

## Between machines that both have AVX-512

| Program | From | To | criu | transplant |
|---|---|---|---|---|
| in_handler | AMD | AMD | **6**/6 | **6**/6 |
| in_handler | AMD | Intel | **0**/3, 3 different | **0**/3, 3 different |
| in_handler | Intel | AMD | **1**/6, 5 different | **1**/6, 5 different |
| in_handler | Intel | Intel | **3**/3 | **3**/3 |
| torch_ops | AMD | AMD | **6**/6 | **6**/6 |
| torch_ops | AMD | Intel | **0**/3, 3 different | **3**/3 |
| torch_ops | Intel | AMD | **9**/9 | **9**/9 |
| torch_tf | AMD | AMD | **6**/6 | **6**/6 |
| torch_tf | Intel | AMD | **9**/9 | **9**/9 |
| torch_tf | Intel | Intel | **3**/3 | **3**/3 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| in_handler | AMD | Intel | 3 | **0** (0 to 0) | **1** (1 to 1) | **6** (6 to 7) | **0.984** (0.98 to 0.992) | 0 |
| in_handler | Intel | AMD | 6 | **0** (0 to 0) | **1** (1 to 1) | **6** (5 to 6) | **0.981** (0.953 to 1) | 0 |
| in_handler | Intel | AMD, no AVX-512 | 9 | **0** (0 to 0) | **1** (1 to 1) | **8** (8 to 8) | - | 0 |
| torch_ops | AMD | Intel | 3 | **946** (946 to 946) | **1,293** (1,293 to 1,293) | **477** (474 to 528) | **0.889** (0.871 to 0.924) | 0 |
| torch_ops | Intel | AMD | 9 | **946** (946 to 946) | **1,293** (1,293 to 1,293) | **511** (454 to 520) | **0.987** (0.899 to 1.05) | 0 |
| torch_ops | Intel | AMD, no AVX-512 | 9 | **946** (946 to 946) | **1,293** (1,293 to 1,293) | **633** (628 to 638) | - | 0 |
| torch_tf | Intel | AMD | 9 | **946** (946 to 946) | **1,293** (1,293 to 1,293) | **503** (451 to 535) | **0.971** (0.93 to 1.07) | 0 |
| torch_tf | Intel | AMD, no AVX-512 | 12 | **946** (946 to 946) | **1,293** (1,293 to 1,293) | **636** (629 to 651) | - | 0 |

## Every failure of transplant

- **in_handler** `snap-10/in_handler.tar.zst` snap1, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different, 6430 good lines; first bad: {"line": 0, "got": "m 8790 79044d75d70f9e7a", "want": "m 8790 48244183b42be760", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 8974 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x56377a81e4c0\n           1 enter at 0x56377a81e5e9\n           1 enter at 0x7f05709986c0\n           1 enter at 0x7f057099b244\n           1 enter at 0x7f05709a1e84\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-12`): different, 6411 good lines; first bad: {"line": 0, "got": "m 5454 00085507f7d8fade", "want": "m 5454 4bd0985d621a9412", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 7062 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x55e70b5414c0\n           1 enter at 0x55e70b5415e9\n           1 enter at 0x7f776dd986c0\n           1 enter at 0x7f776dd9b244\n           1 enter at 0x7f776dda1e84\n'` stderr: `''`
- **torch_tf** `snap-10/torch_tf.tar.zst` snap2, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-16`): dead after 0.28 s, 0 good lines; first bad: null; stats {"traps": 6, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'transplant: 8 functions translated; instructions left to software in them: {}\n           1 enter at 0x7f10d0398694\n           1 enter at 0x7f10d039b044\n           1 enter at 0x7f10d039b436\n           1 enter at 0x7f10d039bc46\n           1 enter at 0x7f10d03a16d5\n           1 enter at 0x7f10d03a1e84\n'` stderr: `''`
- **torch_ops** `snap-6/torch_ops.tar.zst` snap1, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-2`): dead after 0.31 s, 1 good lines; first bad: null; stats {"traps": 6, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'transplant: 8 functions translated; instructions left to software in them: {}\n           1 enter at 0x7f387e198694\n           1 enter at 0x7f387e19b044\n           1 enter at 0x7f387e19b436\n           1 enter at 0x7f387e19bc46\n           1 enter at 0x7f387e1a16d5\n           1 enter at 0x7f387e1a1e84\n'` stderr: `''`
- **torch_ops** `snap-8/torch_ops.tar.zst` snap2, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-3`): dead after 0.27 s, 1 good lines; first bad: null; stats {"traps": 6, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'transplant: 8 functions translated; instructions left to software in them: {}\n           1 enter at 0x7f1c8d798694\n           1 enter at 0x7f1c8d79b044\n           1 enter at 0x7f1c8d79b436\n           1 enter at 0x7f1c8d79bc46\n           1 enter at 0x7f1c8d7a16d5\n           1 enter at 0x7f1c8d7a1e84\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor (`res-ctl-10`): different, 9618 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1854 us", "search: function table: 2 x 637 us", "search: read: 3 x 316 us", "search: scan: 3 x 46 us", "signal 14 event 0: 1505 x 4 us", "signal 18 event 0: 1 x 3 us", "signal 5 event 128: 1 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor (`res-ctl-10`): different, 9616 good lines; first bad: {"line": 0, "got": "m 9282 4126cb4d7b50e92f", "want": "m 9282 55bf204d5718dd6a", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1715 us", "search: function table: 2 x 518 us", "search: read: 3 x 292 us", "search: scan: 3 x 42 us", "signal 14 event 0: 1505 x 4 us", "signal 18 event 0: 1 x 3 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap2, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor (`res-ctl-10`): different, 9616 good lines; first bad: {"line": 0, "got": "m 13792 33701bbb8d449b15", "want": "m 13792 a3d2e19eb7d09dae", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1780 us", "search: function table: 2 x 536 us", "search: read: 3 x 304 us", "search: scan: 3 x 41 us", "signal 14 event 0: 1505 x 5 us", "signal 18 event 0: 1 x 3 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor (`res-ctl-14`): different, 10319 good lines; first bad: {"line": 0, "got": "m 6433 b6ee1396b711d3b6", "want": "m 6433 8a4d6281ba3c19bb", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1560 us", "search: function table: 2 x 492 us", "search: read: 3 x 258 us", "search: scan: 3 x 37 us", "signal 14 event 0: 1505 x 4 us", "signal 18 event 0: 1 x 3 us", "signal 5 event 128: 1 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap2, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor (`res-ctl-14`): different, 10434 good lines; first bad: {"line": 0, "got": "m 8615 5f1120ecf9bd97f0", "want": "m 8615 ed11a30a92dee82a", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1718 us", "search: function table: 2 x 492 us", "search: read: 3 x 271 us", "search: scan: 3 x 43 us", "signal 14 event 0: 1505 x 6 us", "signal 18 event 0: 1 x 3 us", "signal 5 event 128: 1 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-6/in_handler.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-17`): different, 8248 good lines; first bad: {"line": 0, "got": "m 4712 74243895b83c40b4", "want": "m 4712 623fed8520cf2f44", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2050 us", "search: function table: 2 x 823 us", "search: read: 3 x 315 us", "search: scan: 3 x 67 us", "signal 14 event 0: 1504 x 4 us", "signal 18 event 0: 1 x 5 us", "signal 5 event 128: 1 x 9 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-6/in_handler.tar.zst` snap1, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-17`): different, 8197 good lines; first bad: {"line": 0, "got": "m 7153 105c07fcc0f7e70b", "want": "m 7153 f679f4f1c9a038ff", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1852 us", "search: function table: 2 x 538 us", "search: read: 3 x 309 us", "search: scan: 3 x 67 us", "signal 14 event 0: 1504 x 4 us", "signal 18 event 0: 1 x 4 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-6/in_handler.tar.zst` snap2, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-17`): different, 8198 good lines; first bad: {"line": 0, "got": "m 11648 d3bbb77d220ca687", "want": "m 11648 db13a6ef1c0a57c4", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2055 us", "search: function table: 2 x 542 us", "search: read: 3 x 302 us", "search: scan: 3 x 64 us", "signal 14 event 0: 1503 x 4 us", "signal 18 event 0: 1 x 4 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`

## How the other tools failed (most common last words)

- criu: 3 x ('dead', ('traps: in_handler[1565724] trap invalid opcode ip:55e1f0eb85e9 sp:7fffdaf92fe8 error:0 in in_handler[15e9,55e1',), 'None', '')
- criu: 3 x ('dead', ('traps: in_handler[1567705] trap invalid opcode ip:56179eddc5e9 sp:7ffef92d6228 error:0 in in_handler[15e9,5617',), 'None', '')
- criu: 3 x ('dead', ('traps: python3.12[1202457] trap invalid opcode ip:7f43f83a1e84 sp:7ffc171725a8 error:0 in libc.so.6[1a1e84,7f4',), 'None', '')
- criu: 3 x ('dead', ('traps: in_handler[1563820] trap invalid opcode ip:5596451b25e9 sp:7fffd1d0f268 error:0 in in_handler[15e9,5596',), 'None', '')
- criu: 2 x ('dead', ('traps: in_handler[1566329] trap invalid opcode ip:56377a81e5e9 sp:7ffc5e68e428 error:0 in in_handler[15e9,5637',), 'None', '')
- criu: 2 x ('dead', ('traps: in_handler[1560657] trap invalid opcode ip:55e70b5415e9 sp:7ffddb1ad068 error:0 in in_handler[15e9,55e7',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19568 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | different | 6430 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19588 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19645 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19586 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19671 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19806 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19752 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19729 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19576 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19711 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19588 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 6411 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19343 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19630 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19730 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19665 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19669 | 15.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 41648 | 15.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 45405 | 15.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 44952 | 15.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 41127 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 45486 | 15.01 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 45266 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 68389 | 15.01 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 74104 | 15.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 75349 | 15.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 41912 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 43702 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 43744 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 74659 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | dead | 1 | 0.31 | 0.31 |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 75963 | 15.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 74544 | 15.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 76488 | 15.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | dead | 1 | 0.27 | 0.27 |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 168 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 169 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 161 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 619 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 620 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | dead | 0 | 0.28 | 0.28 |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 172 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 170 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 172 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 169 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 167 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 170 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 607 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 642 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 632 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 158 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 167 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 165 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26141 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25940 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26168 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25897 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26023 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25828 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 9639 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | different | 9618 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 9536 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | different | 9616 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 9869 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | different | 9616 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27886 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26935 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27760 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27164 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27700 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27199 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31678 | 15.01 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31266 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31841 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31741 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 32074 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31813 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 31566 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31045 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10586 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | different | 10319 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10417 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | different | 10434 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 8234 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 8248 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 8185 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 8197 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 8070 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 8198 | 15.0 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 169960 | 15.01 |  |
| torch_ops | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 174370 | 15.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 179991 | 15.0 |  |
| torch_ops | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 174537 | 15.01 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 181269 | 15.0 |  |
| torch_ops | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 173196 | 15.01 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 121389 | 15.01 |  |
| torch_ops | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 122896 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 126926 | 15.0 |  |
| torch_ops | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 123312 | 15.01 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 130847 | 15.0 |  |
| torch_ops | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 123902 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 108933 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 112572 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 110321 | 15.0 |  |
| torch_ops | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 116372 | 15.01 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 115374 | 15.01 |  |
| torch_ops | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 114770 | 15.02 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 119779 | 15.01 |  |
| torch_ops | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 117668 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 126591 | 15.0 |  |
| torch_ops | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 110371 | 15.01 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 116616 | 15.0 |  |
| torch_ops | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 111278 | 15.0 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 109417 | 15.01 |  |
| torch_ops | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 114259 | 15.01 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 114159 | 15.0 |  |
| torch_ops | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 112747 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 114435 | 15.0 |  |
| torch_ops | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 115234 | 15.01 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 24 | 15.01 |  |
| torch_ops | snap-8 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 101213 | 15.01 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 13 | 15.01 |  |
| torch_ops | snap-8 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 99661 | 15.01 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 3 | 15.01 |  |
| torch_ops | snap-8 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 100224 | 15.01 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 925 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 893 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 953 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 891 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 972 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 924 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 817 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 769 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 838 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 845 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 819 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 817 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1306 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1320 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1397 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1318 | 15.01 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1328 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1317 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1207 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1283 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1271 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1250 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1267 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1282 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1040 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1021 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1110 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1094 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1108 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1082 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1504 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1497 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1595 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1501 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1562 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1468 | 15.0 |  |

</details>

## Not captured, not woken


Machines: AMD EPYC 9V45 96-Core Processor (AVX-512) x4; Intel(R) Xeon(R) 6975P-C (AVX-512) x1; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x1; AMD EPYC 9V74 80-Core Processor (AVX-512) x6; Intel(R) Xeon(R) 6973P-C (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x4
