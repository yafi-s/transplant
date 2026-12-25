Tool: 420edfc, src/ as in main at 4ab3543. Woken on: AMD EPYC 7763 64-Core Processor. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.

## Outcome per program

Bold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.

| Program | Snapshots taken | Threads at / near AVX-512 | transplant | control: CRIU, AVX-512 host |
|---|---:|---:|---|---|
| bash_loop | 6 | 0 / 0 of 6 | - | - |
| perl_text | 6 | 0 / 0 of 6 | - | - |
| py_idle | 6 | 0 / 0 of 6 | - | - |
| py_json | 6 | 1 / 0 of 6 | - | - |
| py_sqlite | 6 | 0 / 0 of 6 | - | - |
| np_blas | 6 | 2 / 0 of 12 | - | - |
| np_blas_mt | 6 | 7 / 0 of 24 | - | - |
| np_sort | 6 | 2 / 4 of 12 | - | - |
| np_ufunc | 6 | 2 / 0 of 12 | - | - |
| torch_mlp | 6 | 1 / 0 of 24 | - | - |
| torch_tf | 6 | 1 / 0 of 48 | **50**/50 | **130**/130 |
| torch_conv | 6 | 0 / 0 of 24 | - | - |

## Totals

| | transplant | control |
|---|---|---|
| All real programs | 50/50 (93-100 %) | 130/130 (97-100 %) |
| Only snapshots whose control was identical | 50/50 (93-100 %) | |
| Only snapshots with a thread at or near AVX-512 | 50/50 (93-100 %) | |
| Constructed programs | - | - |

Brackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.

## transplant in detail

Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.

| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| torch_tf | 11, 12 | - | 0 | - | - | 493527 | 473378 | 50/50 | 0 | - |

## Builds compared, same snapshots

| Program | Snapshot | transplant | transplant@5a9129d |
|---|---|---|---|
| torch_tf | snap-7 snap1 | **50**/50 | **20**/50, 30 stalled |

## A fresh start on each CPU against the original run

No snapshot involved: does the program itself print the same on both machines?

| Program | Original on | Fresh on | Same | Lines compared |
|---|---|---|---|---:|
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | 0/4, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | 0/4, first difference at line 0 | 0 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | 2/2 | 1398 |
| torch_tf | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | 2/3, first difference at line 1 | 1 |

## Every failure of transplant

- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-11`): stalled, 0 good lines; first bad: null; stats {"traps": 29, "executed": 4, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'289\n           4 enter at 0x7feb1339f03d\n           1 enter at 0x7feb0f2b826b\n           1 enter at 0x7feb121d51bc\n           1 enter at 0x7feb13718271\n           1 enter at 0x7feb14c04538\n           1 enter at 0x7feb1d998694\n           1 enter at 0x7feb1d9a16d5\n           1 enter at 0x7feb1d9a1e84\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-11`): stalled, 0 good lines; first bad: null; stats {"traps": 29, "executed": 4, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'289\n           4 enter at 0x7feb1339f03d\n           1 enter at 0x7feb0f2b826b\n           1 enter at 0x7feb121d51bc\n           1 enter at 0x7feb13718271\n           1 enter at 0x7feb14c04538\n           1 enter at 0x7feb1d998694\n           1 enter at 0x7feb1d9a16d5\n           1 enter at 0x7feb1d9a1e84\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-11`): stalled, 0 good lines; first bad: null; stats {"traps": 32, "executed": 4, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'289\n           1 enter at 0x7feb0f2b826b\n           1 enter at 0x7feb121d51bc\n           1 enter at 0x7feb135ca63d\n           1 enter at 0x7feb13718271\n           1 enter at 0x7feb14c04538\n           1 enter at 0x7feb1d998694\n           1 enter at 0x7feb1d9a16d5\n           1 enter at 0x7feb1d9a1e84\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-11`): stalled, 0 good lines; first bad: null; stats {"traps": 29, "executed": 4, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'289\n           4 enter at 0x7feb133a001d\n           1 enter at 0x7feb0f2b826b\n           1 enter at 0x7feb121d51bc\n           1 enter at 0x7feb13718271\n           1 enter at 0x7feb14c04538\n           1 enter at 0x7feb1d998694\n           1 enter at 0x7feb1d9a16d5\n           1 enter at 0x7feb1d9a1e84\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-11`): stalled, 0 good lines; first bad: null; stats {"traps": 30, "executed": 4, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'289\n           4 enter at 0x7feb133a001d\n           1 enter at 0x7feb0f2b826b\n           1 enter at 0x7feb121d51bc\n           1 enter at 0x7feb13718271\n           1 enter at 0x7feb14c04538\n           1 enter at 0x7feb1d998694\n           1 enter at 0x7feb1d9a16d5\n           1 enter at 0x7feb1d9a1e84\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-11`): stalled, 0 good lines; first bad: null; stats null; kernel [];   tool: `'-> 0x7feb1dd58280 (242 fast, 0 slow) entry patched: true\ntransplant: 0x7feb121d5180+0x821 in /opt/t/py/cpython-3.12.16-linux-x86_64-gnu/lib/python3.12/site-packages/torch/lib/libtorch_cpu.so -> 0x7feb1dd67880 (4 fast, 0 slow) entry patched: true\ntransplant: 0x7feb1339f03d+0xfa7: entry not patchable\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-14`): stalled, 0 good lines; first bad: null; stats null; kernel [];   tool: `'-> 0x7feb1dd58280 (242 fast, 0 slow) entry patched: true\ntransplant: 0x7feb121d5180+0x821 in /opt/t/py/cpython-3.12.16-linux-x86_64-gnu/lib/python3.12/site-packages/torch/lib/libtorch_cpu.so -> 0x7feb1dd67880 (4 fast, 0 slow) entry patched: true\ntransplant: 0x7feb1339f03d+0xfa7: entry not patchable\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-14`): stalled, 0 good lines; first bad: null; stats null; kernel [];   tool: `'-> 0x7feb1dd58280 (242 fast, 0 slow) entry patched: true\ntransplant: 0x7feb121d5180+0x821 in /opt/t/py/cpython-3.12.16-linux-x86_64-gnu/lib/python3.12/site-packages/torch/lib/libtorch_cpu.so -> 0x7feb1dd67880 (4 fast, 0 slow) entry patched: true\ntransplant: 0x7feb1339f03d+0xfa7: entry not patchable\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-14`): stalled, 0 good lines; first bad: null; stats {"traps": 29, "executed": 4, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'289\n           4 enter at 0x7feb1339f03d\n           1 enter at 0x7feb0f2b826b\n           1 enter at 0x7feb121d51bc\n           1 enter at 0x7feb13718271\n           1 enter at 0x7feb14c04538\n           1 enter at 0x7feb1d998694\n           1 enter at 0x7feb1d9a16d5\n           1 enter at 0x7feb1d9a1e84\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-14`): stalled, 0 good lines; first bad: null; stats null; kernel [];   tool: `'-> 0x7feb1dd58280 (242 fast, 0 slow) entry patched: true\ntransplant: 0x7feb121d5180+0x821 in /opt/t/py/cpython-3.12.16-linux-x86_64-gnu/lib/python3.12/site-packages/torch/lib/libtorch_cpu.so -> 0x7feb1dd67880 (4 fast, 0 slow) entry patched: true\ntransplant: 0x7feb1339f03d+0xfa7: entry not patchable\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-14`): stalled, 0 good lines; first bad: null; stats {"traps": 30, "executed": 4, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'289\n           4 enter at 0x7feb133a001d\n           1 enter at 0x7feb0f2b826b\n           1 enter at 0x7feb121d51bc\n           1 enter at 0x7feb13718271\n           1 enter at 0x7feb14c04538\n           1 enter at 0x7feb1d998694\n           1 enter at 0x7feb1d9a16d5\n           1 enter at 0x7feb1d9a1e84\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-14`): stalled, 0 good lines; first bad: null; stats null; kernel [];   tool: `'-> 0x7feb1dd58280 (242 fast, 0 slow) entry patched: true\ntransplant: 0x7feb121d5180+0x821 in /opt/t/py/cpython-3.12.16-linux-x86_64-gnu/lib/python3.12/site-packages/torch/lib/libtorch_cpu.so -> 0x7feb1dd67880 (4 fast, 0 slow) entry patched: true\ntransplant: 0x7feb1339f03d+0xfa7: entry not patchable\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-18`): stalled, 0 good lines; first bad: null; stats null; kernel [];   tool: `'-> 0x7feb1dd58280 (242 fast, 0 slow) entry patched: true\ntransplant: 0x7feb121d5180+0x821 in /opt/t/py/cpython-3.12.16-linux-x86_64-gnu/lib/python3.12/site-packages/torch/lib/libtorch_cpu.so -> 0x7feb1dd67880 (4 fast, 0 slow) entry patched: true\ntransplant: 0x7feb1339f03d+0xfa7: entry not patchable\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-18`): stalled, 0 good lines; first bad: null; stats null; kernel [];   tool: `'-> 0x7feb1dd58280 (242 fast, 0 slow) entry patched: true\ntransplant: 0x7feb121d5180+0x821 in /opt/t/py/cpython-3.12.16-linux-x86_64-gnu/lib/python3.12/site-packages/torch/lib/libtorch_cpu.so -> 0x7feb1dd67880 (4 fast, 0 slow) entry patched: true\ntransplant: 0x7feb1339f03d+0xfa7: entry not patchable\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-18`): stalled, 0 good lines; first bad: null; stats {"traps": 32, "executed": 4, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'289\n           4 enter at 0x7feb133a001d\n           2 enter at 0x7feb121d51bc\n           1 enter at 0x7feb0f2b826b\n           1 enter at 0x7feb13718271\n           1 enter at 0x7feb14c04538\n           1 enter at 0x7feb1d998694\n           1 enter at 0x7feb1d9a16d5\n           1 enter at 0x7feb1d9a1e84\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-18`): stalled, 0 good lines; first bad: null; stats null; kernel [];   tool: `'-> 0x7feb1dd58280 (242 fast, 0 slow) entry patched: true\ntransplant: 0x7feb121d5180+0x821 in /opt/t/py/cpython-3.12.16-linux-x86_64-gnu/lib/python3.12/site-packages/torch/lib/libtorch_cpu.so -> 0x7feb1dd67880 (4 fast, 0 slow) entry patched: true\ntransplant: 0x7feb1339f03d+0xfa7: entry not patchable\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-18`): stalled, 0 good lines; first bad: null; stats {"traps": 29, "executed": 4, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'289\n           4 enter at 0x7feb133a001d\n           1 enter at 0x7feb0f2b826b\n           1 enter at 0x7feb121d51bc\n           1 enter at 0x7feb13718271\n           1 enter at 0x7feb14c04538\n           1 enter at 0x7feb1d998694\n           1 enter at 0x7feb1d9a16d5\n           1 enter at 0x7feb1d9a1e84\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-18`): stalled, 0 good lines; first bad: null; stats {"traps": 31, "executed": 4, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'289\n           4 enter at 0x7feb133a001d\n           2 enter at 0x7feb121d51bc\n           1 enter at 0x7feb0f2b826b\n           1 enter at 0x7feb13718271\n           1 enter at 0x7feb14c04538\n           1 enter at 0x7feb1d998694\n           1 enter at 0x7feb1d9a16d5\n           1 enter at 0x7feb1d9a1e84\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-4`): stalled, 0 good lines; first bad: null; stats null; kernel [];   tool: `'-> 0x7feb1dd58280 (242 fast, 0 slow) entry patched: true\ntransplant: 0x7feb121d5180+0x821 in /opt/t/py/cpython-3.12.16-linux-x86_64-gnu/lib/python3.12/site-packages/torch/lib/libtorch_cpu.so -> 0x7feb1dd67880 (4 fast, 0 slow) entry patched: true\ntransplant: 0x7feb1339f03d+0xfa7: entry not patchable\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-4`): stalled, 0 good lines; first bad: null; stats {"traps": 29, "executed": 4, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'289\n           4 enter at 0x7feb1339f03d\n           1 enter at 0x7feb0f2b826b\n           1 enter at 0x7feb121d51bc\n           1 enter at 0x7feb13718271\n           1 enter at 0x7feb14c04538\n           1 enter at 0x7feb1d998694\n           1 enter at 0x7feb1d9a16d5\n           1 enter at 0x7feb1d9a1e84\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-4`): stalled, 0 good lines; first bad: null; stats null; kernel [];   tool: `'-> 0x7feb1dd58280 (242 fast, 0 slow) entry patched: true\ntransplant: 0x7feb121d5180+0x821 in /opt/t/py/cpython-3.12.16-linux-x86_64-gnu/lib/python3.12/site-packages/torch/lib/libtorch_cpu.so -> 0x7feb1dd67880 (4 fast, 0 slow) entry patched: true\ntransplant: 0x7feb1339f03d+0xfa7: entry not patchable\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-4`): stalled, 0 good lines; first bad: null; stats null; kernel [];   tool: `'-> 0x7feb1dd58280 (242 fast, 0 slow) entry patched: true\ntransplant: 0x7feb121d5180+0x821 in /opt/t/py/cpython-3.12.16-linux-x86_64-gnu/lib/python3.12/site-packages/torch/lib/libtorch_cpu.so -> 0x7feb1dd67880 (4 fast, 0 slow) entry patched: true\ntransplant: 0x7feb1339f03d+0xfa7: entry not patchable\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-4`): stalled, 0 good lines; first bad: null; stats {"traps": 32, "executed": 4, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'289\n           4 enter at 0x7feb133a001d\n           2 enter at 0x7feb121d51bc\n           1 enter at 0x7feb0f2b826b\n           1 enter at 0x7feb13718271\n           1 enter at 0x7feb14c04538\n           1 enter at 0x7feb1d998694\n           1 enter at 0x7feb1d9a16d5\n           1 enter at 0x7feb1d9a1e84\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-4`): stalled, 0 good lines; first bad: null; stats {"traps": 30, "executed": 4, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'289\n           4 enter at 0x7feb133a001d\n           1 enter at 0x7feb0f2b826b\n           1 enter at 0x7feb121d51bc\n           1 enter at 0x7feb13718271\n           1 enter at 0x7feb14c04538\n           1 enter at 0x7feb1d998694\n           1 enter at 0x7feb1d9a16d5\n           1 enter at 0x7feb1d9a1e84\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-4`): stalled, 0 good lines; first bad: null; stats null; kernel [];   tool: `'-> 0x7feb1dd58280 (242 fast, 0 slow) entry patched: true\ntransplant: 0x7feb121d5180+0x821 in /opt/t/py/cpython-3.12.16-linux-x86_64-gnu/lib/python3.12/site-packages/torch/lib/libtorch_cpu.so -> 0x7feb1dd67880 (4 fast, 0 slow) entry patched: true\ntransplant: 0x7feb1339f03d+0xfa7: entry not patchable\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-4`): stalled, 0 good lines; first bad: null; stats null; kernel [];   tool: `'-> 0x7feb1dd58280 (242 fast, 0 slow) entry patched: true\ntransplant: 0x7feb121d5180+0x821 in /opt/t/py/cpython-3.12.16-linux-x86_64-gnu/lib/python3.12/site-packages/torch/lib/libtorch_cpu.so -> 0x7feb1dd67880 (4 fast, 0 slow) entry patched: true\ntransplant: 0x7feb1339f03d+0xfa7: entry not patchable\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-6`): stalled, 0 good lines; first bad: null; stats {"traps": 30, "executed": 4, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'289\n           4 enter at 0x7feb133a001d\n           1 enter at 0x7feb0f2b826b\n           1 enter at 0x7feb121d51bc\n           1 enter at 0x7feb13718271\n           1 enter at 0x7feb14c04538\n           1 enter at 0x7feb1d998694\n           1 enter at 0x7feb1d9a16d5\n           1 enter at 0x7feb1d9a1e84\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-6`): stalled, 0 good lines; first bad: null; stats null; kernel [];   tool: `'-> 0x7feb1dd58280 (242 fast, 0 slow) entry patched: true\ntransplant: 0x7feb121d5180+0x821 in /opt/t/py/cpython-3.12.16-linux-x86_64-gnu/lib/python3.12/site-packages/torch/lib/libtorch_cpu.so -> 0x7feb1dd67880 (4 fast, 0 slow) entry patched: true\ntransplant: 0x7feb1339f03d+0xfa7: entry not patchable\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-6`): stalled, 0 good lines; first bad: null; stats {"traps": 32, "executed": 4, "cleared": 0, "ambiguous": 16, "rewound": 0}; kernel [];   tool: `'289\n           4 enter at 0x7feb121d51bc\n           4 enter at 0x7feb1339f03d\n           1 enter at 0x7feb0f2b826b\n           1 enter at 0x7feb13718271\n           1 enter at 0x7feb14c04538\n           1 enter at 0x7feb1d998694\n           1 enter at 0x7feb1d9a16d5\n           1 enter at 0x7feb1d9a1e84\n'` stderr: `''`
- **torch_tf** `snap-7/torch_tf.tar.zst` snap1, from Intel(R) Xeon(R) 6975P-C, woken on AMD EPYC 7763 64-Core Processor (`res-tgt-6`): stalled, 0 good lines; first bad: null; stats null; kernel [];   tool: `'-> 0x7feb1dd58280 (242 fast, 0 slow) entry patched: true\ntransplant: 0x7feb121d5180+0x821 in /opt/t/py/cpython-3.12.16-linux-x86_64-gnu/lib/python3.12/site-packages/torch/lib/libtorch_cpu.so -> 0x7feb1dd67880 (4 fast, 0 slow) entry patched: true\ntransplant: 0x7feb1339f03d+0xfa7: entry not patchable\n'` stderr: `''`

## How the other tools failed (most common last words)


## Self-test of the other tools on these machines


## Every wake

<details><summary>All of them, with the number of lines checked</summary>

| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |
|---|---|---|---|---|---|---:|---:|---:|
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 11 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | identical | 12 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 7763 64-Core Processor | transplant@5a9129d | stalled | 0 | 15.01 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 971 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1018 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1020 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1015 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1018 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1037 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1052 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1031 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1029 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1021 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1033 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1062 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1037 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1022 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 978 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 993 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1015 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1038 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1002 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 990 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1352 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1349 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1305 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1347 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1324 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1343 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1348 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1359 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1338 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1322 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1340 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1366 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1351 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1340 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1345 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1361 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1368 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1362 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1355 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1334 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1069 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1080 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1073 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1058 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1068 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1079 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1073 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1069 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1042 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1067 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1047 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1037 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1033 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1045 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1043 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1030 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1070 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1077 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1080 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1044 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1565 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1593 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1550 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1520 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1548 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1591 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1510 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1569 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1804 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1765 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1982 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 2009 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1980 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 2014 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1976 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 2010 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1978 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1979 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1916 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1996 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1295 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1311 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1326 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1313 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1322 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1304 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1331 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1339 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1333 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | Intel(R) Xeon(R) 6975P-C | control | identical | 1317 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1536 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1637 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1665 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1632 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1646 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1615 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1685 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1616 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1635 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1551 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1037 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1042 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1060 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1052 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1067 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1030 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1057 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1069 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1077 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | INTEL(R) XEON(R) PLATINUM 8573C | control | identical | 1064 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1101 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1114 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1116 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1112 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1103 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1058 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1105 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1104 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1102 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V74 80-Core Processor | control | identical | 1094 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1836 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1837 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1826 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1815 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1853 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1827 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1766 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1889 | 15.03 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1822 | 15.02 |  |
| torch_tf | snap-7 1 | Intel(R) Xeon(R) 6975P-C | AMD EPYC 9V45 96-Core Processor | control | identical | 1822 | 15.03 |  |

</details>

## Not captured, not woken


Machines: INTEL(R) XEON(R) PLATINUM 8573C (AVX-512) x2; AMD EPYC 9V74 80-Core Processor (AVX-512) x4; Intel(R) Xeon(R) 6975P-C (AVX-512) x3; AMD EPYC 9V45 96-Core Processor (AVX-512) x4; AMD EPYC 7763 64-Core Processor (no AVX-512) x5
