#!/usr/bin/env python3
"""Runs as root.   harness.py capture OUT PROG...     start each program, snapshot it at random moments, let it run on
                harness.py wake SNAPS OUT METHODS PROG...   wake every snapshot of these programs with each method and compare with the truth
                harness.py selftest OUT METHODS        can the attaching tools attach to an ordinary process here at all?"""
import bisect, glob, json, os, random, re, shutil, signal, struct, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from programs import ALL, BY, ENV
RUN = "/opt/t/run"; HERE = os.path.dirname(os.path.abspath(__file__)); rng = random.SystemRandom()
WINDOW = float(os.environ.get("EVAL_WINDOW", 30)); SNAPSHOTS = int(os.environ.get("EVAL_SNAPSHOTS", 3)); MIN_LINES = 3; CRIU = ["--file-locks"]; CONTROLS = os.environ.get("EVAL_CONTROLS", "").split()
def read(p, d=b""):
    try:
        with open(p, "rb") as f: return f.read()
    except OSError: return d
def host():
    c = read("/proc/cpuinfo").decode(); x = subprocess.run(["/tmp/xsave"], capture_output=True, text=True).stdout.splitlines() if os.path.exists("/tmp/xsave") else None; return dict(xsave=x, cpu=re.search(r"model name\s*: (.*)", c)[1].strip(), avx512="avx512f" in c, kernel=os.uname().release, flags=re.search(r"flags\s*: (.*)", c)[1])
def stat(pid):
    s = read(f"/proc/{pid}/stat").decode(errors="replace"); return s.rsplit(")", 1)[1].split() if s else None
def members(sid): return [int(p) for p in os.listdir("/proc") if p.isdigit() and (s := stat(p)) and int(s[3]) == sid and s[0] not in "ZX"]
def alive(pid): s = stat(pid); return bool(s) and s[0] not in "ZX"
def kill(sid):
    """End every process of a session and wait until the last trace is gone: CRIU needs their numbers again."""
    for _ in range(300):
        m = members(sid)
        if not m:
            try: os.waitpid(sid, os.WNOHANG)   # ours, if we started it
            except OSError: pass
            if not any(p.isdigit() and (s := stat(p)) and int(s[3]) == sid for p in os.listdir("/proc")) and not os.path.exists(f"/proc/{sid}"): return
        for p in m:
            try: os.kill(p, signal.SIGKILL)
            except OSError: pass
        time.sleep(0.1)
def out(d, name, **k): print(json.dumps(k), flush=True); open(f"{d}/{name}.jsonl", "a").write(json.dumps(k) + "\n")
def launch(p, live, cmd=None, pid=None):
    shutil.rmtree(live, ignore_errors=True); os.makedirs(live)
    if pid: open("/proc/sys/kernel/pid_max", "w").write("4194304"); open("/proc/sys/kernel/ns_last_pid", "w").write(str(pid))  # numbers that are free on the other machine
    t0 = time.time(); c = subprocess.Popen(cmd or p["cmd"], cwd=live, stdin=subprocess.DEVNULL, stdout=open(f"{live}/log", "wb"), stderr=open(f"{live}/err", "wb"), env={**ENV, **p["env"]}, start_new_session=True); c.t0 = t0; return c

# ---- capture ----
def fields(b):
    p = 0; o = []
    def var():
        nonlocal p; v = s = 0
        while True:
            x = b[p]; p += 1; v |= (x & 127) << s; s += 7
            if x < 128: return v
    while p < len(b):
        t = var(); w = t & 7
        if w == 0: o.append((t >> 3, var()))
        elif w == 2: n = var(); o.append((t >> 3, b[p:p + n])); p += n
        elif w == 1: o.append((t >> 3, struct.unpack_from("<Q", b, p)[0])); p += 8
        else: o.append((t >> 3, struct.unpack_from("<I", b, p)[0])); p += 4
    return o
def rip(core):
    b = read(core); f = lambda m, n: next(v for k, v in m if k == n); e = fields(b[12:12 + struct.unpack_from("<I", b, 8)[0]]); return f(fields(f(fields(f(e, 2)), 2)), 17)
def frames(img, tid):
    """Signal frames on the thread's stack: the kernel marks the register area in them with a magic number, its size and the parts it holds."""
    b = read(f"{img}/core-{tid}.img"); f = lambda m, n: next(v for k, v in m if k == n); sp = f(fields(f(fields(f(fields(b[12:12 + struct.unpack_from("<I", b, 8)[0]]), 2)), 2)), 20); o = []
    try:
        with open(f"/proc/{tid}/mem", "rb", 0) as m:
            m.seek(sp); s = b""
            while len(s) < 1 << 18 and (x := m.read(4096)): s += x
    except OSError: pass
    p = s.find(b"\x53\x58\x50\x46")
    while p >= 0:
        if p >= 464 and len(s) > p + 72: _, ext, feat, size = struct.unpack_from("<IIQI", s, p); o.append(dict(at=hex(sp + p - 464), extended_size=ext, xfeatures=hex(feat), xstate_size=size, xstate_bv=hex(struct.unpack_from("<Q", s, p + 48)[0]), xcomp_bv=hex(struct.unpack_from("<Q", s, p + 56)[0])))
        p = s.find(b"\x53\x58\x50\x46", p + 4)
    return o[:4]
def where(img):
    """For each thread: is the next instruction AVX-512, or is there one among the next 16 in a straight line?"""
    import capstone
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_64); r = []
    for c in glob.glob(f"{img}/core-*.img"):
        tid = int(re.search(r"core-(\d+)", c)[1]); ip = rip(c); k = "other"
        try:
            with open(f"/proc/{tid}/mem", "rb", 0) as f: f.seek(ip); code = f.read(160)
        except (OSError, ValueError, OverflowError): code = b""
        for n, i in enumerate(md.disasm(code, ip)):
            if n >= 16: break
            if i.bytes[0] == 0x62 or i.mnemonic[0] == "k": k = "at" if n == 0 else "near"; break
        r.append(k)
    # SIGALRM is blocked while its handler runs: that is how `in_handler` shows where it was stopped.
    alarm = sum(int(re.search(rb"SigBlk:\s*(\w+)", read(f"/proc/{os.path.basename(c)[5:-4]}/status") or b"SigBlk: 0")[1], 16) >> 13 & 1 for c in glob.glob(f"{img}/core-*.img"))
    return dict(threads=len(r), at=r.count("at"), near=r.count("near"), alarm_blocked=alarm, frames=[x for c in glob.glob(f"{img}/core-*.img") for x in frames(img, os.path.basename(c)[5:-4])][:8])
def hook(live, snap):
    if os.environ.get("CRTOOLS_SCRIPT_ACTION") != "post-dump": return   # every process is still stopped at this point
    shutil.rmtree(f"{snap}/live", ignore_errors=True); subprocess.run(["cp", "-a", live, f"{snap}/live"], check=True)
    try: w = where(f"{snap}/img")
    except Exception as e: w = dict(error=repr(e))
    json.dump(w, open(f"{snap}/where.json", "w"))
def freeze(d, live, pid, k, wait):
    """One snapshot, after `wait` seconds. The program goes on afterwards."""
    time.sleep(wait); s = f"{d}/snap{k}"; os.makedirs(f"{s}/img"); open(f"{d}/hook.sh", "w").write(f"#!/bin/sh\nexec python3 {HERE}/harness.py hook {live} {s}\n"); os.chmod(f"{d}/hook.sh", 0o755)
    r = subprocess.run(["criu", "dump", "-t", str(pid), "-D", f"{s}/img", "-o", "dump.log", "--leave-running", "--cpu-cap=cpu", "--action-script", f"{d}/hook.sh"] + CRIU, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=240)
    return r.returncode == 0 and os.path.exists(f"{s}/where.json")
def moment(s): w = json.load(open(f"{s}/where.json")); return None if "threads" not in w else "inside" if w["alarm_blocked"] else "outside"
def capture(o, names):
    h = host(); os.makedirs(o, exist_ok=True); json.dump(h, open(f"{o}/host.json", "w"))
    for name in names:
        p = BY[name]; d = f"{RUN}/{name}"; shutil.rmtree(d, ignore_errors=True); live = f"{d}/live"; base = 1_000_000 + 20_000 * list(BY).index(name) + rng.randrange(9000)
        c = launch(p, live, pid=base); t0 = time.time(); lines = lambda: read(f"{live}/log").count(b"\n")
        while time.time() - t0 < 90 and (time.time() - t0 < p["warm"] or lines() < 3) and c.poll() is None: time.sleep(0.2)
        if c.poll() is not None or lines() < 3: out(o, "capture", prog=name, error="did not start", err=read(f"{live}/err")[-300:].decode(errors="replace")); kill(c.pid); continue
        good = 0
        for k in range(SNAPSHOTS):
            want = (p["moments"] + [None] * SNAPSHOTS)[k]; wait = rng.uniform(0.3, 4); ok, s, tries = freeze(d, live, c.pid, k, wait), f"{d}/snap{k}", 1
            while ok and want and tries < 80 and moment(s) != want: shutil.rmtree(s); wait = rng.uniform(0.05, 0.4); ok = freeze(d, live, c.pid, k, wait); tries += 1   # not the state we want: again, a moment later
            err = [] if ok else [l for l in read(f"{s}/img/dump.log").decode(errors="replace").splitlines() if "Error" in l][:3]
            meta = dict(prog=name, snap=k, pid=c.pid, ok=ok, after_start=round(time.time() - t0, 2), random_wait=round(wait, 3), src=h["cpu"], error=err, **(dict(wanted=want, tries=tries) if want else {}))
            if ok: meta.update(offset=os.path.getsize(f"{s}/live/log"), where=json.load(open(f"{s}/where.json")), mb=sum(os.path.getsize(f) for f in glob.glob(f"{s}/img/*")) >> 20); good += 1
            else: shutil.rmtree(s, ignore_errors=True)
            if ok: json.dump(meta, open(f"{s}/meta.json", "w"))
            out(o, "capture", **meta)
        time.sleep(WINDOW + 10); up = c.poll() is None; code = c.poll(); kill(c.pid); c.wait(); shutil.copy(f"{live}/log", f"{d}/truth"); out(o, "capture", prog=name, exit_code=code, original_alive_at_end=up, truth_lines=lines(), snapshots=good, err=read(f"{live}/err")[-300:].decode(errors="replace"))
        shutil.rmtree(live); subprocess.run(f"tar -C / -cf - opt/t/run/{name} | zstd -q -T0 -3 --long=27 -o {o}/{name}.tar.zst", shell=True, check=True); shutil.rmtree(d)

# ---- wake ----
def compare(truth, got, off, streams=None):
    """Whole lines only, starting with the line in progress at the snapshot. Two parts of a program may print at their own pace, each with its own first letter
    (`streams`): then the lines of each are compared among themselves, and each has to go on."""
    if streams:
        pick = lambda b, c: b"".join(l for l in b[:b.rfind(b"\n") + 1].splitlines(True) if l[:1] == c); before = got[:off]; p = [(c, compare(pick(truth, c), pick(got, c), len(pick(before, c)))) for c in streams]
        odd = [l for l in got[off:got.rfind(b"\n") + 1].splitlines() if l[:1] not in streams]; bad = next((dict(r["first_bad"], stream=c.decode()) for c, r in p if r["first_bad"]), dict(line=0, got=odd[0][:200].decode(errors="replace"), want="") if odd else None)
        return dict(new_lines=sum(r["new_lines"] for _, r in p), beyond_truth=sum(r["beyond_truth"] for _, r in p), same_before=all(r["same_before"] for _, r in p), good_lines=sum(r["good_lines"] for _, r in p) if all(r["new_lines"] for _, r in p) else 0, first_bad=bad, streams={c.decode(): r["good_lines"] for c, r in p})
    b = got.rfind(b"\n", 0, off) + 1; g = got[b:].split(b"\n")[:-1]; t = truth[b:].split(b"\n")[:-1]; r = dict(new_lines=len(g), beyond_truth=max(0, len(g) - len(t)), same_before=got[:off] == truth[:off])
    for i, (x, y) in enumerate(zip(g, t)):
        if x != y: return dict(r, good_lines=i, first_bad=dict(line=i, got=x[:200].decode(errors="replace"), want=y[:200].decode(errors="replace")))
    return dict(r, good_lines=min(len(g), len(t)), first_bad=None)
SDE, DRAVX = "/opt/rivals/sde/sde64", "/opt/rivals/dravx/bin64/dravx"
def watch(path, seconds, up, off=0, before=0.0, seen=None):
    """Follow a log for `seconds`. Returns the outcome of `up`, and how the program got going. Times count from the start of the restore or of the program;
    `before` is what had already passed when watching began, `seen` how long the log was at moments before that."""
    t0 = time.time(); seen = (seen or []) + [(before, os.path.getsize(path))]; dead = None
    while (t := time.time() - t0) < seconds:
        n = os.path.getsize(path)
        if n != seen[-1][1]: seen.append((before + t, n))
        if not up(): dead = round(t, 2); break
        time.sleep(0.002 if t < 5 else 0.005)
    end = before + time.time() - t0; got = read(path); return dead, time.time() - t0, got, start_up(seen, got, off, before, end)
def start_up(seen, got, off, before, end):
    """first_line: first whole new line. to_90: from when on the program runs at 90 % of its steady speed, which is that of the last third of the time.
    Speed at a moment is taken over the following second, or over ten lines if that takes longer."""
    ends = []; p = got.find(b"\n", off)
    while p >= 0: ends.append(p + 1); p = got.find(b"\n", p + 1)
    if not ends: return dict(first_line=None, to_90=None, steady=0.0, per_half_second=[])
    T = [x[0] for x in seen]; L = [bisect.bisect_right(ends, x[1]) for x in seen]; at = lambda t: L[max(0, bisect.bisect_right(T, t) - 1)]
    first = next(t for t, n in zip(T, L) if n > 0); a = before + (end - before) * 2 / 3; steady = (at(end) - at(a)) / (end - a) if end > a else 0.0; w = max(1.0, 10 / steady) if steady else None
    to90 = next((t for t in [first] + [x for x in T if x > first] if t + w <= end and at(t + w) - at(t) >= 0.9 * steady * w), None) if steady else None
    return dict(first_line=round(first, 3), to_90=round(to90, 3) if to90 is not None else None, steady=round(steady, 2), per_half_second=[at(before + i / 2 + 0.5) - at(before + i / 2) for i in range(int((end - before) * 2))])
def attach(method, pids, log, how="stopped"):
    """Attach a rival to the restored processes before they execute anything. `stopped`: they are stopped by SIGSTOP meanwhile, as CRIU leaves them, and go on afterwards. That is
    enough for SDE. DynamoRIO cannot attach to a process stopped like that, so for it (`frozen`) they are put into a frozen cgroup and SIGSTOP is lifted; when the
    cgroup thaws, the attaching tool's own stop comes first."""
    g = "/sys/fs/cgroup/rival"
    if how == "frozen":
        os.makedirs(g, exist_ok=True); open(f"{g}/cgroup.freeze", "w").write("0")
        for p in pids: open(f"{g}/cgroup.procs", "w").write(str(p))
        open(f"{g}/cgroup.freeze", "w").write("1"); t = time.time()
        while "frozen 1" not in read(f"{g}/cgroup.events").decode() and time.time() - t < 5: time.sleep(0.01)
        for p in pids: os.kill(p, signal.SIGCONT)
    ps = [subprocess.Popen([SDE, "-future", "-attach-pid", str(p)] if method == "sde" else [DRAVX, "-verbose", "-attach", str(p)], stdout=log, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, start_new_session=True) for p in pids]; t = time.time()
    if how == "frozen": time.sleep(0.5); open(f"{g}/cgroup.freeze", "w").write("0")   # by now its PTRACE_ATTACH is pending; it is seen before any instruction of the program
    while time.time() - t < 10 and any(q.poll() is None for q in ps):
        if how == "frozen" and time.time() - t > 3: break   # Dr.avx stays until the program ends
        time.sleep(0.1)
    r = dict(attach_how=how, attach_exit=[q.poll() for q in ps], attach_seconds=round(time.time() - t, 1))
    if how == "stopped":
        for p in pids:
            try: os.kill(p, signal.SIGCONT)
            except OSError: pass
    return ps, r
def states(sid, tool):
    """What every thread of a hung tree is doing, seen twice, half a second apart. `syscall` ends with stack pointer and instruction pointer."""
    def at(ip, pid):
        for l in read(f"/proc/{pid}/maps").decode(errors="replace").splitlines():
            a, b = (int(x, 16) for x in l.split()[0].split("-"))
            if a <= ip < b: return f"{l.split()[5] if len(l.split()) > 5 else 'anonymous'} {l.split()[1]}+{ip - a + int(l.split()[2], 16):#x}"
    def look():
        o = []
        for pid in members(sid) + ([tool.pid] if tool else []):
            for t in sorted(os.listdir(f"/proc/{pid}/task"), key=int):
                b = f"/proc/{pid}/task/{t}"; q = read(b + "/syscall").decode().split(); st = read(b + "/status").decode(); v = lambda k: re.search(k + r":\s*(.*)", st); ip = int(q[-1], 16) if len(q) > 2 else None; x = (read(b + "/stat").decode().rsplit(")", 1)[1].split() or [""] * 20)
                o.append(dict(pid=pid, tid=int(t), name=read(b + "/comm").decode().strip(), state=v("State")[1], tracer=v("TracerPid")[1], wchan=read(b + "/wchan").decode(), syscall=" ".join(q), ip=hex(ip) if ip else None, at=at(ip, pid) if ip else None, pending=v("SigPnd")[1], blocked=v("SigBlk")[1], cpu_ticks=int(x[11]) + int(x[12])))
        return o
    try: a = look(); time.sleep(0.5); return [a, look()]
    except Exception as e: return repr(e)
def tail(s, n=1200): return s[-n:].decode(errors="replace")
QUIET = "(output of Intel SDE is not published)"
def wake1(p, m, s, truth, method):
    name = p["name"]; pid = m["pid"]; live = f"{RUN}/{name}/live"; kill(pid); shutil.rmtree(live, ignore_errors=True); subprocess.run(["cp", "-a", f"{s}/live", live], check=True); subprocess.run(["dmesg", "-C"]); img = f"{s}/img"; r = dict(prog=name, snap=m["snap"], src=m["src"], method=method, where=m["where"])
    if method.startswith("transplant") and "+cached" not in method and "+third" not in method:   # the first wake of a snapshot; the others are later ones, with what the first kept beside it
        for f in glob.glob(f"{img}/transplant*.cache"): os.unlink(f)
    log = open(f"{RUN}/{name}/tool.log", "wb+"); t0 = time.time(); tool = None; extra = []; early = []; window = 10 if "@" in method else WINDOW   # an older version is only there to compare its start
    if method.startswith("transplant"):   # transplant@COMMIT is the build of that commit; +trap keeps the software model outside the program, +soft translates nothing
        tool = subprocess.Popen([method.split("+")[0].replace("@", "-"), "wake", img, "--"] + CRIU, stdout=log, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, env={**os.environ, "TRANSPLANT_STATS": "1", **{f"TRANSPLANT_{x.upper()}": "1" for x in method.split("+")[1:] if x not in ("cached", "third", "source")}, **({"TRANSPLANT_SOURCE": "intel" if "intel" in m["src"].lower() else "amd"} if "+source" in method else {})}, start_new_session=True)
        while time.time() - t0 < 120 and tool.poll() is None and b"transplant: woke" not in read(log.name):   # the program may print before we notice that it runs
            n = os.path.getsize(f"{live}/log")
            if not early or n != early[-1][1]: early.append((time.time() - t0, n))
            time.sleep(0.002)
        restored = b"transplant: woke" in read(log.name)
    else:
        c = subprocess.run(["criu", "restore", "-D", img, "-o", "restore.log", "--cpu-cap=none", "-d"] + CRIU + ([] if method == "criu" else ["--leave-stopped"]), stdout=log, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, timeout=120); restored = c.returncode == 0
        if restored and method != "criu": ps, a = attach(method, members(pid), log, "frozen" if method == "dravx" else "stopped"); r.update(a); extra = ps
    r["restore_seconds"] = round(time.time() - t0, 3)
    if not restored:
        e = [l for f in ("restore.log", "wake.log") for l in read(f"{img}/{f}").decode(errors="replace").splitlines() if "Error" in l][:4]; kill(pid); r.update(result="restore_failed", error=e, tool=tail(read(log.name))); return r
    code = lambda: {l.split(None, 5)[5] for q in members(pid) for l in read(f"/proc/{q}/maps").decode(errors="replace").splitlines() if "x" in l.split()[1] and "/" in l}; before = code(); after = set(); near_end = time.time() + window - 1
    def up():
        if not alive(pid): return False
        if time.time() > near_end and not after: after.update(code())   # once, near the end
        return True
    dead, end, got, r["start_up"] = watch(f"{live}/log", window, up, m["offset"], time.time() - t0, early); r["code_loaded_later"] = sorted(after - before)[:20]
    if dead is None and got.count(b"\n", m["offset"]) < MIN_LINES: r["hang"] = states(pid, tool)
    kill(pid)
    for q in extra:
        try: os.killpg(q.pid, signal.SIGKILL)
        except OSError: pass
    if tool:
        try: r["tool_exit"] = tool.wait(20)
        except subprocess.TimeoutExpired: tool.kill(); r["tool_exit"] = "hung"
    r.update(compare(truth, got, m["offset"], p.get("streams"))); r.update(died_after=dead, seconds=round(end, 2), rate=round(got[m["offset"]:].count(b"\n") / end, 2), late_rate=r["start_up"]["steady"] if dead is None else None)
    if r["first_bad"]:
        b = got.rfind(b"\n", 0, m["offset"]) + 1; r["after_first_bad"] = b"\n".join(got[b:].split(b"\n")[r["first_bad"]["line"]:][:25]).decode(errors="replace")[:2500]
        r["crash_report"] = "\n".join(read(f).decode(errors="replace")[:9000] for f in glob.glob(f"{live}/hs_err*.log")[:1])
    r["result"] = "different" if r["first_bad"] or not r["same_before"] else "dead" if dead is not None else "identical" if r["good_lines"] >= MIN_LINES else "stalled"
    r["kernel"] = [re.sub(r"^\[[^]]*\] *", "", l) for l in subprocess.run(["dmesg"], capture_output=True, text=True).stdout.splitlines() if "trap" in l or "segfault" in l][:3]; tl = read(log.name).decode(errors="replace")
    if tool:
        x = re.search(r"(\d+) traps, (\d+) instructions executed, (\d+) upper halves cleared, (\d+) ambiguous, (\d+) rewound", tl); r["stats"] = dict(zip(("traps", "executed", "cleared", "ambiguous", "rewound"), map(int, x.groups()))) if x else None
        e = re.search(r"^transplant: ms after the start: (.*)$", tl, re.M); r["steps"] = {k: int(v) for k, v in re.findall(r"([^,]+?) (\d+)(?:, |$)", e[1])} if e else None
        e = re.search(r"^transplant: events (\[.*\])$", tl, re.M); r["events"] = e[1] if e else None   # where the time of a wake goes
        r["approximations"] = [dict(places=int(a), ms=float(b), unsure=int(c or 0)) for a, b, c in re.findall(r"keeping the approximations of the CPU before: (\d+) instructions in process \d+, ([\d.]+) ms(?:; (\d+) (?:possible )?places outside)?", tl)]
        r["cache"] = sorted((os.path.basename(f), os.path.getsize(f)) for f in glob.glob(f"{img}/transplant*.cache")); x = re.search(r"(\d+) functions translated", tl); r["functions"] = int(x[1]) if x else None; r["complaints"] = [l[:300] for l in tl.splitlines() if re.search("not modelled|cannot|panick|Error|error", l)][:5]
    if method == "sde":   # its messages may also end up in the program's output
        r["tool"] = QUIET; r.pop("after_first_bad", None); r.pop("crash_report", None)
        if r["first_bad"]: r["first_bad"] = dict(r["first_bad"], got=QUIET)
    elif method == "dravx" or r["result"] != "identical": r["tool"] = tail(tl.encode(), 9000 if method.startswith("transplant") else 1200); r["err"] = tail(read(f"{live}/err"), 400); r["err_first"] = read(f"{live}/err")[m.get("err_offset", 0):][:700].decode(errors="replace") if method == "dravx" else None
    return r
def fresh(o, p, truth, src, cpu, pair=None):
    """The same program started from scratch on this machine: its speed, and whether it even computes the same thing here."""
    if not p["fresh"]: return
    live = f"{RUN}/{p['name']}/live"; c = launch(p, live, p["fresh"]); dead, _, g, su = watch(f"{live}/log", max(15, p["warm"] + 12), lambda: c.poll() is None, 0, time.time() - c.t0); up = dead is None; err = tail(read(f"{live}/err"), 300); kill(c.pid); c.wait()
    x = compare(truth, g, 0, p.get("streams")) if truth else {}; out(o, "fresh", prog=p["name"], artifact=src, truth_from=cpu, pair=pair, alive=up, lines_checked=x.get("good_lines"), rate=su["steady"], start_up=su, same_as_truth=not x.get("first_bad"), first_bad=x.get("first_bad"), err=err)
def scratch(o, p, truth, src, cpu, method):
    """The program started from scratch by a rival, which makes it take the AVX-512 path: SDE says that the CPU has everything. Dr.avx does not pretend, so most
    programs choose their AVX2 code under it. For speed against `transplant`, whose woken program is on the AVX-512 path too, and to see whether the output is right."""
    live = f"{RUN}/{p['name']}/live"; q = dict(p, env={**p["env"], "LD_LIBRARY_PATH": p["env"].get("LD_LIBRARY_PATH", "") if method == "sde" else ""}); c = launch(q, live, ([SDE, "-future", "--"] if method == "sde" else [DRAVX, "--"]) + p["cmd"])
    dead, _, g, su = watch(f"{live}/log", max(30, p["warm"] * 3), lambda: c.poll() is None); kill(c.pid); c.wait(); x = compare(truth, g, 0, p.get("streams")) if truth else {}
    out(o, "scratch", prog=p["name"], artifact=src, truth_from=cpu, method=method, alive=dead is None, rate=su["steady"], start_up=su, lines_checked=x.get("good_lines"), same_as_truth=not x.get("first_bad"))
def wake(snaps, o, methods, names):
    open("/proc/sys/kernel/core_pattern", "w").write("|/bin/true")   # no crash reports: they keep a dead process around for seconds
    if "sde" in methods and os.environ.get("SDE_ACCEPTED") != "1": sys.exit("Intel SDE needs SDE_ACCEPTED=1, see rivals.sh")
    os.makedirs(o, exist_ok=True); json.dump(dict(host(), window=WINDOW, methods=methods), open(f"{o}/host.json", "w")); limit = time.time() + 60 * float(os.environ.get("EVAL_MINUTES", 60)); done = set(); items = []
    for a in names: src, name = a.split("/"); items.append((src, name))
    for group in ([x for x in methods if x not in ("sde", "dravx")], [x for x in methods if x in ("sde", "dravx")]):   # rivals last: they may be cut short by the time limit, and that is reported
        if not group: continue
        for src, name in items:
            if time.time() > limit: out(o, "skipped", src=src, prog=name, methods=group); continue
            p = BY[name]; d = f"{RUN}/{name}"; shutil.rmtree(d, ignore_errors=True); subprocess.run(["tar", "-C", "/", "--use-compress-program=zstd --long=27", "-xf", f"{snaps}/{src}/{name}.tar.zst"], check=True); truth = read(f"{d}/truth")
            if (src, name) not in done and "criu" in group and "transplant" not in group: fresh(o, p, truth, src, json.load(open(f"{d}/snap0/meta.json"))["src"]); done.add((src, name))
            only = os.environ.get("EVAL_ONLY", "").split()
            for s in sorted(glob.glob(f"{d}/snap*")):
                m = json.load(open(f"{s}/meta.json"))
                if only and f"{src}/{name}/{m['snap']}" not in only: continue
                turn = sorted(group, key=lambda x: "@" not in x) if (m["snap"] + ("AMD" in m["src"])) % 2 else group   # for half of a program's snapshots the older version goes first: 3 come from AMD, 3 from Intel
                for method in [x for x in turn if x != "transplant+third" or m["snap"] == 0 if x not in ("transplant+trap", "transplant+soft") or m["snap"] == 0 and (not CONTROLS or name in CONTROLS)] * int(os.environ.get("EVAL_REPEAT", 1)):
                    try: r = wake1(p, m, s, truth, method)
                    except Exception as e: kill(m["pid"]); r = dict(prog=name, snap=m["snap"], src=m["src"], method=method, where=m["where"], result="harness_error", error=repr(e))
                    out(o, "wake", artifact=src, **r)
                    if method in ("sde", "dravx") and m["snap"] == 0: scratch(o, p, truth, src, m["src"], method)
                    if method == "transplant" and "criu" in group and os.environ.get("EVAL_FRESH") != "0": fresh(o, p, truth, src, m["src"], pair=m["snap"])   # alternating: wake, fresh start, wake, ...
            shutil.rmtree(d, ignore_errors=True)
def selftest(o, methods):
    """On this machine: does the tool run an AVX-512 program that it starts itself, and can it attach to an ordinary running or stopped process?"""
    for method in methods:
        live = f"{RUN}/selftest/live"; tool = [SDE, "-future", "--"] if method == "sde" else [DRAVX, "--"]
        # Programs that use AVX-512 whatever the CPU says, started by the tool itself, and by `transplant run` for comparison
        for name, cmd, env in (("regs", BY["regs"]["cmd"], {}), ("numpy with OpenBLAS told to use AVX-512", BY["np_blas"]["cmd"], dict(OPENBLAS_CORETYPE="SKYLAKEX")), ("bash", BY["bash_loop"]["cmd"], {})):
            for t in (tool, ["/usr/local/bin/transplant", "run", "--"], []):
                # The tools must not pick up the libraries of the prefix.
                c = launch(dict(BY["np_blas"], env={**env, "LD_LIBRARY_PATH": ""}), live, t + cmd)
                time.sleep(12); g = read(f"{live}/log").decode(errors="replace").splitlines(); up = c.poll() is None; kill(c.pid); c.wait()
                out(o, "selftest", method=os.path.basename(t[0]) if t else "no tool", test="starts " + name, alive=up, lines=len(g), **({} if t and t[0] == SDE else dict(first_line=g[0] if g else None, line_100=g[100] if len(g) > 100 else None)), tool=QUIET if t and t[0] == SDE else tail(read(f"{live}/err"), 1500))
        # The last one is the control for the wakes: frozen and restored on this machine, so nothing it needs is missing
        for how in ("running", "stopped", "frozen", "restored here, " + ("frozen" if method == "dravx" else "stopped")):
            c = launch(BY["bash_loop"], live); time.sleep(2); restored = None; log = open(f"{RUN}/selftest/tool.log", "wb+")
            if how.startswith("restored"):
                img = f"{RUN}/selftest/img"; shutil.rmtree(img, ignore_errors=True); os.makedirs(img); q = dict(stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, stdin=subprocess.DEVNULL, timeout=120)
                restored = subprocess.run(["criu", "dump", "-t", str(c.pid), "-D", img, "-o", "dump.log"] + CRIU, **q).returncode; c.wait()
                restored = restored or subprocess.run(["criu", "restore", "-D", img, "-o", "restore.log", "-d", "--leave-stopped"] + CRIU, **q).returncode
            elif how != "running": os.kill(c.pid, signal.SIGSTOP); time.sleep(0.2)
            ps, a = attach(method, [c.pid], log, how.split(", ")[-1]); n = os.path.getsize(f"{live}/log"); time.sleep(8); up = alive(c.pid); more = os.path.getsize(f"{live}/log") - n; mapped = sorted({l.split()[-1] for l in read(f"/proc/{c.pid}/maps").decode().splitlines() if "/opt/rivals" in l})[:4]; kill(c.pid); c.wait()
            for q in ps:
                try: os.killpg(q.pid, signal.SIGKILL)
                except OSError: pass
            out(o, "selftest", method=method, test="attaches to bash, " + how, criu_failed=restored, alive=up, more_output=more, tool_mapped=mapped, tool=QUIET if method == "sde" else tail(read(log.name), 3000), **a)
if __name__ == "__main__":
    a = sys.argv[1:]
    if a[0] == "hook": hook(a[1], a[2])
    elif a[0] == "capture": capture(a[1], a[2:])
    elif a[0] == "wake": wake(a[1], a[2], a[3].split(","), a[4:])
    elif a[0] == "selftest": selftest(a[1], a[2].split(","))
