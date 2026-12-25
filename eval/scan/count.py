#!/usr/bin/env python3
"""count.py RES    tables from the output of run.sh"""
import json, os, sys, collections
R = sys.argv[1]; L = lambda n: {r["file"]: r for r in map(json.loads, open(f"{R}/{n}.jsonl"))}; A = lambda k: "rcp" in k or "rsqrt" in k   # the SSE and AVX ones; the rest is x87
n = lambda r: sum(v for k, v in r.get("sure", {}).items() if A(k)); q = lambda r: sum(v for k, v in r.get("likely", {}).items() if A(k)); x = lambda r: sum(v for k, v in r.get("sure", {}).items() if not A(k)); y = lambda r: sum(v for k, v in r.get("likely", {}).items() if not A(k))
kinds = lambda r: ", ".join(f"{k} {v}" for k, v in sorted((collections.Counter(r.get("sure", {})) + collections.Counter({k: v for k, v in r.get("likely", {}).items() if A(k)})).items()))
P = L("programs"); m = collections.defaultdict(list)
for l in open(f"{R}/programs.txt"): a, f = l.split(); m[a].append(f)
print("## Programs of the evaluation\n\nInstructions in functions with known bounds (sure) and in other code that decodes consistently (likely). Having one does not mean running it. The x87 column counts only sure\nones: their encodings (d9 ff and the like) are also common in jump tables and offsets, so a likely one there is mostly data.\n\n| Program | rcp, rsqrt: sure | likely | x87 | Where |\n|---|---:|---:|---:|---|")
for a, fs in m.items(): h = [P[f] for f in fs if f in P and n(P[f]) + q(P[f]) + x(P[f])]; print(f"| {a} | {sum(map(n, h))} | {sum(map(q, h))} | {sum(map(x, h))} | {'; '.join(os.path.basename(r['file']) + ' (' + kinds(r) + ')' for r in h) or 'none'} |")
for t, f in (("Python wheels", "wheels"), ("Ubuntu packages and what the runner has installed", "system")):
    d = L(f); h = sorted((r for r in d.values() if n(r) + q(r) + x(r)), key=lambda r: -(n(r) + q(r)) * 1000 - x(r)); print(f"\n## {t}\n\n{sum(1 for r in h if n(r) + q(r))} of {len(d)} files with code contain at least one rcp or rsqrt instruction, {sum(1 for r in h if x(r))} at least one x87 function. {sum('error' in r for r in d.values())} could not be read. A further {sum(1 for r in d.values() if not n(r) + q(r) + x(r) and r.get('bytes'))} hold only the bytes.\n\n| File | MB | rcp, rsqrt: sure | likely | x87 | Which |\n|---|---:|---:|---:|---:|---|")
    for r in h[:150]: print(f"| {r['file'].split('site-packages/')[-1]} | {r['mb']} | {n(r)} | {q(r)} | {x(r)} | {kinds(r)} |")
    if len(h) > 150: print(f"\n{len(h) - 150} more in the records.")
