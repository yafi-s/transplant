import numpy as np
from common import loop
r = np.random.default_rng(0); B = r.integers(0, 1 << 30, 20000, dtype=np.int64)
def step(i): v = (B * (i + 3)) % 1000003; v.sort(); return (np.cumsum(v)[::97] ^ i).tobytes() + np.exp(-(v[:512] / 1e6)).tobytes()
loop(step, 0.002)
