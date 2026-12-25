#!/usr/bin/env bash
# usage: oldframe.sh TRANSPLANT-BINARY   (on a CPU without AVX-512)
W=$(mktemp -d); cd "$(dirname "$0")"; gcc -O1 -no-pie -mavx512f -mavx512bw -o $W/o c/oldframe.c || exit 1; A=$(nm $W/o | awk '$3=="old_return" {print $1}'); echo -n "with help: "; TRANSPLANT_TEST_RETURN=$A timeout 10 $1 run -- $W/o; R=$?; echo -n "without:   "; timeout 10 $1 run -- $W/o; exit $R
