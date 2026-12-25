import numpy as np
from common import loop
r = np.random.default_rng(1); A = r.standard_normal((500, 500)); x = [r.standard_normal((500, 500))]
def step(i):
    y = A @ x[0]; y /= np.abs(y).max(); s = np.linalg.solve(y + 4 * np.eye(500), A); x[0] = np.cos(s + i % 7); return s.tobytes()
loop(step)
