#!/usr/bin/env python3
"""generate.py first|second|third|fourth [--check]    write RESULTS.md's sections of the registered runs, and paper/eval-numbers.tex, from the records of the runs listed in runs.json
generate.py --check RUN...                  a look at any runs, as if they were the main runs of a registered one

The run that is named gives the macros \\EvalPass, \\EvalSpeed and so on, and \\EvalTable. Every other registered run that has been made gives the same macros with its name in
them: \\EvalFirstPass, \\EvalSecondPass, \\EvalThirdPass, ... Besides, whichever run is named:
  \\EvalCompareTable    the speed of each program in the first and the second run
  \\EvalBothTable       the second run in full, with the speeds of the first beside its own
  \\EvalStartTable      the start of each program in the third run: fresh, and woken with the version of the second run and with that of the third, in the same jobs
--check writes into a temporary folder instead, and does not insist on one version of the tool per registered run.

runs.json, for each registered run:
  main      its two halves
  rivals    runs with Dr.avx or Intel SDE on the same snapshots. CRIU and transplant are repeated there; the repeats are shown beside the rival and never added to the main numbers
  vendor    runs between machines that all have AVX-512

Every number comes from the records through table.py. A macro without a value is written as \\pending{?}, so that nothing old stays behind."""
import json, math, os, re, subprocess, sys, tempfile
H = os.path.dirname(os.path.abspath(__file__)); check = "--check" in sys.argv; args = [x for x in sys.argv[1:] if x != "--check"]; REG = json.load(open(f"{H}/runs.json"))
NAMES = ["first", "second", "third", "fourth"]
if len(args) == 1 and args[0] in NAMES: which = args[0]
elif check and args and all(x.isdigit() for x in args): which = "first"; REG = {"first": dict(main=args, rivals=[], vendor=[]), "second": dict(main=[]), "third": dict(main=[]), "fourth": dict(main=[])}
else: sys.exit(__doc__)
for name in NAMES: REG.setdefault(name, dict(main=[], rivals=[], vendor=[]))
for name, spec in REG.items():
    for r in sum(spec.values(), []):
        if not os.path.isdir(f"{H}/records/{r}"): sys.exit(f"no records of run {r}: save.sh {r}")
if not REG[which]["main"]: sys.exit(f"runs.json lists no main runs for the {which} registered run")
of = lambda x: f"{x[0]} of {x[1]}" if x and x[1] else None
num = lambda x: None if x is None else f"{x:.2f}" if x >= 0.095 else f"{x:.2g}"
sec = lambda x: "-" if x is None else f"{x:.2f}"
link = lambda r: f"[{r}](records/{r}/table.md)"
short = lambda c: " ".join(w for w in re.sub(r"\((R|TM)\)| CPU| @.*", "", c).replace("INTEL XEON PLATINUM", "Intel Xeon Platinum").split() if w != "Processor" and not w.endswith("-Core"))
median = lambda l: None if not l else (sorted(l)[(len(l) - 1) // 2] + sorted(l)[len(l) // 2]) / 2
texname = lambda n: n.replace("_", "\\_")
def read(runs):
    with tempfile.TemporaryDirectory() as t:
        f = os.path.join(t, "n.json"); subprocess.run([sys.executable, f"{H}/table.py"] + [f"{H}/records/{r}" for r in runs], stdout=subprocess.DEVNULL, check=True, env={**os.environ, "EVAL_JSON": f, "PYTHONIOENCODING": "utf8"}); return json.load(open(f))
class Run:
    def __init__(self, spec):
        self.spec = spec; self.j = j = read(spec["main"]); self.rival = {r: read([r]) for r in spec["rivals"]}; self.vendor = {r: read([r]) for r in spec["vendor"]}
        if not check:
            tools = {x["tool"] for x in (j, *self.rival.values(), *self.vendor.values())}; assert len(tools) == 1 and ";" not in j["tool"], f"different versions of the tool: {tools}"
            assert not j["repeats"], f"{j['repeats']} wakes were made twice in the main runs; a repeat must not be counted"
        self.P = j["programs"]; self.real = [n for n, p in self.P.items() if not p["constructed"]]; self.M = j["methods"]
    def beside(self, m):
        r = next((x["methods"] for x in self.rival.values() if m in x["methods"]), None); return (r[m]["real"], r.get("transplant", {}).get("real")) if r else (None, None)
    def move(self, prog, d, m):
        l = [x["moves"][prog][d][m] for x in self.vendor.values() if m in x["moves"].get(prog, {}).get(d, {})]; return [sum(x[0] for x in l), sum(x[1] for x in l)] if l else None
    def macros(self):
        """(name without prefix, value, comment)"""
        j, P, real, M = self.j, self.P, self.real, self.M; get = lambda m, k="real": of(M.get(m, {}).get(k)); out_of = lambda k: str(sum(P[n]["outcomes"].get(k, 0) for n in real)); speeds = [P[n]["speed"][0] for n in real if P[n]["speed"]]
        start = {k: [P[n]["first_line"][k] for n in real if P[n]["first_line"][k] is not None] for k in ("fresh", "woken", "again")}; low = lambda l, f=min: num(f(l, default=None))
        o = [("Tool", re.split(r"[,;]", j["tool"])[0], "commit of the tool"), ("Programs", str(len(real)), "real programs"), ("Constructed", str(len(P) - len(real)), "constructed programs"), ("Snapshots", str(sum(j["snapshots"].values())), "all snapshots"), ("SnapshotsReal", str(j["snapshots"]["real"]), "of real programs"),
             ("Targets", ", ".join(short(c) + (" with AVX-512 hidden" if re.search("9V45|9V74|xeon", c, re.I) else "") for c in j["targets"]), "CPUs without AVX-512"), ("Sources", ", ".join(map(short, j["sources"])), "CPUs that froze"), ("Window", "/".join(f"{w:g}" for w in j["window"] if w), "seconds watched"),
             ("Criu", get("criu"), "plain CRIU, real programs"), ("Pass", get("transplant"), "transplant, first wakes, real programs"), ("PassConstructed", get("transplant", "constructed"), "transplant, constructed programs"), ("Cached", get("transplant+cached"), "second wakes, real programs"),
             ("Dravx", of(self.beside("dravx")[0]), "Dr.avx attached, real programs"), ("DravxBeside", of(self.beside("dravx")[1]), "transplant in the same run"), ("Sde", of(self.beside("sde")[0]), "Intel SDE attached, real programs"), ("SdeBeside", of(self.beside("sde")[1]), "transplant in the same run"), ("Control", of(j["control"]["real"]), "plain CRIU onto AVX-512"),
             ("Wrong", out_of("different"), "real programs, wrong line"), ("Dead", out_of("dead"), "died"), ("Hang", out_of("stalled"), "hung"), ("Refused", out_of("restore_failed"), "not restored"), ("ProgramsClean", str(sum(1 for n in real if set(P[n]["outcomes"]) == {"identical"})), "real programs without any failure"),
             ("Speed", num(j["geomean"]), "geometric mean of the medians, against a fresh start"), ("SpeedOf", str(j["geomean_of"]), "programs in that mean"), ("SpeedMin", low(speeds), "slowest program"), ("SpeedMax", low(speeds, max), "fastest program"),
             ("FirstLine", num(median(start["woken"])), "s to the first new line, median over real programs, first wake"), ("FirstLineAgain", num(median(start["again"])), "second wake"), ("FirstLineFresh", num(median(start["fresh"])), "fresh start")]
        for k, w in (("Fresh", "fresh"), ("Woken", "woken"), ("Again", "again")): o += [(f"Start{k}Min", low(start[w]), f"s to the first new line, {dict(fresh='fresh start', woken='first wake', again='second wake')[w]}: the program with the lowest median"), (f"Start{k}Max", low(start[w], max), "the highest")]
        for k, n in (("TorchTf", "torch_tf"), ("TorchMlp", "torch_mlp"), ("TorchConv", "torch_conv")): f = P.get(n, {}).get("first_line", {}); o += [(f"Start{k}{w}", num(f.get(w.lower())), f"{n}, s to the first new line, median, {t}") for w, t in (("Fresh", "fresh start"), ("Woken", "first wake"), ("Again", "second wake"))]
        st = {n: P[n]["start"] for n in real if P[n].get("start")}; mean = lambda l: math.exp(sum(map(math.log, l)) / len(l)) if l else None
        if st:
            for k, i, t in (("Woken", 0, "first wake"), ("Again", 1, "second wake")):
                o += [(f"Old{k}", num(median([x["old"][i] for x in st.values() if x["old"][i]])), f"the older version in the same jobs, {t}: s to the first new line, median over real programs"), (f"Gain{k}", num(mean([x["gain"][i] for x in st.values() if x["gain"][i]])), f"how many times as long it takes, {t}: geometric mean over real programs of the median over pairs")]
        return o + [(f"{k}{w}{t}", of(self.move(p, d, m)), f"{p}, {d}, both with AVX-512, {m}") for k, p in (("Drift", "torch_tf"), ("Frame", "in_handler frozen inside")) for w, d in (("AmdIntel", "AMD to Intel"), ("IntelAmd", "Intel to AMD"), ("IntelIntel", "Intel to Intel"), ("AmdAmd", "AMD to AMD")) for t, m in (("Criu", "criu"), ("Ours", "transplant"))]
    def tex(self, prefix):
        P = self.P; row = lambda n: f"{texname(n)} & {P[n]['criu'][0]}/{P[n]['criu'][1]} & {P[n]['outcomes'].get('identical', 0)}/{sum(P[n]['outcomes'].values())} & {P[n]['lines'][0]:,} & {num(P[n]['speed'][0]) if P[n]['speed'] else '--'} \\\\\n"
        return f"% runs {', '.join(sum(self.spec.values(), []))}\n" + "".join(f"\\newcommand{{\\{prefix}{k}}}{{{v.replace('%', chr(92) + '%') if v else chr(92) + 'pending{?}'}}}  % {c}\n" for k, v, c in self.macros()) + f"\\newcommand{{\\{prefix}Table}}{{%\n\\begin{{tabular}}{{lrrrr}}\\toprule\nProgram & CRIU & \\sys & Lines & Speed \\\\ \\midrule\n" + "".join(map(row, self.real)) + "\\midrule\n" + "".join(row(n) for n in P if P[n]["constructed"]) + "\\bottomrule\\end{tabular}}\n"
    def md(self):
        j, P, M = self.j, self.P, self.M; d = {k: v for k, v, _ in self.macros()}; names = dict(different="wrong line", dead="dead", stalled="hung", restore_failed="not restored", harness_error="script error")
        o = [f"Tool: {j['tool']}. Written by `generate.py` from the records of {', '.join(map(link, self.spec['main']))}; the plan is [`PLAN.md`](PLAN.md).\n",
             f"{j['snapshots']['real']} snapshots of {len(self.real)} real programs and {j['snapshots']['constructed']} of {len(P) - len(self.real)} constructed ones, frozen on {d['Sources']}, woken on {d['Targets']} ({j['machines']} machines), watched for {d['Window']} s.\n",
             "| First wakes that pass | " + " | ".join(M) + " | control |", "|---|" + "---:|" * (len(M) + 1), *(f"| {k} programs | " + " | ".join(of(v[k]) or "-" for v in M.values()) + f" | {of(j['control'][k]) or '-'} |" for k in ("real", "constructed")), "",
             f"`transplant+cached` are second wakes. Failures of transplant among real programs: {d['Wrong']} with a wrong line, {d['Dead']} dead, {d['Hang']} hung, {d['Refused']} not restored.\n",
             f"Speed against a fresh start on the same machine: geometric mean of the medians of {j['geomean_of']} real programs **{d['Speed']}**, from {d['SpeedMin']} to {d['SpeedMax']}. Programs without a passing wake have none.\n",
             "The last three columns: seconds from starting the program, or the wake with CRIU's restore included, to its first whole new line. Medians.\n",
             "| Program | Snapshots | Plain CRIU | transplant | Other outcomes | Second wakes | Lines checked, fewest | Speed (lowest to highest) | Start: fresh | first wake | second wake |", "|---|---:|---:|---:|---|---:|---:|---:|---:|---:|---:|"]
        for n, p in P.items(): s = p["speed"]; f = p["first_line"]; o.append(f"| {n}{' (constructed)' if p['constructed'] else ''} | {p['snapshots']} | {of(p['criu']) or '-'} | {of([p['outcomes'].get('identical', 0), sum(p['outcomes'].values())]) or '-'} | {', '.join(f'{v} {names[k]}' for k, v in p['outcomes'].items() if k != 'identical')} | {of(p['cached']) or '-'} | {p['lines'][0]:,} | {f'{num(s[0])} ({num(s[1])} to {num(s[2])})' if s else '-'} | {sec(f['fresh'])} | {sec(f['woken'])} | {sec(f['again'])} |")
        far = [(n, a, b) for n, p in P.items() for a, b in [(p["first_line_from"]["AMD"][0], p["first_line_from"]["Intel"][0])] if a and b and max(a, b) > 1.5 * min(a, b)]
        if far: o += ["", "First wakes start at very different times depending on where the program was frozen (on AMD, on Intel): " + "; ".join(f"`{n}` {sec(a)} s, {sec(b)} s" for n, a, b in far) + "."]
        for title, l in j["failures"]: o += ["", f"### {title}: {len(l) or 'none'}", *([""] + l if l else [])]
        if j["not_captured"] or j["skipped"]: o += ["", f"Not captured: {len(j['not_captured'])}. Program and machine pairs not reached before the time limit: {j['skipped']}. See the tables of the runs."]
        if self.rival: o += ["", "### Other tools, on the same snapshots\n", "| Run | Wakes of real programs that pass |", "|---|---|"] + [f"| {link(r)} | " + ", ".join(f"{m} {of(v['real'])}" for m, v in x["methods"].items() if v["real"][1]) + " |" for r, x in self.rival.items()]
        if self.vendor: o += ["", "### Moves between two CPUs that both have AVX-512\n", f"Watched for {'/'.join(sorted({format(w, 'g') for x in self.vendor.values() for w in x['window'] if w}))} s after each wake, not {d['Window']} s as in the main runs.\n", "| Run | Program | Direction | Plain CRIU | transplant |", "|---|---|---|---:|---:|"] + [f"| {link(r)} | {p} | {d} | {of(v.get('criu')) or '-'} | {of(v.get('transplant')) or '-'} |" for r, x in self.vendor.items() for p, q in x["moves"].items() for d, v in sorted(q.items())]
        return "\n".join(o)
def compare(a, b):
    """The speed of every program in the first run and in the second: rows of (program, first, second, second / first)"""
    # (generate.py lists them by the vendor the program was frozen on as well: many libraries choose other code on Intel than on AMD)
    s = lambda r, n: (r.P.get(n, {}).get("speed") or [None])[0]; return [(n, s(a, n), s(b, n), s(b, n) / s(a, n) if s(a, n) and s(b, n) else None) for n in b.real]
def place(text, name, md):
    b, e = f"<!-- {name}: begin -->", f"<!-- {name}: end -->"; assert text.count(b) == 1 and text.count(e) == 1, f"RESULTS.md has no place for: {name}"; return text[:text.index(b) + len(b)] + "\n" + md + "\n" + text[text.index(e):]
def starts(second, third):
    """Rows of (program, fresh, second run as published, its version in the third run's jobs, third run) with first and second wakes each"""
    for n in third.real:
        x = third.P[n]; q = x.get("start") or dict(old=[None, None], third=None, gain=[None, None]); f = x["first_line"]; g = second.P.get(n, {}).get("first_line", {}); yield n, f["fresh"], (g.get("woken"), g.get("again")), q["old"], (f["woken"], f["again"], q["third"]), q["gain"]
R = {k: Run(REG[k]) for k in NAMES if REG[k]["main"]}; main = R[which]; tex = "% Written by eval/generate.py. Do not edit.\n"; s = open(f"{H}/RESULTS.md", encoding="utf8").read(); s = place(s, "registered run", R["first"].md())
if "second" in R:
    first, second = R["first"], R["second"]; c = compare(first, second); s = place(s, "second registered run", second.md() + "\n\n### Speed of each program in the first and the second registered run\n\nBoth against a fresh start on the same machine. The snapshots and the machines are different ones. A program frozen on Intel can run other code than the same program frozen on AMD; in the first run chance decided where, so the columns by vendor are the fairer comparison. They were added after the results of the first half were seen.\n\n| Program | First run | Second run | Second / first | Frozen on AMD: first, second | Frozen on Intel: first, second |\n|---|---:|---:|---:|---|---|\n" + "\n".join(f"| {n} | {num(x) or '-'} | {num(y) or '-'} | {num(z) or '-'} | " + " | ".join(", ".join(num(r.P.get(n, {}).get("speed_from", {}).get(u)) or "-" for r in (first, second)) for u in ("AMD", "Intel")) + " |" for n, x, y, z in c)
              + f"\n| **geometric mean** | {num(first.j['geomean'])} | {num(second.j['geomean'])} | | | |")
    tex += "\\newcommand{\\EvalCompareTable}{%\n\\begin{tabular}{lrr}\\toprule\nProgram & First run & Second run \\\\ \\midrule\n" + "".join(f"{texname(n)} & {num(x) or '--'} & {num(y) or '--'} \\\\\n" for n, x, y, _ in c) + f"\\midrule\nGeometric mean & {num(first.j['geomean'])} & {num(second.j['geomean'])} \\\\\n\\bottomrule\\end{{tabular}}}}\n"
    both = lambda n: f"{texname(n)} & {second.P[n]['criu'][0]}/{second.P[n]['criu'][1]} & {second.P[n]['outcomes'].get('identical', 0)}/{sum(second.P[n]['outcomes'].values())} & {second.P[n]['lines'][0]:,} & " + " & ".join(num((r.P.get(n, {}).get("speed") or [None])[0]) or "--" for r in (first, second)) + " \\\\\n"
    tex += "\\newcommand{\\EvalBothTable}{%\n\\begin{tabular}{lrrrrr}\\toprule\n & & & & \\multicolumn{2}{c}{Speed} \\\\\nProgram & CRIU & \\sys & Lines & first & second \\\\ \\midrule\n" + "".join(map(both, second.real)) + f"\\midrule\nGeometric mean & & & & {num(first.j['geomean'])} & {num(second.j['geomean'])} \\\\\n\\midrule\n" + "".join(both(n) for n in second.P if second.P[n]["constructed"]) + "\\bottomrule\\end{tabular}}\n"
for before, this in (("second", "third"), ("third", "fourth")):
    if this not in R: continue
    second, third = R[before], R[this]; c = list(starts(second, third)); d = {k: v for k, v, _ in third.macros()}; ms = lambda x: "-" if x is None else f"{1000 * x:.0f}"
    s = place(s, f"{this} registered run", third.md() + f"\n\n### Time to the first new line{' in the fourth run' if this == 'fourth' else ''}\n\nMilliseconds, medians. \"Older version\" is that of the {before} run, woken in the same jobs on the same snapshots; it is the comparison that counts. The published numbers of the {before} run come from other machines" + (" and were taken with a coarser clock, which made some of them up to 50 ms too long." if before == "second" else ".") + "\n\n| Program | Fresh start | First wake: " + before + " run | older version | **this version** | older / this | Second wake: " + before + " run | older version | **this version** | older / this | Third wake |\n|---|" + "---:|" * 10 + "\n" + "\n".join(f"| {n} | {ms(f)} | {ms(p[0])} | {ms(o[0])} | {ms(t[0])} | {num(g[0]) or '-'} | {ms(p[1])} | {ms(o[1])} | {ms(t[1])} | {num(g[1]) or '-'} | {ms(t[2])} |" for n, f, p, o, t, g in c)
              + f"\n\nOver the real programs: median of the first wakes {d.get('OldWoken')} s with the older version and {d['FirstLine']} s with this one, of the second wakes {d.get('OldAgain')} s and {d['FirstLineAgain']} s. \"older / this\" is the median over pairs from the same snapshot; its geometric mean over the programs is {d.get('GainWoken')} for first and {d.get('GainAgain')} for second wakes. Third wakes were made for one snapshot in three.")
    if this == "third": tex += "\\newcommand{\\EvalStartTable}{%\n\\begin{tabular}{lrrrrr}\\toprule\nProgram & Fresh & \\multicolumn{2}{c}{First wake} & \\multicolumn{2}{c}{Second wake} \\\\ & & older & newer & older & newer \\\\ \\midrule\n" + "".join(f"{texname(n)} & {ms(f)} & {ms(o[0])} & {ms(t[0])} & {ms(o[1])} & {ms(t[1])} \\\\\n" for n, f, p, o, t, g in c) + "\\bottomrule\\end{tabular}}\n"
for k, r in R.items():
    if k != which: tex += r.tex("Eval" + k.capitalize())
tex += main.tex("Eval"); names = re.findall(r"^\\newcommand\{\\(\w+)\}", tex, re.M); assert len(names) == len(set(names)) and all(n.isalpha() for n in names), "two macros have the same name, or TeX would not take one"
out = tempfile.mkdtemp() if check else None
for path, text in ((f"{out}/RESULTS.md" if check else f"{H}/RESULTS.md", s), (f"{out}/eval-numbers.tex" if check else f"{H}/../paper/eval-numbers.tex", tex)): open(path, "w", encoding="utf8", newline="\n").write(text); print(path)
