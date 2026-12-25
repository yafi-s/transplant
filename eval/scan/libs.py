#!/usr/bin/env python3
"""libs.py programs     start every program of the evaluation for a few seconds; which files with code does it map? Prints "PROGRAM FILE" lines."""
import os, subprocess, sys, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import harness as h
h.RUN = "/tmp/run"
for p in h.ALL:
    if p["constructed"]: continue
    c = h.launch(p, f"/tmp/run/{p['name']}/live"); time.sleep(p["warm"] + 1); f = set()
    for m in h.members(c.pid):
        for l in h.read(f"/proc/{m}/maps").decode(errors="replace").splitlines():
            x = l.split()
            if "x" in x[1] and len(x) > 5 and x[5].startswith("/"): f.add(os.path.realpath(x[5]))
    h.kill(c.pid); c.wait()
    for x in sorted(f): print(p["name"], x, flush=True)
    if not f: print(p["name"], "-", h.read(f"/tmp/run/{p['name']}/live/err")[-200:], file=sys.stderr)
