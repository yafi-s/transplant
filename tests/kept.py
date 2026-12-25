#!/usr/bin/env python3
"""Change what a wake has kept beside a snapshot about the functions of the C library, and make its checksum right again.
usage: kept.py FILE hash|list|both < LINES
LINES: what the wake said it has exchanged, `NAME 0xOLD 0xNEW`, in order. hash: the entry belongs to other files or another CPU. list: every function leads to the version
of the first one, which is wrong."""
import struct, sys
M = (1 << 64) - 1; START = 0xcbf29ce484222325
def mix(h, w): p = (h ^ w ^ 0x9e3779b97f4a7c15) * 0xd6e8feb86659fd93; return (((p ^ p >> 64) & M) + ((h << 23 | h >> 41) & M)) & M
def total(b): # `cache::hash`
    h = START; n = len(b) & ~7
    for (w,) in struct.iter_unpack("<Q", b[:n]): h = mix(h, w)
    return mix(mix(h, int.from_bytes(b[n:], "little")), len(b))
path, what = sys.argv[1:]; said = [(int(a, 16), int(b, 16)) for _, a, b in (l.split() for l in sys.stdin if l.strip())]; f = bytearray(open(path, "rb").read()); body = f[:-8]
if not said or total(bytes(body)) != struct.unpack("<Q", f[-8:])[0]: sys.exit("kept.py: no lines, or this is not the checksum that cache.rs makes")
found = []; at = -1; n = struct.pack("<Q", len(said))
while (at := body.find(n, at + 1)) >= 0:
    p = at + 8
    if at < 8 or p + 16 * len(said) > len(body): continue
    v = list(struct.iter_unpack("<QQ", body[p:p + 16 * len(said)]))
    if all((a - v[0][0], b - v[0][0]) == (x - said[0][0], y - said[0][0]) for (a, b), (x, y) in zip(v, said)): found.append((at, v))
if len(found) != 1: sys.exit(f"kept.py: the list is there {len(found)} times")
(at, v), = found
if what != "list": body[at - 8] ^= 1
if what != "hash": body[at + 8:at + 8 + 16 * len(v)] = b"".join(struct.pack("<QQ", a, v[0][1]) for a, _ in v)
open(path, "r+b").write(bytes(body) + struct.pack("<Q", total(bytes(body))))
