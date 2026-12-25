"""Turn the measured steps of rcpps and rsqrtps (eval/vendor/tables, written by approx.c) into plain lookup tables for src/approx.rs.
usage: approx.py DIR-WITH-STEPS OUTDIR. A step is (first input, result); an input is the significand, and for rsqrtps the parity of the exponent above it."""
import struct, sys
for name in ("amd-rcpps", "amd-rsqrtps", "intel-rcpps", "intel-rsqrtps"):
    b = open(f"{sys.argv[1]}/{name}.steps", "rb").read(); s = [struct.unpack_from("<II", b, i) for i in range(0, len(b), 8)]; top = 1 << (24 if "rsqrt" in name else 23); s = [x for x in s if x[0] < top]
    g = min((x[0] & -x[0]).bit_length() - 1 for x in s if x[0]); n = top >> g; t = []; k = 0
    for i in range(n):
        while k + 1 < len(s) and s[k + 1][0] <= i << g: k += 1
        t.append(s[k][1])
    low = min((v & -v).bit_length() - 1 for v in t if v); print(name, len(s), "steps, every", 1 << g, "inputs,", n, "entries; low zero bits of results:", low, hex(min(t)), hex(max(t))); open(f"{sys.argv[2]}/{name}.bin", "wb").write(struct.pack(f"<{n}I", *t))
