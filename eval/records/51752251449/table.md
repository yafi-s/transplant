Tool: 7148984, src/ as in main at f622d90. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|
| torch_tf | 18 | 0 / 0 of 144 | **0**/36, 35 dead, 1 restore failed | **34**/36, 2 dead | **96**/126, 30 different |
| in_handler (constructed) | 18 | 1 / 17 of 18 | **0**/36, 36 dead | **32**/36, 4 different | **46**/126, 64 different, 16 dead |

## Totals

| | criu | transplant | control |
|---|---|---|---|
| All real programs | 0/36 (0-10 %) | 34/36 (82-98 %) | 96/126 (68-83 %) |
| Only snapshots whose control was identical | 0/36 (0-10 %) | 34/36 (82-98 %) | |
| Only snapshots with a thread at or near AVX-512 | - | - | |
| Constructed programs | 0/36 (0-10 %) | 32/36 (75-96 %) | 46/126 (29-45 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| torch_tf | 0, 169 | **0.287** (0.264 to 0.958) | 34 | **12.4** (11.6 to 41.8) | **44.2** (40.5 to 47) | 152 | 0 | 34/36 | 0 | no, from line 0 |
| in_handler | 6419, 19640 | - | 0 | - | - | 4 | 0 | 32/36 | 0 | - |

Geometric mean of the medians of 1 real programs: **0.29**, on AMD EPYC 7763 64-Core Processor. 

### Cold start

Seconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. "Woken again": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).

| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |
|---|---:|---:|---:|---:|---:|---:|---:|
| torch_tf | 34 | **0.967** (0.357 to 1.61) | - | **4.13** (4.08 to 4.55) | **1.61** (0.364 to 3.02) | - | **4.14** (4.08 to 5.09) |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/6, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 3/3 | 971 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 3/3 | 980 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 0/3, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 0/6, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/6, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/6, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 3/3 | 1013 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 3/3 | 1043 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 0/3, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | 0/6, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/6, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/24, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 0/12, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 0/12, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 9/12, first difference at line 1 | 1 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | 18/24, first difference at line 1 | 1 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 16/24, first difference at line 1 | 1 |

## Between machines that both have AVX-512

| Program | From | To | criu | transplant |
|---|---|---|---|---|
| in_handler | AMD | AMD | **18**/18 | **18**/18 |
| in_handler | AMD | Intel | **5**/45, 40 different | **5**/45, 40 different |
| in_handler | Intel | AMD | **2**/18, 16 different | **2**/18, 16 different |
| in_handler | Intel | Intel | **21**/45, 8 different, 16 dead | **21**/45, 8 different, 16 dead |
| torch_tf | AMD | AMD | **12**/12 | **12**/12 |
| torch_tf | AMD | Intel | **0**/30, 30 different | **30**/30 |
| torch_tf | Intel | AMD | **24**/24 | **24**/24 |
| torch_tf | Intel | Intel | **60**/60 | **60**/60 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| in_handler | AMD | Intel | 45 | **0** (0 to 0) | **1** (1 to 1) | **6** (5 to 7) | **0.984** (0.934 to 1.04) | 0 |
| in_handler | Intel | AMD | 18 | **0** (0 to 0) | **1** (1 to 1) | **6** (6 to 7) | **0.99** (0.968 to 1.03) | 0 |
| in_handler | Intel | AMD, no AVX-512 | 18 | **0** (0 to 0) | **1** (1 to 1) | **8** (8 to 9) | - | 0 |
| torch_tf | AMD | Intel | 30 | **946** (946 to 946) | **1,293** (1,293 to 1,293) | **466** (428 to 582) | **0.776** (0.707 to 0.859) | 0 |
| torch_tf | Intel | AMD | 24 | **946** (946 to 946) | **1,293** (1,293 to 1,293) | **520** (504 to 548) | **0.989** (0.932 to 1.04) | 0 |
| torch_tf | Intel | AMD, no AVX-512 | 24 | **946** (946 to 946) | **1,293** (1,293 to 1,293) | **645** (634 to 656) | - | 0 |

## Every failure of transplant

- **in_handler** `snap-10/in_handler.tar.zst` snap1, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-13`): different, 6432 good lines; first bad: {"line": 0, "got": "m 8790 79044d75d70f9e7a", "want": "m 8790 48244183b42be760", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 8731 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x56377a81e4c0\n           1 enter at 0x56377a81e5e9\n           1 enter at 0x7f05709986c0\n           1 enter at 0x7f057099b244\n           1 enter at 0x7f05709a1e84\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-13`): different, 6440 good lines; first bad: {"line": 0, "got": "m 5454 69a9f48173180fc9", "want": "m 5454 4bd0985d621a9412", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 7105 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x55e70b5414c0\n           1 enter at 0x55e70b5415e9\n           1 enter at 0x7f776dd986c0\n           1 enter at 0x7f776dd9b244\n           1 enter at 0x7f776dda1e84\n'` stderr: `''`
- **torch_tf** `snap-10/torch_tf.tar.zst` snap2, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-13`): dead after 0.29 s, 0 good lines; first bad: null; stats {"traps": 6, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'transplant: 8 functions translated; instructions left to software in them: {}\n           1 enter at 0x7f10d0398694\n           1 enter at 0x7f10d039b044\n           1 enter at 0x7f10d039b436\n           1 enter at 0x7f10d039bc46\n           1 enter at 0x7f10d03a16d5\n           1 enter at 0x7f10d03a1e84\n'` stderr: `''`
- **in_handler** `snap-10/in_handler.tar.zst` snap1, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-15`): different, 6436 good lines; first bad: {"line": 0, "got": "m 8790 79044d75d70f9e7a", "want": "m 8790 48244183b42be760", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 8875 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x56377a81e4c0\n           1 enter at 0x56377a81e5e9\n           1 enter at 0x7f05709986c0\n           1 enter at 0x7f057099b244\n           1 enter at 0x7f05709a1e84\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-15`): different, 6419 good lines; first bad: {"line": 0, "got": "m 5454 69a9f48173180fc9", "want": "m 5454 4bd0985d621a9412", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 7046 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x55e70b5414c0\n           1 enter at 0x55e70b5415e9\n           1 enter at 0x7f776dd986c0\n           1 enter at 0x7f776dd9b244\n           1 enter at 0x7f776dda1e84\n'` stderr: `''`
- **torch_tf** `snap-10/torch_tf.tar.zst` snap2, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-15`): dead after 0.32 s, 0 good lines; first bad: null; stats {"traps": 6, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'transplant: 8 functions translated; instructions left to software in them: {}\n           1 enter at 0x7f10d0398694\n           1 enter at 0x7f10d039b044\n           1 enter at 0x7f10d039b436\n           1 enter at 0x7f10d039bc46\n           1 enter at 0x7f10d03a16d5\n           1 enter at 0x7f10d03a1e84\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor (`res-ctl-17`): different, 8738 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1983 us", "search: function table: 2 x 583 us", "search: read: 3 x 325 us", "search: scan: 3 x 47 us", "signal 14 event 0: 1505 x 4 us", "signal 18 event 0: 1 x 3 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor (`res-ctl-17`): different, 8898 good lines; first bad: {"line": 0, "got": "m 9282 4126cb4d7b50e92f", "want": "m 9282 55bf204d5718dd6a", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1981 us", "search: function table: 2 x 596 us", "search: read: 3 x 331 us", "search: scan: 3 x 46 us", "signal 14 event 0: 1504 x 4 us", "signal 18 event 0: 1 x 3 us", "signal 5 event 128: 1 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap2, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor (`res-ctl-17`): different, 8844 good lines; first bad: {"line": 0, "got": "m 13792 33701bbb8d449b15", "want": "m 13792 a3d2e19eb7d09dae", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1927 us", "search: function table: 2 x 579 us", "search: read: 3 x 318 us", "search: scan: 3 x 49 us", "signal 14 event 0: 1505 x 5 us", "signal 18 event 0: 1 x 6 us", "signal 5 event 128: 1 x 9 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-12/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor (`res-ctl-17`): different, 8744 good lines; first bad: {"line": 0, "got": "m 6334 6e5700e1fc686db1", "want": "m 6334 7cb6ab377fe0f6f4", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1968 us", "search: function table: 2 x 586 us", "search: read: 3 x 336 us", "search: scan: 3 x 46 us", "signal 14 event 0: 1505 x 4 us", "signal 18 event 0: 1 x 4 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-12/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor (`res-ctl-17`): different, 8958 good lines; first bad: {"line": 0, "got": "m 6960 763581526bd7546e", "want": "m 6960 c0be579ff4f33d8b", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1993 us", "search: function table: 2 x 592 us", "search: read: 3 x 330 us", "search: scan: 3 x 45 us", "signal 14 event 0: 1504 x 5 us", "signal 18 event 0: 1 x 3 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-12/in_handler.tar.zst` snap2, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor (`res-ctl-17`): different, 8813 good lines; first bad: {"line": 0, "got": "m 9283 18bf5cf778636dbc", "want": "m 9283 a13c224fce75cf19", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2037 us", "search: function table: 2 x 603 us", "search: read: 3 x 348 us", "search: scan: 3 x 48 us", "signal 14 event 0: 1505 x 4 us", "signal 18 event 0: 1 x 3 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor (`res-ctl-17`): different, 8787 good lines; first bad: {"line": 0, "got": "m 6433 b6ee1396b711d3b6", "want": "m 6433 8a4d6281ba3c19bb", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1964 us", "search: function table: 2 x 591 us", "search: read: 3 x 337 us", "search: scan: 3 x 47 us", "signal 14 event 0: 1504 x 4 us", "signal 18 event 0: 1 x 3 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap2, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor (`res-ctl-17`): different, 8865 good lines; first bad: {"line": 0, "got": "m 8615 5f1120ecf9bd97f0", "want": "m 8615 ed11a30a92dee82a", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1991 us", "search: function table: 2 x 593 us", "search: read: 3 x 328 us", "search: scan: 3 x 46 us", "signal 14 event 0: 1505 x 4 us", "signal 18 event 0: 1 x 6 us", "signal 5 event 128: 1 x 9 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-10/in_handler.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-18`): different, 9425 good lines; first bad: {"line": 0, "got": "m 3612 0b8a9ce313cebfe2", "want": "m 3612 4d82d3f3ea6b5df1", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1435 us", "search: function table: 2 x 432 us", "search: read: 3 x 259 us", "search: scan: 3 x 58 us", "signal 14 event 0: 1504 x 6 us", "signal 18 event 0: 1 x 9 us", "signal 5 event 128: 1 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-10/in_handler.tar.zst` snap2, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-18`): different, 9455 good lines; first bad: {"line": 0, "got": "m 12235 256a0a622641621c", "want": "m 12235 63499bafd670a864", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1510 us", "search: function table: 2 x 437 us", "search: read: 3 x 262 us", "search: scan: 3 x 61 us", "signal 14 event 0: 1504 x 2 us", "signal 18 event 0: 1 x 9 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-2/in_handler.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-18`): different, 9396 good lines; first bad: {"line": 0, "got": "m 2796 89ed283c09048be9", "want": "m 2796 3af1145a60540e6e", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1468 us", "search: function table: 2 x 431 us", "search: read: 3 x 280 us", "search: scan: 3 x 60 us", "signal 14 event 0: 1505 x 4 us", "signal 18 event 0: 1 x 9 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-2/in_handler.tar.zst` snap1, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-18`): different, 9391 good lines; first bad: {"line": 0, "got": "m 5484 9a75758400865103", "want": "m 5484 4ca8ace0787e7f5a", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1523 us", "search: function table: 2 x 435 us", "search: read: 3 x 261 us", "search: scan: 3 x 63 us", "signal 14 event 0: 1504 x 5 us", "signal 18 event 0: 1 x 8 us", "signal 5 event 128: 1 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-2/in_handler.tar.zst` snap2, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-18`): different, 9395 good lines; first bad: {"line": 0, "got": "m 6422 88c0ceb75b0d4db5", "want": "m 6422 a110ee49e082283a", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1450 us", "search: function table: 2 x 433 us", "search: read: 3 x 261 us", "search: scan: 3 x 60 us", "signal 14 event 0: 1504 x 3 us", "signal 18 event 0: 1 x 1 us", "signal 5 event 128: 1 x 4 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-6/in_handler.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-18`): different, 9378 good lines; first bad: {"line": 0, "got": "m 4712 74243895b83c40b4", "want": "m 4712 623fed8520cf2f44", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'"search: decode: 2 x 1515 us", "search: function table: 2 x 418 us", "search: read: 3 x 256 us", "search: scan: 3 x 65 us", "signal 14 event 0: 1504 x 7 us", "signal 18 event 0: 1 x 1 us", "signal 5 event 128: 1 x 24 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-6/in_handler.tar.zst` snap1, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-18`): different, 9366 good lines; first bad: {"line": 0, "got": "m 7153 105c07fcc0f7e70b", "want": "m 7153 f679f4f1c9a038ff", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1495 us", "search: function table: 2 x 438 us", "search: read: 3 x 278 us", "search: scan: 3 x 61 us", "signal 14 event 0: 1505 x 6 us", "signal 18 event 0: 1 x 9 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-6/in_handler.tar.zst` snap2, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-18`): different, 9373 good lines; first bad: {"line": 0, "got": "m 11648 d3bbb77d220ca687", "want": "m 11648 db13a6ef1c0a57c4", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1480 us", "search: function table: 2 x 437 us", "search: read: 3 x 263 us", "search: scan: 3 x 62 us", "signal 14 event 0: 1505 x 4 us", "signal 18 event 0: 1 x 9 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-10/in_handler.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-2`): different, 9394 good lines; first bad: {"line": 0, "got": "m 3612 0b8a9ce313cebfe2", "want": "m 3612 4d82d3f3ea6b5df1", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1481 us", "search: function table: 2 x 432 us", "search: read: 3 x 258 us", "search: scan: 3 x 58 us", "signal 14 event 0: 1504 x 4 us", "signal 18 event 0: 1 x 7 us", "signal 5 event 128: 1 x 5 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-10/in_handler.tar.zst` snap2, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-2`): different, 9439 good lines; first bad: {"line": 0, "got": "m 12235 256a0a622641621c", "want": "m 12235 63499bafd670a864", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1505 us", "search: function table: 2 x 418 us", "search: read: 3 x 246 us", "search: scan: 3 x 66 us", "signal 14 event 0: 1504 x 4 us", "signal 18 event 0: 1 x 1 us", "signal 5 event 128: 1 x 4 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-2/in_handler.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-2`): different, 9461 good lines; first bad: {"line": 0, "got": "m 2796 89ed283c09048be9", "want": "m 2796 3af1145a60540e6e", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1533 us", "search: function table: 2 x 417 us", "search: read: 3 x 249 us", "search: scan: 3 x 68 us", "signal 14 event 0: 1505 x 6 us", "signal 18 event 0: 1 x 9 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-2/in_handler.tar.zst` snap1, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-2`): different, 9447 good lines; first bad: {"line": 0, "got": "m 5484 9a75758400865103", "want": "m 5484 4ca8ace0787e7f5a", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1465 us", "search: function table: 2 x 434 us", "search: read: 3 x 258 us", "search: scan: 3 x 64 us", "signal 14 event 0: 1505 x 4 us", "signal 18 event 0: 1 x 1 us", "signal 5 event 128: 1 x 4 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-2/in_handler.tar.zst` snap2, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-2`): different, 9397 good lines; first bad: {"line": 0, "got": "m 6422 88c0ceb75b0d4db5", "want": "m 6422 a110ee49e082283a", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1458 us", "search: function table: 2 x 413 us", "search: read: 3 x 270 us", "search: scan: 3 x 65 us", "signal 14 event 0: 1504 x 3 us", "signal 18 event 0: 1 x 9 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-6/in_handler.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-2`): different, 9411 good lines; first bad: {"line": 0, "got": "m 4712 74243895b83c40b4", "want": "m 4712 623fed8520cf2f44", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1570 us", "search: function table: 2 x 417 us", "search: read: 3 x 254 us", "search: scan: 3 x 66 us", "signal 14 event 0: 1505 x 5 us", "signal 18 event 0: 1 x 9 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-6/in_handler.tar.zst` snap1, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-2`): different, 9402 good lines; first bad: {"line": 0, "got": "m 7153 105c07fcc0f7e70b", "want": "m 7153 f679f4f1c9a038ff", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1474 us", "search: function table: 2 x 426 us", "search: read: 3 x 265 us", "search: scan: 3 x 59 us", "signal 14 event 0: 1505 x 4 us", "signal 18 event 0: 1 x 1 us", "signal 5 event 128: 1 x 4 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-6/in_handler.tar.zst` snap2, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-2`): different, 9413 good lines; first bad: {"line": 0, "got": "m 11648 d3bbb77d220ca687", "want": "m 11648 db13a6ef1c0a57c4", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1509 us", "search: function table: 2 x 435 us", "search: read: 3 x 245 us", "search: scan: 3 x 60 us", "signal 14 event 0: 1505 x 2 us", "signal 18 event 0: 1 x 1 us", "signal 5 event 128: 1 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-10/in_handler.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-5`): different, 8723 good lines; first bad: {"line": 0, "got": "m 3612 0b8a9ce313cebfe2", "want": "m 3612 4d82d3f3ea6b5df1", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2062 us", "search: function table: 2 x 535 us", "search: read: 3 x 304 us", "search: scan: 3 x 71 us", "signal 14 event 0: 1504 x 7 us", "signal 18 event 0: 1 x 6 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-10/in_handler.tar.zst` snap2, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-5`): different, 8641 good lines; first bad: {"line": 0, "got": "m 12235 256a0a622641621c", "want": "m 12235 63499bafd670a864", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'"search: decode: 2 x 2024 us", "search: function table: 2 x 568 us", "search: read: 3 x 297 us", "search: scan: 3 x 70 us", "signal 14 event 0: 1504 x 9 us", "signal 18 event 0: 1 x 6 us", "signal 5 event 128: 1 x 10 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-5`): dead after 0.0 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 1 x 6 us", "signal 18 event 0: 1 x 7 us", "signal 5 event 128: 1 x 11 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-5`): dead after 0.0 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'2 state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 1 x 4 us", "signal 18 event 0: 1 x 6 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap2, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-5`): dead after 0.0 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'2 state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 1 x 4 us", "signal 18 event 0: 1 x 5 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-12/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-5`): dead after 0.0 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'2 state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 1 x 3 us", "signal 18 event 0: 1 x 6 us", "signal 5 event 128: 1 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-12/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-5`): dead after 0.0 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'2 state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 1 x 4 us", "signal 18 event 0: 1 x 5 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-12/in_handler.tar.zst` snap2, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-5`): dead after 0.0 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'2 state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 1 x 6 us", "signal 18 event 0: 1 x 6 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-2/in_handler.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-5`): different, 8591 good lines; first bad: {"line": 0, "got": "m 2796 89ed283c09048be9", "want": "m 2796 3af1145a60540e6e", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2029 us", "search: function table: 2 x 551 us", "search: read: 3 x 293 us", "search: scan: 3 x 69 us", "signal 14 event 0: 1503 x 8 us", "signal 18 event 0: 1 x 5 us", "signal 5 event 128: 1 x 9 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-2/in_handler.tar.zst` snap1, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-5`): different, 8654 good lines; first bad: {"line": 0, "got": "m 5484 9a75758400865103", "want": "m 5484 4ca8ace0787e7f5a", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2092 us", "search: function table: 2 x 533 us", "search: read: 3 x 287 us", "search: scan: 3 x 66 us", "signal 14 event 0: 1503 x 8 us", "signal 18 event 0: 1 x 5 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-2/in_handler.tar.zst` snap2, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-5`): different, 8682 good lines; first bad: {"line": 0, "got": "m 6422 88c0ceb75b0d4db5", "want": "m 6422 a110ee49e082283a", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2040 us", "search: function table: 2 x 554 us", "search: read: 3 x 296 us", "search: scan: 3 x 63 us", "signal 14 event 0: 1504 x 7 us", "signal 18 event 0: 1 x 5 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-5`): dead after 0.0 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'2 state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 1 x 4 us", "signal 18 event 0: 1 x 5 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap2, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-5`): dead after 0.0 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'2 state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 1 x 6 us", "signal 18 event 0: 1 x 5 us", "signal 5 event 128: 1 x 9 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-6/in_handler.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-5`): different, 8723 good lines; first bad: {"line": 0, "got": "m 4712 74243895b83c40b4", "want": "m 4712 623fed8520cf2f44", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2022 us", "search: function table: 2 x 532 us", "search: read: 3 x 282 us", "search: scan: 3 x 65 us", "signal 14 event 0: 1504 x 8 us", "signal 18 event 0: 1 x 5 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-6/in_handler.tar.zst` snap1, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-5`): different, 8673 good lines; first bad: {"line": 0, "got": "m 7153 105c07fcc0f7e70b", "want": "m 7153 f679f4f1c9a038ff", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'"search: decode: 2 x 1983 us", "search: function table: 2 x 535 us", "search: read: 3 x 289 us", "search: scan: 3 x 64 us", "signal 14 event 0: 1504 x 6 us", "signal 18 event 0: 1 x 6 us", "signal 5 event 128: 1 x 10 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-6/in_handler.tar.zst` snap2, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-5`): different, 8703 good lines; first bad: {"line": 0, "got": "m 11648 d3bbb77d220ca687", "want": "m 11648 db13a6ef1c0a57c4", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2050 us", "search: function table: 2 x 536 us", "search: read: 3 x 287 us", "search: scan: 3 x 63 us", "signal 14 event 0: 1504 x 6 us", "signal 18 event 0: 1 x 5 us", "signal 5 event 128: 1 x 9 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-10/in_handler.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): different, 9742 good lines; first bad: {"line": 0, "got": "m 3612 0b8a9ce313cebfe2", "want": "m 3612 4d82d3f3ea6b5df1", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'"search: decode: 2 x 1847 us", "search: function table: 2 x 498 us", "search: read: 3 x 274 us", "search: scan: 3 x 60 us", "signal 14 event 0: 1505 x 4 us", "signal 18 event 0: 1 x 6 us", "signal 5 event 128: 1 x 10 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-10/in_handler.tar.zst` snap2, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): different, 9604 good lines; first bad: {"line": 0, "got": "m 12235 256a0a622641621c", "want": "m 12235 63499bafd670a864", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1621 us", "search: function table: 2 x 462 us", "search: read: 3 x 262 us", "search: scan: 3 x 74 us", "signal 14 event 0: 1504 x 5 us", "signal 18 event 0: 1 x 6 us", "signal 5 event 128: 1 x 9 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): dead after 0.0 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'2 state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 1 x 5 us", "signal 18 event 0: 1 x 7 us", "signal 5 event 128: 1 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): dead after 0.0 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'2 state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 1 x 5 us", "signal 18 event 0: 1 x 6 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap2, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): dead after 0.0 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 1 x 4 us", "signal 18 event 0: 1 x 15 us", "signal 5 event 128: 1 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-12/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): dead after 0.0 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 1 x 4 us", "signal 18 event 0: 1 x 19 us", "signal 5 event 128: 1 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-12/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): dead after 0.0 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'2 state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 1 x 5 us", "signal 18 event 0: 1 x 6 us", "signal 5 event 128: 1 x 9 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-12/in_handler.tar.zst` snap2, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): dead after 0.0 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 1 x 4 us", "signal 18 event 0: 1 x 19 us", "signal 5 event 128: 1 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-2/in_handler.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): different, 9768 good lines; first bad: {"line": 0, "got": "m 2796 89ed283c09048be9", "want": "m 2796 3af1145a60540e6e", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1822 us", "search: function table: 2 x 481 us", "search: read: 3 x 272 us", "search: scan: 3 x 62 us", "signal 14 event 0: 1504 x 4 us", "signal 18 event 0: 1 x 4 us", "signal 5 event 128: 1 x 9 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-2/in_handler.tar.zst` snap1, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): different, 9919 good lines; first bad: {"line": 0, "got": "m 5484 9a75758400865103", "want": "m 5484 4ca8ace0787e7f5a", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'"search: decode: 2 x 1771 us", "search: function table: 2 x 484 us", "search: read: 3 x 280 us", "search: scan: 3 x 60 us", "signal 14 event 0: 1504 x 5 us", "signal 18 event 0: 1 x 4 us", "signal 5 event 128: 1 x 12 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-2/in_handler.tar.zst` snap2, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): different, 9991 good lines; first bad: {"line": 0, "got": "m 6422 88c0ceb75b0d4db5", "want": "m 6422 a110ee49e082283a", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1911 us", "search: function table: 2 x 499 us", "search: read: 3 x 286 us", "search: scan: 3 x 64 us", "signal 14 event 0: 1504 x 4 us", "signal 18 event 0: 1 x 5 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): dead after 0.0 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'2 state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 1 x 6 us", "signal 18 event 0: 1 x 7 us", "signal 5 event 128: 1 x 9 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap2, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): dead after 0.0 s, 0 good lines; first bad: null; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 11 event 0: 1 x 6 us", "signal 18 event 0: 1 x 7 us", "signal 5 event 128: 1 x 10 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-6/in_handler.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): different, 9976 good lines; first bad: {"line": 0, "got": "m 4712 74243895b83c40b4", "want": "m 4712 623fed8520cf2f44", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1875 us", "search: function table: 2 x 471 us", "search: read: 3 x 282 us", "search: scan: 3 x 64 us", "signal 14 event 0: 1504 x 5 us", "signal 18 event 0: 1 x 4 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-6/in_handler.tar.zst` snap1, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): different, 9772 good lines; first bad: {"line": 0, "got": "m 7153 105c07fcc0f7e70b", "want": "m 7153 f679f4f1c9a038ff", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2004 us", "search: function table: 2 x 540 us", "search: read: 3 x 286 us", "search: scan: 3 x 78 us", "signal 14 event 0: 1504 x 5 us", "signal 18 event 0: 1 x 4 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-6/in_handler.tar.zst` snap2, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): different, 10080 good lines; first bad: {"line": 0, "got": "m 11648 d3bbb77d220ca687", "want": "m 11648 db13a6ef1c0a57c4", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1767 us", "search: function table: 2 x 467 us", "search: read: 3 x 282 us", "search: scan: 3 x 74 us", "signal 14 event 0: 1504 x 4 us", "signal 18 event 0: 1 x 3 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-10/in_handler.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-7`): different, 6934 good lines; first bad: {"line": 0, "got": "m 3612 0b8a9ce313cebfe2", "want": "m 3612 4d82d3f3ea6b5df1", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'"search: decode: 2 x 2327 us", "search: function table: 2 x 594 us", "search: read: 3 x 355 us", "search: scan: 3 x 76 us", "signal 14 event 0: 1504 x 5 us", "signal 18 event 0: 1 x 5 us", "signal 5 event 128: 1 x 21 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-10/in_handler.tar.zst` snap2, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-7`): different, 6893 good lines; first bad: {"line": 0, "got": "m 12235 256a0a622641621c", "want": "m 12235 63499bafd670a864", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2097 us", "search: function table: 2 x 638 us", "search: read: 3 x 340 us", "search: scan: 3 x 75 us", "signal 14 event 0: 1504 x 5 us", "signal 18 event 0: 1 x 4 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-7`): different, 6926 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'tate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 14 event 0: 1505 x 5 us", "signal 18 event 0: 1 x 5 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-7`): different, 6915 good lines; first bad: {"line": 0, "got": "m 9282 4126cb4d7b50e92f", "want": "m 9282 55bf204d5718dd6a", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'tate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 14 event 0: 1505 x 5 us", "signal 18 event 0: 1 x 5 us", "signal 5 event 128: 1 x 9 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap2, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-7`): different, 6893 good lines; first bad: {"line": 0, "got": "m 13792 33701bbb8d449b15", "want": "m 13792 a3d2e19eb7d09dae", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'tate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 14 event 0: 1504 x 5 us", "signal 18 event 0: 1 x 5 us", "signal 5 event 128: 1 x 9 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-12/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-7`): different, 7166 good lines; first bad: {"line": 0, "got": "m 6334 6e5700e1fc686db1", "want": "m 6334 7cb6ab377fe0f6f4", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'tate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 14 event 0: 1504 x 5 us", "signal 18 event 0: 1 x 4 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-12/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-7`): different, 7173 good lines; first bad: {"line": 0, "got": "m 6960 763581526bd7546e", "want": "m 6960 c0be579ff4f33d8b", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 14 event 0: 1505 x 5 us", "signal 18 event 0: 1 x 6 us", "signal 5 event 128: 1 x 10 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-12/in_handler.tar.zst` snap2, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-7`): different, 7185 good lines; first bad: {"line": 0, "got": "m 9283 18bf5cf778636dbc", "want": "m 9283 a13c224fce75cf19", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'tate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 14 event 0: 1505 x 5 us", "signal 18 event 0: 1 x 7 us", "signal 5 event 128: 1 x 9 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-2/in_handler.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-7`): different, 7158 good lines; first bad: {"line": 0, "got": "m 2796 89ed283c09048be9", "want": "m 2796 3af1145a60540e6e", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2324 us", "search: function table: 2 x 616 us", "search: read: 3 x 322 us", "search: scan: 3 x 74 us", "signal 14 event 0: 1504 x 5 us", "signal 18 event 0: 1 x 9 us", "signal 5 event 128: 1 x 9 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-2/in_handler.tar.zst` snap1, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-7`): different, 7193 good lines; first bad: {"line": 0, "got": "m 5484 9a75758400865103", "want": "m 5484 4ca8ace0787e7f5a", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'search: decode: 2 x 2180 us", "search: function table: 2 x 613 us", "search: read: 3 x 329 us", "search: scan: 3 x 71 us", "signal 14 event 0: 1504 x 6 us", "signal 18 event 0: 1 x 17 us", "signal 5 event 128: 1 x 22 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-2/in_handler.tar.zst` snap2, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-7`): different, 7116 good lines; first bad: {"line": 0, "got": "m 6422 88c0ceb75b0d4db5", "want": "m 6422 a110ee49e082283a", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2222 us", "search: function table: 2 x 627 us", "search: read: 3 x 335 us", "search: scan: 3 x 79 us", "signal 14 event 0: 1504 x 5 us", "signal 18 event 0: 1 x 4 us", "signal 5 event 128: 1 x 9 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-7`): different, 7018 good lines; first bad: {"line": 0, "got": "m 6433 b6ee1396b711d3b6", "want": "m 6433 8a4d6281ba3c19bb", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 14 event 0: 1505 x 5 us", "signal 18 event 0: 1 x 18 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap2, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-7`): different, 7084 good lines; first bad: {"line": 0, "got": "m 8615 5f1120ecf9bd97f0", "want": "m 8615 ed11a30a92dee82a", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'tate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 14 event 0: 1505 x 5 us", "signal 18 event 0: 1 x 5 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-6/in_handler.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-7`): different, 6925 good lines; first bad: {"line": 0, "got": "m 4712 74243895b83c40b4", "want": "m 4712 623fed8520cf2f44", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2209 us", "search: function table: 2 x 620 us", "search: read: 3 x 329 us", "search: scan: 3 x 72 us", "signal 14 event 0: 1504 x 6 us", "signal 18 event 0: 1 x 4 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-6/in_handler.tar.zst` snap1, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-7`): different, 6921 good lines; first bad: {"line": 0, "got": "m 7153 105c07fcc0f7e70b", "want": "m 7153 f679f4f1c9a038ff", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'search: decode: 2 x 2221 us", "search: function table: 2 x 629 us", "search: read: 3 x 329 us", "search: scan: 3 x 69 us", "signal 14 event 0: 1503 x 5 us", "signal 18 event 0: 1 x 16 us", "signal 5 event 128: 1 x 22 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-6/in_handler.tar.zst` snap2, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-7`): different, 6875 good lines; first bad: {"line": 0, "got": "m 11648 d3bbb77d220ca687", "want": "m 11648 db13a6ef1c0a57c4", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'search: decode: 2 x 2159 us", "search: function table: 2 x 615 us", "search: read: 3 x 352 us", "search: scan: 3 x 79 us", "signal 14 event 0: 1503 x 5 us", "signal 18 event 0: 1 x 26 us", "signal 5 event 128: 1 x 21 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor (`res-ctl-8`): different, 8901 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2011 us", "search: function table: 2 x 567 us", "search: read: 3 x 306 us", "search: scan: 3 x 51 us", "signal 14 event 0: 1505 x 7 us", "signal 18 event 0: 1 x 5 us", "signal 5 event 128: 1 x 9 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor (`res-ctl-8`): different, 8863 good lines; first bad: {"line": 0, "got": "m 9282 4126cb4d7b50e92f", "want": "m 9282 55bf204d5718dd6a", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1947 us", "search: function table: 2 x 567 us", "search: read: 3 x 341 us", "search: scan: 3 x 52 us", "signal 14 event 0: 1505 x 8 us", "signal 18 event 0: 1 x 3 us", "signal 5 event 128: 1 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap2, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor (`res-ctl-8`): different, 8880 good lines; first bad: {"line": 0, "got": "m 13792 33701bbb8d449b15", "want": "m 13792 a3d2e19eb7d09dae", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2084 us", "search: function table: 2 x 564 us", "search: read: 3 x 319 us", "search: scan: 3 x 52 us", "signal 14 event 0: 1505 x 7 us", "signal 18 event 0: 1 x 3 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-12/in_handler.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor (`res-ctl-8`): different, 8852 good lines; first bad: {"line": 0, "got": "m 6334 6e5700e1fc686db1", "want": "m 6334 7cb6ab377fe0f6f4", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2012 us", "search: function table: 2 x 567 us", "search: read: 3 x 316 us", "search: scan: 3 x 51 us", "signal 14 event 0: 1504 x 7 us", "signal 18 event 0: 1 x 6 us", "signal 5 event 128: 1 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-12/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor (`res-ctl-8`): different, 8868 good lines; first bad: {"line": 0, "got": "m 6960 763581526bd7546e", "want": "m 6960 c0be579ff4f33d8b", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 1972 us", "search: function table: 2 x 552 us", "search: read: 3 x 318 us", "search: scan: 3 x 49 us", "signal 14 event 0: 1504 x 7 us", "signal 18 event 0: 1 x 3 us", "signal 5 event 128: 1 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-12/in_handler.tar.zst` snap2, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor (`res-ctl-8`): different, 8878 good lines; first bad: {"line": 0, "got": "m 9283 18bf5cf778636dbc", "want": "m 9283 a13c224fce75cf19", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2036 us", "search: function table: 2 x 564 us", "search: read: 3 x 317 us", "search: scan: 3 x 49 us", "signal 14 event 0: 1505 x 8 us", "signal 18 event 0: 1 x 3 us", "signal 5 event 128: 1 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor (`res-ctl-8`): different, 8886 good lines; first bad: {"line": 0, "got": "m 6433 b6ee1396b711d3b6", "want": "m 6433 8a4d6281ba3c19bb", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'["search: decode: 2 x 2009 us", "search: function table: 2 x 563 us", "search: read: 3 x 304 us", "search: scan: 3 x 49 us", "signal 14 event 0: 1505 x 7 us", "signal 18 event 0: 1 x 3 us", "signal 5 event 128: 1 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **in_handler** `snap-4/in_handler.tar.zst` snap2, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor (`res-ctl-8`): different, 8857 good lines; first bad: {"line": 0, "got": "m 8615 5f1120ecf9bd97f0", "want": "m 8615 ed11a30a92dee82a", "stream": "m"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'"search: decode: 2 x 1948 us", "search: function table: 2 x 557 us", "search: read: 3 x 391 us", "search: scan: 3 x 51 us", "signal 14 event 0: 1504 x 7 us", "signal 18 event 0: 1 x 6 us", "signal 5 event 128: 1 x 11 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`

## How the other tools failed (most common last words)

- criu: 6 x ('dead', ('traps: in_handler[1565724] trap invalid opcode ip:55e1f0eb85e9 sp:7fffdaf92fe8 error:0 in in_handler[15e9,55e1',), 'None', '')
- criu: 6 x ('dead', ('traps: in_handler[1563820] trap invalid opcode ip:5596451b25e9 sp:7fffd1d0f268 error:0 in in_handler[15e9,5596',), 'None', '')
- criu: 6 x ('dead', ('traps: in_handler[1567705] trap invalid opcode ip:56179eddc5e9 sp:7ffef92d6228 error:0 in in_handler[15e9,5617',), 'None', '')
- criu: 6 x ('dead', ('traps: python3.12[1202457] trap invalid opcode ip:7f43f83a1e84 sp:7ffc171725a8 error:0 in libc.so.6[1a1e84,7f4',), 'None', '')
- criu: 4 x ('dead', ('traps: in_handler[1566329] trap invalid opcode ip:56377a81e5e9 sp:7ffc5e68e428 error:0 in in_handler[15e9,5637',), 'None', '')
- criu: 4 x ('dead', ('traps: in_handler[1568975] trap invalid opcode ip:55ca363b25e9 sp:7fffcfbd6f68 error:0 in in_handler[15e9,55ca',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19607 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19646 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | different | 6432 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | different | 6436 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19725 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19639 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19634 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19703 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19344 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19328 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19807 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19547 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19720 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19611 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19768 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19615 | 15.01 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19642 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19548 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19701 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19650 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19623 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19707 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19756 | 15.01 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19696 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 6440 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 6419 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19667 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19550 | 15.01 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19630 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 19570 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19641 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19583 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19736 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19727 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19667 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 19649 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 157 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 155 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 169 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 170 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 156 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 169 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 621 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 601 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 590 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 600 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | dead | 0 | 0.29 | 0.29 |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | dead | 0 | 0.32 | 0.32 |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 170 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 164 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 168 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 166 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 170 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 169 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 169 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 165 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 167 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 149 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 168 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 161 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 615 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 569 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 611 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 582 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 603 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 566 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 168 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 159 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 169 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 160 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 169 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 162 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 25864 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9384 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9396 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 8713 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 9598 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6815 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26160 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 26177 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 9425 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 9394 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 8723 | 15.01 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 9742 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 6934 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 26023 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 25785 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27915 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27958 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 25721 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | identical | 28169 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 19306 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26184 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 25484 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27368 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26815 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 25176 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 29442 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19546 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25987 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 26353 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9428 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9378 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 8703 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 9946 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6904 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26204 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 25558 | 15.01 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 9455 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 9439 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 8641 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 9604 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 6893 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25941 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 8689 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27960 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27947 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6902 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8845 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | different | 8738 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27019 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26968 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 6926 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | different | 8901 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 8956 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27938 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27877 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6893 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8886 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | different | 8898 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26716 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27407 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 6915 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | different | 8863 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 8775 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27972 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27948 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6925 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8869 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | different | 8844 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26860 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26259 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 6893 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | different | 8880 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 8835 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27891 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27941 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7158 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8843 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | different | 8744 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26910 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27317 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 7166 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | different | 8852 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 8716 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27885 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27927 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7104 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8828 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | different | 8958 | 15.01 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26940 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27315 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 7173 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | different | 8868 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 8869 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27872 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27964 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | dead | 0 | 0.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | dead | 0 | 0.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7158 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8852 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | different | 8813 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27286 | 15.01 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27470 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | dead | 0 | 0.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | dead | 0 | 0.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 7185 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | different | 8878 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 26418 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9395 | 15.01 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9380 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 8590 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 9594 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7168 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26153 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 26141 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 9396 | 15.01 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 9461 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 8591 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 9768 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 7158 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 26010 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 25839 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9376 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9436 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 8524 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 9776 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7155 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26196 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 25682 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 9391 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 9447 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 8654 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 9919 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 7193 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25984 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 26200 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9376 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9436 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 8642 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 9875 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7146 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26154 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 26032 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 9395 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 9397 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 8682 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 9991 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 7116 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25967 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 26072 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27955 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27887 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 25499 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 29096 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 20430 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 26156 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 25848 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26698 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26938 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 25385 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 29412 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19820 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25839 | 15.01 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 8834 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27902 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27996 | 15.01 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | dead | 0 | 0.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | dead | 0 | 0.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7011 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8846 | 15.01 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | different | 8787 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26981 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26952 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | dead | 0 | 0.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | dead | 0 | 0.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 7018 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | different | 8886 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 8771 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27934 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27869 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | dead | 0 | 0.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | dead | 0 | 0.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7021 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8836 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | different | 8865 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27012 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26687 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | dead | 0 | 0.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | dead | 0 | 0.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 7084 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | different | 8857 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 26014 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9403 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9389 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 8672 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 10028 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6884 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26171 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 26150 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 9378 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 9411 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 8723 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 9976 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 6925 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25879 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 26912 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9345 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9416 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 8672 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 9905 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6908 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26219 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 26177 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 9366 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 9402 | 15.01 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 8673 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 9772 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 6921 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25924 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 26744 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9367 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9374 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 8684 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 9912 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6827 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26145 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 26158 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 9373 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 9413 | 15.01 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 8703 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 10080 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 6875 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25936 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1521 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1267 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1284 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1075 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1270 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 978 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1026 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1521 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1310 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1316 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1074 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1220 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1046 | 15.0 |  |
| torch_tf | snap-1 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1015 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1524 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1304 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1337 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1091 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1229 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1059 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1069 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1393 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1309 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1311 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1091 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1262 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1064 | 15.0 |  |
| torch_tf | snap-1 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1026 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1446 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1298 | 15.01 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1334 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1086 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1273 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1045 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1101 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1281 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1316 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1334 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1101 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1205 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1064 | 15.0 |  |
| torch_tf | snap-1 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1033 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 855 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 853 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 800 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 620 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 603 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 531 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 605 | 15.0 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 476 | 15.01 |  |
| torch_tf | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 803 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 787 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 779 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 836 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 615 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 626 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 560 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 578 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 461 | 15.0 |  |
| torch_tf | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 843 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 839 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.01 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 826 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 770 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 608 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 594 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 543 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 611 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 451 | 15.0 |  |
| torch_tf | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 827 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1302 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1323 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1321 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1087 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1214 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1042 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1035 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1214 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1297 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1324 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1067 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1224 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1049 | 15.0 |  |
| torch_tf | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 985 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1281 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1286 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1320 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1067 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1205 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1051 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1057 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1224 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1281 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1313 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1070 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1199 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1037 | 15.0 |  |
| torch_tf | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1001 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1297 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1339 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1324 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1071 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1185 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1047 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1037 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1252 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1321 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1325 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1096 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1172 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1027 | 15.0 |  |
| torch_tf | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 997 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1272 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1325 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1300 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1077 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1207 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1021 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1019 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1230 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1326 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1308 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1089 | 15.01 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1228 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1038 | 15.0 |  |
| torch_tf | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 985 | 15.01 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1270 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1349 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1333 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1098 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1211 | 15.01 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1025 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1053 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1226 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1334 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1312 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1097 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1245 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1034 | 15.0 |  |
| torch_tf | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1001 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1251 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1297 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1334 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1102 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1227 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1019 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1068 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1227 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1301 | 15.01 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1331 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1091 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1233 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1010 | 15.0 |  |
| torch_tf | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1033 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 787 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 824 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 855 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 606 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 642 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 524 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 626 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 490 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 876 | 15.01 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 783 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 827 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 866 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 600 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 632 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 517 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 597 | 15.0 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 480 | 15.01 |  |
| torch_tf | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 872 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 822 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 822 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 912 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 640 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 636 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 532 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 645 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 452 | 15.0 |  |
| torch_tf | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 834 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1470 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1315 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1322 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1069 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1254 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1052 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1079 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1369 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1331 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1304 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1095 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1250 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1058 | 15.0 |  |
| torch_tf | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 996 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1447 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1330 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1356 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1098 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1256 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1042 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1076 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1378 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1300 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1341 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1112 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1262 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1060 | 15.0 |  |
| torch_tf | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1029 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1356 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1282 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1322 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1095 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1289 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1032 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1062 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1257 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1294 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1315 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1096 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1302 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1028 | 15.0 |  |
| torch_tf | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1053 | 15.0 |  |

</details>

## Not captured, not woken


Machines: AMD EPYC 9V45 96-Core Processor (AVX-512) x1; Intel(R) Xeon(R) 6975P-C (AVX-512) x2; Intel(R) Xeon(R) 6973P-C (AVX-512) x2; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x1; AMD EPYC 9V74 80-Core Processor (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x2
