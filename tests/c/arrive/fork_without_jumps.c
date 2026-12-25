// functions that begin with the target of a jump, so that none of ours fits there: one thread uses them for the first time while another one forks
// flags: -O2 -w -fcf-protection=none
//> 0 of 30 children wrong
#include "many.h"
#define OJ(n) __attribute__((naked,noinline)) static unsigned q##n(unsigned x) { __asm__ volatile("xor %%ecx,%%ecx\n 1: inc %%ecx\n nop\n vpbroadcastd %%edi,%%zmm1\n vpaddd %%zmm1,%%zmm1,%%zmm17\n vextracti32x4 $3,%%zmm17,%%xmm2\n vmovd %%xmm2,%%eax\n add $0x1" #n ",%%eax\n cmp $2,%%ecx\n jb 1b\n ret" ::); }
R256(OJ)
#define RQ(n) q##n,
static unsigned (*Q[256])(unsigned) = { R256(RQ) }; static int ok(int i, unsigned x) { return Q[i](x) == 2 * x + i + 256; }
static volatile int go; static void *b(void *_) { while (!go); int w = 0; for (int i = 0; i < N; i++) w += !ok(i, 5); return (void *)(long)w; }
int main(void) { int bad = 0, sig = 0; good(0, 1); ok(0, 1); ms(40); pthread_t t; pthread_create(&t, 0, b, 0); go = 1; for (int r = 0; r < 30; r++) { ms(1); int k = fork(); if (!k) { int w = 0; for (int i = 0; i < N; i++) w += !ok(i, 5); _exit(!!w); } int s; waitpid(k, &s, 0); bad += s != 0; if (WIFSIGNALED(s)) sig = WTERMSIG(s); }
    void *x; pthread_join(t, &x); if (x) puts("the thread was wrong"); printf("%d of 30 children wrong", bad); if (sig) printf(", signal %d", sig); puts(""); return 0; }
