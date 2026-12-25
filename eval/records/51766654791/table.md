Tool: 3a82c9e. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|
| java | 8 | 0 / 1 of 104 | **0**/16, 15 different, 1 restore failed | **16**/16 | **48**/56, 8 different |
| regs_vex (constructed) | 8 | 0 / 8 of 8 | **0**/16, 16 dead | **16**/16 | **56**/56 |
| in_handler (constructed) | 8 | 0 / 8 of 8 | **0**/16, 16 dead | **8**/16, 8 different | **40**/56, 16 different |

## Totals

| | criu | transplant | control |
|---|---|---|---|
| All real programs | 0/16 (0-19 %) | 16/16 (81-100 %) | 48/56 (74-93 %) |
| Only snapshots whose control was identical | 0/16 (0-19 %) | 16/16 (81-100 %) | |
| Only snapshots with a thread at or near AVX-512 | 0/2 (0-66 %) | 2/2 (34-100 %) | |
| Constructed programs | 0/32 (0-11 %) | 24/32 (58-87 %) | 96/112 (78-91 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| java | 25294, 29060 | - | 0 | - | - | 52 | 0 | 2/16 | 0 | - |
| regs_vex | 15117, 15176 | - | 0 | - | - | 2 | 0 | 0/16 | 0 | - |
| in_handler | 3269, 3378 | - | 0 | - | - | 4 | 0 | 11/16 | 0 | - |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|

## Between machines that both have AVX-512

| Program | From | To | criu | transplant |
|---|---|---|---|---|
| in_handler | AMD | AMD | **16**/16 | **16**/16 |
| in_handler | AMD | Intel | **6**/12, 6 different | **12**/12 |
| in_handler | Intel | AMD | **8**/16, 8 different | **16**/16 |
| in_handler | Intel | Intel | **10**/12, 2 different | **12**/12 |
| java | AMD | AMD | **24**/24 | **24**/24 |
| java | AMD | Intel | **18**/18 | **18**/18 |
| java | Intel | AMD | **0**/8, 8 different | **8**/8 |
| java | Intel | Intel | **6**/6 | **6**/6 |
| regs_vex | AMD | AMD | **24**/24 | **24**/24 |
| regs_vex | AMD | Intel | **18**/18 | **18**/18 |
| regs_vex | Intel | AMD | **8**/8 | **8**/8 |
| regs_vex | Intel | Intel | **6**/6 | **6**/6 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| in_handler | AMD | Intel | 12 | **0** (0 to 0) | **0** (0 to 0) | **5** (5 to 9) | **0.929** (0.898 to 0.979) | 0 |
| in_handler | Intel | AMD | 16 | **0** (0 to 0) | **0** (0 to 0) | **7** (5 to 7) | **0.974** (0.947 to 0.995) | 0 |
| in_handler | Intel | AMD, no AVX-512 | 8 | **0** (0 to 0) | **0** (0 to 0) | **8** (8 to 9) | - | 0 |
| java | AMD | Intel | 18 | **161** (161 to 161) | **0** (0 to 0) | **38.5** (36 to 55) | **1** (0.995 to 1.01) | 0 |
| java | Intel | AMD | 8 | **161** (161 to 161) | **0** (0 to 0) | **49.5** (42 to 53) | - | 0 |
| java | Intel | AMD, no AVX-512 | 4 | **161** (161 to 161) | **0** (0 to 0) | **59.5** (59 to 61) | - | 0 |
| regs_vex | AMD | Intel | 18 | **0** (0 to 0) | **0** (0 to 0) | **5** (5 to 7) | **1** (0.947 to 1.06) | 0 |
| regs_vex | Intel | AMD | 8 | **0** (0 to 0) | **0** (0 to 0) | **7** (5 to 7) | **1** (0.978 to 1.01) | 0 |
| regs_vex | Intel | AMD, no AVX-512 | 4 | **0** (0 to 0) | **0** (0 to 0) | **8** (8 to 8) | - | 0 |

## Every failure of transplant

- **in_handler** `snap-11/in_handler.tar.zst` snap1, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-16`): different, 3281 good lines; first bad: {"line": 0, "got": "m 7209 8904681c7a1bc7bb", "want": "m 7209 ab85aea270f2e329", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 8622 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x5561d755b4c0\n           1 enter at 0x5561d755b5e9\n           1 enter at 0x7f63f43986c0\n           1 enter at 0x7f63f439b244\n           1 enter at 0x7f63f43a1e84\n'` stderr: `''`
- **in_handler** `snap-12/in_handler.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-16`): different, 3323 good lines; first bad: {"line": 0, "got": "m 7244 c623fe23ebe32b10", "want": "m 7244 c516723ac11c065d", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 176, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 8825 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x5633f41804c0\n           1 enter at 0x5633f41805e9\n           1 enter at 0x7ff9637986c0\n           1 enter at 0x7ff96379b244\n           1 enter at 0x7ff9637a1e84\n'` stderr: `''`
- **in_handler** `snap-2/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-16`): different, 3290 good lines; first bad: {"line": 0, "got": "m 5757 076ed68bb6cb4f8f", "want": "m 5757 79b439637ba5aef1", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 48, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 7140 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x563d4b3554c0\n           1 enter at 0x563d4b3555e9\n           1 enter at 0x7f989eb986c0\n           1 enter at 0x7f989eb9b244\n           1 enter at 0x7f989eba1e84\n'` stderr: `''`
- **in_handler** `snap-3/in_handler.tar.zst` snap0, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-16`): different, 3331 good lines; first bad: {"line": 0, "got": "m 4604 93bd36948d2e7529", "want": "m 4604 577c55648f79dd45", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 7025 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x5626661a44c0\n           1 enter at 0x5626661a45e9\n           1 enter at 0x7f80213986c0\n           1 enter at 0x7f802139b244\n           1 enter at 0x7f80213a1e84\n'` stderr: `''`
- **in_handler** `snap-11/in_handler.tar.zst` snap1, from AMD EPYC 9V74 80-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-7`): different, 3477 good lines; first bad: {"line": 0, "got": "m 7209 8904681c7a1bc7bb", "want": "m 7209 ab85aea270f2e329", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 8703 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x5561d755b4c0\n           1 enter at 0x5561d755b5e9\n           1 enter at 0x7f63f43986c0\n           1 enter at 0x7f63f439b244\n           1 enter at 0x7f63f43a1e84\n'` stderr: `''`
- **in_handler** `snap-12/in_handler.tar.zst` snap0, from AMD EPYC 9V45 96-Core Processor, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-7`): different, 3488 good lines; first bad: {"line": 0, "got": "m 7244 c623fe23ebe32b10", "want": "m 7244 c516723ac11c065d", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 8787 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x5633f41804c0\n           1 enter at 0x5633f41805e9\n           1 enter at 0x7ff9637986c0\n           1 enter at 0x7ff96379b244\n           1 enter at 0x7ff9637a1e84\n'` stderr: `''`
- **in_handler** `snap-2/in_handler.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-7`): different, 3426 good lines; first bad: {"line": 0, "got": "m 5757 14e81e6eb8b5525d", "want": "m 5757 79b439637ba5aef1", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 49, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 7354 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x563d4b3554c0\n           1 enter at 0x563d4b3555e9\n           1 enter at 0x7f989eb986c0\n           1 enter at 0x7f989eb9b244\n           1 enter at 0x7f989eba1e84\n'` stderr: `''`
- **in_handler** `snap-3/in_handler.tar.zst` snap0, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-7`): different, 3446 good lines; first bad: {"line": 0, "got": "m 4604 e2858c1f585a6e6d", "want": "m 4604 577c55648f79dd45", "stream": "m"}; stats {"traps": 5, "executed": 0, "cleared": 16, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `' "where threads stand: 1 x 8740 us"]\ntransplant: 5 functions translated; instructions left to software in them: {}\n           1 enter at 0x5626661a44c0\n           1 enter at 0x5626661a45e9\n           1 enter at 0x7f80213986c0\n           1 enter at 0x7f802139b244\n           1 enter at 0x7f80213a1e84\n'` stderr: `''`

## How the other tools failed (most common last words)

- criu: 15 x ('different', (), 'None', '')
- criu: 4 x ('dead', ('traps: regs[1546903] trap invalid opcode ip:560e9846127c sp:7fffb540e4b0 error:0 in regs[127c,560e98461000+100',), 'None', '')
- criu: 4 x ('dead', ('traps: regs[1544420] trap invalid opcode ip:55ce3568227c sp:7ffe7f39fff0 error:0 in regs[127c,55ce35682000+100',), 'None', '')
- criu: 4 x ('dead', ('traps: regs[1545330] trap invalid opcode ip:564898c8827c sp:7ffcf0b77ef0 error:0 in regs[127c,564898c88000+100',), 'None', '')
- criu: 4 x ('dead', ('traps: regs[1545063] trap invalid opcode ip:55ff9fb9427c sp:7ffcc6a3c0e0 error:0 in regs[127c,55ff9fb94000+100',), 'None', '')
- criu: 2 x ('dead', ('traps: in_handler[1560361] trap invalid opcode ip:5561d755b5e9 sp:7ffef7eba4a8 error:0 in in_handler[15e9,5561',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3305 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3513 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | different | 3281 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | different | 3477 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | different | 3323 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | different | 3488 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3316 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 3456 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3331 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3435 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 3290 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 3426 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | different | 3331 | 15.01 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | different | 3446 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3269 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 3430 | 15.01 |  |
| java | snap-1 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-1 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-1 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 34880 | 15.0 |  |
| java | snap-1 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 35075 | 15.0 |  |
| java | snap-1 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-1 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-1 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 34986 | 15.0 |  |
| java | snap-1 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 35048 | 15.0 |  |
| java | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 29791 | 15.0 |  |
| java | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 29726 | 15.0 |  |
| java | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 29843 | 15.0 |  |
| java | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 29691 | 15.01 |  |
| java | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 27438 | 15.0 |  |
| java | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 27299 | 15.0 |  |
| java | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 28424 | 15.0 |  |
| java | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 28428 | 15.01 |  |
| java | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | restore_failed | 0 | 0 |  |
| java | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 25312 | 15.0 |  |
| java | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 25402 | 15.0 |  |
| java | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 25294 | 15.0 |  |
| java | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 25344 | 15.0 |  |
| regs_vex | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15128 | 15.0 |  |
| regs_vex | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15240 | 15.0 |  |
| regs_vex | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15182 | 15.0 |  |
| regs_vex | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15194 | 15.0 |  |
| regs_vex | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15122 | 15.0 |  |
| regs_vex | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15138 | 15.0 |  |
| regs_vex | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15227 | 15.0 |  |
| regs_vex | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15204 | 15.0 |  |
| regs_vex | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15193 | 15.0 |  |
| regs_vex | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15232 | 15.0 |  |
| regs_vex | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15133 | 15.0 |  |
| regs_vex | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 15167 | 15.0 |  |
| regs_vex | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15117 | 15.0 |  |
| regs_vex | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15145 | 15.0 |  |
| regs_vex | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| regs_vex | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15188 | 15.0 |  |
| regs_vex | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 15169 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26232 | 15.01 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 24567 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9369 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9414 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6959 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30552 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 23473 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25474 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 23674 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25784 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26456 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19221 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29750 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 23952 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26165 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 24560 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27949 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 28078 | 15.01 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 19915 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30387 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 25118 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25454 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 23580 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25660 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26233 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19030 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29841 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 22836 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26212 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 23824 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27827 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 28012 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 19935 | 15.01 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30501 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 24263 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25327 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 23567 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25875 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26091 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19156 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29666 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 23402 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26200 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 23988 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9349 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9415 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6829 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30261 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 24873 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25361 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 23274 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25673 | 15.01 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26305 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 18730 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29700 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 24372 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8841 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8385 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27740 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 28028 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6918 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10304 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 7938 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25432 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 23401 | 15.01 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25625 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25857 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19293 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29897 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 22258 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 26220 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 24201 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27784 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27999 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 20213 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 30283 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 23442 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25381 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 23629 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26838 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26271 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19369 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29515 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 22152 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 26156 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 24076 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27956 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27939 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 19906 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 30517 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 23411 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25247 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 23891 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25658 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25702 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19210 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29954 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 22536 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8868 | 15.01 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8115 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27936 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 28000 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6894 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10254 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 7995 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25322 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 23163 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25136 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27112 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 18937 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29846 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 22795 | 15.0 |  |
| java | snap-1 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 1100 | 0.26 | 0.26 |
| java | snap-1 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 1100 | 0.3 | 0.3 |
| java | snap-1 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 79347 | 15.0 |  |
| java | snap-1 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 79419 | 15.0 |  |
| java | snap-1 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 59463 | 15.0 |  |
| java | snap-1 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 1100 | 0.2 | 0.2 |
| java | snap-1 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 1100 | 0.31 | 0.31 |
| java | snap-1 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 76160 | 15.0 |  |
| java | snap-1 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 72253 | 15.0 |  |
| java | snap-1 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 79656 | 15.0 |  |
| java | snap-1 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 79566 | 15.0 |  |
| java | snap-1 0 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 59439 | 15.0 |  |
| java | snap-1 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 92031 | 15.01 |  |
| java | snap-1 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 69298 | 15.01 |  |
| java | snap-1 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 843 | 0.25 | 0.25 |
| java | snap-1 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 843 | 0.26 | 0.26 |
| java | snap-1 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 79457 | 15.0 |  |
| java | snap-1 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 79461 | 15.0 |  |
| java | snap-1 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 59315 | 15.0 |  |
| java | snap-1 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 843 | 0.2 | 0.2 |
| java | snap-1 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 843 | 0.22 | 0.22 |
| java | snap-1 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 76217 | 15.0 |  |
| java | snap-1 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 71716 | 15.0 |  |
| java | snap-1 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 79510 | 15.0 |  |
| java | snap-1 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 79465 | 15.0 |  |
| java | snap-1 1 | INTEL(R) XEON(R) PLATINUM 8573C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 59361 | 15.01 |  |
| java | snap-1 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 91461 | 15.01 |  |
| java | snap-1 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 69947 | 15.0 |  |
| java | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 77662 | 15.01 |  |
| java | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 72434 | 15.0 |  |
| java | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 79541 | 15.0 |  |
| java | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 79512 | 15.0 |  |
| java | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 59988 | 15.01 |  |
| java | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 92580 | 15.0 |  |
| java | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 71319 | 15.0 |  |
| java | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 77375 | 15.0 |  |
| java | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 72512 | 15.0 |  |
| java | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 79153 | 15.01 |  |
| java | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 79360 | 15.0 |  |
| java | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 59582 | 15.0 |  |
| java | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 92868 | 15.0 |  |
| java | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 71699 | 15.0 |  |
| java | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 77655 | 15.01 |  |
| java | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 72868 | 15.0 |  |
| java | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 79578 | 15.0 |  |
| java | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 79496 | 15.0 |  |
| java | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 59872 | 15.0 |  |
| java | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 93387 | 15.01 |  |
| java | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 72015 | 15.0 |  |
| java | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 77729 | 15.0 |  |
| java | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 71993 | 15.0 |  |
| java | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 79239 | 15.0 |  |
| java | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 79386 | 15.0 |  |
| java | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 59510 | 15.01 |  |
| java | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 93207 | 15.0 |  |
| java | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 73426 | 15.0 |  |
| java | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 76293 | 15.0 |  |
| java | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 71259 | 15.0 |  |
| java | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 78871 | 15.0 |  |
| java | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 78977 | 15.0 |  |
| java | snap-11 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 58727 | 15.0 |  |
| java | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 93105 | 15.01 |  |
| java | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 69958 | 15.0 |  |
| java | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 76047 | 15.0 |  |
| java | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 69461 | 15.0 |  |
| java | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 78701 | 15.0 |  |
| java | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 79015 | 15.0 |  |
| java | snap-11 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 58427 | 15.0 |  |
| java | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 93794 | 15.0 |  |
| java | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 71005 | 15.0 |  |
| java | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 76044 | 15.0 |  |
| java | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 70784 | 15.0 |  |
| java | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 79025 | 15.0 |  |
| java | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 78973 | 15.0 |  |
| java | snap-11 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 58558 | 15.0 |  |
| java | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 93174 | 15.0 |  |
| java | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 69791 | 15.0 |  |
| java | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 76102 | 15.0 |  |
| java | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 69026 | 15.0 |  |
| java | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 78899 | 15.0 |  |
| java | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 78814 | 15.01 |  |
| java | snap-11 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 58519 | 15.01 |  |
| java | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 92495 | 15.0 |  |
| java | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 71773 | 15.0 |  |
| java | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 76072 | 15.0 |  |
| java | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 69708 | 15.0 |  |
| java | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 78842 | 15.0 |  |
| java | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 78564 | 15.0 |  |
| java | snap-12 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 59129 | 15.0 |  |
| java | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 92518 | 15.0 |  |
| java | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 70916 | 15.01 |  |
| java | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 75761 | 15.0 |  |
| java | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 70304 | 15.0 |  |
| java | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 78742 | 15.0 |  |
| java | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 78740 | 15.0 |  |
| java | snap-12 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 58718 | 15.01 |  |
| java | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 91503 | 15.0 |  |
| java | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 70925 | 15.01 |  |
| java | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 75428 | 15.0 |  |
| java | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 71265 | 15.0 |  |
| java | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 79061 | 15.0 |  |
| java | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 78919 | 15.01 |  |
| java | snap-12 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 59037 | 15.01 |  |
| java | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 91954 | 15.0 |  |
| java | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 71501 | 15.0 |  |
| java | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 75705 | 15.0 |  |
| java | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 71421 | 15.01 |  |
| java | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 78894 | 15.0 |  |
| java | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 78872 | 15.0 |  |
| java | snap-12 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 58780 | 15.0 |  |
| java | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 92681 | 15.01 |  |
| java | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 71926 | 15.0 |  |
| regs_vex | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 18094 | 15.0 |  |
| regs_vex | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 17133 | 15.0 |  |
| regs_vex | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 19151 | 15.0 |  |
| regs_vex | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 19161 | 15.0 |  |
| regs_vex | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 13840 | 15.0 |  |
| regs_vex | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 21266 | 15.0 |  |
| regs_vex | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 16358 | 15.0 |  |
| regs_vex | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 18112 | 15.0 |  |
| regs_vex | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 17563 | 15.0 |  |
| regs_vex | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 19169 | 15.0 |  |
| regs_vex | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 19158 | 15.0 |  |
| regs_vex | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 14265 | 15.0 |  |
| regs_vex | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 21481 | 15.0 |  |
| regs_vex | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 16183 | 15.0 |  |
| regs_vex | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 18092 | 15.0 |  |
| regs_vex | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 17320 | 15.0 |  |
| regs_vex | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 19162 | 15.0 |  |
| regs_vex | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 19142 | 15.0 |  |
| regs_vex | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 13221 | 15.0 |  |
| regs_vex | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 21177 | 15.0 |  |
| regs_vex | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 16650 | 15.0 |  |
| regs_vex | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 18097 | 15.0 |  |
| regs_vex | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 16777 | 15.0 |  |
| regs_vex | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 19169 | 15.0 |  |
| regs_vex | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 19111 | 15.0 |  |
| regs_vex | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 13961 | 15.01 |  |
| regs_vex | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 21242 | 15.0 |  |
| regs_vex | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 16463 | 15.0 |  |
| regs_vex | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 18083 | 15.0 |  |
| regs_vex | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 17195 | 15.0 |  |
| regs_vex | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 19156 | 15.0 |  |
| regs_vex | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 19143 | 15.0 |  |
| regs_vex | snap-11 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 13534 | 15.0 |  |
| regs_vex | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 21181 | 15.0 |  |
| regs_vex | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 17202 | 15.0 |  |
| regs_vex | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 18156 | 15.0 |  |
| regs_vex | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 16781 | 15.0 |  |
| regs_vex | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 19140 | 15.0 |  |
| regs_vex | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 19174 | 15.0 |  |
| regs_vex | snap-11 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 13363 | 15.0 |  |
| regs_vex | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 21171 | 15.0 |  |
| regs_vex | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 17332 | 15.0 |  |
| regs_vex | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 18115 | 15.0 |  |
| regs_vex | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 17384 | 15.0 |  |
| regs_vex | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 19121 | 15.01 |  |
| regs_vex | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 19157 | 15.0 |  |
| regs_vex | snap-11 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 13580 | 15.0 |  |
| regs_vex | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 21752 | 15.0 |  |
| regs_vex | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 16949 | 15.0 |  |
| regs_vex | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 18138 | 15.0 |  |
| regs_vex | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 17014 | 15.0 |  |
| regs_vex | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 19162 | 15.0 |  |
| regs_vex | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 19174 | 15.0 |  |
| regs_vex | snap-11 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 12929 | 15.01 |  |
| regs_vex | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 21380 | 15.0 |  |
| regs_vex | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 16841 | 15.0 |  |
| regs_vex | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 18117 | 15.0 |  |
| regs_vex | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 16790 | 15.0 |  |
| regs_vex | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 19079 | 15.0 |  |
| regs_vex | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 19156 | 15.0 |  |
| regs_vex | snap-12 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 12991 | 15.0 |  |
| regs_vex | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 21087 | 15.0 |  |
| regs_vex | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 16686 | 15.0 |  |
| regs_vex | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 18138 | 15.0 |  |
| regs_vex | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 16489 | 15.0 |  |
| regs_vex | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 19109 | 15.0 |  |
| regs_vex | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 19184 | 15.0 |  |
| regs_vex | snap-12 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 13168 | 15.0 |  |
| regs_vex | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 21186 | 15.0 |  |
| regs_vex | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 16406 | 15.0 |  |
| regs_vex | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 18110 | 15.0 |  |
| regs_vex | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 16617 | 15.0 |  |
| regs_vex | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 19106 | 15.0 |  |
| regs_vex | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 19167 | 15.0 |  |
| regs_vex | snap-12 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 13488 | 15.0 |  |
| regs_vex | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 21230 | 15.0 |  |
| regs_vex | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 16730 | 15.0 |  |
| regs_vex | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 18128 | 15.0 |  |
| regs_vex | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 16975 | 15.0 |  |
| regs_vex | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 19155 | 15.0 |  |
| regs_vex | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 19178 | 15.0 |  |
| regs_vex | snap-12 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 13710 | 15.0 |  |
| regs_vex | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 21482 | 15.0 |  |
| regs_vex | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 17824 | 15.0 |  |
| regs_vex | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 18074 | 15.0 |  |
| regs_vex | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 16452 | 15.0 |  |
| regs_vex | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 19151 | 15.0 |  |
| regs_vex | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 19160 | 15.0 |  |
| regs_vex | snap-2 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 13277 | 15.0 |  |
| regs_vex | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 21126 | 15.0 |  |
| regs_vex | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 16608 | 15.0 |  |
| regs_vex | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 18117 | 15.0 |  |
| regs_vex | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 16027 | 15.0 |  |
| regs_vex | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 19153 | 15.0 |  |
| regs_vex | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 19188 | 15.0 |  |
| regs_vex | snap-2 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 13365 | 15.0 |  |
| regs_vex | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 21033 | 15.0 |  |
| regs_vex | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 16435 | 15.0 |  |
| regs_vex | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 18108 | 15.0 |  |
| regs_vex | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 16393 | 15.0 |  |
| regs_vex | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 19143 | 15.0 |  |
| regs_vex | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 19163 | 15.0 |  |
| regs_vex | snap-2 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 13271 | 15.0 |  |
| regs_vex | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 21101 | 15.0 |  |
| regs_vex | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 17355 | 15.0 |  |
| regs_vex | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 18084 | 15.0 |  |
| regs_vex | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 16095 | 15.0 |  |
| regs_vex | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 19177 | 15.0 |  |
| regs_vex | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 19176 | 15.0 |  |
| regs_vex | snap-2 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 13111 | 15.0 |  |
| regs_vex | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 21000 | 15.0 |  |
| regs_vex | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 17819 | 15.0 |  |

</details>

## Not captured, not woken


Machines: AMD EPYC 9V74 80-Core Processor (AVX-512) x3; Intel(R) Xeon(R) 6975P-C (AVX-512) x2; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x1; AMD EPYC 9V45 96-Core Processor (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x2
