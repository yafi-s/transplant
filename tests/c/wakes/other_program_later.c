// Frozen before it does anything. After the wake it starts a child. If the file `which` says so the child becomes another program (built from this file without -DB), else it goes on itself.
// Both use a handler that sends the program to `landing`; only with -DB does that contain AVX-512. Everything lies at the same addresses in both (not position independent).
// Expected in every wake: upper half 0 0 0 0
#include "../arrive/many.h"
#include <ucontext.h>
#ifdef B
#define L " vextracti64x4 $1,%zmm0,%ymm1\n"
#else
#define L " vpxor %ymm1,%ymm1,%ymm1\n nopw 0(%rax,%rax,1)\n"
#endif
__asm__(".section .fixed,\"ax\",@progbits\n.balign 64\n.globl start\n.type start,@function\nstart: .cfi_startproc\n vpternlogd $255,%zmm0,%zmm0,%zmm0\n vpaddd (%rdi),%zmm0,%zmm1\n vmovdqu64 %zmm1,(%rsi)\n vzeroupper\n ret\n .cfi_endproc\n.size start,.-start\n"
 ".balign 64\n.globl landing\n.type landing,@function\nlanding: .cfi_startproc\n vmovdqa %ymm0,%ymm0\n" L "1: vmovdqu %ymm1,(%rsi)\n vzeroupper\n ret\n.org landing+48,0x90\n .cfi_endproc\n.size landing,.-landing\n.text\n");
void start(void *, long *); extern char landing[];
static void h(int s, siginfo_t *i, void *u) { ((ucontext_t *)u)->uc_mcontext.gregs[REG_RIP] = (long)landing; }
static void trick(void) { struct sigaction a = { .sa_sigaction = h, .sa_flags = SA_SIGINFO }; sigaction(SIGSEGV, &a, 0); long out[8] = { 7, 7, 7, 7 }; start(0, out); FILE *o = fopen("out", "w"); fprintf(o, "upper half %ld %ld %ld %ld\n", out[0], out[1], out[2], out[3]); fclose(o); }
int main(int c, char **v) { if (c > 1) { trick(); return 0; } while (access("go", F_OK)) usleep(50000); int k = fork(); if (!k) { if (!access("which", F_OK)) execl("./another", "another", "x", (char *)0); trick(); _exit(0); } int s = -1; waitpid(k, &s, 0); return s != 0; }
