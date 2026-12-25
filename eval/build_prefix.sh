#!/usr/bin/env bash
# Build /opt/t: every program and library the evaluation uses, so that both machines hold byte-identical files. Versions end up in /opt/t/VERSIONS.
set -euxo pipefail
E=$(cd "$(dirname "$0")" && pwd); sudo rm -rf /opt/t; sudo mkdir -p /opt/t/{bin,lib,run,w}; sudo chown -R "$USER" /opt/t; T=$(mktemp -d)
sudo apt-get update -qq; sudo apt-get install -y -qq patchelf perl redis-server zstd sqlite3 x264 x265 ffmpeg libssl-dev cmake g++ >/dev/null
(curl -fsSL https://nodejs.org/dist/v22.12.0/node-v22.12.0-linux-x64.tar.xz | tar xJ -C "$T" && cp "$T"/node-*/bin/node /opt/t/bin/) & p1=$!
(curl -fsSL -o "$T/jre.tgz" https://github.com/adoptium/temurin21-binaries/releases/download/jdk-21.0.13.1%2B2/OpenJDK21U-jre_x64_linux_hotspot_21.0.13.1_2.tar.gz && echo "18f44fab9065217f3ba61d0eef8a7b5f3c3713aa7293001b0d4ac10ede3850f0  $T/jre.tgz" | sha256sum -c && mkdir /opt/t/jre && tar xzf "$T/jre.tgz" -C /opt/t/jre --strip-components=1) & p2=$!
(curl -fsSL -o /opt/t/w/model.gguf https://huggingface.co/bartowski/SmolLM2-135M-Instruct-GGUF/resolve/09816acd5d99df7be770d85ea30822623dab342c/SmolLM2-135M-Instruct-Q8_0.gguf) & p3=$!
(git clone -q --depth 1 -b b6000 https://github.com/ggml-org/llama.cpp "$T/llama") & p4=$!
curl -LsSf https://astral.sh/uv/install.sh | sh >/dev/null 2>&1; export PATH="$HOME/.local/bin:$PATH"
UV_PYTHON_INSTALL_DIR=/opt/t/py uv python install 3.12 -q; PY=$(ls -d /opt/t/py/cpython-3.12*/bin/python3.12 | head -1); ln -sfn "$(dirname "$(dirname "$PY")")" /opt/t/python
uv pip install -q --python "$PY" --break-system-packages numpy==2.2.6; uv pip install -q --python "$PY" --break-system-packages torch==2.7.1 --index-url https://download.pytorch.org/whl/cpu
wait $p1; wait $p2; wait $p3; wait $p4
cp "$E"/w/* /opt/t/w/; cd /opt/t/w
# llama.cpp with one CPU backend per instruction set, chosen when the program starts, as in its release builds
cmake -S "$T/llama" -B "$T/lb" -DCMAKE_BUILD_TYPE=Release -DGGML_NATIVE=OFF -DGGML_BACKEND_DL=ON -DGGML_CPU_ALL_VARIANTS=ON -DBUILD_SHARED_LIBS=ON -DLLAMA_BUILD_TESTS=OFF -DLLAMA_BUILD_TOOLS=OFF -DLLAMA_BUILD_EXAMPLES=OFF -DLLAMA_BUILD_SERVER=OFF -DLLAMA_CURL=OFF >/dev/null
cmake --build "$T/lb" -j"$(nproc)" >"$T/lb.log" 2>&1 || { tail -30 "$T/lb.log"; exit 1; }; mkdir /opt/t/llama; cp -L "$T"/lb/bin/*.so* /opt/t/llama/; ls /opt/t/llama; mkdir /opt/t/llama512; for f in /opt/t/llama/libggml-cpu-*.so; do case $f in *sapphirerapids*) ;; *) ln "$f" /opt/t/llama512/;; esac; done
g++ -O2 -std=c++17 llm.cpp -I "$T/llama/include" -I "$T/llama/ggml/include" -L /opt/t/llama -lllama -lggml -lggml-base -o /opt/t/bin/llm
g++ -O3 -std=c++17 -ffp-contract=off throw.cpp -pthread -o /opt/t/bin/throw
gcc -O2 ossl.c -lcrypto -o /opt/t/bin/ossl; openssl genrsa -out key.pem 2048 2>/dev/null; gcc -O2 -mno-red-zone -masm=intel -mavx512f -mavx512bw -mavx512dq -mavx512vl regs.c -o /opt/t/bin/regs; gcc -O2 -mno-red-zone -masm=intel -mavx512f -mavx512bw -mavx512dq -mavx512vl in_handler.c -o /opt/t/bin/in_handler
JH=$(ls -d "$JAVA_HOME_21_X64" /usr/lib/jvm/temurin-21* 2>/dev/null | head -1); "$JH/bin/javac" -d . Loop.java
cp gohash.go "$T/main.go"; (cd "$T" && CGO_ENABLED=0 go build -o /opt/t/bin/gohash main.go)
ffmpeg -v error -f lavfi -i testsrc2=size=1280x720:rate=25 -frames:v 100 -pix_fmt yuv420p -c:v libsvtav1 -preset 8 clip.ivf
for b in bash perl redis-server sqlite3 gzip xz zstd x264 x265 ffmpeg; do cp "$(readlink -f "$(command -v $b)")" /opt/t/bin/$b; done
bins="$PY /opt/t/jre/bin/java"; for b in bash perl redis-server sqlite3 gzip xz zstd x264 x265 ffmpeg node llm ossl regs throw in_handler; do bins="$bins /opt/t/bin/$b"; done
for b in $bins /opt/t/llama/*.so*; do LD_LIBRARY_PATH=/opt/t/llama ldd "$b" | awk '/=> \//{print $3}' | grep -v '^/opt/t' || true; done | sort -u | while read -r l; do cp -Ln "$l" /opt/t/lib/; done
cp -Ln /lib64/ld-linux-x86-64.so.2 /opt/t/lib/; for l in libm.so.6 libstdc++.so.6 libgcc_s.so.1 libpthread.so.0 libdl.so.2 librt.so.1 libutil.so.1 libgomp.so.1; do cp -Ln /lib/x86_64-linux-gnu/$l /opt/t/lib/ || true; done
for b in ${bins/\/opt\/t\/bin\/node/}; do patchelf --set-interpreter /opt/t/lib/ld-linux-x86-64.so.2 --force-rpath --set-rpath /opt/t/lib:/opt/t/python/lib:/opt/t/llama:/opt/t/jre/lib "$b"; done
{ "$PY" -c 'import sys, numpy, torch; print("python", sys.version.split()[0]); print("numpy", numpy.__version__); print("torch", torch.__version__)'; /opt/t/lib/ld-linux-x86-64.so.2 --library-path /opt/t/lib /opt/t/bin/node -e 'console.log("node", process.version)'; go version
  dpkg-query -W -f='${Package} ${Version}\n' libc6 bash perl-base redis-server sqlite3 gzip xz-utils zstd x264 x265 ffmpeg libdav1d7 libssl3t64; grep -a JAVA_RUNTIME_VERSION /opt/t/jre/release; echo "llama.cpp b6000"; sha256sum model.gguf; } | tee /opt/t/VERSIONS
cd "$E/.."; du -sh /opt/t; tar -C / -cf - opt/t | zstd -q -T0 -6 -o prefix.tar.zst; ls -la prefix.tar.zst
