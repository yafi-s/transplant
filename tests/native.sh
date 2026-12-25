#!/usr/bin/env bash
# Run the approximation tests as if the program came from the other vendor's CPU.
set -uo pipefail; M=$(grep -m1 'model name' /proc/cpuinfo | sed 's/.*: //'); A=$(grep -qw avx512bw /proc/cpuinfo && echo yes || echo no); echo "$M, AVX-512: $A"; grep -q GenuineIntel /proc/cpuinfo && O=amd H=intel || O=intel H=amd
rustup target add x86_64-unknown-linux-musl >/dev/null 2>&1; cargo build --release --target x86_64-unknown-linux-musl 2>&1 | tail -1; T=${CARGO_TARGET_DIR:-target}/x86_64-unknown-linux-musl/release; W=$(mktemp -d); R=0
gcc -O2 -o $W/approx tests/c/approx.c || exit 1
for s in $H $O; do E=$($T/approxtest expect $s); G=$(TRANSPLANT_STATS=1 TRANSPLANT_SOURCE=$s timeout 60 $T/transplant run -- $W/approx 5 2> $W/err | sort | uniq -c | sed 's/^ *//'); echo "as if from $s: $G"; [ "$G" = "5 $E" ] || { echo "WRONG, expected 5 $E"; tail -5 $W/err; R=1; }; done; grep -E 'keeping|traps' $W/err | cut -c1-200
if [ $A = yes ]; then gcc -O2 -mavx512f -mavx512bw -pthread -o $W/a5 tests/c/approx512.c || exit 1; echo "alone:      $($W/a5)" || R=1; echo "transplant: $(TRANSPLANT_STATS=1 TRANSPLANT_SOURCE=$O timeout 100 $T/transplant run -- $W/a5 2> $W/err)" || R=1; grep -E 'keeping|traps' $W/err | cut -c1-200; TRANSPLANT_SOURCE=$O timeout 100 $T/transplant run -- $W/a5 > /dev/null 2>&1 || { echo FAILED; R=1; }; fi; exit $R
