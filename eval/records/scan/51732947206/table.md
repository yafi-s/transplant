## Programs of the evaluation

Instructions in functions with known bounds (sure) and in other code that decodes consistently (likely). Having one does not mean running it. The x87 column counts only sure
ones: their encodings (d9 ff and the like) are also common in jump tables and offsets, so a likely one there is mostly data.

| Program | rcp, rsqrt: sure | likely | x87 | Where |
|---|---:|---:|---:|---|
| bash_loop | 0 | 0 | 0 | none |
| perl_text | 0 | 0 | 39 | libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8) |
| py_idle | 0 | 0 | 39 | libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8) |
| py_json | 0 | 0 | 39 | libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8) |
| py_sqlite | 0 | 0 | 39 | libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8) |
| np_blas | 0 | 0 | 39 | libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8) |
| np_blas_mt | 0 | 0 | 39 | libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8) |
| np_sort | 0 | 0 | 39 | libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8) |
| np_ufunc | 0 | 0 | 39 | libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8) |
| torch_mlp | 187 | 375 | 39 | libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8); libtorch_cpu.so (rcpps 153, rsqrtps 125, rsqrtss 44, vrcpps 128, vrcpss 1, vrsqrtps 87, vrsqrtss 23); libtorch_python.so (rsqrtps 1) |
| torch_tf | 187 | 375 | 39 | libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8); libtorch_cpu.so (rcpps 153, rsqrtps 125, rsqrtss 44, vrcpps 128, vrcpss 1, vrsqrtps 87, vrsqrtss 23); libtorch_python.so (rsqrtps 1) |
| torch_conv | 187 | 375 | 39 | libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8); libtorch_cpu.so (rcpps 153, rsqrtps 125, rsqrtss 44, vrcpps 128, vrcpss 1, vrsqrtps 87, vrsqrtss 23); libtorch_python.so (rsqrtps 1) |
| java | 122 | 9 | 39 | libjsvml.so (rcpps 37, rsqrtps 21, vrcpps 46, vrsqrtps 21); libjvm.so (rcpps 2, rsqrtps 4); libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8) |
| redis | 0 | 0 | 39 | libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8) |
| sqlite_cli | 0 | 0 | 39 | libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8) |
| gzip | 0 | 0 | 39 | libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8) |
| zstd | 0 | 0 | 39 | libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8) |
| xz | 0 | 0 | 39 | libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8) |
| openssl | 0 | 0 | 0 | none |
| x264 | 34 | 6 | 39 | libavcodec.so.60 (rsqrtps 4); libcodec2.so.1.2 (vrcpps 4); libjxl.so.0.7 (rcpps 21, vrcpps 7); libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8); libopus.so.0 (rcpps 1, rsqrtps 1); libx264.so.164 (vrcpps 2) |
| x265 | 0 | 0 | 39 | libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8) |
| ffmpeg_av1 | 34 | 6 | 41 | libavcodec.so.60 (rsqrtps 4); libcaca.so.0 (f2xm1 1, fyl2x 1); libcodec2.so.1.2 (vrcpps 4); libjxl.so.0.7 (rcpps 21, vrcpps 7); libm.so.6 (f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8); libopus.so.0 (rcpps 1, rsqrtps 1); libx264.so.164 (vrcpps 2) |
| go_hash | 0 | 0 | 0 | none |

## Python wheels

34 of 761 files with code contain at least one rcp or rsqrt instruction, 0 at least one x87 function. 0 could not be read. A further 80 hold only the bytes.

| File | MB | rcp, rsqrt: sure | likely | x87 | Which |
|---|---:|---:|---:|---:|---|
| /tmp/v/lib/libmkl_vml_avx2.so.3 | 14 | 0 | 578 | 0 | rcpps 3, vrcpps 377, vrcpss 15, vrsqrtps 171, vrsqrtss 12 |
| /tmp/v/lib/libmkl_vml_mc3.so.3 | 12 | 0 | 461 | 0 | rcpps 329, rsqrtps 132 |
| tensorflow/libtensorflow_cc.so.2 | 776 | 379 | 0 | 0 | vrcpps 138, vrsqrtps 241 |
| /tmp/v/lib/libmkl_vml_def.so.3 | 8 | 0 | 245 | 0 | rcpps 185, rsqrtps 60 |
| nvidia/nccl/lib/libnccl.so.2 | 189 | 0 | 227 | 0 | rcpps 109, rsqrtps 69, vrcpps 4, vrcpss 21, vrsqrtss 24 |
| cv2/cv2.abi3.so | 78 | 2 | 152 | 0 | rcpps 15, rsqrtps 105, vrcpps 20, vrcpss 4, vrsqrtps 10 |
| /tmp/v/lib/libmkl_avx2.so.3 | 56 | 142 | 0 | 0 | vrcpps 90, vrsqrtps 8, vrsqrtss 44 |
| /tmp/v/lib/libmkl_mc3.so.3 | 57 | 129 | 0 | 0 | rcpps 60, rsqrtps 12, rsqrtss 57 |
| /tmp/v/lib/libmkl_def.so.3 | 47 | 112 | 0 | 0 | rcpps 56, rsqrtps 12, rsqrtss 44 |
| /tmp/v/lib/libmkl_intel_thread.so.3 | 42 | 66 | 0 | 0 | rcpps 48, rsqrtss 18 |
| tensorflow/lite/python/libpywrap_tflite_common.so | 15 | 54 | 0 | 0 | rsqrtps 8, vrcpps 18, vrsqrtps 28 |
| opencv_python_headless.libs/libdav1d-38d127d7.so.7.0.0 | 2 | 0 | 45 | 0 | rcpps 16, vrcpps 29 |
| av.libs/libdav1d-7a1d7e67.so.7.0.0 | 1 | 0 | 44 | 0 | rcpps 16, vrcpps 28 |
| imagecodecs.libs/libavif-db7cb030.so.16.4.2 | 4 | 1 | 42 | 0 | rcpps 16, rcpss 1, vrcpps 26 |
| pillow.libs/libavif-c6062d5f.so.16.4.2 | 4 | 0 | 42 | 0 | rcpps 16, vrcpps 26 |
| /tmp/v/lib/libmkl_sequential.so.3 | 24 | 40 | 0 | 0 | rcpps 38, rsqrtss 2 |
| /tmp/v/lib/libmkl_tbb_thread.so.3 | 32 | 40 | 0 | 0 | rcpps 38, rsqrtss 2 |
| /tmp/v/lib/libmkl_scalapack_lp64.so.2 | 6 | 32 | 0 | 0 | rcpps 10, rsqrtps 5, rsqrtss 17 |
| /tmp/v/lib/libmkl_scalapack_ilp64.so.2 | 6 | 32 | 0 | 0 | rcpps 10, rsqrtps 5, rsqrtss 17 |
| imagecodecs.libs/libjxl-e81758c2.so.0.13.0 | 4 | 21 | 0 | 0 | rcpps 14, vrcpps 7 |
| av.libs/libx265-8033038c.so.217 | 19 | 17 | 0 | 0 | rcpps 14, rsqrtps 3 |
| /tmp/v/lib/libmkl_vml_avx10.so.3 | 15 | 0 | 11 | 0 | rcpps 2, vrsqrtps 9 |
| /tmp/v/lib/libmkl_vml_avx512.so.3 | 15 | 0 | 11 | 0 | rcpps 2, vrsqrtps 9 |
| /tmp/v/lib/libmkl_core.so.3 | 69 | 9 | 0 | 0 | rcpps 2, rsqrtss 7 |
| _soundfile_data/libsndfile_x86_64.so | 3 | 6 | 0 | 0 | rcpps 5, rsqrtps 1 |
| opencv_python_headless.libs/libavcodec-e863e0e1.so.63.1.102 | 17 | 0 | 4 | 0 | rsqrtps 4 |
| av.libs/libopus-114e2b1a.so.0.11.1 | 0 | 3 | 0 | 0 | rcpps 2, rsqrtps 1 |
| imagecodecs.libs/libmeshoptimizer-391f53b3.so | 0 | 2 | 0 | 0 | rcpps 1, rsqrtps 1 |
| hf_xet/hf_xet.abi3.so | 11 | 0 | 2 | 0 | vrcpss 2 |
| clang/native/libclang.so | 60 | 0 | 2 | 0 | rcpps 1, vrcpss 1 |
| _polars_runtime_32/_polars_runtime.abi3.so | 163 | 0 | 2 | 0 | vrcpss 2 |
| av.libs/libx264-3d1f6fe9.so.165 | 2 | 0 | 2 | 0 | vrcpps 2 |
| /tmp/v/lib/libmkl_gnu_thread.so.3 | 29 | 2 | 0 | 0 | rcpps 2 |
| opencv_python_headless.libs/libavif-24bb8032.so.16.4.2 | 1 | 1 | 0 | 0 | rcpss 1 |

## Ubuntu packages and what the runner has installed

45 of 4936 files with code contain at least one rcp or rsqrt instruction, 2 at least one x87 function. 0 could not be read. A further 490 hold only the bytes.

| File | MB | rcp, rsqrt: sure | likely | x87 | Which |
|---|---:|---:|---:|---:|---|
| /usr/lib/x86_64-linux-gnu/libembree4.so.4 | 38 | 17152 | 0 | 0 | rcpps 1885, rcpss 512, rsqrtps 251, rsqrtss 787, vrcpps 7696, vrcpss 1886, vrsqrtps 1339, vrsqrtss 2796 |
| /usr/lib/x86_64-linux-gnu/libgromacs_mpi.so.8.0.0 | 16 | 2830 | 0 | 0 | rcpps 495, rsqrtps 2335 |
| /usr/lib/x86_64-linux-gnu/libgromacs.so.8.0.0 | 17 | 2830 | 0 | 0 | rcpps 495, rsqrtps 2335 |
| /usr/lib/firefox/libxul.so | 181 | 1668 | 45 | 0 | rcpps 1222, rcpss 49, rsqrtps 366, rsqrtss 15, vrcpps 51, vrsqrtps 10 |
| /usr/lib/x86_64-linux-gnu/libgromacs_mpi_d.so.8.0.0 | 17 | 1711 | 0 | 0 | rcpps 467, rsqrtps 1244 |
| /usr/lib/x86_64-linux-gnu/libgromacs_d.so.8.0.0 | 17 | 1711 | 0 | 0 | rcpps 467, rsqrtps 1244 |
| /usr/bin/blender | 75 | 300 | 6 | 0 | rcpps 3, rcpss 18, rsqrtps 264, vrcpss 19, vrsqrtss 2 |
| /usr/lib/jvm/temurin-21-jdk-amd64/lib/libjsvml.so | 0 | 122 | 3 | 0 | rcpps 37, rsqrtps 21, vrcpps 46, vrsqrtps 21 |
| /usr/lib/jvm/java-21-openjdk-amd64/lib/libjsvml.so | 0 | 122 | 0 | 0 | rcpps 37, rsqrtps 18, vrcpps 46, vrsqrtps 21 |
| /usr/lib/jvm/temurin-25-jdk-amd64/lib/libjsvml.so | 0 | 122 | 0 | 0 | rcpps 37, rsqrtps 18, vrcpps 46, vrsqrtps 21 |
| /usr/lib/jvm/temurin-17-jdk-amd64/lib/libjsvml.so | 0 | 122 | 0 | 0 | rcpps 37, rsqrtps 18, vrcpps 46, vrsqrtps 21 |
| /usr/lib/x86_64-linux-gnu/libmvec.so.1 | 0 | 45 | 0 | 0 | rcpps 13, rsqrtps 9, vrcpps 13, vrsqrtps 10 |
| /usr/lib/firefox/libmozavcodec.so | 4 | 0 | 42 | 0 | rcpps 16, vrcpps 26 |
| /usr/lib/llvm-18/bin/llvm-exegesis | 88 | 0 | 39 | 0 | rcpps 22, rsqrtps 16, vrcpss 1 |
| /usr/lib/x86_64-linux-gnu/libLLVM.so.19.1 | 122 | 0 | 29 | 0 | rcpps 3, rsqrtps 26 |
| /usr/lib/x86_64-linux-gnu/libjxl.so.0.7.0 | 3 | 28 | 0 | 0 | rcpps 21, vrcpps 7 |
| /usr/lib/llvm-18/lib/libLLVM.so.1 | 117 | 0 | 20 | 0 | rcpps 4, rsqrtps 15, vrcpss 1 |
| /usr/lib/x86_64-linux-gnu/libgdal.so.34.3.8.4 | 23 | 20 | 0 | 0 | rcpps 2, rsqrtps 2, rsqrtss 14, vrcpps 2 |
| /usr/lib/x86_64-linux-gnu/libLLVM.so.20.1 | 136 | 0 | 19 | 0 | rcpps 15, rsqrtps 4 |
| /usr/lib/x86_64-linux-gnu/libLLVM-16.so.1 | 117 | 0 | 14 | 0 | rcpps 2, rsqrtps 12 |
| /usr/lib/jvm/temurin-11-jdk-amd64/lib/server/libjvm.so | 23 | 0 | 10 | 0 | rcpps 7, rsqrtps 3 |
| /usr/lib/llvm-16/bin/llvm-exegesis | 89 | 0 | 10 | 0 | rcpps 5, rsqrtps 3, vrsqrtss 2 |
| /usr/lib/x86_64-linux-gnu/libLLVM-17.so.1 | 117 | 0 | 8 | 0 | rcpps 2, rsqrtps 6 |
| /usr/lib/llvm-17/bin/llvm-exegesis | 89 | 0 | 8 | 0 | rcpps 2, rsqrtps 6 |
| /usr/lib/jvm/temurin-21-jdk-amd64/lib/server/libjvm.so | 25 | 0 | 6 | 0 | rcpps 2, rsqrtps 4 |
| /usr/lib/x86_64-linux-gnu/libopencv_core.so.4.6.0 | 3 | 6 | 0 | 0 | rsqrtps 2, vrsqrtps 4 |
| /usr/lib/llvm-18/bin/obj2yaml | 6 | 0 | 5 | 0 | rcpps 4, rsqrtps 1 |
| /usr/lib/firefox/libgkcodecs.so | 9 | 4 | 0 | 0 | rcpps 1, rsqrtps 3 |
| /usr/lib/x86_64-linux-gnu/libcodec2.so.1.2 | 16 | 4 | 0 | 0 | vrcpps 4 |
| /usr/lib/x86_64-linux-gnu/libavcodec.so.60.31.102 | 15 | 0 | 4 | 0 | rsqrtps 4 |
| /usr/lib/x86_64-linux-gnu/liblldb-16.so.1 | 15 | 0 | 4 | 0 | rcpps 4 |
| /usr/lib/x86_64-linux-gnu/libclang-17.so.17 | 30 | 0 | 3 | 0 | rcpps 1, rsqrtps 2 |
| /usr/lib/llvm-16/bin/clang-tidy | 27 | 0 | 3 | 0 | rsqrtps 3 |
| /usr/lib/x86_64-linux-gnu/libx264.so.164 | 1 | 0 | 2 | 0 | vrcpps 2 |
| /usr/lib/x86_64-linux-gnu/libclang-18.so.18 | 32 | 0 | 2 | 0 | rcpps 1, rsqrtps 1 |
| /usr/lib/x86_64-linux-gnu/libopus.so.0.9.0 | 0 | 2 | 0 | 0 | rcpps 1, rsqrtps 1 |
| /usr/lib/llvm-18/bin/clang-reorder-fields | 0 | 0 | 1 | 0 | rcpps 1 |
| /usr/lib/llvm-18/bin/diagtool | 0 | 0 | 1 | 0 | rcpps 1 |
| /usr/lib/llvm-18/bin/c-index-test | 31 | 0 | 1 | 0 | rsqrtps 1 |
| /usr/lib/llvm-18/lib/libclang-cpp.so.18.1 | 61 | 0 | 1 | 0 | rsqrtps 1 |
| /usr/lib/llvm-18/lib/LLVMPolly.so | 3 | 0 | 1 | 0 | rcpps 1 |
| /usr/lib/x86_64-linux-gnu/libOpenImageIO.so.2.4.17 | 8 | 1 | 0 | 0 | rcpss 1 |
| /usr/lib/llvm-17/lib/clang/17/lib/linux/libclang_rt.hwasan_aliases-x86_64.so | 0 | 0 | 1 | 0 | rcpps 1 |
| /usr/lib/llvm-16/bin/c-index-test | 31 | 0 | 1 | 0 | rsqrtps 1 |
| /usr/lib/llvm-16/lib/libclang-cpp.so.16 | 59 | 0 | 1 | 0 | rsqrtps 1 |
| /usr/lib/x86_64-linux-gnu/libm.so.6 | 0 | 0 | 0 | 39 | f2xm1 5, fpatan 22, fyl2x 4, fyl2xp1 8 |
| /usr/lib/x86_64-linux-gnu/libcaca.so.0.99.20 | 0 | 0 | 0 | 2 | f2xm1 1, fyl2x 1 |
