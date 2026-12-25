// A signal frame as the kernel writes it on a CPU with AVX-512, built by hand for both vendors' layouts, and returned through. The registers must all
// come back, also those this CPU does not have. Run with TRANSPLANT_TEST_RETURN=<address of old_return> (tests/oldframe.sh).
#define _GNU_SOURCE
#include <immintrin.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <ucontext.h>
void old_return(void); void landing(void); __asm__(".globl old_return\nold_return: mov $15, %rax\n syscall\n");
static uint8_t got[2048 + 64] __attribute__((aligned(64))), frame[16384] __attribute__((aligned(64)));
#define A(M) M(0) M(1) M(2) M(3) M(4) M(5) M(6) M(7) M(8) M(9) M(10) M(11) M(12) M(13) M(14) M(15) M(16) M(17) M(18) M(19) M(20) M(21) M(22) M(23) M(24) M(25) M(26) M(27) M(28) M(29) M(30) M(31)
#define S(n) "vmovdqu64 %%zmm" #n ", 64*" #n "(%0)\n"
#define B(M) M(0) M(1) M(2) M(3) M(4) M(5) M(6) M(7)
#define KS(n) "kmovq %%k" #n ", 2048+8*" #n "(%0)\n"
int main(void) {
  long bad = 0; for (int intel = 0; intel < 2; intel++) {
    ucontext_t *u = (void *)frame; memset(frame, 0, sizeof frame); getcontext(u); int size = intel ? 2696 : 2440, k = intel ? 1088 : 832, hi = intel ? 1152 : 896, more = intel ? 1664 : 1408; uint8_t *x = frame + 4096; uint32_t *w = (void *)x; *(uint16_t *)x = 0x37f; w[6] = 0x1f80;
    w[116] = 0x46505853; w[117] = size + 4; *(uint64_t *)(x + 472) = 0x2e7; w[120] = size; *(uint64_t *)(x + 512) = 0xe7; memcpy(x + size, "\x45\x58\x50\x46", 4); uint8_t want[2048 + 64];
    for (int n = 0; n < 32; n++) for (int i = 0; i < 64; i++) want[n * 64 + i] = n * 7 + i * 3 + intel; for (int n = 0; n < 8; n++) *(uint64_t *)(want + 2048 + 8 * n) = 0x1111111111111111ull * (n + 1);
    for (int n = 0; n < 16; n++) { memcpy(x + 160 + 16 * n, want + 64 * n, 16); memcpy(x + 576 + 16 * n, want + 64 * n + 16, 16); memcpy(x + hi + 32 * n, want + 64 * n + 32, 32); memcpy(x + more + 64 * n, want + 64 * (n + 16), 64); } memcpy(x + k, want + 2048, 64);
    u->uc_mcontext.fpregs = (void *)x; u->uc_flags = 7; u->uc_mcontext.gregs[REG_CSGSFS] = 0x002b000000000033; u->uc_mcontext.gregs[REG_EFL] = 0x202;
    __asm__ volatile("lea 1f(%%rip), %%rax\n mov %%rax, 168(%1)\n mov %%rsp, 160(%1)\n mov %%rbp, 120(%1)\n mov %%rbx, 128(%1)\n mov %0, 112(%1)\n mov %%r12, 72(%1)\n mov %%r13, 80(%1)\n mov %%r14, 88(%1)\n mov %%r15, 96(%1)\n mov %1, %%rsp\n jmp old_return\n 1:\n" ::"S"(got), "D"(u) : "rax", "rcx", "rdx", "r8", "r9", "r10", "r11", "memory");
    __asm__ volatile(A(S) B(KS) ::"r"(got) : "memory"); for (int n = 0; n < 32; n++) bad += memcmp(got + 64 * n, want + 64 * n, 64) != 0; bad += memcmp(got + 2048, want + 2048, 64) != 0; }
  printf("registers lost in old signal frames: %ld\n", bad); return bad != 0; }
