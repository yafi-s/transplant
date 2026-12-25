"""Train a small transformer: forward, backward and an AdamW step with four threads."""
import torch
from common import loop
torch.set_num_threads(4); torch.manual_seed(0); torch.use_deterministic_algorithms(True)
V, D = 97, 128
class M(torch.nn.Module):
    def __init__(s):
        super().__init__(); s.e = torch.nn.Embedding(V, D); s.p = torch.nn.Parameter(torch.randn(48, D) * 0.02); s.b = torch.nn.ModuleList(torch.nn.TransformerEncoderLayer(D, 4, 256, 0.0, batch_first=True, norm_first=True) for _ in range(2)); s.o = torch.nn.Linear(D, V)
    def forward(s, t):
        x = s.e(t) + s.p; k = torch.nn.Transformer.generate_square_subsequent_mask(48)
        for b in s.b: x = b(x, src_mask=k)
        return s.o(x)
m = M(); opt = torch.optim.AdamW(m.parameters(), 1e-3)
def step(i):
    t = (torch.arange(49)[None] * (torch.arange(16)[:, None] + 1 + i % 23) + i) % V; l = torch.nn.functional.cross_entropy(m(t[:, :-1]).reshape(-1, V), t[:, 1:].reshape(-1))
    opt.zero_grad(); l.backward(); opt.step(); return l.detach().numpy().tobytes() + m.o.weight.detach().numpy().tobytes()
loop(step)
