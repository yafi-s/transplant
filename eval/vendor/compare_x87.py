#!/usr/bin/env python3
"""compare_x87.py AMD.bin INTEL.bin    how many of the first 20000 results of each x87 instruction differ, and by how many units in the last place.
The files are written by x87.c and kept in the artifacts vendor-*."""
import sys
import numpy as np
N = ["fsqrt", "fsin small", "fsin large", "fcos small", "fcos large", "fsincos small", "fsincos large", "fptan small", "fptan large", "f2xm1", "fpatan", "fyl2x", "fyl2x near 1", "fyl2xp1", "fprem", "fprem1"]
a, b = (np.fromfile(f, dtype=np.uint8).reshape(16, 20000, 10) for f in sys.argv[1:3])
def parts(x): return x[:, :8].copy().view("<u8")[:, 0], x[:, 8:].copy().view("<u2")[:, 0] & 0x7fff
for n, p, q in zip(N, a, b):
    (m, e), (o, f) = parts(p), parts(q); d = (p != q).any(1); s = d & (e == f); u = np.where(m > o, m - o, o - m)[s]; print(f"{n:14} {100 * d.mean():6.2f} % differ, by at most {u.max() if len(u) else 0} units, {(e != f).sum()} with another exponent")
