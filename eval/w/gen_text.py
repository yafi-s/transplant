"""An endless, deterministic, moderately compressible stream."""
import hashlib, os
W = [hashlib.md5(str(i).encode()).hexdigest()[:3 + i % 7] for i in range(3000)]; B = [" ".join(W[(i * 131 + j * j * 17) % 3000] for j in range(700)).encode() + b"\n" for i in range(256)]
i = 0
while True:
    d = b"".join(B[(i * 73 + j * 29 + i // 256) % 256] for j in range(16)) + str(i).encode()
    while d: d = d[os.write(1, d):]
    i += 1
