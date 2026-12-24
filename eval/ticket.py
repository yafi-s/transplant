#!/usr/bin/env python3
"""Runners cannot be chosen, so each one says what it is by uploading a small artifact, and all of one kind share the work.
ticket.py KIND NAME CLOCK      wait until everyone has had time to register, then print "rank=R total=N" among tickets KIND-* made before the deadline"""
import json, os, subprocess, sys, time
kind, me, clock = sys.argv[1], sys.argv[2], int(sys.argv[3]); deadline = clock + 150
time.sleep(max(0, deadline + 15 - time.time())); l = []
for page in range(1, 6):
    x = json.loads(subprocess.run(["gh", "api", f"repos/{os.environ['GITHUB_REPOSITORY']}/actions/runs/{os.environ['GITHUB_RUN_ID']}/artifacts?per_page=100&page={page}"], capture_output=True, text=True, check=True).stdout)["artifacts"]; l += x
    if len(x) < 100: break
import datetime
t = sorted(a["name"] for a in l if a["name"].startswith(kind + "-") and datetime.datetime.fromisoformat(a["created_at"].replace("Z", "+00:00")).timestamp() <= deadline)
print(f"rank={t.index(me) if me in t else -1} total={len(t)}"); print("tickets", t, file=sys.stderr)
