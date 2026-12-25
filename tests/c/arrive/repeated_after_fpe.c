// a handler for SIGFPE lets the vector division be done again: what the code around it has put into 512-bit registers is still there
// flags: -O1
//> divisor 5, 0 faults: 4 4 4 4 4 4 4 4 4 4 4 4 4 4 4 4
//> divisor 0, 1 faults: -1 -1 -1 -1 -1 -1 -1 -1 -1 -1 -1 -1 -1 -1 -1 -1
#define _GNU_SOURCE
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <ucontext.h>
static int hits; static void h(int s, siginfo_t *i, void *u) { hits++; ((ucontext_t *)u)->uc_mcontext.fpregs->mxcsr |= 0x1f80; }
uint32_t in[16] __attribute__((aligned(64))), out[16] __attribute__((aligned(64))); void f(void *in, void *out, long div);
// zmm1 is all ones in 512 bits. That is not written down before the division, because it is written again before anything else can fault
asm(".text\n.globl f\n.type f,@function\nf: .cfi_startproc\n mov %rdx,%rcx\n vpbroadcastd (%rdi),%zmm0\n vzeroupper\n vmovdqu (%rdi),%ymm0\n vpbroadcastd %ecx,%zmm3\n mov $100,%eax\n vpternlogd $255,%zmm1,%zmm1,%zmm1\n vcvtdq2ps %zmm3,%zmm4\n vdivps %zmm4,%zmm4,%zmm5\n vpaddd %zmm1,%zmm3,%zmm2\n vpxor %xmm1,%xmm1,%xmm1\n vmovdqu64 %zmm2,(%rsi)\n vzeroupper\n ret\n .cfi_endproc\n.size f,.-f\n");
int main(void) { struct sigaction a = { 0 }; a.sa_sigaction = h; a.sa_flags = SA_SIGINFO; sigaction(SIGFPE, &a, 0); for (int i = 0; i < 16; i++) in[i] = i + 1;
    for (int r = 0; r < 2; r++) { unsigned m = 0x1f80 & ~0x280; asm volatile("ldmxcsr %0" ::"m"(m)); memset(out, 0, 64); f(in, out, r ? 0 : 5); printf("divisor %d, %d faults:", r ? 0 : 5, hits); for (int i = 0; i < 16; i++) printf(" %d", (int)out[i]); puts(""); } return 0; }
