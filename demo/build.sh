#!/usr/bin/env bash
# Build /opt/d: llama.cpp compiled for AVX-512 only, a small open model, and the libraries they need.
set -euxo pipefail
sudo rm -rf /opt/d; sudo mkdir -p /opt/d/{bin,lib,run}; sudo chown -R "$USER" /opt/d; (sudo apt-get update -qq; sudo apt-get install -y -qq patchelf zstd ninja-build >/dev/null) & a=$!
git clone -q --depth 1 https://github.com/ggml-org/llama.cpp lc; git -C lc log -1 --format='llama.cpp %H %cs' | tee /opt/d/SOURCES
curl -sSL -o /opt/d/model.gguf https://huggingface.co/HuggingFaceTB/SmolLM2-360M-Instruct-GGUF/resolve/main/smollm2-360m-instruct-q8_0.gguf & m=$!
wait $a; cmake -S lc -B lc/b -G Ninja -DCMAKE_BUILD_TYPE=Release -DGGML_NATIVE=OFF -DGGML_AVX=ON -DGGML_AVX2=ON -DGGML_FMA=ON -DGGML_F16C=ON -DGGML_BMI2=ON -DGGML_AVX512=ON -DGGML_AVX512_VNNI=ON -DGGML_OPENMP=OFF -DBUILD_SHARED_LIBS=OFF -DLLAMA_CURL=OFF -DLLAMA_BUILD_SERVER=OFF -DLLAMA_BUILD_TESTS=OFF >/dev/null
cmake --build lc/b --target llama-simple -j4 | tail -2; cp lc/b/bin/llama-simple /opt/d/bin/
# the same program compiled for AVX2, to compare speed on the machine that wakes it
cmake -S lc -B lc/b2 -G Ninja -DCMAKE_BUILD_TYPE=Release -DGGML_NATIVE=OFF -DGGML_AVX=ON -DGGML_AVX2=ON -DGGML_FMA=ON -DGGML_F16C=ON -DGGML_BMI2=ON -DGGML_OPENMP=OFF -DBUILD_SHARED_LIBS=OFF -DLLAMA_CURL=OFF -DLLAMA_BUILD_SERVER=OFF -DLLAMA_BUILD_TESTS=OFF >/dev/null
cmake --build lc/b2 --target llama-simple -j4 | tail -1; cp lc/b2/bin/llama-simple /opt/d/bin/llama-simple-avx2; wait $m; echo "model SmolLM2-360M-Instruct Q8_0 (Apache-2.0) $(sha256sum /opt/d/model.gguf)" >> /opt/d/SOURCES
ldd /opt/d/bin/llama-simple | awk '/=> \//{print $3}' | while read -r l; do cp -Ln "$l" /opt/d/lib/; done; cp -L /lib64/ld-linux-x86-64.so.2 /opt/d/lib/; patchelf --set-interpreter /opt/d/lib/ld-linux-x86-64.so.2 --force-rpath --set-rpath /opt/d/lib /opt/d/bin/llama-simple /opt/d/bin/llama-simple-avx2
objdump -d /opt/d/bin/llama-simple | grep -c zmm; tar -C / -cf - opt/d | zstd -q -T0 -3 -o demo.tar.zst; ls -la demo.tar.zst
