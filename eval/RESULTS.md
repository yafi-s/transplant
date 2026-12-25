# Results so far

The full run registered in [`PLAN.md`](PLAN.md) has not been made yet. What follows are the runs before it. Raw records and complete tables are in
[`records/`](records); every number here can be recomputed with `python3 eval/table.py eval/records/RUN`.

## Do woken programs print what the original printed?

| Run | Tool | Programs, snapshots | CRIU alone | transplant | Lines wrong |
|---|---|---|---:|---:|---:|
| [51722178407](records/51722178407/) | 5a9129d | 12, 72 | 0/72 | **71/72**, 1 hang | 0 |
| [51726200319](records/51726200319/table.md) | 7f13458 | 12, 72 new ones | 0/72 | **69/72**, 3 died | 0 |

| [51738930868](records/51738930868/table.md) | a344c11 | 13 other real ones, 25 | 0/25 | **20/25** | see below |

All woken on AMD EPYC 7763, the only CPU without AVX-512 that we have been given. The programs are bash, perl, three of Python, four of NumPy and three of PyTorch.

- The hang: 30 of 50 repeats with the same build hung, 0 of 50 with the build that fixed a race in the supervisor (run [51724751815](records/51724751815/table.md)).
- The three deaths: a panic of the supervisor at the first trap (`trace.rs:150`), in `torch_conv` twice and `torch_mlp` once.
- The five failures of the third run: `node_json` twice (translations were placed too far from the program; fixed later), `java` twice (below), `llama` once (it used AMX, and does not
  survive CRIU between two machines with AMX either).
- `java` goes on correctly and then dies: 1,357 and 468 lines, then a crash report. The virtual machine executes `serialize`, which Xeon 6975P-C has and the EPYC CPUs do not. Plain
  CRIU between a Xeon 6975P-C and an EPYC 9V74, both with AVX-512, dies at the same place (run [51744362233](records/51744362233/table.md)). By our definitions that counts as
  a wrong line, because the crash report goes to standard output.
- Constructed programs in the third run: `regs` and `throw` right, 4 of 4. `regs_vex` wrong, 2 of 2: a VEX instruction clears upper halves between the wake and the first trap, where
  nothing can be seen from outside.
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
(run [51724877483](records/51724877483/table.md)). With transplant, which keeps the approximations of the first CPU, 16 of 16 are right where plain CRIU gets 0 of 16
(`torch_tf` and `torch_ops`, run [51735874323](records/51735874323/table.md); the vendor of the first CPU was given by hand). It costs 1.4 s at the start of each wake there, and
`torch_tf` runs at 0.76 of its speed under plain CRIU. The cause is `rsqrtps`: see [`vendor/README.md`](vendor/README.md). Which libraries contain such instructions:
[`records/scan`](records/scan/51732947206/table.md).
