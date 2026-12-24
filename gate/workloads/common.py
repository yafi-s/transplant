"""Every workload prints 'i hash' lines from a deterministic computation, so an interrupted run can be compared with an uninterrupted one."""
import hashlib, sys, time
def loop(step, pause=0.0, n=10**9):
    h = hashlib.sha256()
    for i in range(n):
        h.update(step(i)); sys.stdout.write(f"{i} {h.hexdigest()[:16]}\n"); sys.stdout.flush()
        if pause: time.sleep(pause)
