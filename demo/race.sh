#!/usr/bin/env bash
# On a machine without AVX-512: wake every frozen model, let it finish, compare all of its output with the original's, and measure speed.
set -uo pipefail; mkdir -p res; (rustup target add x86_64-unknown-linux-musl >/dev/null 2>&1; cargo build --release --target x86_64-unknown-linux-musl 2>&1 | tail -1) & b=$!
sudo add-apt-repository -y ppa:criu/ppa >/dev/null 2>&1; sudo apt-get update -qq; sudo apt-get install -y -qq criu zstd bc >/dev/null; sudo tar -C / --zstd -xf demo.tar.zst; sudo chown -R root /opt/d; wait $b
T=$PWD/target/x86_64-unknown-linux-musl/release/transplant; Q="Once upon a time, in a data center far away, a small language model was running on a very large server. One night,"; speed() { grep -aoE 'decoded.*' "$1" | tail -1; }
echo "woken on $(grep -m1 'model name' /proc/cpuinfo | sed 's/.*: //')" | tee res/summary.txt
for r in 1 2 3; do /opt/d/bin/llama-simple-avx2 -m /opt/d/model.gguf -ngl 0 -n 200 "$Q" > /dev/null 2> n.err; echo "fresh, compiled for AVX2:           $(speed n.err)"; $T run -- /opt/d/bin/llama-simple -m /opt/d/model.gguf -ngl 0 -n 200 "$Q" > /dev/null 2> t.err; echo "fresh, AVX-512 build, translated:   $(speed t.err)"; done | tee -a res/summary.txt
for f in frozen/*/frozen.tar.zst; do d=$(dirname $f); sudo rm -rf /opt/d/run; sudo tar -C / --zstd -xf $f; sudo cp $d/cpu.txt /opt/d/run/; for n in 1 2 3 4; do sudo bash demo/wake.sh $T $n 240 40 > out.txt 2>&1; cp out.txt res/$(basename $d)-s$n.txt
  echo "frozen on $(cat $d/cpu.txt), state $n: $(grep -a 'new bytes' out.txt | sed 's/^--- //') | $(grep -aoE '[0-9]+ traps.*' out.txt | head -1) | $(grep -a -- '--- exit' out.txt | sed 's/--- //')"; done; done | tee -a res/summary.txt
cat res/summary.txt >> "$GITHUB_STEP_SUMMARY"
