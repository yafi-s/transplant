Tool: 18f6a0c, src/ as in main at 18f6a0c. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|
| torch_tf | 18 | 0 / 0 of 144 | - | - | - |
| in_handler (constructed) | 18 | 1 / 17 of 18 | **0**/18, 18 dead | **18**/18 | **114**/306, 176 different, 16 dead |

## Totals

| | criu | transplant | control |
|---|---|---|---|
| All real programs | - | - | - |
| Only snapshots whose control was identical | - | - | |
| Only snapshots with a thread at or near AVX-512 | - | - | |
| Constructed programs | 0/18 (0-18 %) | 18/18 (82-100 %) | 114/306 (32-43 %) |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| in_handler | 18740, 18852 | - | 0 | - | - | 3 | 0 | 18/18 | 0 | - |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|

## Between machines that both have AVX-512

| Program | From | To | criu | transplant |
|---|---|---|---|---|
| in_handler | AMD | AMD | **63**/63 | **63**/63 |
| in_handler | AMD | Intel | **10**/90, 80 different | **90**/90 |
| in_handler | Intel | AMD | **7**/63, 56 different | **63**/63 |
| in_handler | Intel | Intel | **34**/90, 40 different, 16 dead | **90**/90 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| in_handler | AMD | Intel | 90 | **0** (0 to 0) | **0** (0 to 0) | **7** (5 to 7) | **0.964** (0.888 to 1.08) | 0 |
| in_handler | Intel | AMD | 63 | **0** (0 to 0) | **0** (0 to 0) | **6** (5 to 7) | **0.97** (0.948 to 1.01) | 0 |
| in_handler | Intel | AMD, no AVX-512 | 9 | **0** (0 to 0) | **0** (0 to 0) | **8** (8 to 9) | - | 0 |

## Failures of transplant (first and second wakes): none



## Failures of the control with the software model outside the program (`transplant+trap`): none



## Failures of the software-only control (`transplant+soft`), which is not the normal mode: none



## Failures of plain CRIU between machines that both have AVX-512: 192

- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-10`): wrong line, 8202 good lines; first bad: {"line": 0, "got": "m 3612 0b8a9ce313cebfe2", "want": "m 3612 4d82d3f3ea6b5df1", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-10`): wrong line, 8217 good lines; first bad: {"line": 0, "got": "m 12235 256a0a622641621c", "want": "m 12235 63499bafd670a864", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-10`): wrong line, 8187 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-10`): wrong line, 8205 good lines; first bad: {"line": 0, "got": "m 9282 4126cb4d7b50e92f", "want": "m 9282 55bf204d5718dd6a", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-10`): wrong line, 8222 good lines; first bad: {"line": 0, "got": "m 13792 33701bbb8d449b15", "want": "m 13792 a3d2e19eb7d09dae", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-10`): wrong line, 8217 good lines; first bad: {"line": 0, "got": "m 6334 6e5700e1fc686db1", "want": "m 6334 7cb6ab377fe0f6f4", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-10`): wrong line, 8216 good lines; first bad: {"line": 0, "got": "m 6960 763581526bd7546e", "want": "m 6960 c0be579ff4f33d8b", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-10`): wrong line, 8204 good lines; first bad: {"line": 0, "got": "m 9283 18bf5cf778636dbc", "want": "m 9283 a13c224fce75cf19", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-10`): wrong line, 8213 good lines; first bad: {"line": 0, "got": "m 2796 89ed283c09048be9", "want": "m 2796 3af1145a60540e6e", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-10`): wrong line, 8206 good lines; first bad: {"line": 0, "got": "m 5484 9a75758400865103", "want": "m 5484 4ca8ace0787e7f5a", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-10`): wrong line, 8216 good lines; first bad: {"line": 0, "got": "m 6422 88c0ceb75b0d4db5", "want": "m 6422 a110ee49e082283a", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-10`): wrong line, 8209 good lines; first bad: {"line": 0, "got": "m 6433 b6ee1396b711d3b6", "want": "m 6433 8a4d6281ba3c19bb", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-10`): wrong line, 8208 good lines; first bad: {"line": 0, "got": "m 8615 5f1120ecf9bd97f0", "want": "m 8615 ed11a30a92dee82a", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-10`): wrong line, 8213 good lines; first bad: {"line": 0, "got": "m 4712 74243895b83c40b4", "want": "m 4712 623fed8520cf2f44", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-10`): wrong line, 8188 good lines; first bad: {"line": 0, "got": "m 7153 105c07fcc0f7e70b", "want": "m 7153 f679f4f1c9a038ff", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-10`): wrong line, 8215 good lines; first bad: {"line": 0, "got": "m 11648 d3bbb77d220ca687", "want": "m 11648 db13a6ef1c0a57c4", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-11`): wrong line, 6891 good lines; first bad: {"line": 0, "got": "m 3612 0b8a9ce313cebfe2", "want": "m 3612 4d82d3f3ea6b5df1", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-11`): wrong line, 6867 good lines; first bad: {"line": 0, "got": "m 12235 256a0a622641621c", "want": "m 12235 63499bafd670a864", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-11`): wrong line, 6941 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-11`): wrong line, 6920 good lines; first bad: {"line": 0, "got": "m 9282 4126cb4d7b50e92f", "want": "m 9282 55bf204d5718dd6a", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-11`): wrong line, 6941 good lines; first bad: {"line": 0, "got": "m 13792 33701bbb8d449b15", "want": "m 13792 a3d2e19eb7d09dae", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-11`): wrong line, 6877 good lines; first bad: {"line": 0, "got": "m 6334 6e5700e1fc686db1", "want": "m 6334 7cb6ab377fe0f6f4", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-11`): wrong line, 6885 good lines; first bad: {"line": 0, "got": "m 6960 763581526bd7546e", "want": "m 6960 c0be579ff4f33d8b", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-11`): wrong line, 6900 good lines; first bad: {"line": 0, "got": "m 9283 18bf5cf778636dbc", "want": "m 9283 a13c224fce75cf19", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-11`): wrong line, 6853 good lines; first bad: {"line": 0, "got": "m 2796 89ed283c09048be9", "want": "m 2796 3af1145a60540e6e", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-11`): wrong line, 6859 good lines; first bad: {"line": 0, "got": "m 5484 9a75758400865103", "want": "m 5484 4ca8ace0787e7f5a", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-11`): wrong line, 6928 good lines; first bad: {"line": 0, "got": "m 6422 88c0ceb75b0d4db5", "want": "m 6422 a110ee49e082283a", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-11`): wrong line, 7027 good lines; first bad: {"line": 0, "got": "m 6433 b6ee1396b711d3b6", "want": "m 6433 8a4d6281ba3c19bb", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-11`): wrong line, 7057 good lines; first bad: {"line": 0, "got": "m 8615 5f1120ecf9bd97f0", "want": "m 8615 ed11a30a92dee82a", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-11`): wrong line, 6889 good lines; first bad: {"line": 0, "got": "m 4712 74243895b83c40b4", "want": "m 4712 623fed8520cf2f44", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-11`): wrong line, 6838 good lines; first bad: {"line": 0, "got": "m 7153 105c07fcc0f7e70b", "want": "m 7153 f679f4f1c9a038ff", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-11`): wrong line, 6867 good lines; first bad: {"line": 0, "got": "m 11648 d3bbb77d220ca687", "want": "m 11648 db13a6ef1c0a57c4", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): wrong line, 8031 good lines; first bad: {"line": 0, "got": "m 3612 0b8a9ce313cebfe2", "want": "m 3612 4d82d3f3ea6b5df1", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): wrong line, 7997 good lines; first bad: {"line": 0, "got": "m 12235 256a0a622641621c", "want": "m 12235 63499bafd670a864", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): dead after 0.0 s, 0 good lines; first bad: null
- `criu`: **in_handler** `snap-11/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): dead after 0.0 s, 0 good lines; first bad: null
- `criu`: **in_handler** `snap-11/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): dead after 0.0 s, 0 good lines; first bad: null
- `criu`: **in_handler** `snap-12/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): dead after 0.0 s, 0 good lines; first bad: null
- `criu`: **in_handler** `snap-12/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): dead after 0.0 s, 0 good lines; first bad: null
- `criu`: **in_handler** `snap-12/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): dead after 0.0 s, 0 good lines; first bad: null
- `criu`: **in_handler** `snap-2/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): wrong line, 8402 good lines; first bad: {"line": 0, "got": "m 2796 89ed283c09048be9", "want": "m 2796 3af1145a60540e6e", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): wrong line, 8452 good lines; first bad: {"line": 0, "got": "m 5484 9a75758400865103", "want": "m 5484 4ca8ace0787e7f5a", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): wrong line, 8415 good lines; first bad: {"line": 0, "got": "m 6422 88c0ceb75b0d4db5", "want": "m 6422 a110ee49e082283a", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): dead after 0.0 s, 0 good lines; first bad: null
- `criu`: **in_handler** `snap-4/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): dead after 0.0 s, 0 good lines; first bad: null
- `criu`: **in_handler** `snap-6/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): wrong line, 7996 good lines; first bad: {"line": 0, "got": "m 4712 74243895b83c40b4", "want": "m 4712 623fed8520cf2f44", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): wrong line, 7947 good lines; first bad: {"line": 0, "got": "m 7153 105c07fcc0f7e70b", "want": "m 7153 f679f4f1c9a038ff", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-12`): wrong line, 8015 good lines; first bad: {"line": 0, "got": "m 11648 d3bbb77d220ca687", "want": "m 11648 db13a6ef1c0a57c4", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-13`): wrong line, 9430 good lines; first bad: {"line": 0, "got": "m 3612 0b8a9ce313cebfe2", "want": "m 3612 4d82d3f3ea6b5df1", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-13`): wrong line, 9401 good lines; first bad: {"line": 0, "got": "m 12235 256a0a622641621c", "want": "m 12235 63499bafd670a864", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-13`): wrong line, 9375 good lines; first bad: {"line": 0, "got": "m 2796 89ed283c09048be9", "want": "m 2796 3af1145a60540e6e", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-13`): wrong line, 9394 good lines; first bad: {"line": 0, "got": "m 5484 9a75758400865103", "want": "m 5484 4ca8ace0787e7f5a", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-13`): wrong line, 9398 good lines; first bad: {"line": 0, "got": "m 6422 88c0ceb75b0d4db5", "want": "m 6422 a110ee49e082283a", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-13`): wrong line, 9365 good lines; first bad: {"line": 0, "got": "m 4712 74243895b83c40b4", "want": "m 4712 623fed8520cf2f44", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-13`): wrong line, 9396 good lines; first bad: {"line": 0, "got": "m 7153 105c07fcc0f7e70b", "want": "m 7153 f679f4f1c9a038ff", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-13`): wrong line, 9401 good lines; first bad: {"line": 0, "got": "m 11648 d3bbb77d220ca687", "want": "m 11648 db13a6ef1c0a57c4", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-14`): wrong line, 9378 good lines; first bad: {"line": 0, "got": "m 3612 0b8a9ce313cebfe2", "want": "m 3612 4d82d3f3ea6b5df1", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-14`): wrong line, 9382 good lines; first bad: {"line": 0, "got": "m 12235 256a0a622641621c", "want": "m 12235 63499bafd670a864", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-14`): wrong line, 9350 good lines; first bad: {"line": 0, "got": "m 2796 89ed283c09048be9", "want": "m 2796 3af1145a60540e6e", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-14`): wrong line, 9337 good lines; first bad: {"line": 0, "got": "m 5484 9a75758400865103", "want": "m 5484 4ca8ace0787e7f5a", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-14`): wrong line, 9350 good lines; first bad: {"line": 0, "got": "m 6422 88c0ceb75b0d4db5", "want": "m 6422 a110ee49e082283a", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-14`): wrong line, 9392 good lines; first bad: {"line": 0, "got": "m 4712 74243895b83c40b4", "want": "m 4712 623fed8520cf2f44", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-14`): wrong line, 9380 good lines; first bad: {"line": 0, "got": "m 7153 105c07fcc0f7e70b", "want": "m 7153 f679f4f1c9a038ff", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-14`): wrong line, 9385 good lines; first bad: {"line": 0, "got": "m 11648 d3bbb77d220ca687", "want": "m 11648 db13a6ef1c0a57c4", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-15`): wrong line, 8896 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-15`): wrong line, 8875 good lines; first bad: {"line": 0, "got": "m 9282 4126cb4d7b50e92f", "want": "m 9282 55bf204d5718dd6a", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-15`): wrong line, 8853 good lines; first bad: {"line": 0, "got": "m 13792 33701bbb8d449b15", "want": "m 13792 a3d2e19eb7d09dae", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-15`): wrong line, 8842 good lines; first bad: {"line": 0, "got": "m 6334 6e5700e1fc686db1", "want": "m 6334 7cb6ab377fe0f6f4", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-15`): wrong line, 8848 good lines; first bad: {"line": 0, "got": "m 6960 763581526bd7546e", "want": "m 6960 c0be579ff4f33d8b", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-15`): wrong line, 8837 good lines; first bad: {"line": 0, "got": "m 9283 18bf5cf778636dbc", "want": "m 9283 a13c224fce75cf19", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-15`): wrong line, 8869 good lines; first bad: {"line": 0, "got": "m 6433 b6ee1396b711d3b6", "want": "m 6433 8a4d6281ba3c19bb", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-15`): wrong line, 8870 good lines; first bad: {"line": 0, "got": "m 8615 5f1120ecf9bd97f0", "want": "m 8615 ed11a30a92dee82a", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-16`): wrong line, 10293 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-16`): wrong line, 10296 good lines; first bad: {"line": 0, "got": "m 9282 4126cb4d7b50e92f", "want": "m 9282 55bf204d5718dd6a", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-16`): wrong line, 10188 good lines; first bad: {"line": 0, "got": "m 13792 33701bbb8d449b15", "want": "m 13792 a3d2e19eb7d09dae", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-16`): wrong line, 10251 good lines; first bad: {"line": 0, "got": "m 6334 6e5700e1fc686db1", "want": "m 6334 7cb6ab377fe0f6f4", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-16`): wrong line, 10258 good lines; first bad: {"line": 0, "got": "m 6960 763581526bd7546e", "want": "m 6960 c0be579ff4f33d8b", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-16`): wrong line, 10253 good lines; first bad: {"line": 0, "got": "m 9283 18bf5cf778636dbc", "want": "m 9283 a13c224fce75cf19", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-16`): wrong line, 10444 good lines; first bad: {"line": 0, "got": "m 6433 b6ee1396b711d3b6", "want": "m 6433 8a4d6281ba3c19bb", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-16`): wrong line, 10679 good lines; first bad: {"line": 0, "got": "m 8615 5f1120ecf9bd97f0", "want": "m 8615 ed11a30a92dee82a", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 6896 good lines; first bad: {"line": 0, "got": "m 3612 0b8a9ce313cebfe2", "want": "m 3612 4d82d3f3ea6b5df1", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 6898 good lines; first bad: {"line": 0, "got": "m 12235 256a0a622641621c", "want": "m 12235 63499bafd670a864", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 6880 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 6826 good lines; first bad: {"line": 0, "got": "m 9282 4126cb4d7b50e92f", "want": "m 9282 55bf204d5718dd6a", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 6907 good lines; first bad: {"line": 0, "got": "m 13792 33701bbb8d449b15", "want": "m 13792 a3d2e19eb7d09dae", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 6894 good lines; first bad: {"line": 0, "got": "m 6334 6e5700e1fc686db1", "want": "m 6334 7cb6ab377fe0f6f4", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 6908 good lines; first bad: {"line": 0, "got": "m 6960 763581526bd7546e", "want": "m 6960 c0be579ff4f33d8b", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 6881 good lines; first bad: {"line": 0, "got": "m 9283 18bf5cf778636dbc", "want": "m 9283 a13c224fce75cf19", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 6954 good lines; first bad: {"line": 0, "got": "m 2796 89ed283c09048be9", "want": "m 2796 3af1145a60540e6e", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 6911 good lines; first bad: {"line": 0, "got": "m 5484 9a75758400865103", "want": "m 5484 4ca8ace0787e7f5a", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 6818 good lines; first bad: {"line": 0, "got": "m 6422 88c0ceb75b0d4db5", "want": "m 6422 a110ee49e082283a", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 7027 good lines; first bad: {"line": 0, "got": "m 6433 b6ee1396b711d3b6", "want": "m 6433 8a4d6281ba3c19bb", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 7027 good lines; first bad: {"line": 0, "got": "m 8615 5f1120ecf9bd97f0", "want": "m 8615 ed11a30a92dee82a", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 6906 good lines; first bad: {"line": 0, "got": "m 4712 74243895b83c40b4", "want": "m 4712 623fed8520cf2f44", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 6801 good lines; first bad: {"line": 0, "got": "m 7153 105c07fcc0f7e70b", "want": "m 7153 f679f4f1c9a038ff", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-17`): wrong line, 6844 good lines; first bad: {"line": 0, "got": "m 11648 d3bbb77d220ca687", "want": "m 11648 db13a6ef1c0a57c4", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): wrong line, 8291 good lines; first bad: {"line": 0, "got": "m 3612 0b8a9ce313cebfe2", "want": "m 3612 4d82d3f3ea6b5df1", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): wrong line, 8336 good lines; first bad: {"line": 0, "got": "m 12235 256a0a622641621c", "want": "m 12235 63499bafd670a864", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): dead after 0.0 s, 0 good lines; first bad: null
- `criu`: **in_handler** `snap-11/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): dead after 0.0 s, 0 good lines; first bad: null
- `criu`: **in_handler** `snap-11/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): dead after 0.0 s, 0 good lines; first bad: null
- `criu`: **in_handler** `snap-12/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): dead after 0.0 s, 0 good lines; first bad: null
- `criu`: **in_handler** `snap-12/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): dead after 0.0 s, 0 good lines; first bad: null
- `criu`: **in_handler** `snap-12/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): dead after 0.0 s, 0 good lines; first bad: null
- `criu`: **in_handler** `snap-2/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): wrong line, 8426 good lines; first bad: {"line": 0, "got": "m 2796 89ed283c09048be9", "want": "m 2796 3af1145a60540e6e", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): wrong line, 8409 good lines; first bad: {"line": 0, "got": "m 5484 9a75758400865103", "want": "m 5484 4ca8ace0787e7f5a", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): wrong line, 8423 good lines; first bad: {"line": 0, "got": "m 6422 88c0ceb75b0d4db5", "want": "m 6422 a110ee49e082283a", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): dead after 0.0 s, 0 good lines; first bad: null
- `criu`: **in_handler** `snap-4/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): dead after 0.0 s, 0 good lines; first bad: null
- `criu`: **in_handler** `snap-6/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): wrong line, 8355 good lines; first bad: {"line": 0, "got": "m 4712 74243895b83c40b4", "want": "m 4712 623fed8520cf2f44", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): wrong line, 8397 good lines; first bad: {"line": 0, "got": "m 7153 105c07fcc0f7e70b", "want": "m 7153 f679f4f1c9a038ff", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on INTEL(R) XEON(R) PLATINUM 8573C with AVX-512 (`res-ctl-18`): wrong line, 8331 good lines; first bad: {"line": 0, "got": "m 11648 d3bbb77d220ca687", "want": "m 11648 db13a6ef1c0a57c4", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-1`): wrong line, 8849 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-1`): wrong line, 8816 good lines; first bad: {"line": 0, "got": "m 9282 4126cb4d7b50e92f", "want": "m 9282 55bf204d5718dd6a", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-1`): wrong line, 8826 good lines; first bad: {"line": 0, "got": "m 13792 33701bbb8d449b15", "want": "m 13792 a3d2e19eb7d09dae", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-1`): wrong line, 8843 good lines; first bad: {"line": 0, "got": "m 6334 6e5700e1fc686db1", "want": "m 6334 7cb6ab377fe0f6f4", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-1`): wrong line, 8828 good lines; first bad: {"line": 0, "got": "m 6960 763581526bd7546e", "want": "m 6960 c0be579ff4f33d8b", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-1`): wrong line, 8793 good lines; first bad: {"line": 0, "got": "m 9283 18bf5cf778636dbc", "want": "m 9283 a13c224fce75cf19", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-1`): wrong line, 8837 good lines; first bad: {"line": 0, "got": "m 6433 b6ee1396b711d3b6", "want": "m 6433 8a4d6281ba3c19bb", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-1`): wrong line, 8855 good lines; first bad: {"line": 0, "got": "m 8615 5f1120ecf9bd97f0", "want": "m 8615 ed11a30a92dee82a", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-2`): wrong line, 8227 good lines; first bad: {"line": 0, "got": "m 3612 0b8a9ce313cebfe2", "want": "m 3612 4d82d3f3ea6b5df1", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-2`): wrong line, 8182 good lines; first bad: {"line": 0, "got": "m 12235 256a0a622641621c", "want": "m 12235 63499bafd670a864", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-2`): wrong line, 8214 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-2`): wrong line, 8220 good lines; first bad: {"line": 0, "got": "m 9282 4126cb4d7b50e92f", "want": "m 9282 55bf204d5718dd6a", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-2`): wrong line, 8206 good lines; first bad: {"line": 0, "got": "m 13792 33701bbb8d449b15", "want": "m 13792 a3d2e19eb7d09dae", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-2`): wrong line, 8212 good lines; first bad: {"line": 0, "got": "m 6334 6e5700e1fc686db1", "want": "m 6334 7cb6ab377fe0f6f4", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-2`): wrong line, 8196 good lines; first bad: {"line": 0, "got": "m 6960 763581526bd7546e", "want": "m 6960 c0be579ff4f33d8b", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-2`): wrong line, 8190 good lines; first bad: {"line": 0, "got": "m 9283 18bf5cf778636dbc", "want": "m 9283 a13c224fce75cf19", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-2`): wrong line, 8227 good lines; first bad: {"line": 0, "got": "m 2796 89ed283c09048be9", "want": "m 2796 3af1145a60540e6e", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-2`): wrong line, 8205 good lines; first bad: {"line": 0, "got": "m 5484 9a75758400865103", "want": "m 5484 4ca8ace0787e7f5a", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-2`): wrong line, 8206 good lines; first bad: {"line": 0, "got": "m 6422 88c0ceb75b0d4db5", "want": "m 6422 a110ee49e082283a", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-2`): wrong line, 8203 good lines; first bad: {"line": 0, "got": "m 6433 b6ee1396b711d3b6", "want": "m 6433 8a4d6281ba3c19bb", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-2`): wrong line, 8191 good lines; first bad: {"line": 0, "got": "m 8615 5f1120ecf9bd97f0", "want": "m 8615 ed11a30a92dee82a", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-2`): wrong line, 8214 good lines; first bad: {"line": 0, "got": "m 4712 74243895b83c40b4", "want": "m 4712 623fed8520cf2f44", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-2`): wrong line, 8201 good lines; first bad: {"line": 0, "got": "m 7153 105c07fcc0f7e70b", "want": "m 7153 f679f4f1c9a038ff", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-2`): wrong line, 8212 good lines; first bad: {"line": 0, "got": "m 11648 d3bbb77d220ca687", "want": "m 11648 db13a6ef1c0a57c4", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-3`): wrong line, 10689 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-3`): wrong line, 10572 good lines; first bad: {"line": 0, "got": "m 9282 4126cb4d7b50e92f", "want": "m 9282 55bf204d5718dd6a", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-3`): wrong line, 10357 good lines; first bad: {"line": 0, "got": "m 13792 33701bbb8d449b15", "want": "m 13792 a3d2e19eb7d09dae", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-3`): wrong line, 10420 good lines; first bad: {"line": 0, "got": "m 6334 6e5700e1fc686db1", "want": "m 6334 7cb6ab377fe0f6f4", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-3`): wrong line, 10533 good lines; first bad: {"line": 0, "got": "m 6960 763581526bd7546e", "want": "m 6960 c0be579ff4f33d8b", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-3`): wrong line, 10603 good lines; first bad: {"line": 0, "got": "m 9283 18bf5cf778636dbc", "want": "m 9283 a13c224fce75cf19", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-3`): wrong line, 10650 good lines; first bad: {"line": 0, "got": "m 6433 b6ee1396b711d3b6", "want": "m 6433 8a4d6281ba3c19bb", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-3`): wrong line, 10468 good lines; first bad: {"line": 0, "got": "m 8615 5f1120ecf9bd97f0", "want": "m 8615 ed11a30a92dee82a", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-5`): wrong line, 10357 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-5`): wrong line, 10338 good lines; first bad: {"line": 0, "got": "m 9282 4126cb4d7b50e92f", "want": "m 9282 55bf204d5718dd6a", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-5`): wrong line, 10260 good lines; first bad: {"line": 0, "got": "m 13792 33701bbb8d449b15", "want": "m 13792 a3d2e19eb7d09dae", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-5`): wrong line, 10532 good lines; first bad: {"line": 0, "got": "m 6334 6e5700e1fc686db1", "want": "m 6334 7cb6ab377fe0f6f4", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-5`): wrong line, 10488 good lines; first bad: {"line": 0, "got": "m 6960 763581526bd7546e", "want": "m 6960 c0be579ff4f33d8b", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-5`): wrong line, 10344 good lines; first bad: {"line": 0, "got": "m 9283 18bf5cf778636dbc", "want": "m 9283 a13c224fce75cf19", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-5`): wrong line, 10454 good lines; first bad: {"line": 0, "got": "m 6433 b6ee1396b711d3b6", "want": "m 6433 8a4d6281ba3c19bb", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V45 96-Core Processor with AVX-512 (`res-ctl-5`): wrong line, 10403 good lines; first bad: {"line": 0, "got": "m 8615 5f1120ecf9bd97f0", "want": "m 8615 ed11a30a92dee82a", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-6`): wrong line, 8213 good lines; first bad: {"line": 0, "got": "m 3612 0b8a9ce313cebfe2", "want": "m 3612 4d82d3f3ea6b5df1", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-6`): wrong line, 8196 good lines; first bad: {"line": 0, "got": "m 12235 256a0a622641621c", "want": "m 12235 63499bafd670a864", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-6`): wrong line, 8221 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-6`): wrong line, 8213 good lines; first bad: {"line": 0, "got": "m 9282 4126cb4d7b50e92f", "want": "m 9282 55bf204d5718dd6a", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-6`): wrong line, 8218 good lines; first bad: {"line": 0, "got": "m 13792 33701bbb8d449b15", "want": "m 13792 a3d2e19eb7d09dae", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-6`): wrong line, 8189 good lines; first bad: {"line": 0, "got": "m 6334 6e5700e1fc686db1", "want": "m 6334 7cb6ab377fe0f6f4", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-6`): wrong line, 8215 good lines; first bad: {"line": 0, "got": "m 6960 763581526bd7546e", "want": "m 6960 c0be579ff4f33d8b", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-6`): wrong line, 8208 good lines; first bad: {"line": 0, "got": "m 9283 18bf5cf778636dbc", "want": "m 9283 a13c224fce75cf19", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-6`): wrong line, 8183 good lines; first bad: {"line": 0, "got": "m 2796 89ed283c09048be9", "want": "m 2796 3af1145a60540e6e", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-6`): wrong line, 8213 good lines; first bad: {"line": 0, "got": "m 5484 9a75758400865103", "want": "m 5484 4ca8ace0787e7f5a", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-6`): wrong line, 8204 good lines; first bad: {"line": 0, "got": "m 6422 88c0ceb75b0d4db5", "want": "m 6422 a110ee49e082283a", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-6`): wrong line, 8226 good lines; first bad: {"line": 0, "got": "m 6433 b6ee1396b711d3b6", "want": "m 6433 8a4d6281ba3c19bb", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-6`): wrong line, 8213 good lines; first bad: {"line": 0, "got": "m 8615 5f1120ecf9bd97f0", "want": "m 8615 ed11a30a92dee82a", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-6`): wrong line, 8201 good lines; first bad: {"line": 0, "got": "m 4712 74243895b83c40b4", "want": "m 4712 623fed8520cf2f44", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-6`): wrong line, 8209 good lines; first bad: {"line": 0, "got": "m 7153 105c07fcc0f7e70b", "want": "m 7153 f679f4f1c9a038ff", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz with AVX-512 (`res-ctl-6`): wrong line, 8208 good lines; first bad: {"line": 0, "got": "m 11648 d3bbb77d220ca687", "want": "m 11648 db13a6ef1c0a57c4", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-7`): wrong line, 8884 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-7`): wrong line, 8877 good lines; first bad: {"line": 0, "got": "m 9282 4126cb4d7b50e92f", "want": "m 9282 55bf204d5718dd6a", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-7`): wrong line, 8878 good lines; first bad: {"line": 0, "got": "m 13792 33701bbb8d449b15", "want": "m 13792 a3d2e19eb7d09dae", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-7`): wrong line, 8876 good lines; first bad: {"line": 0, "got": "m 6334 6e5700e1fc686db1", "want": "m 6334 7cb6ab377fe0f6f4", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-7`): wrong line, 8869 good lines; first bad: {"line": 0, "got": "m 6960 763581526bd7546e", "want": "m 6960 c0be579ff4f33d8b", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-7`): wrong line, 8868 good lines; first bad: {"line": 0, "got": "m 9283 18bf5cf778636dbc", "want": "m 9283 a13c224fce75cf19", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-7`): wrong line, 8851 good lines; first bad: {"line": 0, "got": "m 6433 b6ee1396b711d3b6", "want": "m 6433 8a4d6281ba3c19bb", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-7`): wrong line, 8867 good lines; first bad: {"line": 0, "got": "m 8615 5f1120ecf9bd97f0", "want": "m 8615 ed11a30a92dee82a", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/0`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-8`): wrong line, 9411 good lines; first bad: {"line": 0, "got": "m 3612 0b8a9ce313cebfe2", "want": "m 3612 4d82d3f3ea6b5df1", "stream": "m"}
- `criu`: **in_handler** `snap-10/in_handler/2`, from AMD EPYC 9V45 96-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-8`): wrong line, 9419 good lines; first bad: {"line": 0, "got": "m 12235 256a0a622641621c", "want": "m 12235 63499bafd670a864", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-8`): wrong line, 9386 good lines; first bad: {"line": 0, "got": "m 2796 89ed283c09048be9", "want": "m 2796 3af1145a60540e6e", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-8`): wrong line, 9345 good lines; first bad: {"line": 0, "got": "m 5484 9a75758400865103", "want": "m 5484 4ca8ace0787e7f5a", "stream": "m"}
- `criu`: **in_handler** `snap-2/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-8`): wrong line, 9401 good lines; first bad: {"line": 0, "got": "m 6422 88c0ceb75b0d4db5", "want": "m 6422 a110ee49e082283a", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/0`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-8`): wrong line, 9391 good lines; first bad: {"line": 0, "got": "m 4712 74243895b83c40b4", "want": "m 4712 623fed8520cf2f44", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/1`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-8`): wrong line, 9377 good lines; first bad: {"line": 0, "got": "m 7153 105c07fcc0f7e70b", "want": "m 7153 f679f4f1c9a038ff", "stream": "m"}
- `criu`: **in_handler** `snap-6/in_handler/2`, from AMD EPYC 9V74 80-Core Processor, woken on Intel(R) Xeon(R) 6975P-C with AVX-512 (`res-ctl-8`): wrong line, 9365 good lines; first bad: {"line": 0, "got": "m 11648 d3bbb77d220ca687", "want": "m 11648 db13a6ef1c0a57c4", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-9`): wrong line, 8854 good lines; first bad: {"line": 0, "got": "m 4823 5f0b2ad5be566de2", "want": "m 4823 1dd73629631f2ab2", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-9`): wrong line, 8879 good lines; first bad: {"line": 0, "got": "m 9282 4126cb4d7b50e92f", "want": "m 9282 55bf204d5718dd6a", "stream": "m"}
- `criu`: **in_handler** `snap-11/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-9`): wrong line, 8877 good lines; first bad: {"line": 0, "got": "m 13792 33701bbb8d449b15", "want": "m 13792 a3d2e19eb7d09dae", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/0`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-9`): wrong line, 8836 good lines; first bad: {"line": 0, "got": "m 6334 6e5700e1fc686db1", "want": "m 6334 7cb6ab377fe0f6f4", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-9`): wrong line, 8855 good lines; first bad: {"line": 0, "got": "m 6960 763581526bd7546e", "want": "m 6960 c0be579ff4f33d8b", "stream": "m"}
- `criu`: **in_handler** `snap-12/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-9`): wrong line, 8817 good lines; first bad: {"line": 0, "got": "m 9283 18bf5cf778636dbc", "want": "m 9283 a13c224fce75cf19", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/1`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-9`): wrong line, 8853 good lines; first bad: {"line": 0, "got": "m 6433 b6ee1396b711d3b6", "want": "m 6433 8a4d6281ba3c19bb", "stream": "m"}
- `criu`: **in_handler** `snap-4/in_handler/2`, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor with AVX-512 (`res-ctl-9`): wrong line, 8819 good lines; first bad: {"line": 0, "got": "m 8615 5f1120ecf9bd97f0", "want": "m 8615 ed11a30a92dee82a", "stream": "m"}

## How the other tools failed (most common last words)

- criu: 3 x ('dead', ('traps: in_handler[1565724] trap invalid opcode ip:55e1f0eb85e9 sp:7fffdaf92fe8 error:0 in in_handler[15e9,55e1',), 'None', '')
- criu: 3 x ('dead', ('traps: in_handler[1563820] trap invalid opcode ip:5596451b25e9 sp:7fffd1d0f268 error:0 in in_handler[15e9,5596',), 'None', '')
- criu: 3 x ('dead', ('traps: in_handler[1567705] trap invalid opcode ip:56179eddc5e9 sp:7ffef92d6228 error:0 in in_handler[15e9,5617',), 'None', '')
- criu: 2 x ('dead', ('traps: in_handler[1566329] trap invalid opcode ip:56377a81e5e9 sp:7ffc5e68e428 error:0 in in_handler[15e9,5637',), 'None', '')
- criu: 2 x ('dead', ('traps: in_handler[1568975] trap invalid opcode ip:55ca363b25e9 sp:7fffcfbd6f68 error:0 in in_handler[15e9,55ca',), 'None', '')
- criu: 2 x ('dead', ('traps: in_handler[1560657] trap invalid opcode ip:55e70b5415e9 sp:7ffddb1ad068 error:0 in in_handler[15e9,55e7',), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 18919 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 18916 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 18790 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18859 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18784 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18972 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18858 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18866 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18876 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 18809 | 15.01 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 18849 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 18825 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18748 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18752 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 18740 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 18826 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 18855 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | criu | dead | 0 | 0.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 7763 64-Core Processor | transplant | identical | 18878 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8202 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6891 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 8031 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9430 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9378 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26175 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30954 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6896 | 15.01 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 8291 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26167 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8227 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31783 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30801 | 15.01 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8213 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26073 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9411 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26176 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23390 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19689 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 22880 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26750 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26099 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25260 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29842 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19109 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23829 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25323 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23439 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30612 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29569 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23311 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25258 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25283 | 15.0 |  |
| in_handler | snap-10 0 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25160 | 15.01 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24243 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 20204 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 23058 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27935 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27740 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26159 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30407 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 19569 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 23749 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26097 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24163 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31501 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30362 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24229 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26164 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | identical | 27959 | 15.01 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26208 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23232 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19965 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 22256 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26261 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26244 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25322 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29627 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 18525 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 22973 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25337 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23451 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30889 | 15.01 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29407 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23297 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25111 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25800 | 15.0 |  |
| in_handler | snap-10 1 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25380 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8217 | 15.01 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6867 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7997 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9401 | 15.01 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9382 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26162 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30597 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6898 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 8336 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26125 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8182 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31663 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30202 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8196 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26146 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9419 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 25785 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23342 | 15.01 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19719 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 22437 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26695 | 15.01 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25251 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25424 | 15.01 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29821 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 18780 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 22926 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25383 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23432 | 15.01 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30941 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30064 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23245 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25102 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25932 | 15.0 |  |
| in_handler | snap-10 2 | AMD EPYC 9V45 96-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25219 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8187 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6941 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27944 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27874 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8896 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10293 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6880 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | dead | 0 | 0.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8849 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8214 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10689 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10357 | 15.01 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8221 | 15.01 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8884 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27951 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8854 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23452 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19137 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 22282 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25860 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26157 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25348 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29892 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19299 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 22589 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25219 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23526 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31013 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30501 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23265 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25101 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27199 | 15.0 |  |
| in_handler | snap-11 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25367 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8205 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6920 | 15.01 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27910 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27825 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8875 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10296 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6826 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | dead | 0 | 0.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8816 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8220 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10572 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10338 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8213 | 15.01 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8877 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27936 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8879 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23344 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19043 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 20198 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26460 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25995 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25328 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29878 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 18908 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 22259 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25260 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23397 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30058 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30594 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23350 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25198 | 15.0 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 27068 | 15.01 |  |
| in_handler | snap-11 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25337 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8222 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6941 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27930 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27745 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8853 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10188 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6907 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | dead | 0 | 0.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8826 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8206 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10357 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10260 | 15.01 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8218 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8878 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27921 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8877 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23369 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19244 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 21618 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25847 | 15.01 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25800 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25304 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29543 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19054 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23072 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25358 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23433 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29863 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29711 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23327 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25224 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26639 | 15.0 |  |
| in_handler | snap-11 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25406 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8217 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6877 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27849 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27946 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8842 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10251 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6894 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | dead | 0 | 0.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8843 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8212 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10420 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10532 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8189 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8876 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 28052 | 15.01 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8836 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23400 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19337 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23789 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26775 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25603 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25275 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29769 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19278 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23287 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25154 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23481 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30677 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30438 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23312 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25067 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25450 | 15.0 |  |
| in_handler | snap-12 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25377 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8216 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6885 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27877 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27818 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8848 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10258 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6908 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | dead | 0 | 0.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8828 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8196 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10533 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10488 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8215 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8869 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27934 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8855 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23404 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19291 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 24064 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25649 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26633 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25183 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29851 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 18888 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23275 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25250 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23491 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30777 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29932 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23329 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25035 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25252 | 15.0 |  |
| in_handler | snap-12 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25404 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8204 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6900 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | dead | 0 | 0.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27856 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27820 | 15.01 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8837 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10253 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6881 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | dead | 0 | 0.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8793 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8190 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10603 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10344 | 15.01 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8208 | 15.01 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8868 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27945 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8817 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23446 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19176 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 24026 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25783 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25828 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25252 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29915 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19206 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23133 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25310 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23431 | 15.01 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30550 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30280 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23273 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25250 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26298 | 15.0 |  |
| in_handler | snap-12 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25357 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8213 | 15.01 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6853 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 8402 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9375 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9350 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26222 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30581 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6954 | 15.01 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 8426 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26164 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8227 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31399 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30589 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8183 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26182 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9386 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26182 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23440 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19073 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 24128 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25773 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 24690 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25356 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29611 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19138 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23357 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25244 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23482 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30475 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29873 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23304 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25235 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26672 | 15.0 |  |
| in_handler | snap-2 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25424 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8206 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6859 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 8452 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9394 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9337 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26173 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30570 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6911 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 8409 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26016 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8205 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30947 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30737 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8213 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26176 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9345 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26139 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23464 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19286 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23955 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25972 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26400 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25401 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29950 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19381 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23038 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25327 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23358 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30168 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30168 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23315 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25119 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26743 | 15.0 |  |
| in_handler | snap-2 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25370 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8216 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6928 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 8415 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9398 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9350 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26182 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30491 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6818 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 8423 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26084 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8206 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31536 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30971 | 15.01 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8204 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26107 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9401 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26090 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23469 | 15.01 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19360 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23903 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25669 | 15.01 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25595 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25275 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29719 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19168 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23061 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25360 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23488 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30601 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30219 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23366 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25174 | 15.0 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25576 | 15.01 |  |
| in_handler | snap-2 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25203 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24254 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 20530 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 23975 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27805 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27874 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 26186 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 30476 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 20637 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 24835 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 26047 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24258 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 31090 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 31426 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | identical | 24233 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 26071 | 15.01 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27999 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 26148 | 15.01 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23393 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 20020 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23158 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25360 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25873 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25363 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29882 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 20262 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 24448 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25341 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23298 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30110 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30559 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23348 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25184 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25861 | 15.0 |  |
| in_handler | snap-4 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25362 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8209 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7027 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | dead | 0 | 0.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27758 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27879 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8869 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10444 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7027 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | dead | 0 | 0.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8837 | 15.01 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8203 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10650 | 15.01 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10454 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8226 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8851 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27979 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8853 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23397 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19702 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23308 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25740 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25212 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25312 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30811 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 20484 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 24217 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25148 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23430 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30859 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30189 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23235 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25137 | 15.01 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26241 | 15.0 |  |
| in_handler | snap-4 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25408 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8208 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7057 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | dead | 0 | 0.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27889 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27843 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8870 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10679 | 15.01 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7027 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | dead | 0 | 0.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8855 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8191 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10468 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | different | 10403 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8213 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8867 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 27972 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 8819 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23370 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19925 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23900 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25995 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26047 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25229 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31447 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19694 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 24079 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25415 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23485 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30564 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30937 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23262 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25142 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25723 | 15.0 |  |
| in_handler | snap-4 2 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25368 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8213 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6889 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7996 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9365 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9392 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26181 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31699 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6906 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 8355 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26008 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8214 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31161 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30872 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8201 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26127 | 15.01 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9391 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26142 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23342 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19053 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 22405 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25208 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25938 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25299 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31036 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 18744 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23510 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25181 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23495 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30540 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29923 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23362 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25133 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26349 | 15.0 |  |
| in_handler | snap-6 0 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25405 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8188 | 15.01 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6838 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 7947 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9396 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9380 | 15.01 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26179 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31300 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6801 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 8397 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26144 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8201 | 15.01 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31792 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30585 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8209 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26114 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9377 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26228 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23344 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19325 | 15.01 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 22840 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26566 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25746 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25268 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 31596 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19106 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23696 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25273 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23533 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30716 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30037 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23354 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25206 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26057 | 15.0 |  |
| in_handler | snap-6 1 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25305 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8215 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6867 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 8015 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9401 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9385 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26177 | 15.01 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31832 | 15.01 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 6844 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | control | different | 8331 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26176 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8212 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 31443 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | control | identical | 30941 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | control | different | 8208 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26174 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | control | different | 9365 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | control | identical | 26194 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23364 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19188 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 21703 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 26845 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25186 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25298 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30883 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 19068 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | INTEL(R) XEON(R) PLATINUM 8573C | transplant, AVX-512 host | identical | 23302 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25060 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23565 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 30610 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V45 96-Core Processor | transplant, AVX-512 host | identical | 29659 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | transplant, AVX-512 host | identical | 23243 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25167 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 25260 | 15.0 |  |
| in_handler | snap-6 2 | AMD EPYC 9V74 80-Core Processor | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | identical | 25246 | 15.0 |  |

</details>

## Not captured, not woken


Machines: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz (AVX-512) x3; INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x4; Intel(R) Xeon(R) 6975P-C (AVX-512) x3; AMD EPYC 9V74 80-Core Processor (AVX-512) x4; AMD EPYC 9V45 96-Core Processor (AVX-512) x3; AMD EPYC 7763 64-Core Processor (no AVX-512) x1
