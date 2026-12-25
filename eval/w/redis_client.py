"""Starts redis-server as a child and talks to it over a Unix socket. Every reply goes into the hash."""
import os, socket, subprocess, time
from common import loop
if os.path.exists("r.sock"): os.unlink("r.sock")
subprocess.Popen(["/opt/t/bin/redis-server", "--port", "0", "--unixsocket", "r.sock", "--save", "", "--appendonly", "no", "--logfile", "redis.log", "--daemonize", "no"], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL)
s = socket.socket(socket.AF_UNIX)
for _ in range(100):
    try: s.connect("r.sock"); break
    except OSError: time.sleep(0.1)
f = s.makefile("rb")
def reply():
    l = f.readline()
    if not l: raise SystemExit("redis went away")
    if l[:1] == b"$": n = int(l[1:]); return l if n < 0 else l + f.read(n + 2)
    if l[:1] == b"*": return l + b"".join(reply() for _ in range(int(l[1:])))
    return l
def step(i):
    j = i % 500; v = f"value-{i}-" * 20
    q = [("SET", f"k{j}", v), ("GET", f"k{(j * 7) % 500}"), ("STRLEN", f"k{j}"), ("SETBIT", "bits", str(i * 37 % 80000), str(i & 1)), ("BITCOUNT", "bits"), ("LPUSH", "l", v), ("LTRIM", "l", "0", "200"), ("LRANGE", "l", "0", "5"),
         ("ZADD", "z", str(i % 97), f"m{j}"), ("ZRANGE", "z", "0", "9", "WITHSCORES"), ("HSET", "h", f"f{j}", v), ("HGET", "h", f"f{(j * 3) % 500}"), ("INCRBYFLOAT", "f", "0.1"), ("PFADD", "p", v), ("PFCOUNT", "p"), ("APPEND", f"a{j % 9}", "x" * 50), ("GETRANGE", f"a{j % 9}", "0", "99")]
    s.sendall(b"".join(b"*%d\r\n" % len(c) + b"".join(b"$%d\r\n%s\r\n" % (len(a), a.encode()) for a in c) for c in q)); return b"".join(reply() for _ in q)
loop(step)
