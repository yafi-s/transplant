#!/usr/bin/env bash
# Build /opt/t: a self-contained set of programs and libraries, so that both machines hold byte-identical files.
set -euxo pipefail
sudo rm -rf /opt/t; sudo mkdir -p /opt/t/{bin,lib,run,w}; sudo chown -R "$USER" /opt/t
(sudo apt-get update -qq; sudo apt-get install -y -qq patchelf perl redis-server zstd >/dev/null) & apt=$!
(curl -sL https://nodejs.org/dist/v22.12.0/node-v22.12.0-linux-x64.tar.xz | tar xJ -C /opt/t/w && cp /opt/t/w/node-*/bin/node /opt/t/bin/ && rm -rf /opt/t/w/node-*) & node=$!
curl -LsSf https://astral.sh/uv/install.sh | sh >/dev/null 2>&1; export PATH="$HOME/.local/bin:$PATH"
UV_PYTHON_INSTALL_DIR=/opt/t/py uv python install 3.12 -q; PY=$(ls -d /opt/t/py/cpython-3.12*/bin/python3.12 | head -1); ln -sfn "$(dirname "$(dirname "$PY")")" /opt/t/python
uv pip install -q --python "$PY" --break-system-packages numpy; uv pip install -q --python "$PY" --break-system-packages torch --index-url https://download.pytorch.org/whl/cpu
wait $apt; wait $node
cp /bin/bash /usr/bin/perl /opt/t/bin/; cp "$(readlink -f /usr/bin/redis-server)" /opt/t/bin/redis-server
cp gate/workloads/* /opt/t/w/
bins="/opt/t/bin/bash /opt/t/bin/perl /opt/t/bin/node /opt/t/bin/redis-server $PY"
for b in $bins; do ldd "$b" | awk '/=> \//{print $3}' ; done | sort -u | while read -r l; do cp -Ln "$l" /opt/t/lib/; done
cp -Ln /lib64/ld-linux-x86-64.so.2 /opt/t/lib/; for l in libm.so.6 libstdc++.so.6 libgcc_s.so.1 libpthread.so.0 libdl.so.2 librt.so.1 libutil.so.1; do cp -Ln /lib/x86_64-linux-gnu/$l /opt/t/lib/ || true; done
for b in ${bins/\/opt\/t\/bin\/node/}; do patchelf --set-interpreter /opt/t/lib/ld-linux-x86-64.so.2 --force-rpath --set-rpath /opt/t/lib:/opt/t/python/lib "$b"; done
/opt/t/bin/bash -c 'echo bash ok'; "$PY" -c 'import numpy, torch; print("numpy", numpy.__version__, "torch", torch.__version__)'; /opt/t/lib/ld-linux-x86-64.so.2 --library-path /opt/t/lib /opt/t/bin/node -e 'console.log("node", process.version)'; /opt/t/bin/redis-server --version
sha256sum /opt/t/lib/libc.so.6; du -sh /opt/t; tar -C / -cf - opt/t | zstd -q -T0 -6 -o prefix.tar.zst; ls -la prefix.tar.zst
