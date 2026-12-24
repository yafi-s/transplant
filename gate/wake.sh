#!/usr/bin/env bash
# On a machine without AVX-512: restore each snapshot with today's tools only, and see what happens in the next seconds.
set -uo pipefail; . gate/env.sh; mkdir -p res; echo "{\"cpu\":\"$(model)\",\"avx512\":$(has512 && echo true || echo false)}" | tee res/host.json
if has512; then kind=control; else kind=stranded; fi
criu_install; sudo tar -C / --zstd -xf prefix.tar.zst; sudo chown -R root /opt/t
for s in snaps/*/snap.tar.zst; do src=$(dirname $s); sudo rm -rf /opt/t/run; sudo tar -C / --zstd -xf $s; srccpu=$(sed 's/.*"cpu":"\([^"]*\)".*/\1/' $src/host.json)
  for w in $ALL; do d=/opt/t/run/$w; [ -f $d/img/inventory.img ] || continue; before=$(wc -l < $d/log); sudo dmesg -C
    if sudo criu restore -D $d/img -o restore.log --shell-job --file-locks --cpu-cap=none -d >/dev/null 2>&1; then r=ok; else r=fail; fi; sleep 3
    pid=$(pgrep -f "/opt/t/w/$w" | head -1); alive=$([ -n "$pid" ] && echo true || echo false); after=$(wc -l < $d/log); trap=$(sudo dmesg | grep -m1 -o 'trap invalid opcode.* in [^[]*' | sed 's/.* in //; s/"//g')
    echo "{\"w\":\"$w\",\"kind\":\"$kind\",\"src\":\"$srccpu\",\"restore\":\"$r\",\"alive\":$alive,\"new_lines\":$((after-before)),\"illegal_in\":\"$trap\"}" | tee -a res/wake.jsonl; [ $r = ok ] || sudo grep -m2 Error $d/img/restore.log; sudo pkill -9 -f "/opt/t/w/$w"; done; done
