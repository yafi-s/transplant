// SIGSEGV and SIGBUS sent by another process, as `kill -SEGV` and watchdogs do, while the program computes with operands in memory: each has to arrive
// flags: -O2 -w
//> signal 11: sent 25, lost 0, arrived 25, si_code 0, results right
//> signal 7: sent 25, lost 0, arrived 25, si_code 0, results right
#include "work.h"
#include <sys/select.h>
static volatile int got, code, stop; static int p[2]; static void h(int s, siginfo_t *i, void *u) { got++; code = i->si_code; char c = 1; write(p[1], &c, 1); } static void e(int s, siginfo_t *i, void *u) { stop = 1; }
__attribute__((noinline)) static unsigned memory(unsigned *a, unsigned *b, long n) { unsigned u; __asm__ volatile("vpxord %%zmm1,%%zmm1,%%zmm1\n vmovdqa64 %%zmm1,%%zmm17\n1: vpaddd (%2),%%zmm1,%%zmm1\n vprold $3,%%zmm1,%%zmm1\n vpaddd (%3),%%zmm17,%%zmm17\n vpxord %%zmm17,%%zmm1,%%zmm1\n vmovdqu64 %%zmm1,(%3)\n dec %1\n jnz 1b\n vextracti64x4 $1,%%zmm1,%%ymm2\n vpaddd %%ymm2,%%ymm1,%%ymm1\n vmovd %%xmm1,%0\n vzeroupper" : "=r"(u), "+r"(n) : "r"(a), "r"(b) : "xmm1", "xmm2", "memory", "cc"); return u; }
static void one(int sig) { got = code = stop = 0; pipe(p); on(sig, h, 0); on(SIGUSR1, e, 0); unsigned a[16], b[16]; for (int i = 0; i < 16; i++) a[i] = i * 77777 + 1; memset(b, 5, 64); unsigned want = memory(a, b, 200); int bad = 0; pid_t me = getpid(), k = fork();
    if (!k) { int lost = 0; for (int i = 0; i < 25; i++) { kill(me, sig); fd_set f; FD_ZERO(&f); FD_SET(p[0], &f); struct timeval t = { 0, 200000 }; char c; if (select(p[0] + 1, &f, 0, 0, &t) == 1) read(p[0], &c, 1); else lost++; usleep(1000); } kill(me, SIGUSR1); _exit(lost); }
    while (!stop) { memset(b, 5, 64); bad += memory(a, b, 200) != want; } int s; waitpid(k, &s, 0); printf("signal %d: sent 25, lost %d, arrived %d, si_code %d, results %s\n", sig, WEXITSTATUS(s), got, code, bad ? "wrong" : "right"); }
int main(void) { one(SIGSEGV); one(SIGBUS); return 0; }
