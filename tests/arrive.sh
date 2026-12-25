#!/bin/bash
# Ways for control to arrive where one of our jumps stands, and other things a program does to its own code. Each program runs twice: with the
# translator, and interpreted only; the output has to be the same. That is for a CPU without AVX-512. One that has it runs the programs without
# the tool: do they print what they are expected to?
# usage: [REPEAT=N] [JOBS=M] arrive.sh TRANSPLANT [NAME...]
# With REPEAT every program runs N times with the translator, M at once, and has to print the right thing every time: many mistakes here are races, which one run
# on an idle machine does not show. (Not on a CPU with AVX-512.)
T=$(realpath "$1"); shift; S=$(cd "$(dirname "$0")/c/arrive" && pwd); D=$(mktemp -d); trap 'rm -rf "$D"' EXIT; cd "$D" || exit 2
grep -q avx512f /proc/cpuinfo && alone=1 || alone=; [ $alone ] && echo "this CPU has AVX-512: the programs without the tool"
grep -q GenuineIntel /proc/cpuinfo && other=amd || other=intel
gcc -O2 -mavx512f -shared -fPIC -DC=3 -o liba.so "$S/lib.c" && gcc -O2 -mavx512f -shared -fPIC -DC=7 -o libb.so "$S/lib.c" && gcc -shared -fPIC -o libc1.so "$S/lib1.c" && gcc -shared -fPIC -DLAST -o libd1.so "$S/lib1.c" || exit 2
all="approx_fault cold_part handler_moves_rip vfork_child code_changed constant_covered dlclose_dlopen other_library no_exec_memory many_threads queued_signals interrupted_wait fork_in_handler many_handlers_left shared_code exec_from_thread ends_while_translating execs_while_translating trap_addresses loop_ecx tail_into_middle constants_replaced generated_code_rewritten exact_signals exact_signals_registers exact_signals_two_ways first_in_handler handler_area_reused first_thread_ends vfork_flag child_ends_in_wait fork_while_translating memory_outlives_process thread_execs_while_translating shared_code_and_threads strict_seccomp parent_ends_while_forking sent_fault_signals masked_wait handlers_stay own_breakpoints exec_in_handler handler_inserts_call handler_changes_xmm switch_in_handlers ends_during_signals stop_and_continue repeated_after_fpe last_thread_loads_library trap_sent_in_handler sent_during_timer fork_with_generated_code fork_during_first_handler fork_without_jumps wait_lets_signal_through vfork_flag_with_threads memory_outlives_exec handler_resets_signal filtered_system_calls small_signal_stack"
# Programs say in lines that begin with `// flags:` how they are compiled, and with `//>` what they print if that is known beforehand.
REPEAT=${REPEAT:-1}; JOBS=${JOBS:-1}; export T LIMIT=20; [ $JOBS -gt 1 ] && LIMIT=90 # seconds; they share the machine
# Everything is read through a pipe: that also waits for children that are still running.
once() { got=$(timeout -k 2 $LIMIT setarch -R "$T" run -- "./$1" 2> err.$2; echo "exit $?"); printf '%s\n' "$got" > out.$2; }; export -f once
bad=0; for n in ${@:-$all}; do
    f=$(sed -n 's,^// flags: ,,p' "$S/$n.c"); more=; [ -e "$S/$n.S" ] && more="$S/$n.S"; gcc ${f:--O2 -mavx512f} -o "$n" "$S/$n.c" ${more:+"$more"} -ldl -lpthread 2> gcc.txt || { cat gcc.txt; exit 2; }; unset TRANSPLANT_SOURCE; [ "$n" = approx_fault ] && export TRANSPLANT_SOURCE=$other
    if [ $alone ]; then got=$(timeout -k 2 20 "./$n" 2>&1; echo "exit $?"); want=$(sed -n 's,^//> ,,p' "$S/$n.c"; echo "exit 0"); if [ "$want" = "$got" ]; then echo "ok    $n"; elif [ "$want" = "exit 0" ]; then echo "      $n prints:"; echo "$got" | sed 's/^/    /'; else bad=$((bad + 1)); echo "FAIL  $n by itself"; echo "$got" | sed 's/^/    /'; fi; continue; fi
    # libraries at the same address in both runs, so that the outputs can be compared
    if grep -q '^//>' "$S/$n.c"; then of=expected; want=$(sed -n 's,^//> ,,p' "$S/$n.c"; echo "exit 0"); else of=interpreted; want=$(TRANSPLANT_SOFT=1 timeout -k 2 20 setarch -R "$T" run -- "./$n" 2> /dev/null; echo "exit $?"); fi; rm -f out.* err.*; seq $REPEAT | xargs -P $JOBS -I{} bash -c 'once "$0" "$1"' "$n" {}
    good=0; first=; for i in $(seq $REPEAT); do if [ "$want" = "$(cat out.$i 2> /dev/null)" ]; then good=$((good + 1)); else first=${first:-$i}; fi; done; times=; [ $REPEAT -gt 1 ] && times=", $REPEAT times, $JOBS at once"
    if [ -z "$first" ]; then echo "ok    $n$times"; else bad=$((bad + 1)); echo "FAIL  $n${times:+, $((REPEAT - good)) of $REPEAT times, $JOBS at once}: $(head -1 "$S/$n.c")"; diff <(echo "$want") <(cat out.$first) | sed "s/^</    $of: /; s/^>/    translated:  /" | grep : | head -12; tail -1 err.$first | cut -c1-300 | sed 's/^/    /'; fi
done; echo "$bad fail"; exit $((bad > 0))
