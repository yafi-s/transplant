"""Convolutions, for which PyTorch generates machine code at run time (oneDNN)."""
import torch
from common import loop
torch.set_num_threads(2); torch.manual_seed(0); N = torch.nn
m = N.Sequential(N.Conv2d(3, 32, 3, padding=1), N.BatchNorm2d(32), N.ReLU(), N.Conv2d(32, 32, 3, padding=1, groups=8), N.Conv2d(32, 48, 1), N.MaxPool2d(2), N.Conv2d(48, 3, 5, padding=2), N.Upsample(scale_factor=2)).eval(); x = [torch.randn(4, 3, 64, 64)]
def step(i):
    with torch.no_grad(): x[0] = torch.sin(5 * m(x[0])) + 0.3 * x[0].flip(3)
    return x[0].numpy().tobytes()
loop(step)
