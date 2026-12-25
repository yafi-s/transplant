#!/bin/bash
# Ways for control to arrive where one of our jumps stands, and other things a program does to its own code. Each program runs twice: with the
# translator, and interpreted only; the output has to be the same. For a CPU without AVX-512.
# usage: arrive.sh TRANSPLANT [NAME...]
T=$(realpath "$1"); shift; S=$(cd "$(dirname "$0")/c/arrive" && pwd); D=$(mktemp -d); trap 'rm -rf "$D"' EXIT; cd "$D" || exit 2
grep -q avx512f /proc/cpuinfo && { echo "this CPU has AVX-512: nothing to see here"; exit 0; }
grep -q GenuineIntel /proc/cpuinfo && other=amd || other=intel
gcc -O2 -mavx512f -shared -fPIC -DC=3 -o liba.so "$S/lib.c" && gcc -O2 -mavx512f -shared -fPIC -DC=7 -o libb.so "$S/lib.c" && gcc -shared -fPIC -o libc1.so "$S/lib1.c" && gcc -shared -fPIC -DLAST -o libd1.so "$S/lib1.c" || exit 2
bad=0; for n in ${@:-approx_fault cold_part handler_moves_rip vfork_child code_changed constant_covered dlclose_dlopen other_library no_exec_memory many_threads queued_signals first_in_handler}; do
    for512=-mavx512f; [ "$n" = queued_signals ] && for512= # that one is to spend all its time in one instruction
    gcc -O2 $for512 -o "$n" "$S/$n.c" -ldl -lpthread || exit 2; unset TRANSPLANT_SOURCE; [ "$n" = approx_fault ] && export TRANSPLANT_SOURCE=$other
    # libraries at the same address in both runs, so that the outputs can be compared
    want=$(TRANSPLANT_SOFT=1 timeout 20 setarch -R "$T" run -- "./$n" 2> /dev/null; echo "exit $?"); got=$(timeout 20 setarch -R "$T" run -- "./$n" 2> err; echo "exit $?")
    if [ "$want" = "$got" ]; then echo "ok    $n"; else bad=$((bad + 1)); echo "FAIL  $n: $(head -1 "$S/$n.c")"; diff <(echo "$want") <(echo "$got") | sed 's/^</    interpreted: /; s/^>/    translated:  /' | grep : ; tail -1 err | sed 's/^/    /'; fi
done; echo "$bad fail"; exit $((bad > 0))
