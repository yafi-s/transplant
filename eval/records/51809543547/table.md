Tool: 18f6a0c, src/ as in main at 18f6a0c. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|
| java | 8 | 0 / 1 of 104 | - | - | - |
| regs_vex (constructed) | 8 | 0 / 8 of 8 | - | - | - |
| in_handler (constructed) | 8 | 0 / 8 of 8 | **0**/16, 16 dead | **16**/16 | **92**/128, 36 different |

## Totals

| | criu | transplant | control |
|---|---|---|---|
| All real programs | - | - | - |
| Only snapshots whose control was identical | - | - | |
| Only snapshots with a thread at or near AVX-512 | - | - | |
| Constructed programs | 0/16 (0-19 %) | 16/16 (81-100 %) | 92/128 (64-79 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| in_handler | 17605, 18278 | - | 0 | - | - | 4 | 0 | 16/16 | 0 | - |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|

## Between machines that both have AVX-512

| Program | From | To | criu | transplant |
|---|---|---|---|---|
| in_handler | AMD | AMD | **24**/24 | **24**/24 |
| in_handler | AMD | Intel | **20**/40, 20 different | **40**/40 |
| in_handler | Intel | AMD | **12**/24, 12 different | **24**/24 |
| in_handler | Intel | Intel | **36**/40, 4 different | **40**/40 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| in_handler | AMD | Intel | 40 | **0** (0 to 0) | **0** (0 to 0) | **5** (5 to 7) | **0.942** (0.875 to 0.979) | 0 |
| in_handler | Intel | AMD | 24 | **0** (0 to 0) | **0** (0 to 0) | **6** (5 to 7) | **0.973** (0.95 to 1.03) | 0 |
| in_handler | Intel | AMD, no AVX-512 | 8 | **0** (0 to 0) | **0** (0 to 0) | **8** (8 to 9) | - | 0 |

## Failures of transplant (first and second wakes): none



## Failures of the control with the software model outside the program (`transplant+trap`): none



## Failures of the software-only control (`transplant+soft`), which is not the normal mode: none



## Failures of plain CRIU between machines that both have AVX-512: 36

- `criu`: **in_handler** `snap-11/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-10`): wrong line, 9381 good lines; first bad: {"line": 0, "got": "m 5597 6d226afef10b4fe9", "want": "m 5597 f7d177d7eb6cf5cc", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-10`): wrong line, 9397 good lines; first bad: {"line": 0, "got": "m 8974 ef689643fbab34b4", "want": "m 8974 2f7be4eb58c32450", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-11`): wrong line, 8189 good lines; first bad: {"line": 0, "got": "m 5597 6d226afef10b4fe9", "want": "m 5597 f7d177d7eb6cf5cc", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-11`): wrong line, 8181 good lines; first bad: {"line": 0, "got": "m 8974 ef689643fbab34b4", "want": "m 8974 2f7be4eb58c32450", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-11`): wrong line, 8191 good lines; first bad: {"line": 0, "got": "m 4334 8daf6b5fd166a936", "want": "m 4334 7a58179538b7c60e", "stream": "m"}
- `criu`: **in_handler** `snap-3/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-11`): wrong line, 8205 good lines; first bad: {"line": 0, "got": "m 5867 2519090c352bdf5a", "want": "m 5867 ec2a428f2fa3ee4c", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-12`): wrong line, 9421 good lines; first bad: {"line": 0, "got": "m 5597 6d226afef10b4fe9", "want": "m 5597 f7d177d7eb6cf5cc", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-12`): wrong line, 9371 good lines; first bad: {"line": 0, "got": "m 8974 ef689643fbab34b4", "want": "m 8974 2f7be4eb58c32450", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-13`): wrong line, 9380 good lines; first bad: {"line": 0, "got": "m 5597 6d226afef10b4fe9", "want": "m 5597 f7d177d7eb6cf5cc", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-13`): wrong line, 9407 good lines; first bad: {"line": 0, "got": "m 8974 ef689643fbab34b4", "want": "m 8974 2f7be4eb58c32450", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-14`): wrong line, 9448 good lines; first bad: {"line": 0, "got": "m 5597 6d226afef10b4fe9", "want": "m 5597 f7d177d7eb6cf5cc", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-14`): wrong line, 9422 good lines; first bad: {"line": 0, "got": "m 8974 ef689643fbab34b4", "want": "m 8974 2f7be4eb58c32450", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-15`): wrong line, 9383 good lines; first bad: {"line": 0, "got": "m 5597 6d226afef10b4fe9", "want": "m 5597 f7d177d7eb6cf5cc", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-15`): wrong line, 9379 good lines; first bad: {"line": 0, "got": "m 8974 ef689643fbab34b4", "want": "m 8974 2f7be4eb58c32450", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-16`): wrong line, 10776 good lines; first bad: {"line": 0, "got": "m 4334 8daf6b5fd166a936", "want": "m 4334 7a58179538b7c60e", "stream": "m"}
- `criu`: **in_handler** `snap-3/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-16`): wrong line, 10482 good lines; first bad: {"line": 0, "got": "m 5867 2519090c352bdf5a", "want": "m 5867 ec2a428f2fa3ee4c", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-17`): wrong line, 9414 good lines; first bad: {"line": 0, "got": "m 5597 6d226afef10b4fe9", "want": "m 5597 f7d177d7eb6cf5cc", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-17`): wrong line, 9411 good lines; first bad: {"line": 0, "got": "m 8974 ef689643fbab34b4", "want": "m 8974 2f7be4eb58c32450", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-18`): wrong line, 9419 good lines; first bad: {"line": 0, "got": "m 5597 6d226afef10b4fe9", "want": "m 5597 f7d177d7eb6cf5cc", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-18`): wrong line, 9374 good lines; first bad: {"line": 0, "got": "m 8974 ef689643fbab34b4", "want": "m 8974 2f7be4eb58c32450", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-1`): wrong line, 10238 good lines; first bad: {"line": 0, "got": "m 4334 8daf6b5fd166a936", "want": "m 4334 7a58179538b7c60e", "stream": "m"}
- `criu`: **in_handler** `snap-3/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-1`): wrong line, 10239 good lines; first bad: {"line": 0, "got": "m 5867 2519090c352bdf5a", "want": "m 5867 ec2a428f2fa3ee4c", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-2`): wrong line, 9487 good lines; first bad: {"line": 0, "got": "m 5597 6d226afef10b4fe9", "want": "m 5597 f7d177d7eb6cf5cc", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-2`): wrong line, 9469 good lines; first bad: {"line": 0, "got": "m 8974 ef689643fbab34b4", "want": "m 8974 2f7be4eb58c32450", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-3`): wrong line, 10299 good lines; first bad: {"line": 0, "got": "m 4334 8daf6b5fd166a936", "want": "m 4334 7a58179538b7c60e", "stream": "m"}
- `criu`: **in_handler** `snap-3/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-3`): wrong line, 10514 good lines; first bad: {"line": 0, "got": "m 5867 2519090c352bdf5a", "want": "m 5867 ec2a428f2fa3ee4c", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-4`): wrong line, 8731 good lines; first bad: {"line": 0, "got": "m 4334 8daf6b5fd166a936", "want": "m 4334 7a58179538b7c60e", "stream": "m"}
- `criu`: **in_handler** `snap-3/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-4`): wrong line, 8947 good lines; first bad: {"line": 0, "got": "m 5867 2519090c352bdf5a", "want": "m 5867 ec2a428f2fa3ee4c", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-7`): wrong line, 10694 good lines; first bad: {"line": 0, "got": "m 4334 8daf6b5fd166a936", "want": "m 4334 7a58179538b7c60e", "stream": "m"}
- `criu`: **in_handler** `snap-3/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-7`): wrong line, 10755 good lines; first bad: {"line": 0, "got": "m 5867 2519090c352bdf5a", "want": "m 5867 ec2a428f2fa3ee4c", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-8`): wrong line, 8217 good lines; first bad: {"line": 0, "got": "m 5597 6d226afef10b4fe9", "want": "m 5597 f7d177d7eb6cf5cc", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-8`): wrong line, 8205 good lines; first bad: {"line": 0, "got": "m 8974 ef689643fbab34b4", "want": "m 8974 2f7be4eb58c32450", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-8`): wrong line, 8204 good lines; first bad: {"line": 0, "got": "m 4334 8daf6b5fd166a936", "want": "m 4334 7a58179538b7c60e", "stream": "m"}
- `criu`: **in_handler** `snap-3/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-8`): wrong line, 8210 good lines; first bad: {"line": 0, "got": "m 5867 2519090c352bdf5a", "want": "m 5867 ec2a428f2fa3ee4c", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-9`): wrong line, 8846 good lines; first bad: {"line": 0, "got": "m 4334 8daf6b5fd166a936", "want": "m 4334 7a58179538b7c60e", "stream": "m"}
- `criu`: **in_handler** `snap-3/in_handler/1`, from INTEL(R) XEON(R) PLATINUM 8573C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-9`): wrong line, 8839 good lines; first bad: {"line": 0, "got": "m 5867 2519090c352bdf5a", "want": "m 5867 ec2a428f2fa3ee4c", "stream": "m"}

## How the other tools failed (most common last words)

- criu: 2 x ('dead', ('traps: in_handler[1560361] trap invalid opcode ip:5561d755b5e9 sp:7ffef7eba4a8 error:0 in in_handler[15e9,5561',), 'None', '')
- criu: 2 x ('dead', ('traps: in_handler[1560361] trap invalid opcode ip:5561d755b4c0 sp:7ffef7ebaae8 error:0 in in_handler[14c0,5561',), 'None', '')
- criu: 2 x ('dead', ('traps: in_handler[1566678] trap invalid opcode ip:5633f41804c0 sp:7ffda343f7e8 error:0 in in_handler[14c0,5633',), 'None', '')
- criu: 2 x ('dead', ('traps: in_handler[1566678] trap invalid opcode ip:5633f41805e9 sp:7ffda343f1a8 error:0 in in_handler[15e9,5633',), 'None', '')
- criu: 2 x ('dead', ('traps: in_handler[1566466] trap invalid opcode ip:563d4b3555e9 sp:7ffee208d2e8 error:0 in in_handler[15e9,563d',), 'None', '')
- criu: 2 x ('dead', ('traps: in_handler[1566466] trap invalid opcode ip:563d4b3554c0 sp:7ffee208daa8 error:0 in in_handler[14c0,563d',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 17683 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 18930 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 17638 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 18964 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 17605 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 18886 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 17731 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 18939 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 17658 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18846 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 17666 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18824 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 17614 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18832 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 17716 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18910 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9381 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8189 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9421 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9380 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9448 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9383 | 15.01 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 32231 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9414 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9419 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30583 | 15.01 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9487 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 32157 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 26336 | 15.01 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31609 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8217 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26189 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25349 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23263 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25882 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26790 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25765 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26677 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31627 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26312 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26439 | 15.01 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29837 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26285 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30951 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 25212 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31162 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23433 | 15.0 |  |
| in_handler | snap-11 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25194 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27850 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24123 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27935 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27841 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27893 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27967 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 32220 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27985 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27977 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30754 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27853 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31017 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 26199 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31492 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24306 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26122 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25983 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23271 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25409 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26376 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25164 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26774 | 15.01 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31427 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 24677 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25035 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29405 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25831 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30292 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 25020 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31343 | 15.0 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23484 | 15.01 |  |
| in_handler | snap-11 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25303 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27925 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24207 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27914 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 28053 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27854 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27944 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 32391 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27976 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27867 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30355 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27921 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30990 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 26071 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31567 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24254 | 15.01 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26182 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25482 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23212 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26795 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25904 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25446 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25142 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31192 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26130 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26071 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29631 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27288 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30231 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 25878 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31166 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23429 | 15.0 |  |
| in_handler | snap-12 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25277 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9397 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8181 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9371 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9407 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9422 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9379 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 32339 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9411 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9374 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30483 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9469 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30875 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 26507 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31453 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8205 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26213 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25712 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23256 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25494 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27449 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26085 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25091 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31359 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26828 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25640 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30039 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25804 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29887 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 25329 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31104 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23398 | 15.0 |  |
| in_handler | snap-12 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25239 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27980 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8191 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27884 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 28071 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 28015 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27881 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10776 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27961 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27885 | 15.01 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10238 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27933 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10299 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 8731 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10694 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8204 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8846 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26194 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23220 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26748 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25910 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26252 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25839 | 15.01 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31302 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26333 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26385 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29597 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25752 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29833 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 25566 | 15.01 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30830 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23436 | 15.0 |  |
| in_handler | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25210 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27936 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24147 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27968 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 28044 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27937 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27945 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 30765 | 15.01 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27951 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 28031 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 30337 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27998 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 30455 | 15.01 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 26063 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 31456 | 15.01 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24264 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 26171 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25112 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23260 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25891 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25221 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26243 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26163 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31277 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26395 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26111 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29919 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25531 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30081 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 25299 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31171 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23377 | 15.0 |  |
| in_handler | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25331 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27924 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24117 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27951 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27826 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27955 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27998 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 31943 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27953 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27816 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 30827 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 28008 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 32106 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 26190 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | identical | 31867 | 15.01 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24321 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | identical | 26123 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26491 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23208 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25720 | 15.01 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25838 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26058 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26873 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30801 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26471 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26404 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30066 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27564 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29880 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 25412 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31216 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23416 | 15.0 |  |
| in_handler | snap-3 0 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25284 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27889 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8205 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 28003 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27828 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27911 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 28036 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10482 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 28020 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27826 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10239 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | control | identical | 27882 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10514 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 8947 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | control | different | 10755 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8210 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | control | different | 8839 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 24957 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23250 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25692 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26354 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25165 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26042 | 15.01 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30794 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25307 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26258 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29955 | 15.01 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25868 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30568 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 25145 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30670 | 15.0 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23493 | 15.01 |  |
| in_handler | snap-3 1 | INTEL(R) XEON(R) PLATINUM 8573C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25263 | 15.0 |  |

</details>

## Not captured, not woken


Machines: Intel(R) Xeon(R) 6975P-C (AVX-512) x8; Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz (AVX-512) x2; AMD EPYC 9V45 96-Core Processor (AVX-512) x5; AMD EPYC 9V74 80-Core Processor (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x2
