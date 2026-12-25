i=0; s=seed
while :; do s="${s:0:40}$((i*7919%104729))x"; t="${s//1/z}"; case "$t" in *zz*) k=a;; *) k=b;; esac; s="$k$t"; echo "$i $s"; i=$((i+1)); for j in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do :; done; done
