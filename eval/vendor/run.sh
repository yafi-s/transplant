#!/usr/bin/env bash
set -uo pipefail; mkdir -p res; grep -m1 'model name' /proc/cpuinfo | sed 's/.*: //' | tee res/cpu.txt; grep -o -m1 avx512f /proc/cpuinfo | head -1 >> res/cpu.txt; V=eval/vendor
gcc -O1 $V/approx.c -o approx && ./approx res | tee res/approx.txt; gcc -O2 $V/step.c -o step 2>/dev/null
gcc -O1 $V/xsave.c -o xsave && ./xsave | tee res/xsave.txt
gcc -O1 -w -masm=intel -mno-red-zone $V/x87.c -o x87 -lm && ./x87 res/x87.bin | tee res/x87.txt
gh run download "$PREFIX_RUN" -n prefix; sudo tar -C / --zstd -xf prefix.tar.zst; rm prefix.tar.zst; PY=/opt/t/python/bin/python3.12; export LC_ALL=C PYTHONHASHSEED=0 LD_LIBRARY_PATH=/opt/t/lib OMP_NUM_THREADS=1
$PY $V/ops.py | tee res/ops.txt
echo "adamw of the frozen program, native, then with each vendor's rsqrtps" | tee res/swap.txt
for t in "" amd intel; do echo "-- ${t:-native}"; RSQRTPS=${t:+$V/tables/$t-rsqrtps.steps} ; if [ -n "$t" ]; then export RSQRTPS; else unset RSQRTPS; fi; ./step $PY $PWD/$V/ops.py =adamw; done | tee -a res/swap.txt; unset RSQRTPS
L=$(ls /opt/t/python/lib/python3.12/site-packages/torch/lib/libtorch_cpu.so); K=$(LD_LIBRARY_PATH= nm "$L" | awk '$3=="mkl_vml_kernel_sSqrt_EXHAynn"{print $1}'); LD_LIBRARY_PATH= gcc -O1 $V/kernel.c -o kernel -ldl -lm
echo "MKL's kernel for AMD (mkl_vml_kernel_sSqrt_EXHAynn at $K), called directly" | tee res/kernel.txt; for t in "" amd intel; do echo "-- ${t:-native}"; if [ -n "$t" ]; then export RSQRTPS=$V/tables/$t-rsqrtps.steps; else unset RSQRTPS; fi; ./step /opt/t/lib/ld-linux-x86-64.so.2 --library-path /opt/t/lib:$(dirname "$L") ./kernel "$L" "$K" | grep -v libtorch; done 2>&1 | tee -a res/kernel.txt; unset RSQRTPS
for o in adamw sqrt exp log tanh; do echo "== $o"; ./step $PY $V/ops.py $o; done | tee res/steps.txt
unset LD_LIBRARY_PATH; L=$(ls /opt/t/python/lib/python3.12/site-packages/torch/lib/libtorch_cpu.so); readelf -SW "$L" | grep -E 'symtab|dynsym|\.text|eh_frame' | tee res/sections.txt; python3 $V/symbols.py "$L" res/steps.txt | tee res/symbols.txt; rm -f res/*.o
