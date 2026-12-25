#!/usr/bin/env bash
# bench/run.sh TRANSPLANT [filter]: native AVX2 against the AVX-512 build under transplant, on a CPU without AVX-512
T=$1; B=${TMPDIR:-/tmp}/tbench; mkdir -p $B; cd "$(dirname "$0")"; F="-O3 -ffast-math -fno-math-errno"
gcc $F -march=x86-64-v3 -o $B/v3 kernels.c || exit 1; gcc $F -march=x86-64-v4 -mavx512vnni -mprefer-vector-width=512 -o $B/v4 kernels.c || exit 1
$B/v3 $2 > $B/v3.txt; $T run -- $B/v4 $2 > $B/v4.txt; paste -d' ' $B/v3.txt $B/v4.txt | awk 'function lg(x){return log(x)} {r=$5/$2; s+=lg(r); n++; printf "%-12s AVX2 %8.0f ns   translated AVX-512 %8.0f ns   %.2fx\n", $1, $2, $5, r} END {printf "geometric mean %.2fx over %d\n", exp(s/n), n}'
