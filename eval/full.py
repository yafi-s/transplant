#!/usr/bin/env python3
"""full.py STEP TOOL [RUN]    write the request of one step of the registered run. TOOL: the commit of transplant, in full. RUN: the run of step 1, whose snapshots all others wake.

  1        freeze all programs and wake the first half     (commit and push eval/request.json to start it)
  2        wake the second half                            (push when only the jobs without AVX-512 of step 1 are left: at most 20 jobs run at a time, and late machines get no work)
  dravx    Dr.avx beside CRIU and transplant, on Ubuntu 22.04
  vendor   torch_tf and in_handler on every machine, with AVX-512 or not
  soft     repeats the wakes with transplant+soft that our own script spoiled (see "Changes" in PLAN.md)
  sde      writes eval/requests/sde.json instead. Started by hand by whoever accepts the licence: gh workflow run eval.yml --ref dev/eval -f sde=true -f request=sde"""
import json, os, re, sys
H = os.path.dirname(os.path.abspath(__file__)); step, tool = sys.argv[1:3]; run = sys.argv[3] if len(sys.argv) > 3 else None
assert re.fullmatch("[0-9a-f]{40}", tool), "give the full commit of the tool, so that every step uses the same"; assert step == "1" or run, "which run froze the programs?"
main = dict(window=30, minutes=150, methods="criu,transplant,transplant+cached,transplant+trap,transplant+soft"); both = dict(window=30, minutes=150, methods="criu,transplant", fresh=False)
q = {"1": dict(main, snapshots=3, machines_per_program=2, part=[1, 2]), "2": dict(main, part=[2, 2]), "dravx": dict(both, methods="criu,transplant,dravx", os="ubuntu-22.04"), "sde": both,
     "soft": dict(both, methods="transplant+soft", only="snap-1/llama/0 snap-1/llama_avx512/0 snap-1/np_sort/0 snap-4/openssl/0 snap-4/torch_conv/0 snap-4/torch_tf/0 snap-6/openssl/0 snap-6/torch_conv/0 snap-6/x264/0 snap-7/x264/0 snap-7/x265/0 snap-8/np_blas_mt/0 snap-8/x265/0 snap-9/llama/0 snap-9/np_blas_mt/0 snap-9/np_sort/0 snap-10/llama_avx512/0 snap-11/torch_tf/0".split()),
     "vendor": dict(both, window=15, minutes=60, programs=["torch_tf", "in_handler"], every_machine=True, control_methods="criu,transplant")}[step]
q = dict(note=f"registered run, step {step}", tool=tool, **({"reuse_run": run} if run else {}), **q); p = f"{H}/requests/sde.json" if step == "sde" else f"{H}/request.json"
open(p, "w", newline="\n").write(json.dumps(q, indent=1) + "\n"); print(p, json.dumps(q))
