#!/bin/bash
# Ways for control to arrive where one of our jumps stands, and other things a program does to its own code. Each program runs twice: with the
# translator, and interpreted only; the output has to be the same. That is for a CPU without AVX-512. One that has it runs the programs without
# the tool: do they print what they are expected to?
# usage: arrive.sh TRANSPLANT [NAME...]
T=$(realpath "$1"); shift; S=$(cd "$(dirname "$0")/c/arrive" && pwd); D=$(mktemp -d); trap 'rm -rf "$D"' EXIT; cd "$D" || exit 2
grep -q avx512f /proc/cpuinfo && alone=1 || alone=; [ $alone ] && echo "this CPU has AVX-512: the programs without the tool"
grep -q GenuineIntel /proc/cpuinfo && other=amd || other=intel
gcc -O2 -mavx512f -shared -fPIC -DC=3 -o liba.so "$S/lib.c" && gcc -O2 -mavx512f -shared -fPIC -DC=7 -o libb.so "$S/lib.c" && gcc -shared -fPIC -o libc1.so "$S/lib1.c" && gcc -shared -fPIC -DLAST -o libd1.so "$S/lib1.c" || exit 2
all="approx_fault cold_part handler_moves_rip vfork_child code_changed constant_covered dlclose_dlopen other_library no_exec_memory many_threads queued_signals interrupted_wait fork_in_handler many_handlers_left shared_code exec_from_thread ends_while_translating execs_while_translating trap_addresses loop_ecx tail_into_middle constants_replaced generated_code_rewritten exact_signals exact_signals_registers exact_signals_two_ways first_in_handler handler_area_reused first_thread_ends vfork_flag child_ends_in_wait fork_while_translating memory_outlives_process thread_execs_while_translating shared_code_and_threads strict_seccomp parent_ends_while_forking sent_fault_signals masked_wait handlers_stay own_breakpoints exec_in_handler handler_inserts_call handler_changes_xmm switch_in_handlers ends_during_signals stop_and_continue repeated_after_fpe last_thread_loads_library trap_sent_in_handler sent_during_timer fork_with_generated_code fork_during_first_handler fork_without_jumps wait_lets_signal_through vfork_flag_with_threads memory_outlives_exec handler_resets_signal filtered_system_calls small_signal_stack"
# Programs say in lines that begin with `// flags:` how they are compiled, and with `//>` what they print if that is known beforehand.
bad=0; for n in ${@:-$all}; do
    f=$(sed -n 's,^// flags: ,,p' "$S/$n.c"); more=; [ -e "$S/$n.S" ] && more="$S/$n.S"; gcc ${f:--O2 -mavx512f} -o "$n" "$S/$n.c" ${more:+"$more"} -ldl -lpthread 2> gcc.txt || { cat gcc.txt; exit 2; }; unset TRANSPLANT_SOURCE; [ "$n" = approx_fault ] && export TRANSPLANT_SOURCE=$other
    if [ $alone ]; then got=$(timeout -k 2 20 "./$n" 2>&1; echo "exit $?"); want=$(sed -n 's,^//> ,,p' "$S/$n.c"; echo "exit 0"); if [ "$want" = "$got" ]; then echo "ok    $n"; elif [ "$want" = "exit 0" ]; then echo "      $n prints:"; echo "$got" | sed 's/^/    /'; else bad=$((bad + 1)); echo "FAIL  $n by itself"; echo "$got" | sed 's/^/    /'; fi; continue; fi
    # libraries at the same address in both runs, so that the outputs can be compared
    if grep -q '^//>' "$S/$n.c"; then of=expected; want=$(sed -n 's,^//> ,,p' "$S/$n.c"; echo "exit 0"); else of=interpreted; want=$(TRANSPLANT_SOFT=1 timeout -k 2 20 setarch -R "$T" run -- "./$n" 2> /dev/null; echo "exit $?"); fi; got=$(timeout -k 2 20 setarch -R "$T" run -- "./$n" 2> err; echo "exit $?")
    if [ "$want" = "$got" ]; then echo "ok    $n"; else bad=$((bad + 1)); echo "FAIL  $n: $(head -1 "$S/$n.c")"; diff <(echo "$want") <(echo "$got") | sed "s/^</    $of: /; s/^>/    translated:  /" | grep : | head -12; tail -1 err | cut -c1-300 | sed 's/^/    /'; fi
done; echo "$bad fail"; exit $((bad > 0))
