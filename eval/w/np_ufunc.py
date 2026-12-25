import numpy as np
from common import loop
r = np.random.default_rng(2); a = r.standard_normal(4096); b = r.standard_normal(4096).astype(np.float32); m = r.integers(0, 2, 4096).astype(bool)
def step(i):
    x = a * (1 + i % 13); y = b * np.float32(1 + i % 17)
    return b"".join(v.tobytes() for v in (np.exp(-x * x), np.log1p(np.abs(x)), np.tanh(y), np.sin(y), np.arctan2(x, a + 1), np.power(np.abs(x), 1.7), np.where(m, x, -x).cumsum(), np.floor(y * 9).astype(np.int32), np.maximum(x, a[::-1]), x[m][:900], np.array([x.sum(), y.sum(), x @ a])))
loop(step)
