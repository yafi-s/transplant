// an instruction that is left to the model, 3000 times
#include <stdio.h>
__attribute__((noinline)) static unsigned g(unsigned x) { unsigned u; __asm__ volatile("vpbroadcastd %1,%%zmm1\n vgf2p8mulb %%zmm1,%%zmm1,%%zmm2\n vmovd %%xmm2,%0" : "=r"(u) : "r"(x) : "xmm1", "xmm2"); return u; }
int main() { unsigned s = 0; for (int k = 0; k < 3000; k++) s += g(k * 77 + 7); printf("%08x\n", s); }
