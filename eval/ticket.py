#!/usr/bin/env python3
"""Runners cannot be chosen, so each one says what it is by uploading a small artifact, and all of one kind share the work.
ticket.py KIND NAME      everyone of KIND that registered within 150 s of the first one takes part; prints "rank=R total=N". Late ones get rank -1.
A name may hold the CPU vendor (cap-1-amd-3); then it prints vendors=amd,intel,... too, in the order of the ranks"""
import datetime, json, os, subprocess, sys, time
kind, me = sys.argv[1:3]
def tickets():
    l = []
    for page in range(1, 6):
        for n in range(5):
            r = subprocess.run(["gh", "api", f"repos/{os.environ['GITHUB_REPOSITORY']}/actions/runs/{os.environ['GITHUB_RUN_ID']}/artifacts?per_page=100&page={page}"], capture_output=True, text=True)
            if r.returncode == 0: break
            time.sleep(5)
        x = json.loads(r.stdout)["artifacts"]; l += x
        if len(x) < 100: break
    return {a["name"]: datetime.datetime.fromisoformat(a["created_at"].replace("Z", "+00:00")).timestamp() for a in l if a["name"].startswith(kind + "-")}
while me not in (t := tickets()): time.sleep(5)
end = min(t.values()) + 150; time.sleep(max(0, end + 15 - time.time())); t = sorted(n for n, at in tickets().items() if at <= end)
print(f"rank={t.index(me) if me in t else -1} total={len(t)} vendors={','.join('amd' if '-amd-' in n else 'intel' if '-intel-' in n else '' for n in t)}"); print("tickets", t, file=sys.stderr)
