// breakpoints of the program itself in a function with AVX-512 instructions, and SIGTRAP that it sends itself: the handler sees the right places
// flags: -O2 -w
//> 150 traps, 0 at the wrong place, result 4190572124
#include "work.h"
extern char b1[], b2[]; static volatile int got, bad; static void h(int s, siginfo_t *i, void *u) { char *p = (char *)((ucontext_t *)u)->uc_mcontext.gregs[REG_RIP]; got++; bad += p != b1 && p != b2 && i->si_code != SI_TKILL; work(5, 3); }
__attribute__((noinline, noclone)) static int f(int x) { int u; __asm__ volatile("vpbroadcastd %1,%%zmm1\n vpaddd %%zmm1,%%zmm1,%%zmm16\n int3\nb1: vpaddd %%zmm16,%%zmm1,%%zmm1\n vpmulld %%zmm1,%%zmm1,%%zmm2\n nop\n int3\nb2: vpaddd %%zmm2,%%zmm1,%%zmm1\n vextracti64x4 $1,%%zmm1,%%ymm1\n vmovd %%xmm1,%0\n vzeroupper" : "=r"(u) : "r"(x) : "xmm1", "xmm2"); return u; }
int main(void) { on(SIGTRAP, h, 0); unsigned s = 0; for (int i = 0; i < 50; i++) { s = s * 31 + f(i); raise(SIGTRAP); } printf("%d traps, %d at the wrong place, result %u\n", got, bad, s); return 0; }
