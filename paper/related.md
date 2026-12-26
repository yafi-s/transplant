# Related work: sources, read levels and risks

**Access date:** all sources accessed 2026-12-24. The last section was added on 2026-12-25.

**Read levels**
- **R:** raw primary text, relevant parts only.
- **F:** primary page read through a summarizing fetch tool.
- **A:** abstract or metadata only.
- **S:** search snippet only, unverified.
- **†:** read by a delegated agent; the level is as it reported.

BibTeX is in `refs.bib`.

## Q1. Cross-vendor numerical drift

| Source | What it does | Difference from our tool | Read |
|---|---|---|---|
| O'Callahan, [rr Trace Portability: Diverging Behavior of RSQRTSS in AMD vs Intel](https://robert.ocallahan.org/2021/09/rr-trace-portability-diverging-behavior.html), blog, 9 Sep 2021 | RSQRTSS(256) gives `3d7ff000` on Skylake and `3d7ff800` on AMD Rome, which broke a real replay. It notes RCPSS and likely the packed and VEX forms too, and an x87 FIP difference. | Record-replay, not live migration. | R |
| O'Callahan, [Emulating AMD Approximate Arithmetic Instructions On Intel](https://robert.ocallahan.org/2021/09/emulating-amd-rsqrtss-etc-on-intel.html), blog, 11 Sep 2021 | Computes all 2³² inputs on both vendors and XORs them: 22 distinct differences for RSQRT and 17 for RCP, indexed by the top 21 bits (2 MB per table). Pernosco's instrumentation applies this to the SSE and VEX forms, including memory operands, in either direction. | **Same fix in principle.** It needs an rr recording; ours works on a live restored process. | R |
| O'Callahan, [Releasing rr Remix](https://robert.ocallahan.org/2026/12/rr-remix.html), 3 Dec 2026; [rr source](https://github.com/rr-debugger/rr) at `73a7a59`, `src/remix/` | Open-sources the instrumentation. `RemixModule.cc:325-327` turns on RCP/RSQRT correction when the host vendor differs from the trace vendor. `Generator.cc` covers eight SSE and VEX opcodes using `zen_rcp_deltas` and `zen_rsqrt_deltas`. Tool code runs inside the tracee's address space. | Replay only. | R |
| shadPS4, [PR #5241](https://github.com/shadps4-emu/shadPS4/pull/5241), merged 6 Oct 2026 | Patches (V)RCPPS and (V)RSQRTPS in a running game so Intel hosts return AMD's values, using XOR tables; it credits the Pernosco post. | In-place patching with vendor tables, but for an emulated game, not a migrated process. | R |
| hakuX-lr, [PR #316](https://github.com/portare-ch/hakuX-lr/pull/316), Nov 2026 (small project) | Corrects RCPSS/RCPPS register forms to Intel values inside a KVM guest on AMD. | Emulator-specific, not migration of a general process. | R |
| Dawson, [Floating-Point Determinism](https://randomascii.wordpress.com/2013/07/16/floating-point-determinism/), blog, 2013 | Says the four estimate instructions differ across vendors, and that "it is also a concern for live migration of virtual machines". | States the problem; no fix. | R |
| Intel, [oneMKL Developer Guide, Conditional Numerical Reproducibility](https://www.intel.com/content/www/us/en/docs/onemkl/developer-guide-linux/2025-2/get-started-with-conditional-num-reproducibility.html) | Says `rcpps`/`rsqrtps` may differ on Intel-compatible CPUs; the COMPATIBLE branch avoids them. | Avoidance inside MKL only, chosen by the user in advance. | F |
| [Bochs `sse_rcp.cc`](https://github.com/bochs-emu/Bochs/blob/master/bochs/cpu/sse_rcp.cc) | Uses its own fixed tables (2048 entries for RCP, two of 1024 for RSQRT). The one value checked, rsqrt(256), matches the Intel value above; no vendor switch seen. | Full-system emulator, one behaviour. | R |
| [QEMU `ops_sse.h`](https://github.com/qemu/qemu/blob/master/target/i386/ops_sse.h) | TCG computes exact-style `1/x` and `1/sqrt(x)` in softfloat, so it matches neither vendor. | No hardware fidelity. | R |
| Valgrind, VEX [`host_amd64_isel.c`](https://sourceware.org/git/?p=valgrind.git;a=blob;f=VEX/priv/host_amd64_isel.c) | Lowers the estimate operations back to native RCPF/RSQRTF, so results follow the host. | Passthrough. | R |
| Ahrens, Demmel, Nguyen, [Algorithms for Efficient Reproducible Floating Point Summation](https://doi.org/10.1145/3389360), TOMS 2020 (ReproBLAS) | Reproducible summation despite reordering. | Does not address estimate instructions, going by the abstract. | A |
| PyTorch, [Reproducibility notes](https://docs.pytorch.org/docs/2.16/notes/randomness.html) | Gives no guarantee across releases or platforms. | Disclaimer only. | R |

**Searches that found nothing** (absence in these searches, not proof):
- A VMware, KVM, Xen or QEMU migration guide mentioning these instructions.
- A CRIU GitHub issue matching `rsqrtps`.
- A report of mixed-fleet ML training drifting because of them.
- Official physics-engine documentation on the vendor difference.

**Other instructions.** The rr posts name CPUID and x87 FIP; rr Remix also handles LZCNT/TZCNT and XSAVE format differences.

## Q2. Running AVX-512 programs on CPUs without it

| Source | What it does | Difference from our tool | Read |
|---|---|---|---|
| Tang, Wu, Li, Liao, Guo, Huang, [Dr.avx](https://doi.org/10.1109/CGO68049.2026.11394840), CGO 2026; [code](https://github.com/solecnugit/Dr.avx) at `5ad5201` | DynamoRIO 10.0.0-based AVX-512-to-AVX2 translation (mirroring, AVX lowering, scalar fallback). Reports 1.44× on SPEC CINT2017 **against native AVX-512**, and 95–99% of native tokens/s on llama.cpp. | See below. | A, repo R; **paper body not read** |
| Cai, Zhang (Montage), [US12817653B2](https://patents.google.com/patent/US12817653B2/en), filed 2021, dated 1 Dec 2026 | After VM live migration, the exception is trapped, KVM decodes the instruction and emulates it with the destination's ISA. Claim 4 names AVX-512 source and AVX2 destination; claim 1 includes a regression test library. | **Closest for migration.** VM-level and per instruction. A text search of the description finds no mention of registers, zmm, opmask or translating surrounding code. | R |
| Undo, [AVX-512 recording portability](https://docs.undo.io/GlibcAVX512.html); [release notes](https://docs.undo.io/ReleaseNotesArchive.html) (6.12, 7.3) | Since 6.12, recordings whose AVX-512 use comes from glibc string and wchar functions replay on hosts without AVX-512; the 7.3 notes refer to the engine's AVX-512 emulation. Other AVX-512 use is refused. | Replay of a recording, limited coverage. | R |
| He et al., [Chimera](https://doi.org/10.1145/3767295.3769323), EuroSys 2026 ([PDF](https://eurosys26p57.github.io/Chimerapaper/Eurosys2026Chimera.pdf)) | Rewrites RISC-V extension instructions for cores lacking them. Extension registers live in reserved memory; instructions missed statically are rewritten at run time on the illegal-instruction fault. | **Very similar mechanism**, but RISC-V, mainly ahead-of-time, scheduling across cores. | R (parts) |
| Georgakoudis, Nikolopoulos, Vandierendonck, Lalis, [Fast Dynamic Binary Rewriting…](https://doi.org/10.1109/SAMOS.2014.6893207), SAMOS 2014 | A faulting accelerator instruction gets a trampoline to an emulation routine, reverted on migrating back. | Per instruction, in the OS, embedded shared-ISA prototype. | R† |
| Li et al., [OS support for overlapping-ISA heterogeneous multi-core architectures](https://doi.org/10.1109/HPCA.2010.5416660), HPCA 2010 | Fault-and-migrate (Chimera's related work attributes the term to it). | Moves the thread to a capable core. | A† |
| Brantsch, [Core Specialization for AVX-512 Using Fault-and-Migrate](https://os.itec.kit.edu/downloads/2019_MA_Brantsch_AVX512_Fault_and_Migrate.pdf), KIT MSc thesis, 2019 | Traps AVX-512 use and migrates the task to chosen cores. | No emulation. | A† |
| Gadalin, Faust, Valter (Amazon), [US11803407B1](https://patents.google.com/patent/US11803407B1/en), 2023 | Runs a migrated VM under an emulation layer when the gain outweighs the penalty. | Generic VM emulation layer. | R (abstract, claim 1) |
| Mehra, Heidinga (Red Hat), [US11899546B2](https://patents.google.com/patent/US11899546B2/en), filed 2022, granted 2024 | After a restore, queries the new CPU and chooses again among a function's CPU-specific implementations. As described, a resolver records the call sites in a table before the checkpoint; the restore points them back at the resolver. | **Closest to our second question to the C library** (`redispatch`). Says nothing about threads frozen inside such a function, about vector registers, or about code that has no other version; no translation or emulation. Ours needs no table from before. | R (claims, description) |
| Mehra, Heidinga (Red Hat), [US12504984B2](https://patents.google.com/patent/US12504984B2/en), 2025 | A JVM marks CPU-specific compiled code non-entrant before checkpoint; the destination recompiles or interprets. | Needs runtime cooperation before checkpoint; no instruction emulation. | R |
| [US12223318B2](https://patents.google.com/patent/US12223318B2/en) (Intel), [US12436818B2](https://patents.google.com/patent/US12436818B2/en) (IBM), 2025 | Hardware-assisted emulation of deprecated instructions in VMs; orderly failure for transactional memory after partition migration. | Tangential. | R (abstract, claims) |
| ai-dynamo/snapshot [#543](https://github.com/ai-dynamo/snapshot/issues/543), [#547](https://github.com/ai-dynamo/snapshot/pull/547), 2026 | Reports a restore without AVX-512 "succeeding" and then dying with SIGILL; #547 (merged 29 Oct 2026) refuses such restores. | Refuses; ours runs. | R |
| Bapat, Shastri, Wang, Sundarasamy, Ravindran, [Dapper](https://doi.org/10.1109/ICDCS60910.2024.00074), ICDCS 2024 | Rewrites CRIU images to move a process across x86-64 and ARM using compiler metadata. | Needs special compilation; no AVX handling seen. | R (parts) |
| Barbalace et al., [Popcorn](https://doi.org/10.1145/2741948.2741962), EuroSys 2015; [heterogeneous-ISA datacenters](https://doi.org/10.1145/3037697.3037738), ASPLOS 2017; Xing et al., [H-Container](https://doi.org/10.1145/3524452), TOCS | Migration between ISAs with compiler and OS or container support. | State transformation, not emulating a missing extension. | A |
| [opemu-linux](https://github.com/mirh/opemu-linux) | Kernel module emulating SSE3/SSSE3/SSE4 on #UD. | Old SIMD, per instruction. | R (README) |
| Linux, [arm64 legacy instruction emulation](https://docs.kernel.org/arch/arm64/legacy_instructions.html) | Kernel trap-and-emulate of deprecated instructions. | Precedent for the trap, not for AVX-512. | R |
| [Intel-Phi-AVX512](https://github.com/Lasimeri/Intel-Phi-AVX512) (hobby project) | SIGILL handler translates AVX-512 code to run on a Knights Corner card. | Offloads to other hardware. | R (README) |
| Jacobs et al., [lazypoline](https://doi.org/10.1109/DSN58291.2024.00030), DSN 2024; Yasukata et al., [zpoline](https://www.usenix.org/conference/atc23/presentation/yasukata), USENIX ATC 2023 | In-memory rewriting of syscall instructions; lazypoline traps first use, then patches. | Same trap-then-rewrite pattern, different target. | A |
| Buck, Hollingsworth, [An API for Runtime Code Patching](https://doi.org/10.1177/109434200001400404), IJHPCA 2000 (Dyninst) | API for patching running programs. | General patching tool. | A |
| [DMTCP FAQ](https://dmtcp.sourceforge.io/FAQ.html) | Addresses "illegal instruction" after restarting on a different CPU. | No emulation seen. | R (part) |

**Dr.avx details that matter for wording**
- Emulated zmm and k state sits in DynamoRIO's per-thread spill area (`core/arch/arch_exports.h:223-224`). On Linux x86-64 that area is addressed through `gs` (`core/unix/os_exports.h`). **Do not present memory-behind-`gs` registers as new.**
- The documented use is launching a program with `dravx -- prog`. The launcher is built from DynamoRIO's `drdeploy.c`, which still has `-attach <pid>` (line 1214). The README says nothing about attach or checkpoints; not tested.
- Its artifact asks for an AVX-512 Xeon, so evaluation on a host lacking AVX-512 is not confirmed.

**rr Remix is not an AVX-512 emulator.** A source comment (`Generator.cc` near line 2012) says replay is doomed if state the host lacks is in use.

**Emulators and translators†** (R means source or docs)

| Tool | AVX-512 on a host without it | Takes over a restored process? | Read |
|---|---|---|---|
| [QEMU TCG](https://github.com/qemu/qemu/blob/master/target/i386/cpu.c) | No | No documented attach | R† |
| [Box64](https://github.com/ptitSeb/box64/pull/3843) | Small EVEX 128/256 subset, no masks or zmm | Not mentioned | R† |
| [FEX](https://github.com/FEX-Emu/FEX/pull/6238) | No; full v4 PR closed unmerged 14 Dec 2026 | Not mentioned | R† |
| [Rosetta 2](https://developer.apple.com/documentation/apple-silicon/about-the-rosetta-translation-environment) | No (AVX and AVX2 only) | Not mentioned | R† |
| [Prism](https://learn.microsoft.com/en-us/windows/arm/apps-on-arm-x86-emulation) | No AVX-512 mentioned | Not mentioned | R† |
| [Intel SDE](https://www.intel.com/content/www/us/en/developer/articles/tool/software-development-emulator.html) | Yes | Page mentions an attach mode (F); how `-attach-pid` behaves is S | F |
| [Bochs](https://github.com/bochs-emu/Bochs/blob/master/bochs/CHANGES) | Yes, full system | No (inference) | R† |
| Unicorn | No | Library | R† |
| [Valgrind](https://bugs.kde.org/show_bug.cgi?id=383010) | Not in mainline; bug open | Not checked | R† |
| [DynamoRIO](https://dynamorio.org/page_deploy.html) | Instrumentation, not ISA emulation (inference) | Attach is experimental | R† |
| [Miri](https://github.com/rust-lang/miri/blob/master/src/intrinsics/x86/avx512.rs) | A few intrinsics | Not a binary emulator | R† |

No Linux patch emulating AVX-512 on #UD and no user-space AVX2 trap-and-emulator for checkpoints was found. The search of kernel mailing lists was brief.

## Q3. What providers do today

The common answers are to mask, pin or refuse.

| Source | Practice | Read |
|---|---|---|
| [CRIU](https://github.com/checkpoint-restore/criu) `criu-dev`, `cr-restore.c`, `arch/x86/crtools.c`, `Documentation/criu.txt` | The image cpuinfo check runs only if `--cpu-cap` or RPC `cpu_cap` asks for it (†, and #543 agrees). `restore_fpu` (line 456) copies opmask and zmm state only if the host has those features, so **it is dropped silently**. | R |
| [Firecracker snapshot support](https://github.com/firecracker-microvm/firecracker/blob/main/docs/snapshotting/snapshot-support.md); [CPU templates](https://github.com/firecracker-microvm/firecracker/blob/main/docs/cpu_templates/cpu-templates.md) | Requires identical hardware and software (R). Templates mask features; static ones are deprecated (F†). | R / F† |
| [QEMU x86 CPU models](https://www.qemu.org/docs/master/system/i386/cpu.html) | Named baseline models; host passthrough is unsafe to migrate. | F† |
| Intel [FlexMigration app note](https://www.intel.com/content/www/us/en/content-details/671288/intel-virtualization-technology-flexmigration-intel-vt-flexmigration-application-note.html) 323850-002, 2011 | VMM changes what CPUID reports. PDF read from an unofficial mirror. | R† |
| AMD [Extended Migration](https://kib.kiev.ua/x86docs/AMD/Pacifica/43781-r3.00.pdf) #43781, 2008 (mirror) | CPUID override MSRs; new instructions must be hidden. | R† |
| [VMware EVC Explained](https://www.vmware.com/docs/enhanced-vmotion-compatibility-evc-explained) | Cluster-wide CPUID baseline. | F† |
| [Hyper-V processor compatibility](https://learn.microsoft.com/en-us/windows-server/virtualization/hyper-v/processor-compatibility-mode), 2026 | Fixed or cluster-common feature set; cancels incompatible moves. | R† |
| [gVisor checkpoint/restore](https://gvisor.dev/docs/user_guide/checkpoint_restore/) | Restore requires the host to have all features; an annotation can restrict them in advance. | R |
| [CRaC CPU features](https://github.com/CRaC/docs/blob/master/cpu-features.md); [Azul](https://docs.azul.com/core/crac/cpu-features) | `-XX:CPUFeatures` targets a baseline; restore checks it. | F† |
| [Modal docs](https://modal.com/docs/guide/memory-snapshots); [blog, 2025](https://modal.com/blog/mem-snapshots); [blog, 2026](https://modal.com/blog/truly-serverless-gpus) | Snapshots depend on CPU flags, so there are several per function. | R (docs) / F† |
| [Cerebrium blog](https://cerebrium.ai/blog/reducing-gpu-cold-starts-with-memory-snapshots-restoring-cuda-workloads-in-second), 2026 | Keys checkpoints by GPU, CPU architecture, machine type, driver and gVisor version. | F† |
| [GKE Pod snapshots](https://docs.cloud.google.com/kubernetes-engine/docs/concepts/pod-snapshots) | Requires same machine series, CPU vendor and CPUID features by default. | F† |
| [Dynamo snapshot guide v1.1.1](https://docs.nvidia.com/dynamo/v1.1.1/kubernetes-deployment/deployment-guide/snapshot); [cuda-checkpoint](https://github.com/NVIDIA/cuda-checkpoint) | No CPU-feature rule seen (the guide predates #547). | F† |
| [Fly.io](https://docs.fly.io/reference/suspend-resume), [Koyeb](https://koyeb.com/blog/scale-to-zero-wake-vms-in-200-ms-with-light-sleep-ebpf-and-snapshots), [AWS SnapStart](https://docs.aws.amazon.com/lambda/latest/dg/snapstart.html) | No CPU-feature statement seen. Fly may discard a snapshot on a host move. | F† / R† |
| Ishiguro et al., [VM Live Migration Between Heterogeneous Processors](https://doi.org/10.1145/3767295.3803609), EuroSys 2026 ([HAL](https://hal.science/hal-05513543v2)) | Studies feasibility and presents MigCheck. It also shows a migrated VM executing AVX512_VNNI although CPUID hides it: masking does not trap. | R (parts) |
| [glibc hwcaps tunables](https://sourceware.org/glibc/manual/latest/html_node/Hardware-Capability-Tunables.html) | Disables AVX-512 paths at launch. | F† |

No first-party statement was found from RunPod, Baseten or Fireworks.

## Q4. Techniques to cite

All rows in this table are †.

| Source | Use in the paper | Difference | Read |
|---|---|---|---|
| Chamith et al., [Instruction Punning](https://doi.org/10.1145/3062341.3062344), PLDI 2017; [Living on the Edge](https://doi.org/10.1145/2908080.2908084), PLDI 2016 | Live patching in tight space; safe cross-modification | Instrumentation probes | A |
| Duck, Gao, Roychoudhury, [E9Patch](https://doi.org/10.1145/3385412.3385972), PLDI 2020 | Rewriting without control-flow recovery | Static | A |
| Bruening, Garnett, Amarasinghe, [DynamoRIO](https://doi.org/10.1109/CGO.2003.1191551), CGO 2003; Luk et al., [Pin](https://doi.org/10.1145/1065010.1065034), PLDI 2005; Nethercote, Seward, [Valgrind](https://doi.org/10.1145/1250734.1250746), PLDI 2007 | Dynamic translation baselines | Whole program from a code cache | A, A, R |
| Martignoni et al., [Testing CPU Emulators](https://doi.org/10.1145/1572272.1572303), ISSTA 2009; [Path-exploration lifting](https://doi.org/10.1145/2150976.2151012), ASPLOS 2012 | **Closest method to our hardware validation** | Test existing emulators | A |
| Jiang et al., [EXAMINER](https://doi.org/10.1145/3503222.3507736), ASPLOS 2022 | Emulator versus device testing | ARM | A |
| Oleksenko et al., [Revizor](https://doi.org/10.1145/3503222.3507729), ASPLOS 2022 | Random program generation only | Tests speculation leaks, **not** functional equivalence | R (parts) |
| Kim et al., [Testing IRs for Binary Analysis](https://doi.org/10.1109/ASE.2017.8115648), ASE 2017; Lopes et al., [Alive2](https://doi.org/10.1145/3453483.3454030), PLDI 2021 | Lifter testing; translation validation | Offline, IR level | A |
| Engelke, Okwieka, Schulz, [Efficient LLVM-based DBT](https://doi.org/10.1145/3453933.3454022), VEE 2021 | Function-level translation that promotes guest registers | Not about wider vectors | R |
| Meng et al., [Low-compilation-cost register allocation](https://doi.org/10.1145/3767295.3803591), EuroSys 2026 | Register promotion in translators | Compile cost | A |
| Liu et al., [SIMD asymmetry in ARM-to-x86 DBT](https://doi.org/10.1145/3301488), TACO 2019; Wu et al., [SIMD in cross-ISA virtualization](https://doi.org/10.1145/3453933.3454016), VEE 2021 | SIMD width mismatch | Host has spare width | A |
| [glibc AVX-512 and EVEX variants](https://github.com/bminor/glibc/blob/master/sysdeps/x86_64/multiarch/ifunc-impl-list.c) | Why ordinary binaries use AVX-512 | Chosen at startup | R |
| [OpenBLAS](https://github.com/OpenMathLib/OpenBLAS), [BLIS](https://github.com/flame/blis/blob/master/docs/HardwareSupport.md), [NumPy](https://numpy.org/doc/stable/reference/simd/build-options.html), [PyTorch dispatch](https://github.com/pytorch/pytorch/blob/main/aten/src/ATen/native/DispatchStub.cpp), [oneDNN](https://github.com/uxlfoundation/oneDNN/blob/main/doc/performance/dispatcher_control.md) | AVX-512 kernels and dispatch controls | Same | R |

No paper on promoting memory-resident emulated 512-bit registers into AVX2 registers was found; the search was brief.

## Risks for the paper

1. **Obvious reviewer baseline:** `criu restore --leave-stopped`, then attach SDE or Dr.avx. From the CRIU code, zmm and opmask state would already be lost on the destination, so the tool must take it from the image. This is a reading of the code; it was not run.
2. **Existing workaround for drift:** `MKL_CBWR=COMPATIBLE` set at launch, where MKL is the source of the estimates.
3. **AVX-512 estimates:** O'Callahan notes Intel publishes reference implementations for them, but it was not verified that AMD's `rcp14`/`rsqrt14` match bit for bit. The "even when both have AVX-512" wording covers the legacy and VEX forms only.
4. **One table per vendor is an assumption.** A commenter on the 2021 post speculated about differences between Intel families. No evidence was found either way.
5. **Wording:** avoid "first to" for the table fix, for trap-and-emulate on migration, or for registers behind `gs`. What remains defensible is takeover of a CRIU-restored unmodified process, trap-then-translate in place, and measured drift in a real training job.

## Added after follow-up (2026-12-25)

**Dr.avx paper body:** no free copy found, so it is still unread (arXiv: no hit; university record: DOI only; ACM DL: 403; IEEE: empty 202; CGO pre-print link: 404). The 4 GB artifact image was not downloaded.

| Point | Finding | Read |
|---|---|---|
| Hardware | The [artifact guide](https://doi.org/10.5281/zenodo.17902199) asks for an AVX-512 Xeon (Gold 6342 or similar). Hosts used in the paper: unknown. | R |
| llama.cpp 95–99% | The abstract says native without naming AVX-512 or AVX2. | A |
| Correctness checks | The repo has 19 prebuilt unit-test binaries; `docs/guide.md` asks each to cross-check C, assembly and native AVX-512 versions. The paper's method: unknown. | R |
| Exception flags, rounding | No MXCSR, embedded-rounding or SAE handling found in `core/arch/rewrite.c` by text search. | R |
| Signals | `core/unix/signal.c` does not refer to the emulated `zmm_regs`/`k_regs`. That a handler could clobber them is an inference. | R |
| Self-modifying code | Nothing Dr.avx-specific found. | R |
| Fault inside a translation | No rewrite-specific code found in `core/translate.c`. The sample sequence in the artifact guide borrows `ymm10`/`ymm11` and saves them at `gs` offsets; wrong values after a fault there are an inference, not tested. | R |
| Coverage of the public code | `docs/coverage.md` lists 160 instructions and no floating-point add, multiply or FMA. `vaddps`, `vmulps` and `vfmadd231ps` map to `rw_func_empty` in `core/arch/rewrite.c`. The artifact image may differ; run it before saying anything in the paper. | R |

**zmm and mask state on attach (host without AVX-512):** no documentation found in the [DynamoRIO deployment page](https://dynamorio.org/page_deploy.html) (R), the Dr.avx README and docs (R), or the SDE pages read (F, S; the SDE kit's own user guide was not read). In the Dr.avx tree, `core/unix/signal_linux_x86.c` copies zmm and opmask state from the signal context only when the host has them, and no code seeding the emulated registers on attach was found (R).

**`vrcp14`/`vrsqrt14` across vendors**
- rr Remix does not correct them. They appear in `src/remix/generator_utils.h` only in a fault-suppression classification (R).
- No source saying they differ was found (searches only).
- [skia-rust PR #27](https://github.com/CoolBeansStudioOfficial/skia-rust/pull/27) reports all 2³² inputs of `vrcp14ps`/`vrsqrt14ps` on Zen 4 matching a model whose coefficients equal Intel's published tables. It is self-reported, single precision only, and no Intel silicon was measured (R).
- [Intel's reference implementations](https://www.intel.com/content/www/us/en/developer/articles/code-sample/reference-implementations-for-ia-approximation-instructions-vrcp14-vrsqrt14-vrcp28-vrsqrt28-vexp2.html) name no vendor (F).
