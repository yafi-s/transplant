#!/usr/bin/env python3
"""Write tests/MUTANTS.md from the logs of one or more runs of the workflow `mutants`.
usage: mutants_table.py RUN@COMMIT=DIRECTORY...     (a directory holds the logs of the jobs of a run; where two runs tried the same bug, the later one counts)"""
import glob, re, sys
src = open("tools/mutants.py", encoding="utf-8").read(); g = {}; exec(src.split("def main")[0], g)
runs = [a.split("=", 1) for a in sys.argv[1:]]; at = dict(a.split("@") for a, _ in runs); runs = [(a.split("@")[0], d) for a, d in runs]
# What is known about those that got through, until a later run has caught them.
WHY = {"comparison: red zone overwritten": "a gap in the test: the red-zone stores of random programs never reached rsp-8, where it writes. Since 3e50e43 they do, and a trial by hand noticed the bug at program 55; `tests/seq.txt` holds two programs that see it. To be repeated with the others",
       "begin: said to be known where it depends on the way": "a gap in the test: it takes a place that is reached with an upper half set on one way and cleared on the other, which random programs hardly had, and a thread that has not been put back just before. `joined` in seqtest makes such places now"}
found = {}; control = {}
names = [m[0] for m in g["M"]]
for run, where in runs:
    for f in glob.glob(where + "/*"):
        for l in open(f, encoding="utf-8", errors="replace"):
            l = re.sub(r"^\d{4}-\d\d-\d\dT[\d:.]+Z ", "", l.rstrip("\n")); m = re.match(r" *(\d+|crash|equal|record)  (.*)$", l)
            if m:
                for n in (n for n in names if m[2].startswith(n + "  [")): found[n] = (m[1], m[2][len(n) + 3:].rstrip("]"), run)
                if m[2].startswith("(unmodified"): control[(m[2].split("  [")[0], run)] = m[1]
            m = re.match(r"SURVIVED (.*) after \d+ programs(?:  \{.*\})?$", l)
            if m: found[m[1]] = ("SURVIVED", "", run); control.update({(m[1], run): "SURVIVED"} if m[1].startswith("(unmodified") else {})
            m = re.match(r"REFUSES (.*)  \{", l)
            if m: found[m[1]] = ("REFUSED", "", run)
            m = re.match(r"(NOBUILD|STALE) +([^:]*(?:: [^:]*)?):", l)
            if m and m[2] in names: found[m[2]] = (m[1], "", run)
found = {n: ("equal",) + v[1:] if v[0] == "SURVIVED" and n in g["HARMLESS"] else v for n, v in found.items()} # explained after the run
rows = [(m[0], m[1].split("/")[-1]) + found.get(m[0], ("not run", "", "")) for m in g["M"]]; of = lambda *c: [r for r in rows if r[2] in c]
caught = [r for r in rows if r[2].isdigit()]; none, rec, open_ = of("equal"), of("record"), [r for r in rows if not r[2].isdigit() and r[2] not in ("equal", "record", "not run")]; todo = of("not run")
link = lambda r: f"[{r}](https://github.com/yafi-s/transplant/actions/runs/{r})"; first = lambda s: re.sub(r"\s+", " ", ":".join(s.split(":")[:2]) if s.startswith("walk") else s.split(":")[0])
o = ["# Deliberate bugs", "", "Each line is one bug put into the translator by `tools/mutants.py`, and how many random programs `seqtest` ran until it noticed (at most 100,000).",
     f"{', '.join(f'Run {link(r)} of commit {at[r]}' for r, _ in runs)}. The kind says where the difference showed first.", "",
     f"{len(rows)} bugs: {len(caught)} caught by random programs, {len(rec)} only by a recorded program, {len(none)} without an effect that a program can see, {len(open_)} survived" + (f", **{len(todo)} not run yet**." if todo else "."),
     "The translator as it is passed the same programs." if control and set(control.values()) == {"equal"} else "**The translator as it is did not pass, or was not tried.**", "",
     "| Bug | File | Programs | Seen as |", "| --- | --- | ---: | --- |"] + [f"| {n} | {f} | {int(c):,} | {first(s)} |" for n, f, c, s, _ in sorted(caught, key=lambda r: int(r[2]))]
if none: o += ["", "## Changes that cannot be seen", "", "They alter the text of the translator but nothing a program can observe, as far as reading the code and counting the cases shows.", "", "| Change | File | Why |", "| --- | --- | --- |"] + [f"| {r[0]} | {r[1]} | {g['HARMLESS'][r[0]]} |" for r in none]
if rec: o += ["", "## Only seen by a recorded program", "", "100,000 random programs did not notice these, but `tests/seq.txt` holds a program that does. Most of those come from runs of a million.", "", "| Bug | File |", "| --- | --- |"] + [f"| {r[0]} | {r[1]} |" for r in rec]
for title, v in (("Survived", open_), ("Not run yet", todo)):
    if v: o += ["", "## " + title, ""] + [f"- {r[0]} ({r[1]})" + (f": {WHY.get(r[0], r[2])}" if v is open_ else "") for r in v]
open("tests/MUTANTS.md", "w", encoding="utf-8", newline="\n").write("\n".join(o) + "\n"); print(o[5]); print(o[6]); print([(r[0], r[2]) for r in open_])
