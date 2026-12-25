# Results so far

The full run registered in [`PLAN.md`](PLAN.md) has not been made yet. What follows are the runs before it. Raw records and complete tables are in
[`records/`](records); every number here can be recomputed with `python3 eval/table.py eval/records/RUN`.

## Do woken programs print what the original printed?

| Run | Tool | Programs, snapshots | CRIU alone | transplant | Lines wrong |
|---|---|---|---:|---:|---:|
| [51722178407](records/51722178407/) | 5a9129d | 12, 72 | 0/72 | **71/72**, 1 hang | 0 |
| [51726200319](records/51726200319/table.md) | 7f13458 | 12, 72 new ones | 0/72 | **69/72**, 3 died | 0 |

All woken on AMD EPYC 7763, the only CPU without AVX-512 that we have been given. The programs are bash, perl, three of Python, four of NumPy and three of PyTorch.

- The hang: 30 of 50 repeats with the same build hung, 0 of 50 with the build that fixed a race in the supervisor (run [51724751815](records/51724751815/table.md)).
- The three deaths: a panic of the supervisor at the first trap (`trace.rs:150`), in `torch_conv` twice and `torch_mlp` once.
- In the first run slow programs were checked over few lines, as few as 12 for a wake of `torch_tf`.

## Speed

Run 51726200319: woken program against alternating fresh starts of the same program on the same machine. A fresh start uses the AVX2 code the program has itself.

| Program | Median | Lowest to highest |
|---|---:|---|
| py_idle | 1.00 | 1.00 to 1.00 |
| torch_mlp | 0.87 | 0.14 to 0.88 |
| bash_loop, perl_text | 0.64 | 0.63 to 0.66 |
| py_json | 0.53 | 0.52 to 0.53 |
| py_sqlite | 0.46 | 0.43 to 0.48 |
| np_blas | 0.39 | 0.38 to 0.39 |
| torch_tf | 0.25 | 0.15 to 0.36 |
| np_blas_mt | 0.20 | 0.20 to 0.20 |
| torch_conv | 0.15 | 0.14 to 0.16 |
| np_ufunc | 0.12 | 0.12 to 0.12 |
| np_sort | 0.10 | 0.03 to 0.11 |

## Moves between two CPUs that both have AVX-512

Plain CRIU, nothing crashes, and PyTorch goes on with other numbers when it moves from AMD to Intel: 0 of 20 right, against 52 of 52 in the other directions
(run [51724877483](records/51724877483/table.md)). The cause is `rsqrtps`: see [`vendor/README.md`](vendor/README.md). Which libraries contain such instructions:
[`records/scan`](records/scan/51732947206/table.md).
