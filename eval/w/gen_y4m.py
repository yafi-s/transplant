"""An endless deterministic clip, 640x360, as uncompressed video."""
import os, sys
import numpy as np
w, h = 640, 360; y, x = np.mgrid[0:h, 0:w].astype(np.int32); N = np.random.default_rng(3).integers(0, 24, (h + 64, w + 64)).astype(np.int32)
def out(b):
    m = memoryview(b)
    while m: m = m[os.write(1, m):]
out(b"YUV4MPEG2 W640 H360 F25:1 Ip A1:1 C420jpeg\n"); i = 0
while True:
    t = i % 1000; Y = ((x * 2 + y + t * 3) // 4 % 200 + N[t % 64:t % 64 + h, t * 3 % 64:t * 3 % 64 + w]); Y[60:160, (t * 5) % 540:(t * 5) % 540 + 100] = 220 - Y[60:160, (t * 5) % 540:(t * 5) % 540 + 100] // 2
    U = 128 + ((x[::2, ::2] - t * 2) // 16 % 32); V = 100 + ((y[::2, ::2] + t) // 8 % 48); out(b"FRAME\n" + Y.astype(np.uint8).tobytes() + U.astype(np.uint8).tobytes() + V.astype(np.uint8).tobytes()); i += 1
