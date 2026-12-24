# transplant

**Status: early research prototype, being built in the open. Nothing here is ready to use.**

A process that was frozen on a server with AVX-512 usually dies when it is restored on a CPU without it, because
libraries choose their code paths once, at start-up. Today's tools detect the mismatch and refuse the restore.

This project asks two questions:

1. How often do real frozen processes break this way, and how much AVX-512 state do they really carry? (`gate/`)
2. Can such a process be repaired from the snapshot alone, so that it wakes on the other CPU and finishes with
   bit-identical output?

Results will be added here once they have been measured.
