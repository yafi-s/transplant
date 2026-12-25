#!/usr/bin/env python3
"""cpus.py RECORDS... [-- FEATURE_DIRS...]    Which CPU features differ between the machines we met, and which of our programs contain instructions of those features?
RECORDS are searched for host.json files with flags; FEATURE_DIRS hold the output of features.sh."""
import collections, glob, json, os, sys
a = sys.argv[1:]; k = a.index("--") if "--" in a else len(a); cpus = collections.defaultdict(list)
for d in a[:k] + a[k + 1:]:
    for f in glob.glob(f"{d}/**/host.json", recursive=True):
        h = json.load(open(f))
        if "flags" in h: cpus[(" ".join(w for w in h["cpu"].replace("(R)", "").replace("(TM)", "").replace("CPU", "").split() if not w.endswith("-Core") and w not in ("Processor", "@", "2.80GHz")), h["avx512"])].append(set(h["flags"].split()))
C = sorted(cpus, key=lambda c: (c[1], c[0])); has = lambda c, f: "yes" if all(f in s for s in cpus[c]) else "some" if any(f in s for s in cpus[c]) else "-"
kernel = {"nopl", "tsc_known_freq", "constant_tsc", "rep_good", "arch_perfmon", "xtopology", "cpuid", "tsc_reliable", "nonstop_tsc", "aperfmperf", "hypervisor", "extd_apicid", "vmmcall", "tsc_deadline_timer", "arat"}
allf = {f for l in cpus.values() for s in l for f in s} - kernel; diff = sorted(f for f in allf if len({has(c, f) for c in C}) > 1)
name = {"SERIALIZE": "serialize", "SHA": "sha_ni", "PKU": "pku", "MOVDIR64B": "movdir64b", "CLWB": "clwb"}; flag = lambda x: name.get(x.split(" ")[0], x.split(" ")[0].lower())
prog = collections.defaultdict(lambda: collections.defaultdict(set)); lib = {}
for d in a[k + 1:]:
    for f in glob.glob(f"{d}/**/features.jsonl", recursive=True) + glob.glob(f"{d}/features.jsonl"):
        for r in map(json.loads, open(f)): lib[r["file"]] = r
        for l in open(os.path.join(os.path.dirname(f), "programs.txt")): p, q = l.split(); prog[p][""].add(q)
print("## CPU features that differ between the machines we met\n\nFrom /proc/cpuinfo. \"some\": not on every machine of that model, because the provider hides it on some.\n")
short = lambda c: c[0] + ("" if c[1] else " (no AVX-512)")
print("| Feature | " + " | ".join(f"{short(c)}, {len(cpus[c])} seen" for c in C) + " |\n|---|" + "---|" * len(C))
for f in diff:
    if not f.startswith("avx512"): print(f"| {f} | " + " | ".join(has(c, f) for c in C) + " |")
print("\n" + str(sum(f.startswith("avx512") for f in diff)) + " further differing features are parts of AVX-512.\n")
if not lib: sys.exit()
use = collections.defaultdict(lambda: collections.defaultdict(lambda: [0, 0, set()]))
for p, q in prog.items():
    for f in q[""]:
        for where, i in (("sure", 0), ("elsewhere", 1)):
            for x, n in lib.get(f, {}).get(where, {}).items(): u = use[x][p]; u[i] += n; u[2].add(os.path.basename(f))
print("## Which programs contain such instructions\n\nCounted in every file with code that a program maps, in functions with known bounds (sure). Code between functions is counted apart: data there can look like instructions.\nCode generated while the program runs (Java, Node.js, oneDNN) is not in the files. Containing an instruction does not mean running it.\n\n| Feature | Missing on | Programs (sure) | Files | Between functions only |\n|---|---|---|---|---|")
rest = []
for x in sorted(use, key=lambda x: (flag(x) not in diff, x)):
    if flag(x) not in diff: rest.append(x + (" (on every machine)" if has(C[0], flag(x)) == "yes" else "")); continue   # no machine differs in it
    s = {p: u for p, u in use[x].items() if u[0]}; e = sorted(p for p, u in use[x].items() if not u[0]); g = collections.defaultdict(list); [g[u[0]].append(p) for p, u in s.items()]
    miss = [short(c) for c in C if has(c, flag(x)) == "-"]; print(f"| {x} | {'every machine' if len(miss) == len(C) else ', '.join(miss) or 'none'} | {'; '.join(', '.join(sorted(v)) + f' ({n})' for n, v in sorted(g.items(), reverse=True)) or '-'} | {', '.join(sorted({f for u in s.values() for f in u[2]})[:8]) or '-'} | {', '.join(e[:12]) or '-'} |")
print(f"\nAlso found, but no two of our machines differ in them: {', '.join(rest)}. Those that no machine has are chosen by CPU at run time and never run here.")
