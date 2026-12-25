#!/usr/bin/env bash
set -uo pipefail; mkdir -p res; grep -m1 'model name' /proc/cpuinfo | sed 's/.*: //' | tee res/cpu.txt; grep -o -m1 avx512f /proc/cpuinfo | head -1 >> res/cpu.txt; V=eval/vendor
gcc -O1 $V/approx.c -o approx && ./approx res | tee res/approx.txt; gcc -O2 $V/step.c -o step 2>/dev/null
gh run download "$PREFIX_RUN" -n prefix; sudo tar -C / --zstd -xf prefix.tar.zst; rm prefix.tar.zst; PY=/opt/t/python/bin/python3.12; export LC_ALL=C PYTHONHASHSEED=0 LD_LIBRARY_PATH=/opt/t/lib OMP_NUM_THREADS=1
$PY $V/ops.py | tee res/ops.txt
for o in adamw sqrt rsqrt reciprocal div addcdiv; do echo "== $o"; ./step $PY $V/ops.py $o; done | tee res/steps.txt
unset LD_LIBRARY_PATH; L=$(ls /opt/t/python/lib/python3.12/site-packages/torch/lib/libtorch_cpu.so); readelf -SW "$L" | grep -E 'symtab|dynsym|\.text|eh_frame' | tee res/sections.txt; python3 $V/symbols.py "$L" res/steps.txt | tee res/symbols.txt; rm -f res/*.o
