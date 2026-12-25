#!/usr/bin/env bash
# Dr.avx, built in a container with Ubuntu 20.04 and GCC 9.4, the system its README names. Built with the compilers of Ubuntu 22.04 or 24.04 it crashes while starting
# /bin/true (run 51744362295, see dravx.sh).
set -euxo pipefail
D=$PWD; T=$(mktemp -d); git clone -q https://github.com/solecnugit/Dr.avx.git "$T/d"; git -C "$T/d" checkout -q 5ad5201116962df21a442529a7d3bfdeaf763d57
docker run --rm -v "$T/d:/d" -w /d ubuntu:20.04 bash -c 'apt-get update -qq; DEBIAN_FRONTEND=noninteractive apt-get install -y -qq git cmake g++ make perl zlib1g-dev libunwind-dev libsnappy-dev liblz4-dev libxxhash-dev >/dev/null; git config --global --add safe.directory /d; gcc --version | head -1; cmake -S . -B build -DCMAKE_BUILD_TYPE=Release >/dev/null; cmake --build build -j4 >b.log 2>&1 || { tail -30 b.log; exit 1; }'
sudo mkdir -p /opt/rivals/dravx; cd "$T/d"; for x in bin64 lib64 include ext tools; do [ -e build/$x ] && sudo cp -a build/$x /opt/rivals/dravx/; done; sudo cp License.txt /opt/rivals/dravx/; ls -R /opt/rivals/dravx/lib64 | head; tar -C / --exclude='*.a' --exclude='*.o' -cf - opt/rivals/dravx | zstd -q -T0 -9 -o "$D/dravx.tar.zst"; ls -la "$D/dravx.tar.zst"
