#!/bin/bash
# Snapshots that have to be made on a CPU with AVX-512 and woken on one without it. As root, with CRIU; everything is in /tmp/frozen-test on both
# (or FROZEN_DIR, the same for all three steps). `freeze` only clears that directory if it has made it itself.
# usage: frozen.sh build DIR | freeze DIR | wake TRANSPLANT [NAME...]
W=${FROZEN_DIR:-/tmp/frozen-test}; S=$(cd "$(dirname "$0")/c/frozen" && pwd); ALL="pending_signal library_choices choices_by_linker"; N=6
wants() { case $1 in pending_signal) echo "wrong: 0, enough rounds: yes" ;; *) echo "wrong: 0, changed values: 0" ;; esac; }
# The same program, started as `ld.so PROGRAM`: then the kernel does not tell where the dynamic linker is.
how_to_start() { case $1 in choices_by_linker) echo ./ld.so.2 ./library_choices ;; *) echo ./$1 ;; esac; }
case $1 in
    # library_choices is linked dynamically, with a loader and a C library that travel with it: the machines may not have the same
    build) mkdir -p "$2" && gcc -O2 -static -o "$2/pending_signal" "$S/pending_signal.c" && cp -L /lib64/ld-linux-x86-64.so.2 "$2/ld.so.2" && cp -L "$(gcc -print-file-name=libc.so.6)" "$2/libc.so.6" &&
        gcc -O1 -fno-builtin -fno-tree-loop-distribute-patterns -mno-avx -pthread -Wl,--dynamic-linker=$W/ld.so.2 -Wl,-rpath,$W -o "$2/library_choices" "$S/library_choices.c" &&
        gcc -O1 -Wl,--dynamic-linker=$W/ld.so.2 -Wl,-rpath,$W -o "$2/fresh_choice" "$S/fresh_choice.c" ;;
    freeze) [ ! -e $W ] || [ -e $W/made-by-frozen.sh ] || { echo "$W is there already, and not from this script"; exit 2; }; rm -rf $W; mkdir -p $W; touch $W/made-by-frozen.sh; cp "$2"/* $W; cd $W || exit 2
        for p in $ALL; do (touch go; $(how_to_start $p); echo "$p by itself: $(cat result)"; cat detail 2> /dev/null; rm -f go result detail)
            for i in $(seq $N); do rm -f values; at=$((${at:-300000} + 200)); echo $at > /proc/sys/kernel/ns_last_pid; # numbers that are free on the other machine
                 setsid $(how_to_start $p) < /dev/null > /dev/null 2>&1 & P=$!; [ $p != pending_signal ] && until [ -s values ]; do sleep 0.05; done; sleep 0.$((i * 13 % 70 + 20)); [ $p = pending_signal ] && { kill -STOP $P; kill -USR1 $P; }; mkdir $p.$i
                criu dump -t $P -D $p.$i --cpu-cap=cpu -o dump.log && echo "$p, snapshot $i" || { tail -3 $p.$i/dump.log; kill -9 $P; rm -rf $p.$i; }; done; done; mv values values.before ;;
    wake) T=$(realpath "$2"); shift 2; cd $W || exit 2; touch go; bad=0
        for p in ${@:-$ALL}; do for how in on off; do [ $how = off ] && [ $p != library_choices ] && continue; n=0; b=0
            for d in $p.*/; do rm -f result detail $d/transplant*cache; TRANSPLANT_REDISPATCH=$how TRANSPLANT_STATS=1 TRANSPLANT_SOURCE=none timeout 90 "$T" wake $d > /dev/null 2> err; e=$?; n=$((n + 1)); got="$(cat result 2> /dev/null), exit $e"
                k=$(sed -n 's/^transplant: \([0-9]*\) functions of the C library replaced.*/\1/p' err); [ $p != pending_signal ] && { [ $how = on ] && [ "${k:-0}" -lt 20 ] && got="$got, only ${k:-0} functions replaced"; [ $how = off ] && [ -n "$k" ] && got="$got, replaced although switched off"
                    # Are they the ones that a program started here gets?
                    [ $how = on ] && { fresh=$(./fresh_choice $(sed -n 's/^transplant:   \([^ ]*\) 0x[0-9a-f]* -> \(0x[0-9a-f]*\) in .*libc\.so.*/\1 \2/p' err)); f=$(echo "$fresh" | tail -1); [ "${f%% *}" -ge 20 ] && [ "${f%% *}" = "$(echo "$f" | cut -d' ' -f3)" ] || got="$got, $(echo $fresh | cut -c1-300)"; }; }
                [ "$got" = "$(wants $p), exit 0" ] || { b=$((b + 1)); echo "    $d $got"; cat detail 2> /dev/null | cut -c1-160 | sed 's/^/        /'; grep -v "^ \|^transplant:  \|events\|entry patched" err | tail -2 | cut -c1-200 | sed 's/^/        /'; grep -h Error $d/wake.log 2> /dev/null | head -2 | cut -c1-200 | sed 's/^/        /'; }; done
            t=$p; [ $how = off ] && t="$p, redispatch off"; [ $n -gt 0 ] && [ $b = 0 ] && echo "ok    $t, $n snapshots" || { echo "FAIL  $t: $b of $n snapshots"; bad=1; }; done; done; exit $bad ;;
    *) echo "usage: frozen.sh build DIR | freeze DIR | wake TRANSPLANT [NAME...]"; exit 2 ;;
esac
