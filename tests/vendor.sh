#!/bin/bash
# What a review found around instructions that differ between vendors, the model, and the cache. Each test has failed once.
# usage: vendor.sh TRANSPLANT [NAME...]       The last sixteen need root and CRIU. Some need a CPU without AVX-512.
T=$(realpath "$1"); shift; S=$(cd "$(dirname "$0")/c/vendor" && pwd); WAKES=$(realpath "$(dirname "$0")/wakes.sh"); D=$(mktemp -d); trap 'rm -rf "$D"' EXIT; cd "$D" || exit 2; mkdir "my tools"; cp "$T" "my tools/transplant"
grep -q GenuineIntel /proc/cpuinfo && other=amd || other=intel; grep -q avx512f /proc/cpuinfo && has512=1 || has512=; criu=; [ "$(id -u)" = 0 ] && command -v criu > /dev/null && criu=1
bad=0; say() { if [ "$2" = ok ]; then echo "ok    $1"; else bad=$((bad + 1)); echo "FAIL  $1: $2"; tail -2 err 2> /dev/null | cut -c1-300 | sed 's/^/    /'; fi; }
build() { gcc -O2 -fcf-protection=full -pthread "$@" -o "$n" "$S/$n.c" -lm -ldl || exit 2; }
traps() { sed -n 's/^transplant: \([0-9]*\) traps.* \([0-9]*\) rewound.*/\1 \2/p' err; } # how often the supervisor was needed; faults it has dealt with
# The same as when everything is interpreted, REPEAT times over
same() { export TRANSPLANT_SOURCE=$1; want=$(TRANSPLANT_SOFT=1 timeout 60 "$T" run -- "./$n" 2> err; echo "exit $?"); for i in $(seq "$2"); do got=$(TRANSPLANT_STATS=1 timeout 60 "$T" run -- "./$n" 2> err; echo "exit $?"); [ "$want" = "$got" ] || { say "$n" "time $i: $(echo $got | cut -c1-120) instead of $(echo $want | cut -c1-120)"; return 1; }; done; }
freeze() { rm -rf go load loaded result; setsid ./asleep "$1" result < /dev/null > /dev/null 2>&1 & P=$!; sleep 0.3; }
dump() { mkdir -p "$1"; criu dump -t $P -D "$1" --cpu-cap=cpu -o dump.log $2 || { tail -3 "$1/dump.log"; exit 2; }; }
wake() { rm -f result; touch go; timeout 60 "$1" wake "$2" > /dev/null 2> err; echo "exit $?" > code; cat result code 2> /dev/null; } # TRANSPLANT, directory
for n in ${@:-barrier_powl endbr_rsqrt killed_children thread_local late_library torn path_with_space jit_counted cache_without_model cache_of_older_snapshot zombie_child idle_thread_enters number_on_stack other_library_later other_program_later children_again first_deeds program_with_library asked_to_stop stays_stopped many_short_children no_room read_only}; do unset TRANSPLANT_SOURCE; case $n in
    # linked statically: libraries that are loaded later are not searched
    barrier_powl) build -static; want=$(./$n; echo "exit $?"); why=ok; for i in 1 2 3 4 5; do got=$(TRANSPLANT_SOURCE=$other timeout 60 "$T" run -- ./$n 2> err; echo "exit $?"); [ "$want" = "$got" ] || { why="time $i: $(echo $got)"; break; }; done; say $n "$why" ;;
    endbr_rsqrt) build; same $other 5 && say $n ok ;;
    killed_children) build; got=$(TRANSPLANT_SOURCE=$other timeout 100 "$T" run -- ./$n 2> err; echo "exit $?"); [ "$got" = "done
exit 0" ] && say $n ok || say $n "$(echo $got)" ;;
    thread_local) build; if same $other 1; then set -- $(traps); [ "${2:-0}" -lt 100 ] && say $n ok || say $n "$2 faults for 2000 instructions"; fi ;;
    late_library) build; gcc -O2 -shared -fPIC -o libr.so "$S/libr.c" || exit 2; why=ok; for by in "" /lib64/ld-linux-x86-64.so.2; do got=$(TRANSPLANT_SOURCE=$other timeout 60 "$T" run -- $by ./$n 2> err; echo "exit $?"); [ "$got" = "0 of 1000 differ
0 of 1000 differ
exit 0" ] || { why="${by:+started by the dynamic linker: }$(echo $got)"; break; }; done; say $n "$why" ;;
    torn) [ $has512 ] && { echo "skip  $n"; continue; }; build; got=$(timeout 100 "$T" run -- ./$n 2> err); [ "$got" = "whole, both seen" ] && say $n ok || say $n "$got" ;;
    path_with_space) [ $has512 ] && { echo "skip  $n"; continue; }; n=model; build; TRANSPLANT_STATS=1 timeout 60 "my tools/transplant" run -- ./model > /dev/null 2> err; set -- $(traps); [ "${1:-9999}" -lt 300 ] && say path_with_space ok || say path_with_space "${1:-no} traps for 3000 instructions" ;;
    jit_counted | cache_without_model | cache_of_older_snapshot | zombie_child | idle_thread_enters) [ $criu ] || { echo "skip  $n"; continue; }; t=$n; n=asleep; build; gcc -O2 -shared -fPIC -o libr.so "$S/libr.c" || exit 2; export TRANSPLANT_SOURCE=$other; rm -rf s1 s2; case $t in
        jit_counted) freeze jit; dump s1; wake "$T" s1 > got; grep -q "exit 0" got && grep -i "generated code" err | grep -q "[1-9]" && say $t ok || say $t "$(tail -1 got), no word about rsqrtss in generated code" ;;
        cache_without_model) [ $has512 ] && { echo "skip  $t"; continue; }; freeze model; dump s1; wake "$T" s1 > want; wake "$PWD/my tools/transplant" s1 > got; cmp -s want got && grep -q "exit 0" got && say $t ok || say $t "$(tail -1 want), then $(tail -1 got)" ;;
        idle_thread_enters) [ $has512 ] && { echo "skip  $t"; continue; }; export TRANSPLANT_SOURCE=none; why=ok; for m in idle-main idle-second; do rm -rf s1; freeze $m; dump s1; wake "$T" s1 > got; [ "$(cat got)" = "wrong: 0
exit 0" ] || { why="$m: $(echo $(cat got))"; break; }; done; say $t "$why" ;;
        zombie_child) freeze zombie; until [ -e loaded ]; do sleep 0.1; done; dump s1; wake "$T" s1 > got; [ "$(cat got)" = "the child ended with 3
exit 0" ] && say $t ok || say $t "$(echo $(cat got))" ;;
        cache_of_older_snapshot) freeze lib; dump s1 -R; touch load; until [ -e loaded ]; do sleep 0.1; done; dump s2; TRANSPLANT_CACHE=off wake "$T" s2 > want; TRANSPLANT_SOURCE=none TRANSPLANT_CACHE=off wake "$T" s2 > here; wake "$T" s1 > /dev/null; cp s1/transplant*cache s2/; wake "$T" s2 > got
            if cmp -s want here; then say $t "nothing to tell the vendors apart"; elif cmp -s want got; then say $t ok; else say $t "$(cmp -s got here && echo 'the numbers of this CPU' || tail -1 got)"; fi ;; esac ;;
    number_on_stack | other_library_later | other_program_later | children_again | first_deeds | program_with_library | asked_to_stop | stays_stopped | many_short_children | no_room | read_only) [ $criu ] && [ ! $has512 ] || { echo "skip  $n"; continue; }; got=$(bash "$WAKES" "$T" $n) && say $n ok || { rm -f err; say $n "$(echo $got)"; } ;;
    *) echo "no such test: $n"; exit 2 ;; esac; done; echo "$bad fail"; exit $((bad > 0))
