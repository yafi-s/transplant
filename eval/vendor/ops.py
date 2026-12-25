"""ops.py            one hash per operation, from a fresh start
ops.py NAME       do NAME once between two SIGUSR1, for step.c, and print its hash
ops.py =NAME      the same with an operation of ../w/torch_ops.py, on the same numbers as the frozen program; one thread, because step.c follows one"""
import ctypes, hashlib, sys
import torch
torch.set_num_threads(1); torch.manual_seed(0); F = torch.nn.functional
p, g = torch.randn(20000), torch.randn(20000); c = torch.randn(20000).abs() + 0.01; a, b = torch.randn(64, 128), torch.randn(128, 128); m1 = 0.1 * g; m2 = 0.001 * g * g
def adamw(**k): w = torch.nn.Parameter(p.clone()); o = torch.optim.AdamW([w], 1e-3, **k); w.grad = g.clone(); o.step(); return w.detach()
OPS = dict(adamw=adamw, adamw_not_foreach=lambda: adamw(foreach=False), sqrt=lambda: c.sqrt(), sqrt_inplace=lambda: c.clone().sqrt_(), rsqrt=lambda: c.rsqrt(), reciprocal=lambda: c.reciprocal(), div=lambda: g / c, div_scalar=lambda: g / 0.0316227766, addcdiv=lambda: torch.addcdiv(p, m1, c, value=-1e-3), addcmul=lambda: torch.addcmul(p, g, g, value=1e-3), lerp=lambda: p.lerp(g, 0.1), mul=lambda: p * 0.999,
           exp=lambda: g.exp(), log=lambda: c.log(), sin=lambda: g.sin(), tanh=lambda: g.tanh(), gelu=lambda: F.gelu(g), softmax=lambda: F.softmax(a, -1), layer_norm=lambda: F.layer_norm(a, (128,)), matmul=lambda: a @ b, pow=lambda: c.pow(1.7), norm=lambda: a.norm(dim=-1))
sha = lambda t: hashlib.sha256(t.contiguous().numpy().tobytes()).hexdigest()[:16]
if len(sys.argv) > 1:
    f = OPS.get(sys.argv[1])
    if sys.argv[1][0] == "=": g = {}; exec(open(__file__.replace("vendor/ops.py", "w/torch_ops.py")).read().split("for i in itertools")[0], g); torch.set_num_threads(1); f = g["OPS"][sys.argv[1][1:]]
    f(); f(); r = ctypes.CDLL(None)["raise"]; r(10); t = f(); r(10); print(sys.argv[1], sha(t))
else:
    for n, f in OPS.items(): print(n, sha(f()), flush=True)
