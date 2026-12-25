import torch
from common import loop
torch.set_num_threads(2); torch.manual_seed(0)
m = torch.nn.Sequential(torch.nn.Linear(256, 512), torch.nn.GELU(), torch.nn.LayerNorm(512), torch.nn.Linear(512, 256)); x = [torch.randn(32, 256)]
def step(i):
    with torch.no_grad(): x[0] = torch.sin(4 * m(x[0])) + 0.5 * x[0].roll(1, 1)
    return x[0].numpy().tobytes()
loop(step)
