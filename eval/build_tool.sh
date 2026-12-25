#!/usr/bin/env bash
# Build transplant from the commit that request.json names as "tool" (in full; default: this one) and install it. Writes the commit to res/commit.
# No branches: every machine builds for itself, and a branch that moves meanwhile would give them different versions.
set -euo pipefail
R=$(python3 -c 'import json; print(json.load(open("eval/request.json")).get("tool", "HEAD"))'); [[ $R = HEAD || $R =~ ^[0-9a-f]{40}$ ]] || { echo "\"tool\" must be a full commit, not $R"; exit 1; }; C=$(git rev-parse "$R^{commit}"); mkdir -p res; echo "$C" > res/commit
git worktree add -q --force /tmp/tool "$C"; rustup target add x86_64-unknown-linux-musl 2>&1 | tail -1; cd /tmp/tool
CARGO_TARGET_DIR=/tmp/tool-target cargo build --release --target x86_64-unknown-linux-musl --bin transplant 2>&1 | tail -2; sudo cp /tmp/tool-target/x86_64-unknown-linux-musl/release/transplant /usr/local/bin/transplant
echo "transplant from $C"; file /usr/local/bin/transplant
