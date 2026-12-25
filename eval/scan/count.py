#!/usr/bin/env python3
"""count.py RES    tables from the output of run.sh"""
import json, os, sys, collections
R = sys.argv[1]; L = lambda n: {r["file"]: r for r in map(json.loads, open(f"{R}/{n}.jsonl"))}; n = lambda r: sum(r.get("sure", {}).values()); q = lambda r: sum(r.get("likely", {}).values())
kinds = lambda r: ", ".join(f"{k} {v}" for k, v in sorted((collections.Counter(r.get("sure", {})) + collections.Counter(r.get("likely", {}))).items()))
P = L("programs"); m = collections.defaultdict(list)
for l in open(f"{R}/programs.txt"): a, f = l.split(); m[a].append(f)
print("## Programs of the evaluation\n\nInstructions in functions with known bounds (sure) and in other code that decodes consistently (likely). Having one does not mean running it.\n\n| Program | sure | likely | Where |\n|---|---:|---:|---|")
for a, fs in m.items(): h = [P[f] for f in fs if f in P and n(P[f]) + q(P[f])]; print(f"| {a} | {sum(map(n, h))} | {sum(map(q, h))} | {'; '.join(os.path.basename(r['file']) + ' (' + kinds(r) + ')' for r in h) or 'none'} |")
for t, f in (("Python wheels", "wheels"), ("Ubuntu packages and what the runner has installed", "system")):
    d = L(f); h = sorted((r for r in d.values() if n(r) + q(r)), key=lambda r: -(n(r) + q(r))); print(f"\n## {t}\n\n{len(h)} of {len(d)} files with code contain at least one. {sum('error' in r for r in d.values())} could not be read. A further {sum(1 for r in d.values() if not n(r) + q(r) and r.get('bytes'))} hold only the bytes.\n\n| File | MB | sure | likely | Which |\n|---|---:|---:|---:|---|")
    for r in h[:150]: print(f"| {r['file'].split('site-packages/')[-1]} | {r['mb']} | {n(r)} | {q(r)} | {kinds(r)} |")
    if len(h) > 150: print(f"\n{len(h) - 150} more in the records.")
