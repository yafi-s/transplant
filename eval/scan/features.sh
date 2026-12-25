#!/usr/bin/env bash
# Which programs of the evaluation contain instructions, other than AVX-512, that a CPU may lack? Needs prefix.tar.zst. Only the files a program really maps count;
# llama.cpp and others choose files by CPU, so this runs on several machines.
set -uo pipefail; mkdir -p res; (cd eval/scan && cargo build --release 2>&1 | tail -1); F=eval/scan/target/release/features
python3 -c 'import json, sys; sys.path.insert(0, "eval"); import harness; json.dump(harness.host(), open("res/host.json", "w"))'
sudo tar -C / --zstd -xf prefix.tar.zst; python3 eval/scan/libs.py > res/programs.txt; # whichever library llama.cpp would choose on another machine
for f in /opt/t/llama/libggml-cpu-*.so; do echo "llama $f"; done >> res/programs.txt; sort -u -o res/programs.txt res/programs.txt; cut -d' ' -f2 res/programs.txt | sort -u | xargs $F > res/features.jsonl; wc -l res/*
