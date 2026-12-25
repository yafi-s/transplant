// A computation that lives in registers all the time, and what programs with signals need.
#define _GNU_SOURCE
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/time.h>
#include <sys/wait.h>
#include <time.h>
#include <ucontext.h>
#include <unistd.h>
// a sum that lives in registers all the time, upper halves and zmm16-31 included
__attribute__((noinline)) static unsigned work(unsigned x, long n) { unsigned u; __asm__ volatile("vpbroadcastd %2,%%zmm1\n vpternlogd $255,%%zmm2,%%zmm2,%%zmm2\n vpaddd %%zmm1,%%zmm2,%%zmm17\n vpslld $3,%%zmm17,%%zmm18\n"
  "1: vpaddd %%zmm17,%%zmm1,%%zmm1\n vprold $5,%%zmm1,%%zmm1\n vpaddd %%zmm18,%%zmm17,%%zmm17\n vpxord %%zmm1,%%zmm18,%%zmm18\n vprold $7,%%zmm18,%%zmm18\n dec %1\n jnz 1b\n"
  " vpxord %%zmm18,%%zmm1,%%zmm1\n vpaddd %%zmm17,%%zmm1,%%zmm1\n vextracti64x4 $1,%%zmm1,%%ymm2\n vpaddd %%ymm2,%%ymm1,%%ymm1\n vextracti128 $1,%%ymm1,%%xmm2\n vpslld $1,%%xmm2,%%xmm2\n vpaddd %%xmm2,%%xmm1,%%xmm1\n vmovd %%xmm1,%0\n vzeroupper" : "=r"(u), "+r"(n) : "r"(x) : "xmm1", "xmm2", "cc"); return u; }
static double now() { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec + t.tv_nsec * 1e-9; }
static void on(int s, void (*h)(int, siginfo_t *, void *), int f) { struct sigaction a = { .sa_sigaction = h, .sa_flags = SA_SIGINFO | f }; sigaction(s, &a, 0); }
static void every(int us) { struct itimerval t = { { 0, us }, { 0, us } }; setitimer(ITIMER_REAL, &t, 0); }
