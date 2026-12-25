# The same program, other numbers: AMD and Intel

Both machines have AVX-512, CRIU restores the process, nothing crashes, and yet the program goes on with different numbers. In run 51724877483 this
happened in 20 of 20 wakes of `torch_tf` (PyTorch, training a small transformer) from AMD to Intel: 4 snapshots, each woken on 5 machines. In the other directions
(AMD to AMD, Intel to AMD, Intel to Intel) it happened in none of 52 wakes. All with plain CRIU; transplant was not involved.

## Cause

`rsqrtps`, an SSE instruction from 1999 that returns an approximate reciprocal square root. The manuals only bound its error, and AMD and Intel use
different tables: for 53 % of significands the results differ (52 % for `rcpps`), by up to 0.04 %.

| | |
|---|---|
| Operation | the square root in PyTorch's AdamW step, `exp_avg_sq.sqrt()` |
| Library | `libtorch_cpu.so` 2.7.1, which contains Intel MKL |
| On AMD CPUs | MKL picks its generic SSE kernel, `mkl_vml_kernel_sSqrt_EXHAynn`: `rsqrtps` at file offsets 0xa744820, 0xa74483e, 0xa744852, 0xa74485c (and 0xa745730 for the rest), then a refinement step |
| On Intel CPUs | `mkl_vml_kernel_sSqrt_Z0HAynn`: `vrsqrt14ps` at 0xa7307b7. That instruction gives the same results on both vendors |

MKL chooses once, when the program starts. A program started on AMD keeps the kernel with `rsqrtps` after a move to Intel, where the instruction returns
other approximations. The refinement does not remove the difference, because this kernel does not round correctly in the last place: 3,444 of 20,000 square
roots with AMD's table and 3,362 with Intel's are off. A program started on Intel uses `vrsqrt14ps` and is safe in both directions.

## Evidence

1. Hashes over every significand (`approx.c`). `rcpps`, `rcpss`, `rsqrtps`, `rsqrtss`, in SSE and VEX form: one result on EPYC 7763, 9V74 and 9V45,
   another on Xeon 8370C, 8573C, 6973P-C and 6975P-C. These are the seven models we have met; that every CPU of a vendor
   uses the same table is an assumption. `vrcp14ps`, `vrsqrt14ps`, `vsqrtps`: the same everywhere.
2. Stepping through the operation one instruction at a time (`step.c`) lists the instructions above, with their addresses.
3. Exchange. MKL's AMD kernel called directly gives hash `40d74407…` on AMD and `553c440b…` on Intel. With AMD's table in place of the instruction, an Intel CPU
   gives `40d74407…`; with Intel's table, an AMD CPU gives `553c440b…`.
4. The same step in `torch_ops`, a diagnostic that was frozen and moved too. Its AdamW step printed `ee67ae1a121244f2` on AMD, and `a95f85e36fe88d66` after every move to Intel (20 wakes of 4 snapshots). On an AMD CPU, with only
   `rsqrtps` replaced by Intel's table, it prints `a95f85e36fe88d66`.

Records: [`../records/vendor`](../records/vendor). A first attempt at step 4 gave a third value: `step.c` follows one thread, and the program used four. With one
thread every `rsqrtps` is replaced.

A fresh start differs between vendors for this reason and for others: MKL then picks different kernels for `exp`, `log` and `tanh` too.

## Other instructions

[`x87.c`](x87.c) hashes 3 million results per x87 instruction and 400,000 per integer instruction. Run 51732241922: one result on EPYC 9V74, another on Xeon 8370C,
8573C, 6973P-C and 6975P-C, where "differs" is written.

| | AMD against Intel |
|---|---|
| `fsin`, `fcos`, `fsincos`, `fptan`, `fpatan`, `f2xm1`, `fyl2x`, `fyl2xp1` | **every one differs**, for small and for large arguments |
| `fsqrt`, `fprem`, `fprem1` | same |
| Documented results and defined flags of 23 integer instructions | same |
| Flags the manuals call undefined, after `imul`, `mul`, `div`, shifts, rotates, `shld`, `shrd`, `tzcnt`, `lzcnt`, `bextr`, `bzhi`, `blsr`, `andn` | differ |
| Undefined flags after `and`, `bsf`, `bsr`, `bt`; the destination of `bsf` with source 0; `bswap` of 16 bits | same |

How many of 20,000 results differ (run 51732947298, three AMD models equal to each other, Xeon 8573C): `fsin`, `fcos`, `fsincos` 0.5 % for small and 3 % for large arguments,
`fpatan` 1.6 %, `fptan` 6 %, `fyl2x` 6 % (20 % near 1), `f2xm1` 9 %, `fyl2xp1` 13 %. Always by one unit in the last of 64 places. Rounded to `double` almost all of these
disappear.

A compiler does not read undefined flags, so those matter only to code that relies on what is not promised. The x87 functions do matter, but only to programs that use them: on x86-64 that is
mainly `long double` arithmetic, because glibc's `libm` computes several `long double` functions with them, but not the `float` and `double` ones.

## A signal frame from the other vendor

`in_handler` was frozen while a signal handler ran. Under plain CRIU, AMD EPYC 9V45 to Intel Xeon 6975P-C, both with AVX-512, the interrupted loop went on with wrong registers in 5 of 5 snapshots;
frozen outside the handler, in 0 of 1 (run 51745540040). The kernel saves the registers of the interrupted code on the stack with XSAVE, in a layout that the CPU
determines. [`xsave.c`](xsave.c) prints it (run 51749962441):

| Offset of | EPYC 9V45 | Xeon 6975P-C |
|---|---:|---:|
| masks k0 to k7 | 832 | 1088 |
| upper halves of zmm0 to zmm15 | 896 | 1152 |
| zmm16 to zmm31 | 1408 | 1664 |
| whole area | 2432 | 11008 |

So the kernel of the second machine reads the AVX-512 state from the wrong places when the handler returns. That fits what we saw: only the AVX-512 registers of the interrupted code suffer, and only
for a frame that was on the stack during the move. We have not traced a single wrong register back to its wrong place, and the other direction is still to be measured.
