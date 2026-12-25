// generated code with a load that faults, as a null check of Java: the handler finds it by its address. Forked right after the first use, and used in the child
// flags: -O2 -w
//> parent 22, child ended with 0
#include "many.h"
#include <ucontext.h>
__asm__(".text\n.p2align 4\n.globl ml, mle, mf\nml: vpbroadcastd %edi,%zmm1\n vpaddd %zmm1,%zmm1,%zmm17\nmf: mov (%rsi),%eax\n vpaddd %zmm17,%zmm1,%zmm2\n vextracti32x4 $3,%zmm2,%xmm2\n vmovd %xmm2,%ecx\n add %ecx,%eax\n ret\nmle: nop\n"); extern unsigned char ml[], mle[], mf[];
static char *at; static void h(int s, siginfo_t *i, void *u) { greg_t *g = ((ucontext_t *)u)->uc_mcontext.gregs; if ((char *)g[REG_RIP] != at) { signal(SIGSEGV, SIG_DFL); return; } g[REG_RIP] += 2; g[REG_RAX] = 1000; }
int main(void) { struct sigaction a = { .sa_sigaction = h, .sa_flags = SA_SIGINFO }; sigaction(SIGSEGV, &a, 0); unsigned one = 1; unsigned char *x = mmap(0, 4096, 7, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0); memcpy(x, ml, mle - ml); at = (char *)x + (mf - ml); unsigned (*f)(unsigned, unsigned *) = (void *)x;
    unsigned r0 = f(7, &one); int k = fork(); if (!k) { unsigned r = f(7, &one); r += f(7, 0); _exit(r == 22 + 1021 ? 0 : 1); } int s; waitpid(k, &s, 0); printf("parent %u, child ended %s %d\n", r0, WIFSIGNALED(s) ? "by signal" : "with", WIFSIGNALED(s) ? WTERMSIG(s) : WEXITSTATUS(s)); return 0; }
