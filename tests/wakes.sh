#!/bin/bash
# Freeze a program and wake it several times on this machine: what an earlier wake has written down must not be used where it is not true. Everything
# happens in a PID namespace of its own, where process numbers repeat from wake to wake. With CRIU, as root or without; for a CPU without AVX-512.
# usage: wakes.sh TRANSPLANT NAME...
if [ "$1" != inside ]; then
    T=$(realpath "$1"); shift; S=$(cd "$(dirname "$0")/c/wakes" && pwd); ME=$(realpath "$0"); D=$(mktemp -d); trap 'rm -rf "$D"' EXIT; cd "$D" || exit 2; bad=0
    NS="unshare -pfmn --mount-proc"; [ "$(id -u)" = 0 ] || NS="unshare -Urpfmn --mount-proc"
    for n in ${@:-number_on_stack other_library_later other_program_later children_again first_deeds program_with_library}; do rm -rf ./*; right="upper half 0 0 0 0"; case $n in
            children_again) right="80 of 80 children right"; gcc -O2 -w -o prog "$S/$n.c" ;;
            first_deeds) right="right right right right right"; gcc -O2 -w -o prog "$S/$n.c" ;;
            program_with_library) right="6 of 6 programs right"; gcc -O2 -mavx512f -shared -fPIC -DLIB -o libk.so "$S/$n.c" && gcc -O2 -mavx512f -DKID -o kid "$S/$n.c" -L. -lk -Wl,-rpath,"$PWD" && gcc -O2 -o prog "$S/$n.c" ;;
            number_on_stack) gcc -O2 -w -o prog "$S/$n.c" ;;
            other_library_later) gcc -O2 -w -o prog "$S/$n.c" -ldl && gcc -shared -o libA.so "$S/$n.S" && gcc -shared -DB -o libB.so "$S/$n.S" ;;
            other_program_later) F="-O2 -w -no-pie -Wl,--section-start=.fixed=0x600000"; gcc $F -DB -o prog "$S/$n.c" && gcc $F -o another "$S/$n.c" ;; *) echo "no such test: $n"; exit 2 ;; esac || exit 2
        # What the file `which` says in each wake. The first one knows nothing and is right in any case; the later ones may use what it has learnt.
        case $n in other_library_later) wakes="A B B" ;; other_program_later) wakes="yes no no" ;; children_again) wakes="no no no no no" ;; program_with_library) wakes="no yes no yes yes" ;; *) wakes="no no no" ;; esac
        got=$($NS bash "$ME" inside freeze "$(id -u)" < /dev/null 2>&1); for w in $wakes; do case $w in no) rm -f which ;; yes) touch which ;; *) printf './lib%s.so\0' $w > which ;; esac; got="$got; $($NS bash "$ME" inside wake "$(id -u)" "$T" < /dev/null 2>&1 | tr '\n' ' ')"; done
        got=$(echo $got); want=$(echo $(echo "frozen$(for w in $wakes; do echo -n "; $right exit 0 "; done)")); if [ "$got" = "$want" ]; then echo "ok    $n"; else bad=$((bad + 1)); echo "FAIL  $n: $got"; tail -3 log 2> /dev/null | cut -c1-300 | sed 's/^/    /'; fi; done; echo "$bad fail"; exit $((bad > 0)); fi
# CRIU does not freeze a program with files that this script has inherited.
for f in /proc/self/fd/*; do f=${f##*/}; [ "$f" -gt 2 ] && eval "exec $f>&-"; done 2> /dev/null; un=; [ "$3" = 0 ] || un=--unprivileged; ip link set lo up # CRIU looks at what the kernel can do through it
case $2 in
    freeze) mkdir snap; echo 1000 > /proc/sys/kernel/ns_last_pid; setsid setarch -R ./prog < /dev/null > /dev/null 2>&1 & sleep 0.7; criu dump -t "$(pgrep -x prog)" -D snap -o dump.log --cpu-cap=cpu $un && echo frozen || tail -3 snap/dump.log; touch go ;;
    wake) rm -f out; timeout 40 setarch -R "$4" wake snap ${un:+-- $un} > log 2>&1; e=$?; cat out; echo "exit $e" ;;
esac
