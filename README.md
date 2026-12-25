# transplant

**Status: early research prototype, built in the open. Not ready for use.**

A process that was frozen on a server with AVX-512 dies when it is restored on a CPU without it, because libraries choose
their code paths once, at start-up. Today's tools can only detect the mismatch and refuse. `transplant` wakes the process
anyway: it catches each instruction the CPU lacks, runs it in software, then translates the whole function to AVX2 in place.

```
transplant wake SNAPSHOT_DIR -- --shell-job     # restore a CRIU snapshot and keep it running on this CPU (needs root)
transplant run -- PROGRAM ARGS                  # start a program that contains AVX-512 code
transplant inspect SNAPSHOT_DIR                 # show the AVX-512 state a snapshot holds
```

## Measured so far (2026-12-24)

- **The problem.** Restored with CRIU alone, 0 of 79 snapshots survived on CPUs without AVX-512; 181 of 181 survived with it.
  Eight ordinary programs, six capture machines. Details: [gate/results.md](gate/results.md).
- **The software model.** 1,532 AVX-512 instruction forms match real hardware bit for bit, with at least 2,000 random cases each on
  AMD and Intel server CPUs (a few forms exist only on some of them). Exception flags are not modelled; FP16 is out of scope.
- **The translations.** In the last full run 1,005 forms had an AVX2 translation and none disagreed with the model. The rest run in software, slowly.
- **Waking.** One snapshot of each of the eight programs, taken on a Xeon 6975P-C, woke and kept running on a Ryzen 7 5800X. For
  bash, perl and three Python programs every new line matched a native run (85,211 lines for bash). The NumPy and PyTorch results
  have **not** been checked against the original machine yet.
- **A language model** (SmolLM2-360M, llama.cpp) frozen mid-sentence on an EPYC 9V74 woke on the same Ryzen, and the 390 bytes it wrote
  matched the original server's continuation. It is still very slow (44 s for those bytes).

## Known gaps

- Only one snapshot per program has been woken so far, on one machine. No comparison with Intel SDE or Dr.avx yet.
- Whether an older instruction cleared the upper half of a register is inferred at the edges of translated code; undecidable cases are only partly counted.
- Programs that use the `gs` register, Node.js snapshots (CRIU cannot dump `io_uring`) and AVX512-FP16 are not supported.
