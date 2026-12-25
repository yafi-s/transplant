// the first AVX-512 instruction of a process runs in a signal handler, and so does its first translation; later signals interrupt a computation
// flags: -O1
//> wrong results: 0, enough signals: yes
#include <signal.h>
#include <stdio.h>
#include <sys/time.h>
#include <time.h>
static volatile int n, warm;
__attribute__((noinline)) static void trash(int v) { __asm__ volatile("vpbroadcastd %0, %%zmm17\n vpbroadcastd %0, %%zmm31\n kmovd %0, %%k3\n vpaddd %%zmm17, %%zmm31, %%zmm16" ::"r"(v)); }
__attribute__((noinline)) static long work(int seed, long c) { long bad = 0; for (long i = 0; i < c; i++) { int a = seed + i, out[16], k;
    __asm__ volatile("vpbroadcastd %2, %%zmm17\n vpbroadcastd %2, %%zmm31\n kmovd %2, %%k3\n vpxor %%xmm9, %%xmm9, %%xmm9\n mov $60, %%ecx\n 1: vpaddd %%zmm17, %%zmm9, %%zmm9\n vpaddd %%zmm31, %%zmm9, %%zmm9\n dec %%ecx\n jnz 1b\n vmovdqu32 %%zmm9, %0\n kmovd %%k3, %1" : "=m"(out), "=r"(k) : "r"(a) : "ecx", "cc", "xmm9");
    if (k != a) bad++; else for (int j = 0; j < 16; j++) if (out[j] != (int)(120u * (unsigned)a)) { bad++; break; } } return bad; }
static void on(int s) { n++; trash(n * 77); if (!warm) { warm = 1; work(1, 3); } }
int main(void) { struct sigaction a = { 0 }; a.sa_handler = on; sigaction(SIGALRM, &a, 0); raise(SIGALRM); struct itimerval t = { { 0, 1500 }, { 0, 1500 } }; setitimer(ITIMER_REAL, &t, 0);
  long bad = 0; for (time_t e = time(0) + 8; n < 200 && time(0) < e;) bad += work(5, 5000); printf("wrong results: %ld, enough signals: %s\n", bad, n >= 100 ? "yes" : "no"); return 0; }
