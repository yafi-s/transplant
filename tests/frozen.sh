#!/bin/bash
# Snapshots that have to be made on a CPU with AVX-512 and woken on one without it. As root, with CRIU; everything is in /tmp/frozen-test on both.
# usage: frozen.sh build DIR | freeze DIR | wake TRANSPLANT
W=/tmp/frozen-test; S=$(cd "$(dirname "$0")/c/frozen" && pwd); N=6
case $1 in
    build) mkdir -p "$2" && gcc -O2 -static -o "$2/pending_signal" "$S/pending_signal.c" ;;
    freeze) rm -rf $W; mkdir -p $W; cp "$2/pending_signal" $W; cd $W || exit 2
        (touch go; ./pending_signal; echo "by itself: $(cat result)"; rm -f go result)
        for i in $(seq $N); do setsid ./pending_signal < /dev/null > /dev/null 2>&1 & P=$!; sleep 0.$((i * 13 % 70 + 20)); kill -STOP $P; kill -USR1 $P; mkdir s$i; criu dump -t $P -D s$i --cpu-cap=cpu -o dump.log && echo "snapshot $i" || { tail -3 s$i/dump.log; kill -9 $P; rm -rf s$i; }; done ;;
    wake) T=$(realpath "$2"); cd $W || exit 2; touch go; bad=0; n=0
        for d in s*/; do rm -f result $d/transplant*cache; TRANSPLANT_SOURCE=none timeout 60 "$T" wake $d > /dev/null 2> err; e=$?; n=$((n + 1)); [ "$(cat result 2> /dev/null), exit $e" = "wrong: 0, enough rounds: yes, exit 0" ] || { bad=$((bad + 1)); echo "    $d $(cat result 2> /dev/null), exit $e; $(tail -1 err | cut -c1-200)"; }; done
        [ $n -gt 0 ] && [ $bad = 0 ] && echo "ok    pending_signal, $n snapshots" || { echo "FAIL  pending_signal: $bad of $n snapshots"; exit 1; } ;;
    *) echo "usage: frozen.sh build DIR | freeze DIR | wake TRANSPLANT"; exit 2 ;;
esac
