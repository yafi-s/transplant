Tool: b33279d, src/ as in main at fd0ec33. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|
| torch_tf | 6 | 0 / 0 of 48 | **0**/30, 29 dead, 1 restore failed | **15**/30, 15 restore failed | **36**/72, 36 different |

## Totals

| | criu | transplant | control |
|---|---|---|---|
| All real programs | 0/30 (0-11 %) | 15/30 (33-67 %) | 36/72 (39-61 %) |
| Only snapshots whose control was identical | 0/30 (0-11 %) | 15/30 (33-67 %) | |
| Only snapshots with a thread at or near AVX-512 | - | - | |
| Constructed programs | 0/30 (0-11 %) | 30/30 (89-100 %) | 36/72 (39-61 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| torch_tf | 104, 218 | **0.295** (0.171 to 0.353) | 15 | **13.6** (8 to 15.6) | **45.4** (42.1 to 46.9) | 335340 | 0 | 15/15 | 0 | no, from line 0 |

Geometric mean of the medians of 1 real programs: **0.30**, on AMD EPYC 7763 64-Core Processor. 

### Cold start

Seconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. "Woken again": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).

| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |
|---|---:|---:|---:|---:|---:|---:|---:|
| torch_tf | 15 | **0.393** (0.227 to 2.25) | - | **4.08** (4 to 4.32) | **0.405** (0.227 to 2.25) | - | **4.08** (4 to 4.32) |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| torch_ops | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/5, first difference at line 3 | 3 |
| torch_ops | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 179511 |
| torch_ops | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 2/2 | 147428 |
| torch_ops | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 0/4, first difference at line 12 | 12 |
| torch_ops | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 0/1, first difference at line 12 | 12 |
| torch_ops | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/4, first difference at line 12 | 12 |
| torch_ops | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/15, first difference at line 3 | 3 |
| torch_ops | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 3/3 | 184190 |
| torch_ops | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 6/6 | 140876 |
| torch_ops | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 0/12, first difference at line 12 | 12 |
| torch_ops | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | 0/3, first difference at line 12 | 12 |
| torch_ops | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/12, first difference at line 12 | 12 |
| torch_ops | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/5, first difference at line 3 | 3 |
| torch_ops | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 0/1, first difference at line 12 | 12 |
| torch_ops | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 0/2, first difference at line 12 | 12 |
| torch_ops | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 4/4 | 129888 |
| torch_ops | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 151673 |
| torch_ops | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 4/4 | 178024 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/5, first difference at line 3 | 3 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 0/1, first difference at line 12 | 12 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 0/2, first difference at line 12 | 12 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 3/4, first difference at line 12 | 12 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | 1/1 | 154872 |
| torch_ops | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 4/4 | 179576 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/5, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | 1/1 | 1403 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | 2/2 | 1161 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 0/4, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | 0/1, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/4, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/15, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | 3/3 | 1476 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | 6/6 | 1086 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | 0/12, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | 0/3, first difference at line 0 | 0 |
| torch_tf | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | 0/12, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/5, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | 0/1, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | 0/2, first difference at line 0 | 0 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | 3/4, first difference at line 1 | 1 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | 1/1 | 1557 |
| torch_tf | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | 4/4 | 1887 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 0/5, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 0/1, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 0/2, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 4/4 | 1401 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | 1/1 | 1579 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 4/4 | 1760 |

## Between machines that both have AVX-512

| Program | From | To | criu | transplant |
|---|---|---|---|---|
| torch_ops | AMD | AMD | **12**/12 | **12**/12 |
| torch_ops | AMD | Intel | **0**/36, 36 different | **0**/36, 36 different |
| torch_ops | Intel | AMD | **6**/6 | **6**/6 |
| torch_ops | Intel | Intel | **18**/18 | **18**/18 |
| torch_tf | AMD | AMD | **12**/12 | **12**/12 |
| torch_tf | AMD | Intel | **0**/36, 36 different | **0**/36, 36 different |
| torch_tf | Intel | AMD | **6**/6 | **6**/6 |
| torch_tf | Intel | Intel | **18**/18 | **18**/18 |

## Every failure of transplant

- **torch_tf** `snap-1/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-10`): restore_failed, 0 good lines; first bad: null; stats null; kernel None; ["Error (criu/cr-restore.c:1245): Can't fork for 1207960: File exists", 'Error (criu/cr-restore.c:2424): Restoring FAILED.']  tool: `'transplant: criu restore failed, see wake.log\n'` stderr: `''`
- **torch_tf** `snap-3/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-10`): restore_failed, 0 good lines; first bad: null; stats null; kernel None; ["Error (criu/cr-restore.c:1245): Can't fork for 1204100: File exists", 'Error (criu/cr-restore.c:2424): Restoring FAILED.']  tool: `'transplant: criu restore failed, see wake.log\n'` stderr: `''`
- **torch_tf** `snap-4/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-10`): restore_failed, 0 good lines; first bad: null; stats null; kernel None; ["Error (criu/cr-restore.c:1245): Can't fork for 1206057: File exists", 'Error (criu/cr-restore.c:2424): Restoring FAILED.']  tool: `'transplant: criu restore failed, see wake.log\n'` stderr: `''`
- **torch_tf** `snap-2/torch_tf.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-17`): restore_failed, 0 good lines; first bad: null; stats null; kernel None; ["Error (criu/cr-restore.c:1245): Can't fork for 1200076: File exists", 'Error (criu/cr-restore.c:2424): Restoring FAILED.']  tool: `'transplant: criu restore failed, see wake.log\n'` stderr: `''`
- **torch_tf** `snap-6/torch_tf.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-17`): restore_failed, 0 good lines; first bad: null; stats null; kernel None; ["Error (criu/cr-restore.c:1245): Can't fork for 1207703: File exists", 'Error (criu/cr-restore.c:2424): Restoring FAILED.']  tool: `'transplant: criu restore failed, see wake.log\n'` stderr: `''`
- **torch_tf** `snap-1/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-2`): restore_failed, 0 good lines; first bad: null; stats null; kernel None; ["Error (criu/cr-restore.c:1245): Can't fork for 1207960: File exists", 'Error (criu/cr-restore.c:2424): Restoring FAILED.']  tool: `'transplant: criu restore failed, see wake.log\n'` stderr: `''`
- **torch_tf** `snap-2/torch_tf.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-2`): restore_failed, 0 good lines; first bad: null; stats null; kernel None; ["Error (criu/cr-restore.c:1245): Can't fork for 1200076: File exists", 'Error (criu/cr-restore.c:2424): Restoring FAILED.']  tool: `'transplant: criu restore failed, see wake.log\n'` stderr: `''`
- **torch_tf** `snap-6/torch_tf.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-2`): restore_failed, 0 good lines; first bad: null; stats null; kernel None; ["Error (criu/cr-restore.c:1245): Can't fork for 1207703: File exists", 'Error (criu/cr-restore.c:2424): Restoring FAILED.']  tool: `'transplant: criu restore failed, see wake.log\n'` stderr: `''`
- **torch_tf** `snap-1/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-5`): restore_failed, 0 good lines; first bad: null; stats null; kernel None; ["Error (criu/cr-restore.c:1245): Can't fork for 1207960: File exists", 'Error (criu/cr-restore.c:2424): Restoring FAILED.']  tool: `'transplant: criu restore failed, see wake.log\n'` stderr: `''`
- **torch_tf** `snap-3/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-5`): restore_failed, 0 good lines; first bad: null; stats null; kernel None; ["Error (criu/cr-restore.c:1245): Can't fork for 1204100: File exists", 'Error (criu/cr-restore.c:2424): Restoring FAILED.']  tool: `'transplant: criu restore failed, see wake.log\n'` stderr: `''`
- **torch_tf** `snap-4/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-5`): restore_failed, 0 good lines; first bad: null; stats null; kernel None; ["Error (criu/cr-restore.c:1245): Can't fork for 1206057: File exists", 'Error (criu/cr-restore.c:2424): Restoring FAILED.']  tool: `'transplant: criu restore failed, see wake.log\n'` stderr: `''`
- **torch_tf** `snap-5/torch_tf.tar.zst` snap0, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-5`): restore_failed, 0 good lines; first bad: null; stats null; kernel None; ["Error (criu/cr-restore.c:1245): Can't fork for 1203577: File exists", 'Error (criu/cr-restore.c:2424): Restoring FAILED.']  tool: `'transplant: criu restore failed, see wake.log\n'` stderr: `''`
- **torch_tf** `snap-6/torch_tf.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-5`): restore_failed, 0 good lines; first bad: null; stats null; kernel None; ["Error (criu/cr-restore.c:1245): Can't fork for 1207703: File exists", 'Error (criu/cr-restore.c:2424): Restoring FAILED.']  tool: `'transplant: criu restore failed, see wake.log\n'` stderr: `''`
- **torch_tf** `snap-2/torch_tf.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-9`): restore_failed, 0 good lines; first bad: null; stats null; kernel None; ["Error (criu/cr-restore.c:1245): Can't fork for 1200076: File exists", 'Error (criu/cr-restore.c:2424): Restoring FAILED.']  tool: `'transplant: criu restore failed, see wake.log\n'` stderr: `''`
- **torch_tf** `snap-4/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-9`): restore_failed, 0 good lines; first bad: null; stats null; kernel None; ["Error (criu/cr-restore.c:1245): Can't fork for 1206057: File exists", 'Error (criu/cr-restore.c:2424): Restoring FAILED.']  tool: `'transplant: criu restore failed, see wake.log\n'` stderr: `''`
- **torch_ops** `snap-2/torch_ops.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-11`): different, 2 good lines; first bad: {"line": 2, "got": "65672 adamw a95f85e36fe88d66", "want": "65672 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 1 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 294 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-3/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-11`): different, 2 good lines; first bad: {"line": 2, "got": "58924 adamw a95f85e36fe88d66", "want": "58924 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 3 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 3 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-4/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-11`): different, 13 good lines; first bad: {"line": 13, "got": "65308 adamw a95f85e36fe88d66", "want": "65308 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 1 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 3 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-7/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-11`): different, 4 good lines; first bad: {"line": 4, "got": "56712 adamw a95f85e36fe88d66", "want": "56712 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 2 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 119 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-1/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-11`): different, 0 good lines; first bad: {"line": 0, "got": "449 d476678e55ec6ac7", "want": "449 6d10800909dc3c0b"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 1 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 291 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-2/torch_tf.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-11`): different, 0 good lines; first bad: {"line": 0, "got": "660 001074a7da77a9a2", "want": "660 a04addc488fd6bde"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 3 us", "signal 19 event 128: 8 x 2 us", "signal 5 event 128: 8 x 268 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-3/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-11`): different, 0 good lines; first bad: {"line": 0, "got": "346 16a5cd944a726ac1", "want": "346 16c4792df0b621f5"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 2 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 4 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-4/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-11`): different, 0 good lines; first bad: {"line": 0, "got": "400 f448147bfd7b328b", "want": "400 c98155506add616e"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'tate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 2 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 53 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-2/torch_ops.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-12`): different, 2 good lines; first bad: {"line": 2, "got": "65672 adamw a95f85e36fe88d66", "want": "65672 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 2 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 3 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-3/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-12`): different, 2 good lines; first bad: {"line": 2, "got": "58924 adamw a95f85e36fe88d66", "want": "58924 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 1 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 3 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-4/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-12`): different, 13 good lines; first bad: {"line": 13, "got": "65308 adamw a95f85e36fe88d66", "want": "65308 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 1 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 3 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-7/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-12`): different, 4 good lines; first bad: {"line": 4, "got": "56712 adamw a95f85e36fe88d66", "want": "56712 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 5 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 2 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-1/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-12`): different, 0 good lines; first bad: {"line": 0, "got": "449 d476678e55ec6ac7", "want": "449 6d10800909dc3c0b"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 4 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 3 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-2/torch_tf.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-12`): different, 0 good lines; first bad: {"line": 0, "got": "660 001074a7da77a9a2", "want": "660 a04addc488fd6bde"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 3 us", "signal 19 event 128: 8 x 2 us", "signal 5 event 128: 8 x 3 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-3/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-12`): different, 0 good lines; first bad: {"line": 0, "got": "346 16a5cd944a726ac1", "want": "346 16c4792df0b621f5"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 2 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 3 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-4/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-12`): different, 0 good lines; first bad: {"line": 0, "got": "400 f448147bfd7b328b", "want": "400 c98155506add616e"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 2 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 385 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-2/torch_ops.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-15`): different, 2 good lines; first bad: {"line": 2, "got": "65672 adamw a95f85e36fe88d66", "want": "65672 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 2 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 3 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-3/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-15`): different, 2 good lines; first bad: {"line": 2, "got": "58924 adamw a95f85e36fe88d66", "want": "58924 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 2 us", "signal 19 event 128: 8 x 2 us", "signal 5 event 128: 8 x 3 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-4/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-15`): different, 13 good lines; first bad: {"line": 13, "got": "65308 adamw a95f85e36fe88d66", "want": "65308 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 2 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 161 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-7/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-15`): different, 4 good lines; first bad: {"line": 4, "got": "56712 adamw a95f85e36fe88d66", "want": "56712 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 8 us", "signal 19 event 128: 8 x 2 us", "signal 5 event 128: 8 x 2 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-1/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-15`): different, 0 good lines; first bad: {"line": 0, "got": "449 d476678e55ec6ac7", "want": "449 6d10800909dc3c0b"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 2 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 290 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-2/torch_tf.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-15`): different, 0 good lines; first bad: {"line": 0, "got": "660 001074a7da77a9a2", "want": "660 a04addc488fd6bde"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 3 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 187 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-3/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-15`): different, 0 good lines; first bad: {"line": 0, "got": "346 16a5cd944a726ac1", "want": "346 16c4792df0b621f5"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 2 us", "signal 19 event 128: 8 x 2 us", "signal 5 event 128: 8 x 3 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-4/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-15`): different, 0 good lines; first bad: {"line": 0, "got": "400 f448147bfd7b328b", "want": "400 c98155506add616e"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 3 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 5 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-2/torch_ops.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-16`): different, 2 good lines; first bad: {"line": 2, "got": "65672 adamw a95f85e36fe88d66", "want": "65672 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 2 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 3 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-3/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-16`): different, 2 good lines; first bad: {"line": 2, "got": "58924 adamw a95f85e36fe88d66", "want": "58924 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 2 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 2 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-4/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-16`): different, 13 good lines; first bad: {"line": 13, "got": "65308 adamw a95f85e36fe88d66", "want": "65308 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 3 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 5 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-7/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-16`): different, 4 good lines; first bad: {"line": 4, "got": "56712 adamw a95f85e36fe88d66", "want": "56712 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 6 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 2 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-1/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-16`): different, 0 good lines; first bad: {"line": 0, "got": "449 d476678e55ec6ac7", "want": "449 6d10800909dc3c0b"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 6 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 352 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-2/torch_tf.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-16`): different, 0 good lines; first bad: {"line": 0, "got": "660 001074a7da77a9a2", "want": "660 a04addc488fd6bde"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 2 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 3 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-3/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-16`): different, 0 good lines; first bad: {"line": 0, "got": "346 16a5cd944a726ac1", "want": "346 16c4792df0b621f5"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 2 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 147 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-4/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C (`res-ctl-16`): different, 0 good lines; first bad: {"line": 0, "got": "400 f448147bfd7b328b", "want": "400 c98155506add616e"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 3 us", "signal 19 event 128: 8 x 3 us", "signal 5 event 128: 8 x 4 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-2/torch_ops.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-18`): different, 2 good lines; first bad: {"line": 2, "got": "65672 adamw a95f85e36fe88d66", "want": "65672 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 5 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 5 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-3/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-18`): different, 2 good lines; first bad: {"line": 2, "got": "58924 adamw a95f85e36fe88d66", "want": "58924 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 4 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 328 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-4/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-18`): different, 13 good lines; first bad: {"line": 13, "got": "65308 adamw a95f85e36fe88d66", "want": "65308 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 4 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 205 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-7/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-18`): different, 4 good lines; first bad: {"line": 4, "got": "56712 adamw a95f85e36fe88d66", "want": "56712 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 9 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 318 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-1/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-18`): different, 0 good lines; first bad: {"line": 0, "got": "449 d476678e55ec6ac7", "want": "449 6d10800909dc3c0b"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 7 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 4 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-2/torch_tf.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-18`): different, 0 good lines; first bad: {"line": 0, "got": "660 001074a7da77a9a2", "want": "660 a04addc488fd6bde"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 5 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-3/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-18`): different, 0 good lines; first bad: {"line": 0, "got": "346 16a5cd944a726ac1", "want": "346 16c4792df0b621f5"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'tate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 19 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 9 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-4/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-18`): different, 0 good lines; first bad: {"line": 0, "got": "400 f448147bfd7b328b", "want": "400 c98155506add616e"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'tate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 4 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 60 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-2/torch_ops.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-1`): different, 2 good lines; first bad: {"line": 2, "got": "65672 adamw a95f85e36fe88d66", "want": "65672 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'tate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 30 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 9 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-3/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-1`): different, 2 good lines; first bad: {"line": 2, "got": "58924 adamw a95f85e36fe88d66", "want": "58924 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 6 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-4/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-1`): different, 13 good lines; first bad: {"line": 13, "got": "65308 adamw a95f85e36fe88d66", "want": "65308 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 5 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-7/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-1`): different, 4 good lines; first bad: {"line": 4, "got": "56712 adamw a95f85e36fe88d66", "want": "56712 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 6 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-1/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-1`): different, 0 good lines; first bad: {"line": 0, "got": "449 d476678e55ec6ac7", "want": "449 6d10800909dc3c0b"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 5 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-2/torch_tf.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-1`): different, 0 good lines; first bad: {"line": 0, "got": "660 001074a7da77a9a2", "want": "660 a04addc488fd6bde"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 4 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-3/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-1`): different, 0 good lines; first bad: {"line": 0, "got": "346 16a5cd944a726ac1", "want": "346 16c4792df0b621f5"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 5 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 373 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-4/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-1`): different, 0 good lines; first bad: {"line": 0, "got": "400 f448147bfd7b328b", "want": "400 c98155506add616e"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 4 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 322 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-2/torch_ops.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-3`): different, 2 good lines; first bad: {"line": 2, "got": "65672 adamw a95f85e36fe88d66", "want": "65672 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 5 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 8 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-3/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-3`): different, 2 good lines; first bad: {"line": 2, "got": "58924 adamw a95f85e36fe88d66", "want": "58924 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 6 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 5 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-4/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-3`): different, 13 good lines; first bad: {"line": 13, "got": "65308 adamw a95f85e36fe88d66", "want": "65308 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 5 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 4 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-7/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-3`): different, 4 good lines; first bad: {"line": 4, "got": "56712 adamw a95f85e36fe88d66", "want": "56712 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 6 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-1/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-3`): different, 0 good lines; first bad: {"line": 0, "got": "449 d476678e55ec6ac7", "want": "449 6d10800909dc3c0b"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 6 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 4 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-2/torch_tf.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-3`): different, 0 good lines; first bad: {"line": 0, "got": "660 001074a7da77a9a2", "want": "660 a04addc488fd6bde"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 5 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 385 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-3/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-3`): different, 0 good lines; first bad: {"line": 0, "got": "346 16a5cd944a726ac1", "want": "346 16c4792df0b621f5"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 5 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-4/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-3`): different, 0 good lines; first bad: {"line": 0, "got": "400 f448147bfd7b328b", "want": "400 c98155506add616e"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 3 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-2/torch_ops.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-4`): different, 2 good lines; first bad: {"line": 2, "got": "65672 adamw a95f85e36fe88d66", "want": "65672 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 5 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 306 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-3/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-4`): different, 2 good lines; first bad: {"line": 2, "got": "58924 adamw a95f85e36fe88d66", "want": "58924 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 6 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 5 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-4/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-4`): different, 13 good lines; first bad: {"line": 13, "got": "65308 adamw a95f85e36fe88d66", "want": "65308 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'tate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 13 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-7/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-4`): different, 4 good lines; first bad: {"line": 4, "got": "56712 adamw a95f85e36fe88d66", "want": "56712 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 5 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 280 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-1/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-4`): different, 0 good lines; first bad: {"line": 0, "got": "449 d476678e55ec6ac7", "want": "449 6d10800909dc3c0b"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 5 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 387 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-2/torch_tf.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-4`): different, 0 good lines; first bad: {"line": 0, "got": "660 001074a7da77a9a2", "want": "660 a04addc488fd6bde"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'tate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 18 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 5 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-3/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-4`): different, 0 good lines; first bad: {"line": 0, "got": "346 16a5cd944a726ac1", "want": "346 16c4792df0b621f5"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 5 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-4/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C (`res-ctl-4`): different, 0 good lines; first bad: {"line": 0, "got": "400 f448147bfd7b328b", "want": "400 c98155506add616e"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 5 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 7 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-2/torch_ops.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): different, 2 good lines; first bad: {"line": 2, "got": "65672 adamw a95f85e36fe88d66", "want": "65672 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 6 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 324 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-3/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): different, 2 good lines; first bad: {"line": 2, "got": "58924 adamw a95f85e36fe88d66", "want": "58924 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 5 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 5 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-4/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): different, 13 good lines; first bad: {"line": 13, "got": "65308 adamw a95f85e36fe88d66", "want": "65308 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'te in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 10 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 109 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_ops** `snap-7/torch_ops.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): different, 4 good lines; first bad: {"line": 4, "got": "56712 adamw a95f85e36fe88d66", "want": "56712 adamw ee67ae1a121244f2"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 4 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 4 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-1/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): different, 0 good lines; first bad: {"line": 0, "got": "449 d476678e55ec6ac7", "want": "449 6d10800909dc3c0b"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 5 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 340 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-2/torch_tf.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): different, 0 good lines; first bad: {"line": 0, "got": "660 001074a7da77a9a2", "want": "660 a04addc488fd6bde"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'state in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 4 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 6 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-3/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): different, 0 good lines; first bad: {"line": 0, "got": "346 16a5cd944a726ac1", "want": "346 16c4792df0b621f5"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 5 us", "signal 19 event 128: 8 x 5 us", "signal 5 event 128: 8 x 182 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **torch_tf** `snap-4/torch_tf.tar.zst` snap0, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6973P-C (`res-ctl-6`): different, 0 good lines; first bad: {"line": 0, "got": "400 f448147bfd7b328b", "want": "400 c98155506add616e"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'ate in use\ntransplant: 0 traps, 0 instructions executed, 0 upper halves cleared, 0 ambiguous, 0 rewound\ntransplant: events ["signal 18 event 0: 1 x 4 us", "signal 19 event 128: 8 x 4 us", "signal 5 event 128: 8 x 348 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`

## How the other tools failed (most common last words)

- criu: 5 x ('dead', ('traps: python3.12[1541700] trap invalid opcode ip:7f83af1a16d5 sp:7ffec9e177f8 error:0 in libc.so.6[1a16d5,7f8',), 'None', '')
- criu: 5 x ('dead', ('traps: python3.12[1540507] trap invalid opcode ip:7fb7223a1e84 sp:7ffcd3309018 error:0 in libc.so.6[1a1e84,7fb',), 'None', '')
- criu: 5 x ('dead', ('traps: python3.12[1547316] trap invalid opcode ip:7f46023996c4 sp:7ffdae4ab738 error:0 in libc.so.6[1996c4,7f4',), 'None', '')
- criu: 5 x ('dead', ('traps: python3.12[1548767] trap invalid opcode ip:7f57fcba1e84 sp:7ffdd643c8d8 error:0 in libc.so.6[1a1e84,7f5',), 'None', '')
- criu: 5 x ('dead', ('traps: python3.12[1544872] trap invalid opcode ip:7f96979a1e84 sp:7fffdf3988e8 error:0 in libc.so.6[1a1e84,7f9',), 'None', '')
- criu: 5 x ('dead', ('traps: python3.12[1200076] trap invalid opcode ip:7f189b1a1e84 sp:7ffe2c1cc7c8 error:0 in libc.so.6[1a1e84,7f1',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.66 | 1.66 |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.66 | 1.66 |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.57 | 1.56 |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.65 | 1.65 |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.83 | 1.83 |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 56084 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 54649 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 55232 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 52218 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 54784 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.64 | 1.64 |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.64 | 1.64 |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.64 | 1.64 |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 59404 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 52964 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 58491 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 56856 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 52462 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.57 | 1.57 |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.59 | 1.59 |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.59 | 1.59 |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.6 | 1.6 |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.63 | 1.63 |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 58642 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 57511 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 58267 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 57931 | 15.01 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 57819 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.62 | 1.62 |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.61 | 1.61 |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.63 | 1.63 |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.62 | 1.62 |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.63 | 1.63 |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 37047 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 36888 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 36971 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 35448 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 37154 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.85 | 1.85 |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.87 | 1.87 |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.86 | 1.86 |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.85 | 1.85 |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.9 | 1.9 |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 36916 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 36236 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 36357 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 36610 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 37337 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.83 | 1.83 |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.85 | 1.85 |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.84 | 1.84 |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.87 | 1.87 |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.88 | 1.88 |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 58088 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 58466 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 58129 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 57869 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 57991 | 15.01 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.7 | 1.7 |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.68 | 1.68 |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.65 | 1.65 |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.72 | 1.72 |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | restore_failed | 0 | 0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 223 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | restore_failed | 0 | 0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | restore_failed | 0 | 0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 215 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.94 | 1.94 |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.89 | 1.89 |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.92 | 1.92 |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.96 | 1.96 |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.96 | 1.96 |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 222 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | restore_failed | 0 | 0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | restore_failed | 0 | 0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 231 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | restore_failed | 0 | 0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.83 | 1.83 |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.86 | 1.86 |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.85 | 1.85 |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.86 | 1.86 |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 1.89 | 1.89 |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | restore_failed | 0 | 0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 230 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 218 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | restore_failed | 0 | 0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 228 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.2 | 2.2 |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.13 | 2.13 |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.17 | 2.17 |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.14 | 2.14 |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.17 | 2.17 |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | restore_failed | 0 | 0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 228 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 229 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | restore_failed | 0 | 0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | restore_failed | 0 | 0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.02 | 2.02 |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.02 | 2.02 |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.01 | 2.01 |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.02 | 2.02 |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.01 | 2.01 |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 106 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 105 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 106 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | restore_failed | 0 | 0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 106 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.06 | 2.06 |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.03 | 2.03 |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.04 | 2.04 |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.07 | 2.07 |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 2.09 | 2.09 |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 104 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | restore_failed | 0 | 0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | restore_failed | 0 | 0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | restore_failed | 0 | 0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 107 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 131138 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 105335 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 2 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 2 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 2 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 2 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 2 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 104635 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 2 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 2 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 125410 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 113487 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 2 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 2 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 2 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 2 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 2 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 2 | 15.0 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 2 | 15.01 |  |
| torch_ops | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 113023 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.01 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 149174 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 111718 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 2 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 2 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 2 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 2 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 2 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 2 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 109146 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 2 | 15.01 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 2 | 15.01 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 133418 | 15.01 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 112021 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 2 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 2 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 2 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 2 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 2 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 2 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 2 | 15.0 |  |
| torch_ops | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 113621 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 13 | 15.01 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 13 | 15.01 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 144686 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 111060 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 13 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 13 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 13 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 13 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 13 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 13 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 13 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 109042 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 13 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 13 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 145968 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 113818 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 13 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 13 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 13 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 13 | 15.01 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 13 | 15.0 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 13 | 15.01 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 13 | 15.01 |  |
| torch_ops | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 113866 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 136138 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 135018 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 177591 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 125629 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 135687 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 136638 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 110570 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 103458 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 105516 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 106324 | 15.01 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 117530 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 122722 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 134383 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 136838 | 15.01 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 177305 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 132256 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 136470 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 136789 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 111678 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 104908 | 15.01 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 103584 | 15.01 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 104274 | 15.0 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 119294 | 15.01 |  |
| torch_ops | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 129778 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 133169 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 136840 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 171738 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 122824 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 138082 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 137298 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 110639 | 15.01 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 102687 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 104820 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 105712 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 116677 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 132300 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 133364 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 135940 | 15.01 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 168688 | 15.01 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 127917 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 137745 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 137691 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 111201 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 104768 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 104832 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 104149 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 119056 | 15.0 |  |
| torch_ops | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 131194 | 15.01 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 4 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 4 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 146681 | 15.01 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 110321 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 4 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 4 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 4 | 15.01 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 4 | 15.01 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 4 | 15.01 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 4 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 4 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 114584 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 4 | 15.01 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 4 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 150284 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 110548 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 4 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 4 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 4 | 15.01 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 4 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 4 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 4 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 4 | 15.0 |  |
| torch_ops | snap-7 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 113532 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.01 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1084 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 818 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 770 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1090 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 750 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-1 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 830 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1055 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 803 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.01 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 767 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1006 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 751 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-2 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 767 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 915 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 784 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 757 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 913 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 798 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-3 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 746 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 1019 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 806 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | control | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 817 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 948 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 798 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 0 | 15.01 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | different | 0 | 15.0 |  |
| torch_tf | snap-4 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 827 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1306 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1317 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 1528 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 952 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1350 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 1282 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1103 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1012 | 15.01 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1009 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1047 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | control | identical | 1102 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 1020 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1282 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1345 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1433 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 992 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1336 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1269 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1088 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1022 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1018 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1053 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1101 | 15.0 |  |
| torch_tf | snap-5 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 1013 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1296 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1283 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1531 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 965 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1321 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1272 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1078 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1000 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 997 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1022 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | control | identical | 1063 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1002 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1276 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1312 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 1501 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 975 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1296 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 1222 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1041 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 986 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 981 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 1031 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6973P-C | transplant, AVX-512 host | identical | 1057 | 15.0 |  |
| torch_tf | snap-6 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 985 | 15.0 |  |

</details>

## Not captured, not woken


Machines: Intel(R) Xeon(R) 6975P-C (AVX-512) x4; AMD EPYC 9V45 96-Core Processor (AVX-512) x1; AMD EPYC 9V74 80-Core Processor (AVX-512) x2; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x4; Intel(R) Xeon(R) 6973P-C (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x5
