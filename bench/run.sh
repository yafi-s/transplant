#!/usr/bin/env bash
# bench/run.sh TRANSPLANT [filter]: native AVX2 against the AVX-512 build under transplant, on a CPU without AVX-512.
# Two builds for AVX2: as compilers do it by default, and with loops unrolled and sums split over several registers, which is what a careful author
# would write by hand. filter_i32 is written with intrinsics in the AVX-512 build and as a plain loop in the others.
T=$1; B=${TMPDIR:-/tmp}/tbench; mkdir -p $B; cd "$(dirname "$0")" || exit 1; F="-O3 -ffast-math -fno-math-errno"
gcc $F -march=x86-64-v3 -o $B/v3 kernels.c && gcc $F -march=x86-64-v3 -funroll-loops -fvariable-expansion-in-unroller --param max-variable-expansions-in-unroller=8 -o $B/v3u kernels.c && gcc $F -march=x86-64-v4 -mavx512vnni -mprefer-vector-width=512 -o $B/v4 kernels.c || exit 1
$B/v3 $2 > $B/v3.txt; $B/v3u $2 > $B/v3u.txt; $T run -- $B/v4 $2 > $B/v4.txt; paste -d' ' $B/v3.txt $B/v3u.txt $B/v4.txt | awk '{r = $8 / $2; u = $8 / $5; s += log(r); t += log(u); n++; printf "%-12s AVX2 %8.0f ns   unrolled %8.0f ns   translated AVX-512 %8.0f ns   %.2fx  %.2fx\n", $1, $2, $5, $8, r, u} END {printf "geometric mean %.2fx, against unrolled %.2fx, over %d\n", exp(s/n), exp(t/n), n}'
