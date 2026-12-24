# What happens today: 260 real wake-ups

Measured 2026-12-24 on GitHub-hosted runners, run [51633819204](https://github.com/yafi-s/transplant/actions/runs/51633819204).
Eight ordinary programs were started on six machines with AVX-512 and frozen with CRIU after about four seconds. Each
snapshot was then restored on six other machines with CRIU alone, with its CPU check switched off.

| Woken on | Machines | Restored | Still running after 3 s |
| --- | ---: | ---: | ---: |
| a CPU with AVX-512 | 4 | 181 | **181** |
| a CPU without AVX-512 | 2 | 79 | **0** |

"Restored" counts restores that CRIU completed. It attempted 192 and 96; the rest failed inside CRIU before the
program ran, on both kinds of machine, and are not counted either way.

- Every program died: bash, perl, an idle Python loop, Python with `json`/`re`, Python with SQLite, NumPy (matrix
  products), NumPy (sorting) and PyTorch. Where the kernel logged the fault it was an invalid opcode in `libc.so.6`,
  or in NumPy's own library.
- Every program held non-zero AVX-512 registers in **every** sample taken while it ran, on all four CPU models used for
  capture. Most of that is probably left over and never read again; nothing in a snapshot says which part.
- The CPU name does not settle it: one `AMD EPYC 9V74` runner offered AVX-512 and another did not.
- Node.js could not be captured, because CRIU cannot dump `io_uring`.
