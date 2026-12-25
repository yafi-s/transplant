"""Diagnostic, not part of the results: the same inputs over and over, one hash per operation. After a move to another CPU a changed
hash names the operation that computes something else there."""
import hashlib, itertools, sys
import torch
F = torch.nn.functional; torch.set_num_threads(4); torch.manual_seed(0)
a, b, c = torch.randn(64, 128), torch.randn(128, 128), torch.randn(64, 128).abs() + 0.01; q = torch.randn(16, 4, 48, 32); mask = torch.nn.Transformer.generate_square_subsequent_mask(48); y = torch.arange(64); p = torch.randn(20000); g = torch.randn(20000)
def adamw():
    w = torch.nn.Parameter(p.clone()); o = torch.optim.AdamW([w], 1e-3); w.grad = g.clone(); o.step(); return w.detach()
def grad(f):
    x = a.clone().requires_grad_(); f(x).sum().backward(); return x.grad
L = torch.nn.TransformerEncoderLayer(128, 4, 256, 0.0, batch_first=True, norm_first=True)
OPS = dict(matmul=lambda: a @ b, linear=lambda: F.linear(a, b, b[0]), relu=lambda: F.relu(a), gelu=lambda: F.gelu(a), softmax=lambda: F.softmax(a, -1), log_softmax=lambda: F.log_softmax(a, -1), layer_norm=lambda: F.layer_norm(a, (128,)), layer_norm_grad=lambda: grad(lambda x: F.layer_norm(x, (128,)) * a),
           attention=lambda: F.scaled_dot_product_attention(q, q, q), attention_mask=lambda: F.scaled_dot_product_attention(q, q, q, attn_mask=mask), cross_entropy_grad=lambda: grad(lambda x: F.cross_entropy(x, y)), softmax_grad=lambda: grad(lambda x: F.softmax(x, -1) * a), adamw=adamw, sqrt=lambda: c.sqrt(), rsqrt=lambda: c.rsqrt(), reciprocal=lambda: c.reciprocal(),
           exp=lambda: a.exp(), log=lambda: c.log(), sin=lambda: a.sin(), tanh=lambda: a.tanh(), div=lambda: a / c, addcdiv=lambda: torch.addcdiv(a, a, c), sum=lambda: a.sum(0), mean=lambda: a.mean(-1), layer=lambda: L(a[None, :48]).detach(), bmm=lambda: q @ q.transpose(-1, -2), pow=lambda: c.pow(1.7), norm=lambda: a.norm(dim=-1))
for i in itertools.count():
    n = list(OPS)[i % len(OPS)]; sys.stdout.write(f"{i} {n} {hashlib.sha256(OPS[n]().contiguous().numpy().tobytes()).hexdigest()[:16]}\n"); sys.stdout.flush()
