#!/bin/bash
# Snapshots that have to be made on a CPU with AVX-512 and woken on one without it. As root, with CRIU; everything is in /tmp/frozen-test on both
# (or FROZEN_DIR, the same for all three steps). `freeze` only clears that directory if it has made it itself.
# usage: frozen.sh build DIR | freeze DIR | wake TRANSPLANT [NAME...]
#
# When does a green run on GitHub show something? Only about one machine in six there has no AVX-512, and on the others the tool has nothing to translate:
# the jobs end at once, or run the programs without the tool, and are green as well. So look into the logs before believing a run of the workflow `arrive`:
#  - Tests of the tool: start it with `commit=here` (or a commit) and with names in `tests` and `vendor`. That makes 16 tries. With `commit` left empty there are
#    only four, and often none of them counts. A job counts if its log has a line `===== COMMIT` and `ok` lines behind it; `skip` is not `ok`.
#    The run fails if a test fails with `here`, and (job `enough`) if no machine without AVX-512 took part. One run of a test on an idle machine shows few races:
#    leave `repeat` at 24.
#  - Snapshots: start it with `frozen=here`. At least one `freeze` job has to have made snapshots, and at least one `wake` job has to have the line `===== COMMIT`.
#  - A new test has to fail once: name an older commit beside `here`. If it passes with both, it does not test what has changed.
W=${FROZEN_DIR:-/tmp/frozen-test}; S=$(cd "$(dirname "$0")/c/frozen" && pwd); ALL="pending_signal library_choices choices_by_linker"; N=6; KEPT="$(cd "$(dirname "$0")" && pwd)/kept.py"
wants() { case $1 in pending_signal) echo "wrong: 0, enough rounds: yes" ;; *) echo "wrong: 0, changed values: 0" ;; esac; }
# The same program, started as `ld.so PROGRAM`: then the kernel does not tell where the dynamic linker is.
how_to_start() { case $1 in choices_by_linker) echo ./ld.so.2 ./library_choices ;; *) echo ./$1 ;; esac; }
# Wake it with what the wake before has kept. Prints what is not as it should be; $1: the snapshot, $2: must the C library be asked `again` or `not`, $3: how many functions
once_more() { rm -f result detail; TRANSPLANT_STATS=1 TRANSPLANT_SOURCE=none timeout 90 "$T" wake $1 > /dev/null 2> err; e=$?; got="$(cat result 2> /dev/null), exit $e"; [ "$got" = "$(wants library_choices), exit 0" ] || echo "$got"
    k=$(sed -n 's/^transplant: \([0-9]*\) functions of the C library replaced.*/\1/p' err); [ "${k:-0}" = "$3" ] || echo "${k:-0} functions replaced instead of $3"; said err > now; [ $2 = again ] && ! cmp -s now first && echo "asked again, it chose $(wc -l < now) functions, not the same as before"; [ $2 = not ] && [ -s now ] && echo "the C library was asked again"; }
said() { sed -n 's/^transplant:   \([^ ]*\) \(0x[0-9a-f]*\) -> \(0x[0-9a-f]*\) in .*/\1 \2 \3/p' $1; }
# A second wake uses the answers of the first one, unless the files or the CPU are others.
second_wakes() { n=0; b=0; for d in $(ls -d library_choices.*/ | head -3); do n=$((n + 1)); rm -f $d/transplant*cache; TRANSPLANT_STATS=1 TRANSPLANT_SOURCE=none timeout 90 "$T" wake $d > /dev/null 2> err; said err > first; k=$(sed -n 's/^transplant: \([0-9]*\) functions of the C library replaced.*/\1/p' err); c=$(ls $d/transplant*cache); cp $c kept
        if [ -s first ]; then why=$(once_more $d not $k); [ -z "$why" ] || { w=$(once_more $d not $k); why="$why; the third time: ${w:-as it should be};"; }; else why="nothing was exchanged"; fi
        # Once for each machine: another hash with a wrong list, then other files, then a damaged file. And with the right hash the wrong list has to do harm, or all this shows nothing.
        [ -s first ] && [ $n = 1 ] && for how in both files damaged list; do cp kept $c; case $how in files) cp -p libc.so.6 same; touch libc.so.6 ;; damaged) printf '\125' | dd of=$c bs=1 seek=$(($(stat -c %s $c) / 2)) conv=notrunc 2> /dev/null; cmp -s $c kept && printf '\126' | dd of=$c bs=1 seek=$(($(stat -c %s $c) / 2)) conv=notrunc 2> /dev/null ;; *) python3 "$KEPT" $c $how < first || { why="$why kept.py failed"; break; } ;; esac
            w=$(once_more $d again $k); [ $how = files ] && touch -r same libc.so.6; if [ $how = list ]; then [ -n "$(once_more_result)" ] && w= || w="a wrong list did no harm"; fi; [ -z "$w" ] || why="$why $how: $w;"; done
        [ -z "$why" ] || { b=$((b + 1)); echo "    $d" $why; }; done; [ $n -gt 0 ] && [ $b = 0 ] && echo "ok    second_wakes, $n snapshots" || { echo "FAIL  second_wakes: $b of $n snapshots"; bad=1; }; }
once_more_result() { [ "$(cat result 2> /dev/null)" = "$(wants library_choices)" ] || echo harm; }
case $1 in
    # library_choices is linked dynamically, with a loader and a C library that travel with it: the machines may not have the same
    build) mkdir -p "$2" && gcc -O2 -static -o "$2/pending_signal" "$S/pending_signal.c" && cp -L /lib64/ld-linux-x86-64.so.2 "$2/ld.so.2" && cp -L "$(gcc -print-file-name=libc.so.6)" "$2/libc.so.6" &&
        gcc -O1 -fno-builtin -fno-tree-loop-distribute-patterns -mno-avx -pthread -Wl,--dynamic-linker=$W/ld.so.2 -Wl,-rpath,$W -o "$2/library_choices" "$S/library_choices.c" &&
        gcc -O1 -Wl,--dynamic-linker=$W/ld.so.2 -Wl,-rpath,$W -o "$2/fresh_choice" "$S/fresh_choice.c" ;;
    freeze) [ ! -e $W ] || [ -e $W/made-by-frozen.sh ] || { echo "$W is there already, and not from this script"; exit 2; }; rm -rf $W; mkdir -p $W; touch $W/made-by-frozen.sh; cp "$2"/* $W; cd $W || exit 2
        for p in $ALL; do (touch go; $(how_to_start $p); echo "$p by itself: $(cat result)"; cat detail 2> /dev/null; rm -f go result detail)
            for i in $(seq $N); do rm -f values; at=$((${at:-300000} + 200)); echo $at > /proc/sys/kernel/ns_last_pid; # numbers that are free on the other machine
                 setsid $(how_to_start $p) < /dev/null > /dev/null 2>&1 & P=$!; [ $p != pending_signal ] && until [ -s values ]; do sleep 0.05; done; sleep 0.$((i * 13 % 70 + 20)); [ $p = pending_signal ] && { kill -STOP $P; kill -USR1 $P; }; mkdir $p.$i
                criu dump -t $P -D $p.$i --cpu-cap=cpu -o dump.log && echo "$p, snapshot $i" && echo $P > $p.$i/pid || { tail -3 $p.$i/dump.log; kill -9 $P; rm -rf $p.$i; }; done; done; mv values values.before ;;
    wake) T=$(realpath "$2"); shift 2; cd $W || exit 2; touch go; bad=0
        for p in ${@:-$ALL second_wakes}; do [ $p = second_wakes ] && { second_wakes; continue; }; for how in on off; do [ $how = off ] && [ $p != library_choices ] && continue; n=0; b=0
            for d in $p.*/; do rm -f result detail $d/transplant*cache
                # It was stopped when it was frozen, and stays so until somebody lets it go on. Not at once: that has to be so after a while, too.
                [ $p = pending_signal ] && { sleep 1; grep -q "^State:.[Tt]" /proc/$(cat $d/pid)/status && touch stood; for i in 1 2 3 4 5 6; do kill -CONT $(cat $d/pid); sleep 1; done; } 2> /dev/null &
                rm -f stood; TRANSPLANT_REDISPATCH=$how TRANSPLANT_STATS=1 TRANSPLANT_SOURCE=none timeout -k 5 90 "$T" wake $d > /dev/null 2> err; e=$?; n=$((n + 1)); got="$(cat result 2> /dev/null), exit $e"; [ $p = pending_signal ] && [ ! -e stood ] && got="$got, and it did not stay stopped"
                k=$(sed -n 's/^transplant: \([0-9]*\) functions of the C library replaced.*/\1/p' err); [ $p != pending_signal ] && { [ $how = on ] && [ "${k:-0}" -lt 20 ] && got="$got, only ${k:-0} functions replaced"; [ $how = off ] && [ -n "$k" ] && got="$got, replaced although switched off"
                    # Are they the ones that a program started here gets?
                    [ $how = on ] && { fresh=$(./fresh_choice $(sed -n 's/^transplant:   \([^ ]*\) 0x[0-9a-f]* -> \(0x[0-9a-f]*\) in .*libc\.so.*/\1 \2/p' err)); f=$(echo "$fresh" | tail -1); [ "${f%% *}" -ge 20 ] && [ "${f%% *}" = "$(echo "$f" | cut -d' ' -f3)" ] || got="$got, $(echo $fresh | cut -c1-300)"; }; }
                [ "$got" = "$(wants $p), exit 0" ] || { b=$((b + 1)); echo "    $d $got"; cat detail 2> /dev/null | cut -c1-160 | sed 's/^/        /'; grep -v "^ \|^transplant:  \|events\|entry patched" err | tail -2 | cut -c1-200 | sed 's/^/        /'; grep -h Error $d/wake.log 2> /dev/null | head -2 | cut -c1-200 | sed 's/^/        /'; }; done
            t=$p; [ $how = off ] && t="$p, redispatch off"; [ $n -gt 0 ] && [ $b = 0 ] && echo "ok    $t, $n snapshots" || { echo "FAIL  $t: $b of $n snapshots"; bad=1; }; done; done; exit $bad ;;
    *) echo "usage: frozen.sh build DIR | freeze DIR | wake TRANSPLANT [NAME...]"; exit 2 ;;
esac
