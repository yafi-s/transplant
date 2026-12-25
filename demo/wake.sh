#!/usr/bin/env bash
# On a CPU without AVX-512, as root: wake frozen model number N and compare what it writes with what the original went on to write.
# usage: wake.sh TRANSPLANT-BINARY N      (expects /opt/d with the program files and /opt/d/run with the frozen states)
set -u; T=$1; N=$2; cd /opt/d/run; cp s$N.out out.txt; cp s$N.err err.txt; B=$(stat -c %s out.txt); echo "--- frozen on: $(cat /opt/d/run/cpu.txt)"; echo "--- waking on: $(grep -m1 'model name' /proc/cpuinfo | sed 's/.*: //')"; echo "--- frozen mid-sentence after: ...$(tail -c 150 out.txt)"
# the same snapshot by CRIU alone
criu restore -D /opt/d/run/s$N -o alone.log --cpu-cap=none --shell-job -d > /dev/null 2>&1; sleep 3; P=$(pgrep -f '^/opt/d/bin/llama-simple' | head -1); if [ -n "$P" ]; then echo "--- CRIU alone: alive"; kill -9 $P; sleep 1; else echo "--- CRIU alone: dead, $(dmesg | grep -a 'llama-simple.*trap' | tail -1 | grep -oE 'trap [a-z ]+')"; fi; cp s$N.out out.txt; cp s$N.err err.txt
S=$(date +%s.%N); TRANSPLANT_STATS=1 timeout -k 5 ${3:-60} $T wake /opt/d/run/s$N -- --shell-job > wake.txt 2>&1; echo "--- exit $? after $(echo "$(date +%s.%N) - $S" | bc) s"; echo "--- it went on:"; tail -c +$((B+1)) out.txt | head -c 2400; echo; echo "--- $(($(stat -c %s out.txt)-B)) new bytes; compared with the original server's own continuation: $(cmp out.txt truth.txt >/dev/null && echo IDENTICAL || cmp out.txt truth.txt | head -1)"
grep -q 'restore failed' wake.txt && grep -a 'Error' s$N/wake.log | head -3
grep -v 'transplant: 0x' wake.txt | head -${4:-8} | cut -c1-600; tail -4 err.txt
