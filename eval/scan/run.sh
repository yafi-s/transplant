#!/usr/bin/env bash
# Which programs of the evaluation, and which common libraries, contain rcpps, rcpss, rsqrtps or rsqrtss? Needs prefix.tar.zst.
set -uo pipefail; mkdir -p res; (cd eval/scan && cargo build --release 2>&1 | tail -1); S=eval/scan/target/release/scan
sudo tar -C / --zstd -xf prefix.tar.zst; python3 eval/scan/libs.py > res/programs.txt; cut -d' ' -f2 res/programs.txt | sort -u | xargs $S > res/programs.jsonl
python3 -m venv /tmp/v; for w in numpy scipy scikit-learn pandas opencv-python-headless pillow onnxruntime tensorflow-cpu faiss-cpu numba numexpr pyarrow polars duckdb av imagecodecs soundfile soxr librosa shapely mkl jaxlib openvino sentencepiece tokenizers lightgbm xgboost; do /tmp/v/bin/pip install -q "$w" 2>&1 | grep -i error | sed "s/^/$w: /"; done; /tmp/v/bin/pip freeze > res/wheels.txt
find /tmp/v -type f \( -name '*.so' -o -name '*.so.*' \) -print0 | xargs -0 -n 50 $S > res/wheels.jsonl
sudo apt-get update -qq; for p in libavcodec60 libavfilter9 libswscale7 libswresample4 libx264-164 libx265-199 libvpx9 libaom3 libdav1d7 libsvtav1enc1d1 libopus0 libmp3lame0 libspeexdsp1 libfftw3-single3 libfftw3-double3 libgsl27 libopenblas0-pthread libblis4-pthread libatlas3-base libgl1-mesa-dri mesa-vulkan-drivers libpixman-1-0 \
  libopencv-core406t64 libopencv-imgproc406t64 libopencv-dnn406t64 libgdal34t64 libbullet3.24t64 libode8t64 libembree4-4 libopenvdb10.0t64 libsox3 libpipewire-0.3-0t64 libgegl-0.4-0t64 postgresql-16 gromacs lammps blender php8.3-cli ruby3.2 openjdk-21-jre-headless
do sudo apt-get install -y -qq --no-install-recommends $p >/dev/null 2>&1 && dpkg-query -W -f='${Package} ${Version}\n' $p || echo "not installed: $p"; done | tee res/packages.txt
find /usr/lib /usr/bin /usr/sbin /usr/libexec -xdev -type f -size +8k \( -perm -100 -o -name '*.so*' \) -print0 | xargs -0 -n 100 $S > res/system.jsonl; python3 eval/scan/count.py res | tee res/table.md
