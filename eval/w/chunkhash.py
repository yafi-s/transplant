"""Print a chained hash of standard input after every N bytes."""
import hashlib, os, sys
n = int(sys.argv[1]); h = hashlib.sha256(); left = n; i = 0
while True:
    d = os.read(0, min(left, 1 << 16))
    if not d: sys.exit("end of input")
    h.update(d); left -= len(d)
    if not left: print(i, h.hexdigest()[:16], flush=True); i += 1; left = n
