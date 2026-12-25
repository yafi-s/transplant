#!/usr/bin/env python3
"""table.py RESULTS_DIR...    Markdown tables from the raw records, of one run or of several that share the same snapshots. Nothing is dropped: whatever has no
result is listed at the end. With EVAL_JSON=FILE the numbers behind the tables are written there too, for generate.py."""
import collections, glob, json, math, os, statistics as S, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from programs import ALL
RUNS = sys.argv[1:]; DIRS = [d for D in RUNS for d in sorted(glob.glob(f"{D}/*/"))]; rid = lambda d: (os.path.basename(os.path.dirname(d[:-1])) + "/" if len(RUNS) > 1 else "") + os.path.basename(d[:-1]); rows, fresh, skipped, selft, hosts = [], [], [], [], {}
def lines(p): return [json.loads(l) for l in open(p)] if os.path.exists(p) else []
cap = {json.dumps(r, sort_keys=True): r for D in RUNS for f in glob.glob(f"{D}/*/capture.jsonl") + glob.glob(f"{D}/capture.jsonl") for r in lines(f)}.values()
for d in DIRS:
    if not os.path.exists(d + "host.json"): continue
    h = json.load(open(d + "host.json")); hosts[d] = h
    for n, l in (("wake", rows), ("fresh", fresh), ("skipped", skipped), ("selftest", selft)): l += [dict(r, host=h["cpu"], a512=h["avx512"], res=rid(d)) for r in lines(f"{d}{n}.jsonl")]
at = {(r["artifact"], r["prog"], r["snap"]): r["where"] for r in rows if "where" in r}
for r in rows: r.setdefault("where", at.get((r["artifact"], r["prog"], r["snap"]), {}))   # a fault of our script left it out; the snapshot is the same for every method
def wilson(k, n):
    if not n: return "-"
    z = 1.96; p = k / n; c = (p + z * z / 2 / n) / (1 + z * z / n); w = z * math.sqrt(p * (1 - p) / n + z * z / 4 / n / n) / (1 + z * z / n); return f"{k}/{n} ({100 * max(0, c - w):.0f}-{100 * min(1, c + w):.0f} %)"
def cell(l): c = collections.Counter(r["result"] for r in l); return "-" if not l else f"**{c['identical']}**/{len(l)}" + "".join(f", {c[k]} {k.replace('_', ' ')}" for k in ("different", "dead", "stalled", "restore_failed", "harness_error") if c[k])
med = lambda l: S.median(l) if l else None
T = [r for r in rows if not r["a512"]]; C = [r for r in rows if r["a512"] and r["method"] == "criu"]; methods = [m for m in ("criu", "transplant", "transplant+source", "transplant+cached", "transplant+third", "transplant+trap", "transplant+soft", "sde", "dravx") + tuple(sorted({r["method"] for r in rows if "@" in r["method"]})) if any(r["method"] == m for r in T)]
def tool():
    """The commit the tool was built from, and the last commit of main with the same src/, if git can tell."""
    import subprocess
    git = lambda *a: subprocess.run(["git", *a], capture_output=True, text=True, cwd=os.path.dirname(os.path.abspath(__file__))).stdout.strip(); o = []
    for c in sorted({open(f).read().strip() for d in DIRS for f in glob.glob(f"{d}commit") if d in hosts and any(m.startswith("transplant") for m in hosts[d]["methods"])}):
        t = git("rev-parse", f"{c}:src"); m = next((x for x in git("log", "--first-parent", "--format=%h", "-400", git("merge-base", c, "origin/main") or c).split() if git("rev-parse", f"{x}:src") == t), None) if t else None; o.append(f"{c[:7]}" + (f", src/ as in main at {m}" if m else ""))
    return "; ".join(o) or "unknown"
print(f"Tool: {tool()}. Woken on: {', '.join(sorted({r['host'] for r in T})) or 'no machine without AVX-512'}. A snapshot is one freezing; a wake is one attempt to restore it. One snapshot can be woken several times.\n")
print("## Outcome per program\n\nBold: alive at the end of the window with every line identical to what the original printed. Everything else is a failure. The numbers in the columns of the methods are wakes.\n")
print("| Program | Snapshots taken | Threads at / near AVX-512 | " + " | ".join(methods) + " | control: CRIU, AVX-512 host |"); print("|---|---:|---:|" + "---|" * (len(methods) + 1))
real = {p["name"] for p in ALL if not p["constructed"]}
for p in ALL:
    n = p["name"]; k = [r for r in cap if r.get("ok") and r["prog"] == n]; w = [r["where"] for r in k if "threads" in r["where"]]
    if any(r["prog"] == n for r in list(cap) + rows): print(f"| {n}{' (constructed)' if p['constructed'] else ''} | {len(k)} | {sum(x['at'] for x in w)} / {sum(x['near'] for x in w)} of {sum(x['threads'] for x in w)} | " + " | ".join(cell([r for r in T if r["method"] == m and r["prog"] == n]) for m in methods) + f" | {cell([r for r in C if r['prog'] == n])} |")
print("\n## Totals\n\n| | " + " | ".join(methods) + " | control |"); print("|---|" + "---|" * (len(methods) + 1)); ident = lambda l: wilson(sum(r["result"] == "identical" for r in l), len(l))
good = {(r["artifact"], r["prog"], r["snap"]) for r in C if r["result"] == "identical"}
print("| All real programs | " + " | ".join(ident([r for r in T if r["method"] == m and r["prog"] in real]) for m in methods) + f" | {ident([r for r in C if r['prog'] in real])} |")
print("| Only snapshots whose control was identical | " + " | ".join(ident([r for r in T if r["method"] == m and r["prog"] in real and (r["artifact"], r["prog"], r["snap"]) in good]) for m in methods) + " | |")
print("| Only snapshots with a thread at or near AVX-512 | " + " | ".join(ident([r for r in T if r["method"] == m and r["prog"] in real and r["where"].get("at", 0) + r["where"].get("near", 0) > 0]) for m in methods) + " | |")
print("| Constructed programs | " + " | ".join(ident([r for r in T if r["method"] == m and r["prog"] not in real]) for m in methods) + f" | {ident([r for r in C if r['prog'] not in real])} |")
print("\nBrackets: 95 % Wilson interval, treating snapshots as independent although several come from one run.\n\n## transplant in detail\n")
print("Speed: lines per second of a woken program, in the last third of the time watched, divided by the same of the same program started from scratch on the same machine in the same job. Wakes and fresh starts alternate; each pair gives one ratio. Median, and lowest to highest.\n")
print("| Program | Lines checked (fewest, median) | Speed against a fresh start | Pairs | Woken, lines/s | Fresh, lines/s | Traps | Instructions in software | Ambiguous (runs) | Rewound | Fresh start prints the same as the original |"); print("|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|")
gm = []; g3 = lambda v: f"{v:,.0f}" if abs(v) >= 1000 else f"{v:.3g}"; span = lambda v: f"**{g3(med(v))}** ({g3(min(v))} to {g3(max(v))})" if v else "-"
for p in ALL:
    n = p["name"]; w = [r for r in T if r["method"] == "transplant" and r["prog"] == n and r["result"] != "restore_failed"]
    if not w: continue
    f = [r for r in fresh if r["prog"] == n and not r["a512"]]; pr = {(r["res"], r.get("artifact"), r.get("pair")): r["rate"] for r in f if r["alive"]}; v = []
    for r in w:
        a = r.get("late_rate"); b = pr.get((r["res"], r["artifact"], r["snap"]))
        if r["result"] == "identical" and a is not None and b: v.append((a / b, a, b))
    if v and n in real: gm.append((med([x[0] for x in v]), n))
    st = [r["stats"] for r in w if r.get("stats")]; q = lambda k: f"{med([s[k] for s in st]):.0f}" if st else "-"; gl = [r.get("good_lines", 0) for r in w]
    print(f"| {n} | {min(gl)}, {med(gl):.0f} | {span([x[0] for x in v])} | {len(v)} | {span([x[1] for x in v])} | {span([x[2] for x in v])} | {q('traps')} | {q('executed')} | {sum(s['ambiguous'] > 0 for s in st)}/{len(st)} | {q('rewound')} | " + ("-" if not f else "crashed" if not all(r["alive"] for r in f) else "yes" if all(r["same_as_truth"] for r in f) else "no, from line " + str(min(r["first_bad"]["line"] for r in f if r["first_bad"]))) + " |")
if gm:
    where = " and ".join(sorted({r["host"] for r in T})); left = [p["name"] for p in ALL if not p["constructed"] and p["name"] not in {n for _, n in gm} and any(r["prog"] == p["name"] for r in T)]
    print(f"\nGeometric mean of the medians of {len(gm)} real programs: **{math.exp(sum(math.log(x) for x, _ in gm) / len(gm)):.2f}**, on {where}. " + (f"Without a speed, because no wake passed: {', '.join(left)}." if left else ""))
kd = [r for r in T if r["method"] == "transplant+cached"]
if kd:
    print("\n### Second wakes\n\nThe same snapshot again, with the translations of the first wake beside it.\n\n| Program | Wakes | Outcome | Lines checked (fewest) | Traps, first wake | Traps, second wake | Speed, second divided by first |\n|---|---:|---|---:|---:|---:|---:|"); one = {(r["res"], r["artifact"], r["prog"], r["snap"]): r for r in T if r["method"] == "transplant"}
    for p in ALL:
        w = [r for r in kd if r["prog"] == p["name"]]; f1 = [one.get((r["res"], r["artifact"], r["prog"], r["snap"])) for r in w]; tr = lambda l: span([r["stats"]["traps"] for r in l if r and r.get("stats")])
        if w: print(f"| {p['name']} | {len(w)} | {cell(w)} | {min(r.get('good_lines', 0) for r in w)} | {tr(f1)} | {tr(w)} | {span([r['late_rate'] / o['late_rate'] for r, o in zip(w, f1) if o and r['result'] == o['result'] == 'identical' and o.get('late_rate')])} |")
fs = {(f["res"], f.get("artifact"), f["prog"], f.get("pair")): f["start_up"] for f in fresh if f.get("start_up") and f["alive"]}; wc = {(r["res"], r["artifact"], r["prog"], r["snap"]): r["start_up"] for r in T if r["method"] == "transplant+cached" and r["result"] == "identical"}
cs = [(r["prog"], r["start_up"], fs[k], wc.get(k)) for r in T if (k := (r["res"], r["artifact"], r["prog"], r["snap"])) in fs and r["method"] == "transplant" and r["result"] == "identical" and r.get("start_up")]
if cs:
    print("\n### Cold start\n\nSeconds from starting the wake (CRIU's restore included) or the program, to the first whole new line and to 90 % of steady speed. \"Woken again\": the translations of an earlier wake lie beside the snapshot. Median (lowest to highest).\n\n| Program | Pairs | First line: woken | woken again | from scratch | 90 % speed: woken | woken again | from scratch |\n|---|---:|---:|---:|---:|---:|---:|---:|")
    for p in ALL:
        c = [x for x in cs if x[0] == p["name"]]; col = lambda i, k: span([x[i][k] for x in c if x[i] and x[i].get(k) is not None]) + (f", never in {sum(bool(x[i]) and x[i].get(k) is None for x in c)}" if any(x[i] and x[i].get(k) is None for x in c) else "")
        if c: print(f"| {p['name']} | {len(c)} | " + " | ".join(col(i, k) for k in ("first_line", "to_90") for i in (1, 3, 2)) + " |")
md = [m for m in ("transplant+trap", "transplant+soft") if any(r["method"] == m for r in T)]
if md:
    print("\n### What translation and running the model inside the program contribute\n\nSpeed against the same fresh starts. trap: the software model stays outside the program. soft: nothing is translated.\n\n| Program | transplant | " + " | ".join(m.split("+")[1] for m in md) + " |\n|---|---:|" + "---:|" * len(md))
    pr = {(r["res"], r.get("artifact"), r["prog"], r.get("pair")): r["rate"] for r in fresh if r["alive"]}
    for p in ALL:
        c = [span([r["late_rate"] / pr[r["res"], r["artifact"], r["prog"], r["snap"]] for r in T if r["method"] == m and r["prog"] == p["name"] and r["result"] in ("identical", "stalled") and r.get("late_rate") is not None and pr.get((r["res"], r["artifact"], r["prog"], r["snap"]))]) for m in ["transplant"] + md]
        if any(x != "-" for x in c): print(f"| {p['name']} | " + " | ".join(c) + " |")
av = [m for m in dict.fromkeys(r["method"] for r in T) if m.startswith("transplant@")]
if av:
    print("\n## Builds compared, same snapshots\n\n| Program | Snapshot | " + " | ".join(["transplant"] + av) + " |"); print("|---|---|" + "---|" * (len(av) + 1))
    for k in sorted({(r["prog"], r["artifact"], r["snap"]) for r in T if r["method"] in av}): print(f"| {k[0]} | {k[1]} snap{k[2]} | " + " | ".join(cell([r for r in T if r["method"] == m and (r["prog"], r["artifact"], r["snap"]) == k]) for m in ["transplant"] + av) + " |")
print("\n## A fresh start on each CPU against the original run\n\nNo snapshot involved: does the program itself print the same on both machines?\n\n| Program | Original on | Fresh on | Same | Lines compared |\n|---|---|---|---|---:|")
F = collections.defaultdict(list); [F[r["prog"], r.get("truth_from"), r["host"] + ("" if r["a512"] else " (no AVX-512)")].append(r) for r in fresh]
for k in sorted(F, key=str): v = F[k]; b = [r["first_bad"]["line"] for r in v if r.get("first_bad")]; print(f"| {k[0]} | {k[1]} | {k[2]} | {sum(r['same_as_truth'] for r in v)}/{len(v)}{', first difference at line ' + str(min(b)) if b else ''} | {min(r.get('lines_checked') or 0 for r in v)} |")
X = [r for r in rows if r["a512"]]
if any(r["method"] != "criu" for r in X):
    vendor = lambda c: "Intel" if "intel" in c.lower() else "AMD"; xm = list(dict.fromkeys(r["method"] for r in X)); print("\n## Between machines that both have AVX-512\n\n| Program | From | To | " + " | ".join(xm) + " |\n|---|---|---|" + "---|" * len(xm))
    for k in sorted({(r["prog"], vendor(r["src"]), vendor(r["host"])) for r in X}): print(f"| {k[0]} | {k[1]} | {k[2]} | " + " | ".join(cell([r for r in X if r["method"] == m and (r["prog"], vendor(r["src"]), vendor(r["host"])) == k]) for m in xm) + " |")
ap = [r for r in rows if r.get("approximations")]
if ap:
    print("\n### Keeping the approximations of the CPU before\n\nSpeed: steady lines per second under transplant divided by those of the same snapshot under plain CRIU on the same machine.\n\n| Program | From | To | Wakes | Instructions replaced | Places left alone | Search, ms | Speed against plain CRIU | Wakes that loaded more code later |\n|---|---|---|---:|---:|---:|---:|---:|---:|"); cr = collections.defaultdict(list)
    for r in rows:
        if r["method"] == "criu" and r.get("late_rate"): cr[r["res"], r["artifact"], r["prog"], r["snap"]].append(r["late_rate"])
    vendor = lambda c: "Intel" if "intel" in c.lower() else "AMD"; g = collections.defaultdict(list); [g[r["prog"], vendor(r["src"]), vendor(r["host"]) + ("" if r["a512"] else ", no AVX-512")].append(r) for r in ap]
    for k, l in sorted(g.items()): t = lambda x: [sum(a[x] for a in r["approximations"]) for r in l]; v = [r["late_rate"] / med(c) for r in l if r.get("late_rate") and (c := cr.get((r["res"], r["artifact"], r["prog"], r["snap"])))]; print(f"| {k[0]} | {k[1]} | {k[2]} | {len(l)} | {span(t('places'))} | {span(t('unsure'))} | {span(t('ms'))} | {span(v)} | {sum(bool(r.get('code_loaded_later')) for r in l)} |")
KINDS = [("transplant", "Failures of transplant (first and second wakes" + (", third ones" if "transplant+third" in methods else "") + ")"), ("old", "Failures of the older version that is woken for comparison"), ("trap", "Failures of the control with the software model outside the program (`transplant+trap`)"), ("soft", "Failures of the software-only control (`transplant+soft`), which is not the normal mode"),
         ("criu", "Failures of plain CRIU between machines that both have AVX-512")]
def failures():
    """Every wake that did not pass, by kind, each with its method. Plain CRIU on machines without AVX-512 is left out: there it is what we compare with."""
    o = {k: [] for k, _ in KINDS}
    for r in T + C + [r for r in X if r["method"] != "criu"]:
        m = r["method"]
        if r["result"] == "identical" or not (m.startswith("transplant") or m == "criu" and r["a512"]): continue
        what = {"different": "wrong line", "stalled": "stalled (fewer than 3 lines)", "restore_failed": "not restored", "harness_error": "our own script failed"}.get(r["result"], r["result"])
        o["criu" if m == "criu" else "old" if "@" in m else "trap" if "+trap" in m else "soft" if "+soft" in m else "transplant"].append((f"- `{m}`: **{r['prog']}** `{r['artifact']}/{r['prog']}/{r['snap']}`, from {r['src']}, woken on {r['host']}{' with AVX-512' if r['a512'] else ''} (`{r['res']}`): {what}" + (f" after {r['died_after']} s" if r.get("died_after") is not None else "")
            + f", {r.get('good_lines') or 0} good lines; first bad: {json.dumps(r.get('first_bad'))}" + (f"; stats {json.dumps(r['stats'])}" if r.get("stats") else "") + (f"; kernel {r['kernel']}" if r.get("kernel") else "") + (f"; {r['error']}" if r.get("error") else "") + (f"; {r['complaints']}" if r.get("complaints") else ""), f" tool: `{(r.get('tool') or '')[-300:]!r}` stderr: `{(r.get('err') or '')[-200:]!r}`" if m != "criu" else ""))
    return o
F = failures()
for k, title in KINDS: print(f"\n## {title}: {len(F[k]) or 'none'}\n"); print("\n".join(a + b for a, b in F[k]))
print("\n## How the other tools failed (most common last words)\n")
for m in [m for m in methods if not m.startswith("transplant")]:
    c = collections.Counter((r["result"], tuple(str(x)[:110] for x in (r.get("kernel") or [])[:1]), str(r.get("attach_exit")), (r.get("tool") or "").strip()[-160:]) for r in T if r["method"] == m and r["result"] != "identical")
    for k, v in c.most_common(6): print(f"- {m}: {v} x {k}")
sc = [dict(r, res=rid(d)) for d in DIRS for r in lines(d + "scratch.jsonl")]
if sc:
    print("\n## Programs started from scratch by the other tools\n\nSpeed: steady lines per second divided by those of the same program woken by transplant on the same machine.\n\n| Program | Tool | Runs | Alive | Prints what the original printed | Lines compared | Lines/s | Speed against transplant |\n|---|---|---:|---:|---:|---:|---:|---:|")
    for k in sorted({(r["prog"], r["method"]) for r in sc}):
        l = [r for r in sc if (r["prog"], r["method"]) == k]; v = [r["rate"] / med(w) for r in l if r["rate"] and (w := [x["late_rate"] for x in T if x["method"] == "transplant" and x["result"] == "identical" and x.get("late_rate") and (x["res"], x["prog"], x["artifact"]) == (r["res"], r["prog"], r["artifact"])])]; print(f"| {k[0]} | {k[1]} | {len(l)} | {sum(r['alive'] for r in l)} | {sum(r['same_as_truth'] and bool(r['lines_checked']) for r in l)} | {min(r['lines_checked'] or 0 for r in l)} | {span([r['rate'] for r in l])} | {span(v)} |")
print("\n## Self-test of the other tools on these machines\n"); 
for k, v in collections.Counter(json.dumps({x: r.get(x) for x in ("method", "test", "alive", "first_line", "line_100", "attach_exit", "tool_mapped")} | dict(output=bool(r.get("more_output") or r.get("lines")), said="" if r["method"] == "sde" else r["tool"][-250:])) for r in selft).items(): print(f"- {v} x {k}")
print("\n## Every wake\n\n<details><summary>All of them, with the number of lines checked</summary>\n\n| Program | Snapshot | From | To | Method | Outcome | Lines checked | Seconds | Died after |\n|---|---|---|---|---|---|---:|---:|---:|")
for r in sorted(rows, key=lambda r: (r["a512"], r["prog"], r["artifact"], r["snap"], r["method"])): print(f"| {r['prog']} | {r['artifact']} {r['snap']} | {r['src']} | {r['host']} | {('control' if r['method'] == 'criu' else r['method'] + ', AVX-512 host') if r['a512'] else r['method']} | {r['result']} | {r.get('good_lines', 0)} | {r.get('seconds', 0)} | {r.get('died_after') or ''} |")
print("\n</details>")
print("\n## Not captured, not woken\n"); [print(f"- {json.dumps(r)}") for r in list(cap) if r.get("error") or r.get("original_alive_at_end") is False]
seen = {(r["artifact"], r["prog"], r["snap"], r["method"]) for r in T}
for r in skipped: print(f"- time limit: {r['src']}/{r['prog']} {r['methods']} on {r['res']}")
print("\nMachines: " + "; ".join(f"{a} ({'AVX-512' if b else 'no AVX-512'}) x{v}" for (a, b), v in collections.Counter((h["cpu"], h["avx512"]) for h in hosts.values()).items()))
if os.environ.get("EVAL_JSON"):
    P = lambda l: [sum(r["result"] == "identical" for r in l), len(l)]; tally = lambda m, ok: P([r for r in T if r["method"] == m and ok(r["prog"])]); prog = {}
    fp = {(f["res"], f.get("artifact"), f["prog"], f.get("pair")): f["rate"] for f in fresh if f["alive"]}
    for p in ALL:
        n = p["name"]; w = [r for r in T if r["method"] == "transplant" and r["prog"] == n]; v = [r["late_rate"] / b for r in w if r["result"] == "identical" and r.get("late_rate") is not None and (b := fp.get((r["res"], r["artifact"], n, r["snap"])))]
        if not w and not any(r["prog"] == n for r in cap): continue
        k = [r["start_up"] for r in w if r["result"] == "identical" and r.get("start_up")]; c = [r for r in T if r["method"] == "transplant+cached" and r["prog"] == n]; g = [f["start_up"] for f in fresh if f["prog"] == n and not f["a512"] and f["alive"] and f.get("start_up")]; first = lambda l: med([x["first_line"] for x in l if x.get("first_line") is not None])
        # wakes of the same snapshots by an older version in the same jobs: medians, and the median of old / new over pairs
        su = lambda want: {(r["res"], r["artifact"], r["snap"]): r["start_up"]["first_line"] for r in T if r["prog"] == n and want(r["method"]) and r["result"] == "identical" and r.get("start_up") and r["start_up"]["first_line"] is not None}
        new1, new2, old1, old2, third = su(lambda m: m == "transplant"), su(lambda m: m == "transplant+cached"), su(lambda m: "@" in m and "+" not in m), su(lambda m: "@" in m and m.endswith("+cached")), su(lambda m: m == "transplant+third")
        pair = lambda a, b: med([a[k] / b[k] for k in a if k in b and b[k]]); start = dict(old=[med(list(old1.values())), med(list(old2.values()))], third=med(list(third.values())), second_same=med([new2[k] for k in third if k in new2]), gain=[pair(old1, new1), pair(old2, new2)], pairs=[len(old1.keys() & new1.keys()), len(old2.keys() & new2.keys())]) if old1 or third else None
        prog[n] = dict(start=start, constructed=p["constructed"], what=p["what"], snapshots=sum(bool(r.get("ok")) and r["prog"] == n for r in cap), outcomes=dict(collections.Counter(r["result"] for r in w)), criu=P([r for r in T if r["method"] == "criu" and r["prog"] == n]), control=P([r for r in C if r["prog"] == n]), cached=P(c), lines=[min((r.get("good_lines", 0) for r in w), default=0), med([r.get("good_lines", 0) for r in w])],
                       speed=[med(v), min(v), max(v), len(v)] if v else None, speed_from={u: med([r["late_rate"] / b for r in w if r["result"] == "identical" and ("AMD" in r["src"]) == (u == "AMD") and r.get("late_rate") is not None and (b := fp.get((r["res"], r["artifact"], n, r["snap"])))]) for u in ("AMD", "Intel")}, late_rate=med([r["late_rate"] for r in w if r["result"] == "identical" and r.get("late_rate") is not None]), first_line_from={v: [first([r["start_up"] for r in l if r["result"] == "identical" and ("AMD" in r["src"]) == (v == "AMD")]) for l in (w, c)] for v in ("AMD", "Intel")}, first_line=dict(woken=first(k), again=first([r["start_up"] for r in c if r["result"] == "identical"]), fresh=first(g)), traps=med([r["stats"]["traps"] for r in w if r.get("stats")]), traps_again=med([r["stats"]["traps"] for r in c if r.get("stats")]))
    vend = lambda c: "AMD" if "AMD" in c else "Intel"; moves = {}
    for r in rows:
        if r["a512"]: x = moves.setdefault(r["prog"] + ("" if r["prog"] != "in_handler" else " frozen inside" if r["where"].get("alarm_blocked") else " frozen outside"), {}).setdefault(f"{vend(r['src'])} to {vend(r['host'])}", {}).setdefault(r["method"], [0, 0]); x[0] += r["result"] == "identical"; x[1] += 1
    names = {k: [n for n, q in prog.items() if q["constructed"] == (k == "constructed")] for k in ("real", "constructed")}; sp = [q["speed"][0] for q in prog.values() if q["speed"] and not q["constructed"]]
    json.dump(dict(tool=tool(), targets=sorted({r["host"] for r in T}), sources=sorted({r["src"] for r in cap if r.get("src")}), machines=len({r["res"] for r in T}), window=sorted({h.get("window") for h in hosts.values()}, key=str), methods={m: {k: tally(m, lambda n: n in names[k]) for k in names} for m in methods}, control={k: P([r for r in C if r["prog"] in names[k]]) for k in names},
                   snapshots={k: sum(bool(r.get("ok")) and r["prog"] in names[k] for r in cap) for k in names}, not_captured=[r for r in cap if r.get("error")], skipped=len(skipped), moves=moves, failures=[[title, [a for a, _ in F[k]]] for k, title in KINDS if F[k] or k not in ("trap", "old", "soft") or k == "old" and any("@" in m for m in methods) or k == "soft" and "transplant+soft" in methods], repeats=len(rows) - len({(r['artifact'], r['prog'], r['snap'], r['method'], r['a512']) for r in rows}), geomean=math.exp(sum(map(math.log, sp)) / len(sp)) if sp else None, geomean_of=len(sp), programs=prog,
                   scratch=[{k: r.get(k) for k in ("prog", "method", "alive", "rate", "lines_checked", "same_as_truth")} for r in sc]), open(os.environ["EVAL_JSON"], "w"), indent=1)
