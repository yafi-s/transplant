import numpy as np
from common import loop
r = np.random.default_rng(0); B = r.integers(0, 1 << 30, 20000, dtype=np.int64); F = r.standard_normal(20000).astype(np.float32)
def step(i): v = (B * (i + 3)) % 1000003; v.sort(); w = F * np.float32(i % 91 + 1); w.sort(); return (np.cumsum(v)[::97] ^ i).tobytes() + w[::61].tobytes() + np.argsort(B ^ i)[::83].tobytes()
loop(step)
