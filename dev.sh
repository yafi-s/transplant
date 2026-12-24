#!/usr/bin/env bash
# Local helper: build inside Linux with the target directory on the Linux disk, using at most 4 cores at low priority.
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/lab/tgt} PATH=$HOME/.cargo/bin:$PATH; cd "$(dirname "$0")"; exec nice -n 10 "$@"
