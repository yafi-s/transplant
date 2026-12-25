#!/usr/bin/env python3
"""generate.py [--check] RUN... [--rivals RUN...] [--vendor RUN...]    write the section of the registered run in RESULTS.md, and paper/eval-numbers.tex, from eval/records/RUN

RUN...       the halves of the registered run
--rivals     runs with Dr.avx or Intel SDE on the same snapshots. CRIU and transplant are repeated there; those repeats are shown beside the rival and never added to the main numbers
--vendor     runs between machines that all have AVX-512
--check      write into a temporary folder instead, to look at, and do not insist on one version of the tool

Every number comes from the records through table.py. A macro without a value is written as \\pending{?}, so that nothing old stays behind."""
import json, os, re, subprocess, sys, tempfile
H = os.path.dirname(os.path.abspath(__file__)); arg = {"main": [], "--rivals": [], "--vendor": []}; at = "main"; check = "--check" in sys.argv
for x in sys.argv[1:]:
    if x in arg: at = x
    elif x != "--check": arg[at].append(x)
if not arg["main"] or not all(re.fullmatch(r"\d+", r) and os.path.isdir(f"{H}/records/{r}") for r in sum(arg.values(), [])): sys.exit(__doc__ + "\n\nEvery RUN must be a number with records in eval/records/ (save.sh puts them there).")
runs = arg["main"]; out = tempfile.mkdtemp() if check else None
def read(runs):
    with tempfile.TemporaryDirectory() as t:
        f = os.path.join(t, "n.json"); text = subprocess.run([sys.executable, f"{H}/table.py"] + [f"{H}/records/{r}" for r in runs], capture_output=True, text=True, encoding="utf8", check=True, env={**os.environ, "EVAL_JSON": f, "PYTHONIOENCODING": "utf8"}).stdout
        return json.load(open(f)), text
j, table = read(runs); rival = {r: read([r])[0] for r in arg["--rivals"]}; vendor = {r: read([r])[0] for r in arg["--vendor"]}
if not check:
    tools = {x["tool"] for x in (j, *rival.values(), *vendor.values())}; assert len(tools) == 1 and ";" not in j["tool"], f"different versions of the tool: {tools}"
    assert not j["repeats"], f"{j['repeats']} wakes were made twice in the main runs; a repeat must not be counted"
def beside(m):
    r = next((x["methods"] for x in rival.values() if m in x["methods"]), None); return (r[m]["real"], r.get("transplant", {}).get("real"), r.get("criu", {}).get("real")) if r else (None, None, None)
def move(prog, d, m):
    l = [x["moves"][prog][d][m] for x in vendor.values() if m in x["moves"].get(prog, {}).get(d, {})]; return [sum(x[0] for x in l), sum(x[1] for x in l)] if l else None
P = j["programs"]; real = [n for n, p in P.items() if not p["constructed"]]; M = j["methods"]; of = lambda x: f"{x[0]} of {x[1]}" if x and x[1] else None; num = lambda x, d=2: None if x is None else f"{x:.{d}f}" if x >= 0.095 else f"{x:.2g}"
bad = lambda n: sum(v for k, v in P[n]["outcomes"].items() if k != "identical"); out_of = lambda k: sum(P[n]["outcomes"].get(k, 0) for n in real)
short = lambda c: " ".join(w for w in re.sub(r"\((R|TM)\)| CPU| @.*", "", c).replace("INTEL XEON PLATINUM", "Intel Xeon Platinum").split() if w != "Processor" and not w.endswith("-Core"))
fl = [(n, P[n]["first_line"]) for n in real if P[n]["first_line"]["woken"]]; mid = lambda k: sorted(x[k] for _, x in fl if x[k] is not None); median = lambda l: None if not l else (l[(len(l) - 1) // 2] + l[len(l) // 2]) / 2
macros = [("EvalTool", re.split(r"[,;]", j["tool"])[0], "commit of the tool"), ("EvalPrograms", str(len(real)), "real programs"), ("EvalConstructed", str(len(P) - len(real)), "constructed programs"), ("EvalSnapshots", str(sum(j["snapshots"].values())), "all snapshots"), ("EvalSnapshotsReal", str(j["snapshots"]["real"]), "of real programs"),
          ("EvalTargets", ", ".join(short(c) + (" with AVX-512 hidden" if c in j["sources"] else "") for c in j["targets"]), "CPUs without AVX-512"), ("EvalSources", ", ".join(map(short, j["sources"])), "CPUs that froze"), ("EvalWindow", "/".join(f"{w:g}" for w in j["window"] if w), "seconds watched"),
          ("EvalCriu", of(M.get("criu", {}).get("real")), "plain CRIU, real programs"), ("EvalPass", of(M.get("transplant", {}).get("real")), "transplant, first wakes, real programs"), ("EvalPassConstructed", of(M.get("transplant", {}).get("constructed")), "transplant, constructed programs"),
          ("EvalCached", of(M.get("transplant+cached", {}).get("real")), "second wakes, real programs"), ("EvalDravx", of(beside("dravx")[0]), "Dr.avx attached, real programs"), ("EvalDravxBeside", of(beside("dravx")[1]), "transplant in the same run"), ("EvalSde", of(beside("sde")[0]), "Intel SDE attached, real programs"), ("EvalSdeBeside", of(beside("sde")[1]), "transplant in the same run"), ("EvalControl", of(j["control"]["real"]), "plain CRIU onto AVX-512"),
          ("EvalWrong", str(out_of("different")), "real programs, wrong line"), ("EvalDead", str(out_of("dead")), "died"), ("EvalHang", str(out_of("stalled")), "hung"), ("EvalRefused", str(out_of("restore_failed")), "not restored"), ("EvalProgramsClean", str(sum(1 for n in real if not bad(n) and sum(P[n]["outcomes"].values()))), "real programs without any failure"),
          ("EvalSpeed", num(j["geomean"]), "geometric mean of the medians, against a fresh start"), ("EvalSpeedOf", str(j["geomean_of"]), "programs in that mean"), ("EvalSpeedMin", num(min((P[n]["speed"][0] for n in real if P[n]["speed"]), default=None)), "slowest program"), ("EvalSpeedMax", num(max((P[n]["speed"][0] for n in real if P[n]["speed"]), default=None)), "fastest program"),
          ("EvalFirstLine", num(median(mid("woken"))), "median over programs, s to the first new line, first wake"), ("EvalFirstLineAgain", num(median(mid("again"))), "second wake"), ("EvalFirstLineFresh", num(median(mid("fresh"))), "fresh start")]
macros += [(f"Eval{k}{w}{t}", of(move(p, d, m)), f"{p}, {d}, both with AVX-512, {m}") for k, p in (("Drift", "torch_tf"), ("Frame", "in_handler frozen inside")) for w, d in (("AmdIntel", "AMD to Intel"), ("IntelAmd", "Intel to AMD"), ("IntelIntel", "Intel to Intel"), ("AmdAmd", "AMD to AMD")) for t, m in (("Criu", "criu"), ("Ours", "transplant"))]
stamp = f"runs {', '.join(sum(arg.values(), []))}"; tex = f"% Written by eval/generate.py from the records of {stamp}. Do not edit.\n" + "".join(f"\\newcommand{{\\{k}}}{{{v.replace('%', chr(92) + '%') if v else chr(92) + 'pending{?}'}}}  % {c}\n" for k, v, c in macros)
row = lambda n: f"{n.replace('_', chr(92) + '_')} & {P[n]['criu'][0]}/{P[n]['criu'][1]} & {P[n]['outcomes'].get('identical', 0)}/{sum(P[n]['outcomes'].values())} & {P[n]['lines'][0]:,} & {num(P[n]['speed'][0]) if P[n]['speed'] else '--'} \\\\\n"
tex += "\\newcommand{\\EvalTable}{%\n\\begin{tabular}{lrrrr}\\toprule\nProgram & CRIU & \\sys & Lines & Speed \\\\ \\midrule\n" + "".join(map(row, real)) + "\\midrule\n" + "".join(row(n) for n in P if P[n]["constructed"]) + "\\bottomrule\\end{tabular}}\n"
d = dict((k, v) for k, v, _ in macros); o = [f"Tool: {j['tool']}. Written by `generate.py` from the records of {', '.join(f'[{r}](records/{r}/table.md)' for r in runs)}; the plan is [`PLAN.md`](PLAN.md).\n",
     f"{j['snapshots']['real']} snapshots of {len(real)} real programs and {j['snapshots']['constructed']} of {len(P) - len(real)} constructed ones, frozen on {d['EvalSources']}, woken on {d['EvalTargets']} ({j['machines']} machines), watched for {d['EvalWindow']} s.\n",
     "| First wakes that pass | " + " | ".join(M) + " | control |", "|---|" + "---:|" * (len(M) + 1), *(f"| {k} programs | " + " | ".join(of(v[k]) or "-" for v in M.values()) + f" | {of(j['control'][k]) or '-'} |" for k in ("real", "constructed")), "",
     f"`transplant+cached` are second wakes. Failures of transplant among real programs: {d['EvalWrong']} with a wrong line, {d['EvalDead']} dead, {d['EvalHang']} hung, {d['EvalRefused']} not restored.\n",
     f"Speed against a fresh start on the same machine: geometric mean of the medians of {j['geomean_of']} real programs **{d['EvalSpeed']}**, from {d['EvalSpeedMin']} to {d['EvalSpeedMax']}. Programs without a passing wake have none.\n",
     "| Program | Snapshots | Plain CRIU | transplant | Other outcomes | Second wakes | Lines checked, fewest | Speed (lowest to highest) | First line, s: woken, again, fresh |", "|---|---:|---:|---:|---|---:|---:|---:|---|"]
names = dict(different="wrong line", dead="dead", stalled="hung", restore_failed="not restored", harness_error="script error"); sec = lambda x: "-" if x is None else f"{x:.2f}"
for n, p in P.items(): s = p["speed"]; f = p["first_line"]; o.append(f"| {n}{' (constructed)' if p['constructed'] else ''} | {p['snapshots']} | {of(p['criu']) or '-'} | {of([p['outcomes'].get('identical', 0), sum(p['outcomes'].values())]) or '-'} | {', '.join(f'{v} {names[k]}' for k, v in p['outcomes'].items() if k != 'identical')} | {of(p['cached']) or '-'} | {p['lines'][0]:,} | {f'{num(s[0])} ({num(s[1])} to {num(s[2])})' if s else '-'} | {sec(f['woken'])}, {sec(f['again'])}, {sec(f['fresh'])} |")
i = table.find("## Every failure of transplant"); o += ["", "### Every failure of transplant\n", "\n".join(re.sub(r" tool: `.*", "", l) for l in table[i:].split("\n## ")[0].split("\n")[2:] if l.startswith("- ")) or "None."]
if j["not_captured"] or j["skipped"]: o += ["", f"Not captured: {len(j['not_captured'])}. Program and machine pairs not reached before the time limit: {j['skipped']}. See the tables of the runs."]
link = lambda r: f"[{r}](records/{r}/table.md)"
if rival: o += ["", "### Other tools, on the same snapshots\n", "| Run | Wakes of real programs that pass |", "|---|---|"] + [f"| {link(r)} | " + ", ".join(f"{m} {of(v['real'])}" for m, v in x["methods"].items() if v["real"][1]) + " |" for r, x in rival.items()]
if vendor: o += ["", "### Moves between two CPUs that both have AVX-512\n", "| Run | Program | Direction | Plain CRIU | transplant |", "|---|---|---|---:|---:|"] + [f"| {link(r)} | {p} | {d} | {of(v.get('criu')) or '-'} | {of(v.get('transplant')) or '-'} |" for r, x in vendor.items() for p, q in x["moves"].items() for d, v in sorted(q.items())]
md = "\n".join(o); R = f"{H}/RESULTS.md"; s = open(R, encoding="utf8").read(); b, e = "<!-- registered run: begin -->", "<!-- registered run: end -->"; assert b in s and e in s, "RESULTS.md has no place for the registered run"
s = s[:s.index(b) + len(b)] + "\n" + md + "\n" + s[s.index(e):]
for path, text in ((f"{out}/RESULTS.md" if check else R, s), (f"{out}/eval-numbers.tex" if check else f"{H}/../paper/eval-numbers.tex", tex)): open(path, "w", encoding="utf8", newline="\n").write(text); print(path)
