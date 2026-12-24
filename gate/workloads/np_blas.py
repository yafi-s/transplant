import numpy as np
from common import loop
r = np.random.default_rng(0); A = r.standard_normal((160, 160)); A /= np.linalg.norm(A, 2); x = [r.standard_normal((160, 160))]
def step(i): x[0] = A @ x[0] + 0.5 * np.tanh(x[0]); return x[0].tobytes()
loop(step, 0.002)
