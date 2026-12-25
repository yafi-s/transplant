Tool: eff05d3, src/ as in main at 20c38aa. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | criu | transplant | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|---|
| node_json | 2 | 0 / 0 of 14 | - | - | - |
| java | 2 | 0 / 0 of 26 | **0**/2, 2 different | **0**/2, 2 different | **2**/4, 2 different |
| redis | 2 | 0 / 0 of 12 | - | - | - |
| sqlite_cli | 2 | 0 / 1 of 6 | - | - | - |
| gzip | 2 | 0 / 0 of 8 | - | - | - |
| zstd | 2 | 0 / 1 of 12 | - | - | - |
| xz | 2 | 0 / 0 of 12 | - | - | - |
| openssl | 2 | 2 / 0 of 2 | - | - | - |
| x264 | 2 | 1 / 0 of 18 | - | - | - |
| x265 | 2 | 1 / 0 of 24 | - | - | - |
| ffmpeg_av1 | 2 | 0 / 0 of 28 | - | - | - |
| llama | 1 | 0 / 0 of 2 | - | - | - |
| go_hash | 2 | 0 / 0 of 12 | - | - | - |
| regs (constructed) | 2 | 0 / 2 of 2 | - | - | - |
| regs_vex (constructed) | 2 | 0 / 2 of 2 | - | - | - |
| throw (constructed) | 2 | 0 / 1 of 3 | - | - | - |

## Totals

| | criu | transplant | control |
|---|---|---|---|
| All real programs | 0/2 (0-66 %) | 0/2 (0-66 %) | 2/4 (15-85 %) |
| Only snapshots whose control was identical | 0/2 (0-66 %) | 0/2 (0-66 %) | |
| Only snapshots with a thread at or near AVX-512 | - | - | |
| Constructed programs | - | - | - |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| java | 458, 908 | - | 0 | - | - | 52 | 0 | 0/2 | 0 | yes |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| java | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor (no AVX-512) | 2/2 | 98616 |
| java | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 2/2 | 115118 |
| java | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 2/2 | 119761 |

## Between machines that both have AVX-512

| Program | From | To | criu | transplant |
|---|---|---|---|---|
| java | Intel | AMD | **0**/2, 2 different | **0**/2, 2 different |
| java | Intel | Intel | **2**/2 | **2**/2 |

### Keeping the approximations of the CPU before

Speed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.

| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |
|---|---|---|---:|---:|---:|---:|---:|---:|
| java | Intel | AMD | 2 | **161** (161 to 161) | **143** (143 to 143) | **45** (45 to 45) | - | 0 |
| java | Intel | AMD, no AVX-512 | 2 | **161** (161 to 161) | **143** (143 to 143) | **57.5** (56 to 59) | - | 0 |

## Every failure of transplant

- **java** `snap-2/java.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-7`): different after 1.83 s, 1357 good lines; first bad: {"line": 1357, "got": "#", "want": "44636 17e74573b49762a9"}; stats {"traps": 51, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'996\n           1 enter at 0x7f529ab9bc46\n           1 enter at 0x7f529ab9cd9c\n           1 enter at 0x7f529ab9d40d\n           1 enter at 0x7f529ab9d98b\n           1 enter at 0x7f529ab9dbc6\n           1 enter at 0x7f529aba084b\n           1 enter at 0x7f529aba16d5\n           1 enter at 0x7f529aba1e84\n'` stderr: `''`
- **java** `snap-2/java.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-7`): different after 0.74 s, 458 good lines; first bad: {"line": 458, "got": "#", "want": "57052 a124933740141026"}; stats {"traps": 52, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `'436\n           1 enter at 0x7f529ab9b996\n           1 enter at 0x7f529ab9bc46\n           1 enter at 0x7f529ab9cd9c\n           1 enter at 0x7f529ab9d40d\n           1 enter at 0x7f529ab9d98b\n           1 enter at 0x7f529ab9dbc6\n           1 enter at 0x7f529aba084b\n           1 enter at 0x7f529aba1e84\n'` stderr: `''`
- **java** `snap-2/java.tar.zst` snap0, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor (`res-ctl-4`): different after 0.3 s, 1357 good lines; first bad: {"line": 1357, "got": "#", "want": "44636 17e74573b49762a9"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `', "search: scan: 13 x 149 us", "signal 11 event 0: 2 x 9 us", "signal 18 event 0: 1 x 7 us", "signal 19 event 128: 13 x 6 us", "signal 4 event 0: 1 x 15 us", "signal 5 event 128: 13 x 4 us", "signal 6 event 0: 1 x 10 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`
- **java** `snap-2/java.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 9V74 80-Core Processor (`res-ctl-4`): different after 0.27 s, 863 good lines; first bad: {"line": 863, "got": "#", "want": "57457 62a25a54ce910b70"}; stats {"traps": 0, "executed": 0, "cleared": 0, "ambiguous": 0, "rewound": 0}; kernel [];   tool: `', "search: scan: 13 x 145 us", "signal 11 event 0: 8 x 6 us", "signal 18 event 0: 1 x 4 us", "signal 19 event 128: 13 x 6 us", "signal 4 event 0: 1 x 15 us", "signal 5 event 128: 13 x 5 us", "signal 6 event 0: 1 x 12 us"]\ntransplant: 0 functions translated; instructions left to software in them: {}\n'` stderr: `''`

## How the other tools failed (most common last words)

- criu: 2 x ('different', (), 'None', '')

## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| java | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 1357 | 1.83 | 1.83 |
| java | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | criu | different | 0 | 0.0 |  |
| java | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | different | 458 | 0.74 | 0.74 |
| java | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 1357 | 0.28 | 0.28 |
| java | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 52449 | 10.0 |  |
| java | snap-2 0 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | different | 1357 | 0.3 | 0.3 |
| java | snap-2 0 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 52754 | 10.0 |  |
| java | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | different | 863 | 0.2 | 0.2 |
| java | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 52490 | 10.0 |  |
| java | snap-2 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | transplant, AVX-512 host | different | 863 | 0.27 | 0.27 |
| java | snap-2 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | transplant, AVX-512 host | identical | 52671 | 10.0 |  |

</details>

## Not captured, not woken

- {"prog": "llama", "original_alive_at_end": false, "truth_lines": 53, "snapshots": 1, "err": "..\nllama_context: non-unified KV cache requires ggml_set_rows() - forcing unified KV cache\nllama_context: n_ctx_per_seq (256) < n_ctx_train (8192) -- the full capacity of the model will not be utilized\nllama_kv_cache_unified: LLAMA_SET_ROWS=0, using old ggml_cpy() method for backwards compatibility\n"}
- {"prog": "llama", "snap": 1, "pid": 1465796, "ok": false, "after_start": 10.64, "random_wait": 2.976, "src": "Intel(R) Xeon(R) 6975P-C", "error": ["Error (compel/src/lib/infect.c:426): Unable to detach from 1465796: No such process", "Error (criu/cr-dump.c:2005): Dumping FAILED."]}

Machines: AMD EPYC 9V74 80-Core Processor (AVX-512) x1; Intel(R) Xeon(R) 6975P-C (AVX-512) x1; AMD EPYC 7763 64-Core Processor (no AVX-512) x1
