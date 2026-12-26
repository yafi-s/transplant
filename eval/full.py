#!/usr/bin/env python3
"""full.py [--second | --third | --fourth] STEP TOOL [RUN]    write the request of one step of a registered run (without an option: the first one). TOOL: the commit of transplant, in full. RUN: the run of step 1, whose snapshots all others wake.

  1        freeze all programs and wake the first half     (commit and push eval/request.json to start it)
  2        wake the second half                            (push when only the jobs without AVX-512 of step 1 are left: at most 20 jobs run at a time, and late machines get no work)
  dravx    Dr.avx beside CRIU and transplant, on Ubuntu 22.04
  vendor   torch_tf and in_handler on every machine, with AVX-512 or not
  soft     repeats the wakes with transplant+soft that our own script spoiled (see "Changes" in PLAN.md)
  sde      writes eval/requests/sde.json instead. Started by hand by whoever accepts the licence: gh workflow run eval.yml --ref dev/eval -f sde=true -f request=sde

The third run has steps 1 and 2 only, the fourth 1, 2 and vendor. They wake the snapshots of the second run, so all need its RUN, 51818996226."""
import json, os, re, sys
H = os.path.dirname(os.path.abspath(__file__)); second, third, fourth = (f"--{x}" in sys.argv for x in ("second", "third", "fourth")); a = [x for x in sys.argv[1:] if not x.startswith("--")]; step, tool = a[:2]; run = a[2] if len(a) > 2 else None
assert re.fullmatch("[0-9a-f]{40}", tool), "give the full commit of the tool, so that every step uses the same"; assert step == "1" and not third and not fourth or run, "which run froze the programs?"
main = dict(window=30, minutes=150, methods="criu,transplant,transplant+cached,transplant+trap,transplant+soft"); both = dict(window=30, minutes=150, methods="criu,transplant", fresh=False)
q = {"1": dict(main, snapshots=3, machines_per_program=2, part=[1, 2]), "2": dict(main, part=[2, 2]), "dravx": dict(both, methods="criu,transplant,dravx", os="ubuntu-22.04"), "sde": both,
     "soft": dict(both, methods="transplant+soft", only="snap-1/llama/0 snap-1/llama_avx512/0 snap-1/np_sort/0 snap-4/openssl/0 snap-4/torch_conv/0 snap-4/torch_tf/0 snap-6/openssl/0 snap-6/torch_conv/0 snap-6/x264/0 snap-7/x264/0 snap-7/x265/0 snap-8/np_blas_mt/0 snap-8/x265/0 snap-9/llama/0 snap-9/np_blas_mt/0 snap-9/np_sort/0 snap-10/llama_avx512/0 snap-11/torch_tf/0".split()),
     "vendor": dict(both, window=15, minutes=60, programs=["torch_tf", "in_handler"], every_machine=True, control_methods="criu,transplant")}[step]
if second:   # see "Second registered run" in PLAN.md
    assert step in ("1", "2", "vendor"), "the second run has the steps 1, 2 and vendor"
    if step != "vendor": q["controls"] = ["bash_loop", "perl_text", "redis", "np_ufunc", "regs", "regs_vex"]
    if step == "1": q["vendors"] = True
if third:   # see "Third registered run" in PLAN.md
    assert step in ("1", "2"), "the third run has the steps 1 and 2"; old = "transplant@de3feb8e4961"
    q = dict(window=30, minutes=150, methods=f"criu,transplant,transplant+cached,transplant+third,{old},{old}+cached", part=[int(step), 2])
if fourth:   # see "Fourth registered run" in PLAN.md
    assert step in ("1", "2", "vendor"), "the fourth run has the steps 1, 2 and vendor"; old = "transplant@e36101c4bd8b"
    if step != "vendor": q = dict(window=30, minutes=150, methods=f"criu,transplant,transplant+cached,transplant+third,{old},{old}+cached", part=[int(step), 2])
q = dict(note=f"{'second ' if second else 'third ' if third else 'fourth ' if fourth else ''}registered run, step {step}", tool=tool, **({"reuse_run": run} if run else {}), **q); p = f"{H}/requests/sde.json" if step == "sde" else f"{H}/request.json"
open(p, "w", newline="\n").write(json.dumps(q, indent=1) + "\n"); print(p, json.dumps(q))
