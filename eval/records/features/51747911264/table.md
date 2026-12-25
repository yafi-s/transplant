## CPU features that differ between the machines we met

From /proc/cpuinfo. "some": not on every machine of that model, because the provider hides it on some.

| Feature | AMD EPYC 7763 (no AVX-512), 5 seen | AMD EPYC 9V45, 4 seen | AMD EPYC 9V74, 4 seen | Intel Xeon 6975P-C, 4 seen |
|---|---|---|---|---|
| amx_bf16 | - | - | - | yes |
| amx_int8 | - | - | - | yes |
| amx_tile | - | - | - | yes |
| arch_capabilities | - | - | - | yes |
| avx_vnni | - | yes | - | yes |
| bus_lock_detect | - | - | - | yes |
| cldemote | - | - | - | yes |
| clzero | yes | yes | yes | - |
| cmp_legacy | yes | yes | yes | - |
| cpuid_fault | - | - | - | yes |
| cr8_legacy | yes | yes | yes | - |
| decodeassists | yes | yes | yes | - |
| ept | - | - | - | yes |
| ept_ad | - | - | - | yes |
| flexpriority | - | - | - | yes |
| flush_l1d | - | - | - | yes |
| flushbyasid | yes | yes | yes | - |
| fsrm | yes | yes | yes | - |
| fxsr_opt | yes | yes | yes | - |
| gfni | - | yes | yes | yes |
| ibpb | - | - | - | yes |
| ibrs | - | - | - | yes |
| ibrs_enhanced | - | - | - | yes |
| ida | - | - | - | yes |
| md_clear | - | - | - | yes |
| misalignsse | yes | yes | yes | - |
| mmxext | yes | yes | yes | - |
| monitor | - | - | - | yes |
| movdir64b | - | - | - | yes |
| movdiri | - | - | - | yes |
| npt | yes | yes | yes | - |
| nrip_save | yes | yes | yes | - |
| ospke | - | - | - | yes |
| osvw | yes | yes | yes | - |
| pausefilter | yes | yes | yes | - |
| pdcm | - | - | - | yes |
| pfthreshold | yes | yes | yes | - |
| pku | - | - | - | yes |
| rdpru | yes | yes | yes | - |
| serialize | - | - | - | yes |
| ss | - | - | - | yes |
| ssbd | - | - | - | yes |
| sse4a | yes | yes | yes | - |
| stibp | - | - | - | yes |
| svm | yes | yes | yes | - |
| tme | - | - | - | yes |
| topoext | yes | yes | yes | - |
| tpr_shadow | - | - | - | yes |
| tsc_adjust | - | - | - | yes |
| tsc_scale | yes | yes | yes | - |
| user_shstk | yes | yes | yes | - |
| v_vmsave_vmload | yes | yes | yes | - |
| vmcb_clean | yes | yes | yes | - |
| vmx | - | - | - | yes |
| vnmi | - | - | - | yes |
| vpid | - | - | - | yes |
| waitpkg | - | - | - | yes |
| wbnoinvd | - | - | - | yes |
| x2apic | - | yes | - | yes |
| xsaveerptr | yes | yes | yes | - |

14 further differing features are parts of AVX-512.

## Which programs contain such instructions

Counted in every file with code that a program maps, in functions with known bounds (sure). Code between functions is counted apart: data there can look like instructions.
Code generated while the program runs (Java, Node.js, oneDNN) is not in the files. Containing an instruction does not mean running it.

| Feature | Missing on | Programs (sure) | Files | Between functions only |
|---|---|---|---|---|
| AMX_BF16 | AMD EPYC 7763 (no AVX-512), AMD EPYC 9V45, AMD EPYC 9V74 | - | - | torch_conv, torch_mlp, torch_tf |
| AMX_INT8 | AMD EPYC 7763 (no AVX-512), AMD EPYC 9V45, AMD EPYC 9V74 | llama (94) | libggml-cpu-sapphirerapids.so | - |
| AMX_TILE | AMD EPYC 7763 (no AVX-512), AMD EPYC 9V45, AMD EPYC 9V74 | llama (280) | libggml-cpu-sapphirerapids.so | torch_conv, torch_mlp, torch_tf |
| AVX_VNNI | AMD EPYC 7763 (no AVX-512), AMD EPYC 9V74 | llama (281) | libggml-cpu-alderlake.so | - |
| CLDEMOTE | AMD EPYC 7763 (no AVX-512), AMD EPYC 9V45, AMD EPYC 9V74 | - | - | gzip, np_blas, np_blas_mt, np_sort, np_ufunc, py_idle, py_json, py_sqlite, redis, sqlite_cli, torch_conv, torch_mlp |
| PKU | AMD EPYC 7763 (no AVX-512), AMD EPYC 9V45, AMD EPYC 9V74 | bash_loop, ffmpeg_av1, gzip, java, llama, llama_avx512, node_json, np_blas, np_blas_mt, np_sort, np_ufunc, openssl, perl_text, py_idle, py_json, py_sqlite, redis, sqlite_cli, torch_conv, torch_mlp, torch_tf, x264, x265, xz, zstd (3) | libc.so.6 | - |
| SERIALIZE | AMD EPYC 7763 (no AVX-512), AMD EPYC 9V45, AMD EPYC 9V74 | java (4) | libjvm.so | torch_conv, torch_mlp, torch_tf |
| SSE4A | Intel Xeon 6975P-C | - | - | torch_conv, torch_mlp, torch_tf |

Also found, but no two of our machines differ in them: ADX (on every machine), AMX_FP16, AVX_IFMA, AVX_VNNI_INT16, AVX_VNNI_INT8, CMPCCXADD, D3NOW, D3NOWEXT, FMA4, LKGS, LWP, PADLOCK_ACE, PADLOCK_PHE, PADLOCK_RNG, PREFETCHITI, PREFETCHWT1, RDRAND (on every machine), RDSEED (on every machine), RTM, SGX1, SHA (on every machine), SM3, SMAP (on every machine), SMX, VAES (VEX, ymm) (on every machine), VPCLMULQDQ (VEX, ymm) (on every machine), XOP, XSAVEC (on every machine), XSAVES (on every machine). Those that no machine has are chosen by CPU at run time and never run here.
