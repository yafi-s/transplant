# What a hostile reviewer found in README, paper and evaluation texts (2026-12-25)

A record of what these texts looked like at the time (commit f622d90). README and the paper have been rewritten since, so the quotes and line numbers below no longer match them.

## The known silent corruption of upper halves is described as harmless, left out of the limits, and removed from the random test
`paper/paper.tex` line 91, wrong result

A program is frozen while zmm5 holds a live upper half. After the wake it executes `vmovdqa ymm5, ymm5` (or any VEX write that leaves the low half unchanged) before its next AVX-512 instruction. The source CPU would have cleared the upper half. transplant keeps the old one, and the program goes on with wrong numbers and no message. This is the constructed program `regs_vex`: its first new line was already wrong in 2 of 2 snapshots, both with the build of the second pilot (run 51735888117) and with release candidate a344c11 (run 51738930868). Plain CRIU on an AVX-512 machine got the same snapshots right, 2 of 2.

**Remedy:** State it under Limits in README and paper: the upper-half tracking is a heuristic with two undetectable cases, and a constructed program was wrong 2 of 2. Replace the red sentence, and say in the testing section that seqtest skips these instructions. This is committee question 1 ("how often is this wrong in real programs?"). To answer it, single-step real programs on an AVX-512 machine and count how often a same-value VEX write or an SSE write hits a register whose non-zero upper half is read later.

## "At about the speed of code compiled for the new CPU" is contradicted by every whole-program measurement except idle or compression programs
`README.md` line 7, false claim

A reader wakes an OpenSSL service expecting native AVX2 speed. The project's own release-candidate run shows 3.2 lines/s against 983 for a fresh start on the same machine, about 300 times slower.

**Remedy:** Remove "at about the speed" from README.md:7 and paper.tex:57 and from the framing of the abstract. Put the per-program table next to the loop benchmark, slowest programs included, and add the 34 against 69 tokens/s to the demo row. This is committee question 2. It is answered by the full evaluation's speed table on one named commit, plus a profile that explains openssl, go_hash and np_sort.

## The headline correctness result belongs to an earlier tool, and the newer, worse result is missing
`README.md` line 54, false claim

A reader takes "69 correct, none wrong, 3 crashed. The crash is fixed" as the result of the tool described above it. That tool has no recorded wake of bash, perl, any of the Python or NumPy programs, torch_mlp or torch_conv. On the 13 other real programs it passed 20 of 25.

**Remedy:** Put the commit next to each result in README, add the 20/25 and 4/6 rows with their failures, and mark the pilot as superseded. This is committee question 3 ("which tool do your numbers describe?"). It is answered by one run of all registered programs on one tagged commit, with torch_conv, torch_mlp and node_json among them.

## Known wrong results and crashes in the supervisor are missing from Limits, and one sentence there denies them
`README.md` line 74, wrong result

A program unloads one library and loads another, which lands at the same address (dlclose, then dlopen). The first library's function had been translated. Calls into the second library now run the first library's translation: the test printed 8 where 128 is right. Second case: a code generator changes an instruction in the middle of a function whose entry has been patched, as inline caches do. The program goes on with the old code: 11 instead of 15.

**Remedy:** List these cases under Limits in README and paper, and delete "(for the vendor tables only)". Correct paper.tex:108-109 to what `Room` checks: direct branches, returns, addresses named in the function, `endbr64`. Mention that generated code is not re-checked once its entry is patched. Then fix them and run the seven programs in a workflow.

## Only AVX-512 is handled: any other instruction the new CPU lacks kills the program, and this is not stated
`paper/paper.tex` line 173, crash or hang

A Java program is frozen on a Xeon 6975P-C. HotSpot chose the instruction `serialize` at start-up. Woken on an EPYC it prints some correct lines and then the JVM's crash report: 0 of 2 snapshots pass, with both builds tested. It dies the same way under plain CRIU on an EPYC 9V74 that has AVX-512 (0 of 2, run 51738930868).

**Remedy:** Say in the title, abstract and Limits that only AVX-512 (without FP16) is emulated, that other missing extensions end the program, and that moves to a CPU with fewer AVX-512 extensions are not covered. Report java as a failure with its cause. Cite a passing program with a garbage collector (go_hash) or drop that claim.

## "16 of 16" vendor moves: 8 snapshots, half from a diagnostic program, vendor supplied by hand, slowdown omitted
`README.md` line 40, false claim

A reviewer opens run 51735874323. The method column says `transplant+source`, not `transplant`. In the only recorded run where the tool was left to itself on these snapshots (51733020734), 0 of 72 moves from AMD to Intel were right.

**Remedy:** Write "8 of 8 wakes of 4 snapshots of one training program, with the source vendor given by hand", add the 0.76, and drop torch_ops from the count. Then freeze torch_tf with `--cpu-cap=cpu`, move it from AMD to Intel without TRANSPLANT_SOURCE, and report that number. Add a test that goes through cpuinfo.img.

## "The last complete runs ... without a failure" is no longer true for the code in main
`README.md` line 65, false claim

A reviewer opens the run that HANDOFF.md:14-16 says to look at first, 51738718659. It is red.

**Remedy:** Name the commit and run behind the claim and report the three failures with their explanation. Merge c08a36d into main and quote the first complete green run after it. Count compared programs, not generated ones.

## The test called "end to end" does not run the supervisor, where most real failures were, and the known surviving mutants are not reported
`paper/paper.tex` line 59, false claim

A reviewer asks which test would have caught the hang of the first pilot, the three crashes of the second, the Node.js crash or the seven programs of c1df5b4. All of these are in src/trace.rs. Neither seqtest nor the mutants exercise that file.

**Remedy:** Call seqtest a test of the translator with a modelled supervisor. Report the mutants as "8 of 117 survived" and name them, and correct the 91 in numbers.tex. Add a random or scripted test that drives the real binary, with mutants for trace.rs, and run tests/c in a workflow.

## "Finds these instructions in all functions" and "reports the first use" are both untrue for large programs such as PyTorch
`paper/paper.tex` line 142, false claim

(1) PyTorch moves from AMD to Intel. The tool prints 946 instructions replaced and 7,026 "places outside known functions left alone". Any real `rsqrtps` among them silently uses the new CPU's table. (2) A program calls `fsin` from a file with more than 16 MB of code. No warning appears.

**Remedy:** Print 7,026 next to 946 in the paper and check a sample of those places, or all of them with a disassembler, to say how many are real. Write that x87 functions are reported only in files with up to 16 MB of code and in known functions. Put the breakpoint back when `uncover` removes a jump.

## The motivating experiment is misreported: wakes are called snapshots, eight programs became nine, and the moments were not random
`paper/paper.tex` line 64, false claim

A reviewer compares section 2 with gate/results.md and the scripts and finds that program count, unit of measurement and freezing method all differ.

**Remedy:** Write "eight programs, 48 snapshots, frozen about four seconds after start, 260 completed wakes out of 288", and use "wakes" in README.md:53 and in the abstract. Add the leftover-state caveat. Correct PLAN and RESULTS, and state in the evaluation that the destination was always an EPYC 7763.

## Dr.avx: its recorded failures were set-up failures, it can attach, and its published speeds are left out
`paper/paper.tex` line 180, false claim

An author of Dr.avx reviews the paper. The comparison shows it passing nothing, from a build that could not even start `/bin/true`. The text says it works only for programs it launches. The paper does not mention the speed they published for llama.cpp, which transplant does not reach.

**Remedy:** Use only results from the Ubuntu 20.04 build on a kernel where attaching works, and leave the 0 of 31 out of any comparison. Write "its documentation describes launching programs; it can attach". Limit the flags sentence to "we found no handling in its rewriting code". Quote its published numbers beside yours.

## "1.15 times" on 15 loops: not all the same C, and the average rests on loops with a weak baseline
`README.md` line 56, false claim

A reviewer opens bench/kernels.c and sees that `filter_i32` is AVX-512 intrinsics in one build and a scalar loop in the other, and that the loops "faster than native" are mostly plain reductions the compiler did not unroll.

**Remedy:** Say "geometric mean", show all 15 ratios, and either drop `filter_i32` or describe it. Add a baseline with unrolling or several accumulators. Correct README.md:48, and rerun the benchmark on an idle machine or in a workflow.

## The benefit of a second wake is shown by one unrecorded example; the recorded runs disagree
`paper/paper.tex` line 127, false claim

A reader who wants fast starts expects a second wake to be quicker and free of traps. In run 51738930868 the second wake printed its first new line later than the first wake for 6 of 11 programs.

**Remedy:** Replace the single example with the cold-start table, including fresh starts, and say where the cache helps (programs with much code to translate) and where loading it costs more than it saves. Write "rarely traps". Give a record for the NumPy numbers or remove them.

## Paper: wrong statement about AVX-512 encoding, and two test numbers the evidence does not support
`paper/paper.tex` line 72, false claim

An expert reviewer reads "All AVX-512 instructions are encoded with a prefix that a CPU without them rejects" and thinks at once of `kmovq`, which uses the ordinary VEX prefix. The sentence is the basis of "nothing has to be found in advance".

**Remedy:** Write "with the EVEX prefix, or, for mask instructions, as VEX opcodes that such a CPU does not define". Commit the encoding test with its output, or remove the 2.3 million. Give 1,526 forms, 1,520 of them on every AVX-512 CPU tested, and name the 6 forms that could not be tested.

## Two threads reach the same x87 breakpoint: the second one gets SIGTRAP and the program dies
`src/trace.rs` line 369, crash or hang

A snapshot from the other vendor, with several threads calling a long double function of the C library at the same time (powl, expl, atan2l). Thread A runs into the int3 on `fyl2x`/`f2xm1`/`fsin`. Before the supervisor has dealt with A, thread B runs into the same int3. For A, `harmless` takes the breakpoint out of memory and out of `stops`. B's SIGTRAP is handled next, is not recognised, and goes to the program.
Reproduced on 7830250 on a Ryzen 5800X with TRANSPLANT_SOURCE=intel. A program whose 4 threads leave a barrier and call glibc's powl was frozen with CRIU: 3 of 3 wakes exit 133 (SIGTRAP) at that point. With TRANSPLANT_SOURCE=none it finishes. With `run`, an `fsin` function failed in 16 of 20 runs with 2 threads and in 40 of 40 with 4 or 8. One thread is fine.

**Remedy:** Recognise late breakpoints: keep a set of addresses that ever held one of our int3s. On SIGTRAP with rip-1 in that set and a byte other than 0xcc there now, set rip = rip-1 and continue without a signal. Test: N threads behind a barrier calling powl, woken with the other vendor's TRANSPLANT_SOURCE.

## A cache left by an earlier snapshot in the same directory switches the search for rcpps off: silently the wrong vendor's numbers
`src/trace.rs` line 348, wrong result

A long-running job is checkpointed again and again into the same directory. The first snapshot was woken once with the other vendor's tables, which left transplant.cache there. The job then loads another library containing rsqrtps (MKL loads kernels on first use) and is dumped into the directory again with the same pid. The next wake takes the old list of breakpoints and does not search. The new library's rcpps/rsqrtps run natively and the program goes on with this CPU's numbers.
Reproduced on 7830250: dump 1 before dlopen of a library with rsqrtps, wake, then the images of dump 2 (after dlopen) over those of dump 1. The numbers are exactly those of the local CPU, exit 0, no message. The same images without the old cache give the source vendor's numbers.

**Remedy:** Store with `searched` what was searched: a hash over the executable mappings (start, end, offset, name) and preferably their contents or build ids. Search again if it differs. Or put a digest of the snapshot (pstree.img, mm-*.img, pagemap-*.img) into the file header and ignore the file if it does not match.

## On any CPU with AVX-512F the tool assumes all AVX-512 extensions exist; a program that uses one this CPU lacks dies of SIGILL
`src/lib.rs` line 15, crash or hang

A snapshot from Ice Lake, Sapphire Rapids or Zen 4, whose libraries chose VBMI, VBMI2, IFMA, VPOPCNTDQ, BITALG, GFNI, VAES or BF16 code, is woken on Skylake-SP or Cascade Lake. Those have AVX-512F/BW/DQ/VL but not these extensions (Skylake-SP also lacks VNNI). `wake` calls CRIU with --cpu-cap=none, so CRIU's own check is off. The first vpermb, vpcompressb, vpmadd52luq or vcvtneps2bf16 raises #UD, and the supervisor hands SIGILL to the program without a word.
Found by reading; there is no AVX-512 hardware here to run it on.

**Remedy:** Decide per instruction from its cpuid features and this CPU's CPUID. In native mode, handle a SIGILL on an EVEX/VEX instruction the CPU lacks with the model, with the real zmm and k registers loaded and stored. At the very least compare the feature words in cpuinfo.img with this CPU, refuse or warn, and state it in the README.

## A child process killed at the wrong moment ends the supervisor, and with it every process of the snapshot
`src/trace.rs` line 360, crash or hang

A woken program starts a helper and kills it soon afterwards (timeout, subprocess.kill, a job server). SIGKILL also ends a process that is stopped for the supervisor. If it arrives while the supervisor is putting breakpoints or jumps into that child, a write to /proc/PID/mem writes 0 bytes. The tool prints 'transplant: failed to write whole buffer' and exits with 1, and PTRACE_O_EXITKILL kills all the other processes.
Reproduced on 7830250 as root with TRANSPLANT_SOURCE=intel: a program that starts 1000 children and kills each within 6 ms. 2 of 6 runs lost the whole tree. On 302b8af it was 6 of 6, there mostly with 'no syscall instruction found'. As a normal user the message was 'Permission denied'.

**Remedy:** Treat every error from handling one thread's event as that thread's problem. If the process is gone or a zombie, or has a pending SIGKILL, drop the event and wait for the exit status. Map WriteZero, UnexpectedEof, EACCES and ENOENT from /proc/PID/{mem,maps} to ESRCH in one place. Give up the whole run only for errors of the supervisor itself.

## A jump whose last byte covers a breakpoint kills a thread that has just hit that breakpoint (endbr64 followed by rsqrtps)
`src/trace.rs` line 180, crash or hang

Function f begins with the 4-byte endbr64 that distributions' compilers emit by default, directly followed by rcpps/rsqrtps at f+4. Two threads call f for the first time at about the same time. A hits the breakpoint and the supervisor translates f, which takes milliseconds. Meanwhile B hits it as well and stops with rip = f+5. The entry jump is written over f..f+4. B's SIGTRAP is then not recognised and is delivered.
Reproduced on 7830250 with TRANSPLANT_SOURCE=intel: `__m128 f(__m128 x) { return _mm_rsqrt_ps(x); }` built with -fcf-protection and called by 2, 4 or 8 threads fails 60 of 60 times with exit 133. With -fcf-protection=none it always passes. The same happens after a call whose return place has a 4-byte instruction before the rcpps, such as `add $8,%rsp`.

**Remedy:** The general remedy of the first finding covers this too: a SIGTRAP at a place that ever was a breakpoint and now holds something else means rip = rip-1 and continue. If a jump now covers rip-1 without beginning there, continue at the translated address of that instruction, or `uncover` it first. In `patch`, also count a thread as standing at rip-1 if rip-1 is a registered breakpoint.

## Translations made with the model available are used when it is not: the program jumps to address 0
`src/cache.rs` line 47, crash or hang

The first wake uses the tool from /usr/local/bin and leaves a cache whose code calls the model. Later the same binary is started from a path with a space in it, or with TRANSPLANT_TRAP set. The cache is accepted, but the model is not mapped, so the first instruction left to the model jumps to address 0.
Reproduced on 7830250 with a program using vgf2p8mulb: two wakes with the tool at its usual place are fine. The identical binary copied to './my tools/transplant' exits 139 (SIGSEGV) with the cache, and finishes without it.

**Remedy:** Put 'the model is available' into the key. In `install`, refuse units that need the model when there is none (record that per unit).

## With AVX-512: rcpps/rsqrtps with a thread-local operand that holds a zero, negative or special value kills the program
`src/xlate/approx.rs` line 38, crash or hang

AMD to Intel, both with AVX-512. The program executes `rsqrtps %fs:0xfffffffffffffff0,%xmm0` or `rcpss %fs:...`, an operand in thread-local storage, and one element is zero, denormal, infinite, NaN, negative (roots) or very large (rcp). The fast path hands over to the model. The model adds a zero fs base, reads 0xfffffffffffffff0 and faults, and the program gets a SIGSEGV for a valid access.
The wrong read is reproduced on a CPU without AVX-512: 1000 calls with a zero element give '1000 rewound', because there the supervisor repeats the instruction with the right base. In the mode for AVX-512 the fault is passed on instead. That last step is found by reading, and a translation made with NATIVE set shows the jump to the model for this operand.

**Remedy:** In `approximate`, compute the address with `lea` before the hand-over, or return Ok(false) if `!crate::soft::covers(i)`, so that the function is refused and the breakpoint path (`Tracer::approximate`, which has the real fs base) does it. Better: store the thread's fs base in the area (rdfsbase in the entry code, or by the supervisor) and use it in `saved` and `saved_native`.

## rcpps/rsqrtps in generated code are neither replaced nor counted, although the README says places left alone are counted
`src/trace.rs` line 351, false claim

A snapshot of a program with a JIT (LLVM with fast-math, a shader or array compiler) whose generated code uses rsqrtss is woken on the other vendor. The tool prints 'keeping the approximations of the CPU before: 0 instructions in process ...; 1 places outside known functions left alone'. The generated code goes on with this CPU's table.
Reproduced on 7830250 with a program that has `f3 0f 52 c0 c3` in anonymous executable memory before the dump. Its output is exactly that of the local CPU, and the message is the same as for programs without generated code.

**Remedy:** Scan anonymous executable mappings too and add the hits to the count with their own wording ('in generated code'). Where the code around a hit can be followed (`reach` from the threads' positions and return addresses), treat it like the rest. Report skipped x87 searches. Correct the README sentence.

## The model reads and writes 4-byte operands byte by byte, so another thread's float or int can be seen torn
`src/state.rs` line 37, wrong result

One thread stores an aligned 32-bit float with a single mov. Another executes an instruction that goes to the model and reads it, such as `vaddss (mem),%xmm1,%xmm0{%k1}` (all masked scalar arithmetic with a memory operand goes there) or a partly masked `vpdpbusd` with a memory source. The reader gets some bytes of the old and some of the new value. With hardware the aligned dword is always whole, and lock-free programs, Hogwild-style training and JVMs depend on that. Masked vextractf32x4 to memory is written the same way.
Reproduced on 7830250: the stored value alternates between 0x3f800000 and 0x40ffffff. The translated reader saw 1000 values that were never stored (for example 0x3fffffff) within 150,000 reads.

**Remedy:** In `Local::read` and `write`, handle lengths 1, 2, 4 and 8 with one `read_volatile`/`write_volatile` of that type. Do longer lengths in 4- or 8-byte steps aligned to the program's address (or 16-byte AVX moves for aligned 16-byte operands), never with memcpy.

## Whoever can create a file in the snapshot directory decides what code runs in the woken process, and can redirect a write by root
`src/cache.rs` line 55, security

The images are root's or have been checked (signature, digest), but the directory is shared: group-writable, or a sticky directory like /tmp in which others may add files but not replace root's. A local user puts a transplant.cache there with his own bytes as the 'translation' of a function and a recomputed checksum. `transplant wake`, run as root, writes them into the restored process and jumps to them. Separately, he can plant transplant.tmpPID as a symbolic link for the coming process ids; `save` follows it and overwrites the target with root's rights (the sysctl fs.protected_symlinks stops this only in sticky world-writable directories).
Where the user can replace the images themselves, he has these powers already; the cache adds a way in where he cannot. Found by reading, not exploited.

**Remedy:** Open the cache with O_NOFOLLOW and use it only if it is a regular file owned by root or the calling user and not writable by others. Create the temporary file with O_CREAT|O_EXCL|O_NOFOLLOW and mode 0600. Offer a cache directory outside the snapshot (such as /var/cache/transplant, 0700, named by a digest of the snapshot). Document that images and cache must come from a trusted source.

## With AVX-512: a side entry can clear the upper half of the program's zmm15
`src/xlate.rs` line 398, wrong result

AMD to Intel, both with AVX-512. A function has a jump table into an unrolled remainder: `case 3: rsqrtps (%rcx),%xmm1;` falling through to `case 2: rsqrtps %xmm2,%xmm3`. The first form uses rcx and is left to the model. The original indirect jump arrives at case 2 in the original code. After four such arrivals `side` writes a jump there, and from then on every arrival clears bits 256 to 511 of zmm15. If the function or its caller's inline assembly keeps something there, it is lost without a trace. Rare, because it needs 512-bit code around such an instruction.
Checked by translating this code with NATIVE set: `valid` for the second instruction is 0xffffffff, and the last instruction of its side entry that writes a vector register is `vmovdqu %gs:0xA20,%ymm15`. It could not be run here.

**Remedy:** Make `guard` a no-op if `crate::native()`, or return `live` and `valid` as 0 in that mode. Add an assertion that code for this mode contains no VEX write to a register that was not saved in full.

## If the tool's own path contains a space, the model is silently not mapped; its instructions become about 60 times slower
`src/soft.rs` line 90, performance

The tool is built in or copied to a directory with a space in its name, as this repository's own location on the development machine is. No message appears, and every instruction without a translation stops the program and wakes the supervisor. Functions with rcpps forms that need the model are not translated at all.
Measured with one vgf2p8mulb in a loop: 3.7 microseconds per round with the tool in ~/lab, 228 microseconds with the same file in './my tools/'.

**Remedy:** Parse the name as the rest of the line after the inode field (split into at most six fields and trim), and undo the \012 escape. For its own base address the tool can use `__ehdr_start` or the auxiliary vector instead of maps. Print a line when the model is not available.

## One cache file for all kinds of CPU: machines that share a snapshot directory keep throwing away each other's translations
`src/cache.rs` line 47, performance

A snapshot from an AMD server lies on shared storage and is woken alternately on an AMD machine without AVX-512 and on an Intel machine. Each finds a file with the other's key, ignores it, translates everything again and overwrites it. The advertised fast second wake never happens.
Reproduced on 7830250 by alternating TRANSPLANT_SOURCE between none and intel for one snapshot: 0 translations reused in every wake, against 1 of 1 when the setting stays the same.

**Remedy:** Put the key into the file name (transplant-<key>.cache), so that each kind of machine and each build has its own file. Limit the number of files by removing the oldest.
