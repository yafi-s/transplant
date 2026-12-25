"""Summarise hwtest output: counts, then every wrong form with its first counterexample, then unsupported mnemonics."""
import collections, json, re, sys
R = [json.loads(l) for l in open(sys.argv[1])]; c = collections.Counter(r["status"] for r in R); print(dict(c), "cases", sum(r["ran"] for r in R))
for r in R:
    if r["status"] in ("WRONG", "FLAGS"): print(r["status"], r["form"], f'{r["bad"] or r["flagbad"]}/{r["ran"]}', r["first"][:700])
u = collections.Counter(re.sub(r"^(EVEX|VEX)_(V?[A-Za-z0-9]+?)_.*", r"\2", r["form"]) for r in R if r["status"] == "unsupported" and "FP16" not in r["features"])
print("unsupported outside FP16:", ", ".join(f"{k}:{v}" for k, v in sorted(u.items())))

print("not built:", " ".join(r["form"] for r in R if r["status"] == "not-built"))
print("cpu-lacks-it:", " ".join(sorted({r["features"] for r in R if r["status"] == "cpu-lacks-it"})))
print("exception flags set although the instruction faulted:", " ".join(f'{r["form"]}:{r["flags_despite_fault"]}/{r["ran"]}' for r in R if r.get("flags_despite_fault")))
