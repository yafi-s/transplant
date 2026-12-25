#!/usr/bin/env python3
"""plan.py capture RANK TOTAL        programs this machine captures (every program on two machines if there are two)
plan.py wake RANK TOTAL SNAPS      snapshot archives this machine wakes; the others are deleted"""
import glob, json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from programs import ALL, DIAGNOSTIC
q = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "request.json"))); names = [p["name"] for p in ALL if not q.get("programs") or p["name"] in q["programs"]] + [p["name"] for p in DIAGNOSTIC if p["name"] in q.get("diagnostic", [])]; r, n = int(sys.argv[2]), int(sys.argv[3])
if r < 0: sys.exit()
if sys.argv[1] == "capture": print(" ".join(x for i, x in enumerate(names) if r in {(i + c) % n for c in range(q.get("machines_per_program", 2))}))
else:
    part, parts = q.get("part", [1, 1])   # a run can be split into several, each finding machines of its own
    f = sorted(glob.glob(sys.argv[4] + "/*/*.tar.zst"), key=lambda x: (os.path.basename(x), x)); mine = []
    for i, x in enumerate(f):
        if i % parts != part - 1: os.unlink(x); continue
        i //= parts
        if (i % n == r or q.get("every_machine")) and (not q.get("only") or any(o.startswith("/".join(x[:-8].split("/")[-2:]) + "/") for o in q["only"])) and os.path.basename(x)[:-8] in names: mine.append(x)
        else: os.unlink(x)
    print(" ".join("/".join(x[:-8].split("/")[-2:]) for x in mine))
