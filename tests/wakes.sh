#!/bin/bash
# Freeze a program and wake it several times on this machine: what an earlier wake has written down must not be used where it is not true. Everything
# happens in a PID namespace of its own, where process numbers repeat from wake to wake. With CRIU, as root or without; for a CPU without AVX-512.
# usage: wakes.sh TRANSPLANT NAME...
if [ "$1" != inside ]; then
    T=$(realpath "$1"); shift; S=$(cd "$(dirname "$0")/c/wakes" && pwd); ME=$(realpath "$0"); D=$(mktemp -d); trap 'rm -rf "$D"' EXIT; cd "$D" || exit 2; bad=0
    NS="unshare -pfmn --mount-proc"; [ "$(id -u)" = 0 ] || NS="unshare -Urpfmn --mount-proc"
    for n in ${@:-number_on_stack other_library_later other_program_later children_again first_deeds program_with_library asked_to_stop stays_stopped many_short_children no_room read_only}; do rm -rf ./*; right="upper half 0 0 0 0"; case $n in
            children_again) right="80 of 80 children right"; gcc -O2 -w -o prog "$S/$n.c" ;;
            # `during` runs beside the tool, `before` and `after` around it.
            asked_to_stop) right="cleaned up exit 5"; gcc -O2 -w -o prog "$S/$n.c"; echo 'while [ ! -e ready ]; do sleep 0.05; done; rm ready; sleep 0.1; pkill -TERM -x "$TOOL"' > during ;; # in a PID namespace of its own
            stays_stopped) right="one stands still, the other runs, SIGCONT 0 0 0; then it runs, SIGCONT 1, right"; gcc -O2 -w -o prog "$S/$n.c"; echo "head -c 4096 /dev/zero | dd of=shared conv=notrunc 2> /dev/null" > before ;; # its counters
            many_short_children) right="300 of 300 children right small"; gcc -O2 -w -o prog "$S/$n.c"; echo '[ $(cat snap/transplant*cache | wc -c) -lt 1000000 ] && echo small || echo "$(cat snap/transplant*cache | wc -c) bytes kept"' > after ;;
            no_room) right="300 of 300 children right 0 left"; gcc -O2 -w -o prog "$S/many_short_children.c"; echo 'mkdir -p small; mount -t tmpfs -o size=$(($(du -sk snap | cut -f1) + 150))k none small; cp snap/* small; SNAP=small' > before; echo 'echo "$(ls small | grep -c "transplant-") left"' > after ;;
            read_only) right="300 of 300 children right"; gcc -O2 -w -o prog "$S/many_short_children.c"; echo 'mkdir -p same; mount --bind snap same; mount -o remount,ro,bind same; SNAP=same' > before ;;
            first_deeds) right="right right right right right"; gcc -O2 -w -o prog "$S/$n.c" ;;
            program_with_library) right="6 of 6 programs right"; gcc -O2 -mavx512f -shared -fPIC -DLIB -o libk.so "$S/$n.c" && gcc -O2 -mavx512f -DKID -o kid "$S/$n.c" -L. -lk -Wl,-rpath,"$PWD" && gcc -O2 -o prog "$S/$n.c" ;;
            number_on_stack) gcc -O2 -w -o prog "$S/$n.c" ;;
            other_library_later) gcc -O2 -w -o prog "$S/$n.c" -ldl && gcc -shared -o libA.so "$S/$n.S" && gcc -shared -DB -o libB.so "$S/$n.S" ;;
            other_program_later) F="-O2 -w -no-pie -Wl,--section-start=.fixed=0x600000"; gcc $F -DB -o prog "$S/$n.c" && gcc $F -o another "$S/$n.c" ;; *) echo "no such test: $n"; exit 2 ;; esac || exit 2
        # What the file `which` says in each wake. The first one knows nothing and is right in any case; the later ones may use what it has learnt.
        case $n in other_library_later) wakes="A B B" ;; other_program_later) wakes="yes no no" ;; children_again) wakes="no no no no no" ;; program_with_library) wakes="no yes no yes yes" ;; *) wakes="no no no" ;; esac
        got=$($NS bash "$ME" inside freeze "$(id -u)" < /dev/null 2>&1); for w in $wakes; do case $w in no) rm -f which ;; yes) touch which ;; *) printf './lib%s.so\0' $w > which ;; esac; got="$got; $($NS bash "$ME" inside wake "$(id -u)" "$T" < /dev/null 2>&1 | tr '\n' ' ')"; done
        got=$(echo $got); want=$(echo $(echo "frozen$(for w in $wakes; do echo -n "; $right"; [[ $right = *" exit "* ]] || echo -n " exit 0"; echo -n " "; done)")); if [ "$got" = "$want" ]; then echo "ok    $n"; else bad=$((bad + 1)); echo "FAIL  $n: $got"; tail -3 log 2> /dev/null | cut -c1-300 | sed 's/^/    /'; fi; done; echo "$bad fail"; exit $((bad > 0)); fi
# CRIU does not freeze a program with files that this script has inherited.
for f in /proc/self/fd/*; do f=${f##*/}; [ "$f" -gt 2 ] && eval "exec $f>&-"; done 2> /dev/null; un=; [ "$3" = 0 ] || un=--unprivileged; ip link set lo up # CRIU looks at what the kernel can do through it
case $2 in
    freeze) mkdir snap; echo 1000 > /proc/sys/kernel/ns_last_pid; setsid setarch -R ./prog < /dev/null > /dev/null 2>&1 & sleep 0.7; criu dump -t "$(pgrep -x prog)" -D snap -o dump.log --cpu-cap=cpu $un && echo frozen || tail -3 snap/dump.log; touch go ;;
    wake) rm -f out; SNAP=snap; TOOL=$(basename "$4"); export TOOL; [ -e before ] && . ./before; [ -e during ] && bash ./during & timeout 40 setarch -R "$4" wake $SNAP ${un:+-- $un} > log 2>&1; e=$?; cat out; [ -e after ] && . ./after; echo "exit $e" ;;
esac
