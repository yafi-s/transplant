#!/usr/bin/env bash
# On a machine with AVX-512: start each program, sample its registers, freeze it, and keep the snapshot.
set -uo pipefail; . gate/env.sh; mkdir -p out; echo "{\"cpu\":\"$(model)\",\"avx512\":$(has512 && echo true || echo false)}" | tee out/host.json
has512 || { echo "no AVX-512 here"; exit 0; }
criu_install; sudo tar -C / --zstd -xf prefix.tar.zst; sudo chown -R root /opt/t; gcc -O2 -o xsample gate/xsample.c
for w in $ALL; do d=/opt/t/run/$w; sudo mkdir -p $d/img
  sudo -E bash -c ". gate/env.sh; cd /opt/t/w; exec setsid \$(cmd $w) < /dev/null > $d/log 2> $d/err" & sleep 4
  pid=$(pgrep -f "^[^ ]*(bash|perl|python3.12|node) /opt/t/w/$w" | head -1); [ -n "$pid" ] || { echo "{\"w\":\"$w\",\"error\":\"did not start\"}" >> out/capture.jsonl; sudo cat $d/err | tail -3; continue; }
  s=$(sudo ./xsample $pid 300); if sudo criu dump -t $pid -D $d/img -o dump.log --shell-job --file-locks >/dev/null 2>&1; then r=ok; else r=fail; sudo grep -m3 Error $d/img/dump.log; fi
  echo "{\"w\":\"$w\",\"dump\":\"$r\",\"lines\":$(wc -l < $d/log),\"mb\":$(sudo du -sm $d/img | cut -f1),\"regs\":${s:-null}}" | tee -a out/capture.jsonl; sudo pkill -9 -f "/opt/t/w/$w"; done
sudo tar -C / -cf - opt/t/run | zstd -q -T0 -3 -o out/snap.tar.zst; ls -la out
