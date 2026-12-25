# Evaluation: freeze with AVX-512, wake without

[`PLAN.md`](PLAN.md) says what is measured and what counts as success. [`RESULTS.md`](RESULTS.md) has the outcomes.

A *snapshot* is one freezing of a program, a *wake* one attempt to go on from it. Every table names the commit of the tool it belongs to.

## Repeat it

Everything runs on GitHub's free machines. Fork the repository, enable Actions, change something in `eval/request.json` (the `note` will do)
and push. The workflow `eval` then builds the programs (15 minutes the first time, cached afterwards), takes the snapshots, wakes them and
prints the tables in the run's summary. If no machine without AVX-512 turns up among the 18, run it again.

`request.json` (ready-made ones are in `requests/`; the workflow can also be started by hand with the name of one):

| Key | Meaning |
|---|---|
| `programs` | names from `programs.py`; leave out for all |
| `snapshots`, `machines_per_program` | snapshots per run of a program, and on how many machines it runs (3 and 2) |
| `control_methods` | methods for the machines with AVX-512 (`criu`) |
| `methods` | any of `criu`, `transplant`, `transplant+trap`, `transplant+soft`, `dravx`; `transplant@COMMIT` is an older build |
| `reuse_run` | number of an earlier run whose snapshots are woken again, with the tool of the commit that is pushed |
| `tool` | full commit of the tool, never a branch; default: the commit that is pushed |
| `fresh` | `false`: no fresh starts, so no speeds |
| `vendors` | `true`: freeze every program on one AMD and one Intel machine if both turn up |
| `controls` | the programs that `transplant+trap` and `transplant+soft` wake; default: all |
| `repeat` | wake every snapshot this many times |
| `window` | seconds a woken program is watched (30) |
| `only`, `every_machine` | restrict to snapshots like `snap-7/torch_tf/1`; do not share the work but give all of it to every machine |
| `part` | `[1, 2]`: only the first half of the archives; the second half can be woken by another run at the same time, with `reuse_run` |
| `os` | system of the waking machines, `ubuntu-24.04` or `ubuntu-22.04`. DynamoRIO, and Dr.avx with it, can attach to nothing on the first |
| `diagnostic` | tools for finding causes, never in the totals |
| `minutes` | time limit per waking machine; what is left over is listed, not hidden |

Raw records are in the artifacts `res-*` (90 days), snapshots with their truth in `snap-*` (90 days), one archive per program.
`python3 eval/table.py DIR` turns downloaded `res-*` folders into the tables. To wake one snapshot by hand, unpack the artifact `prefix` and
the program's archive at `/`, copy `snapN/live` over `/opt/t/run/PROGRAM/live`, and run
`transplant wake /opt/t/run/PROGRAM/snapN/img -- --file-locks` as root.

| File | Purpose |
|---|---|
| `programs.py`, `w/` | the programs |
| `build_prefix.sh`, `build_dravx.sh`, `fetch_criu.sh` | what both machines need, built once per run |
| `harness.py` | capture, wake, compare |
| `ticket.py`, `plan.py` | how machines register and share the work |
| `rivals.sh` | unpacks Dr.avx, which `build_dravx.sh` builds on Ubuntu 20.04 with GCC 9.4. Intel SDE is written in but switched off: its licence has an indemnity clause that everyone must decide on for themselves. To use it: `gh workflow run eval.yml -f sde=true -f request=sde` |
| `table.py` | tables from the records |

## The registered runs

[`full.py`](full.py) writes the request of each step and explains them; [`save.sh`](save.sh) keeps the records of a finished run; [`runs.json`](runs.json) lists the runs that belong to each registered one;
[`generate.py`](generate.py) turns their records into the sections of [`RESULTS.md`](RESULTS.md) and into `paper/eval-numbers.tex`. No number is copied by hand.
