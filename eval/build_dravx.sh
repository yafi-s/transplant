#!/usr/bin/env bash
set -euxo pipefail
sudo apt-get update -qq; sudo apt-get install -y -qq libunwind-dev libsnappy-dev liblz4-dev libxxhash-dev zstd >/dev/null; D=$PWD; T=$(mktemp -d); git clone -q https://github.com/solecnugit/Dr.avx.git "$T/d"; cd "$T/d"; git checkout -q 5ad5201116962df21a442529a7d3bfdeaf763d57
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release >/dev/null; cmake --build build -j4 >b.log 2>&1 || { tail -30 b.log; exit 1; }
sudo mkdir -p /opt/rivals/dravx; for x in bin64 lib64 include ext tools drmemory; do [ -e build/$x ] && sudo cp -a build/$x /opt/rivals/dravx/; done; sudo cp License.txt /opt/rivals/dravx/; ls build; tar -C / --exclude='*.a' -cf - opt/rivals/dravx | zstd -q -T0 -9 -o "$D/dravx.tar.zst"; ls -la "$D/dravx.tar.zst"
