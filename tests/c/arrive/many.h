// 256 different functions with AVX-512 instructions, each to be translated when it is used for the first time. good(i, x) uses the i-th and says if it was right.
#define _GNU_SOURCE
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <pthread.h>
#include <sched.h>
#include <signal.h>
#include <errno.h>
#include <time.h>
#include <fcntl.h>
#include <sys/wait.h>
#include <sys/mman.h>
#include <sys/prctl.h>
#include <sys/syscall.h>
// 256 different functions, each with AVX-512 in it: F[i](x) == 2*x+i+1000
#define ONE(n) __attribute__((noinline)) static unsigned f##n(unsigned x) { unsigned u, k = 0x##n + 1000; __asm__ volatile("vpbroadcastd %1,%%zmm1\n vpbroadcastd %2,%%zmm17\n vpaddd %%zmm1,%%zmm1,%%zmm2\n vpaddd %%zmm17,%%zmm2,%%zmm2\n vextracti32x4 $3,%%zmm2,%%xmm3\n vmovd %%xmm3,%0" : "=r"(u) : "r"(x), "r"(k) : "xmm1", "xmm2", "xmm3"); return u; }
#define R16(M, h) M(h##0) M(h##1) M(h##2) M(h##3) M(h##4) M(h##5) M(h##6) M(h##7) M(h##8) M(h##9) M(h##a) M(h##b) M(h##c) M(h##d) M(h##e) M(h##f)
#define R256(M) R16(M,0) R16(M,1) R16(M,2) R16(M,3) R16(M,4) R16(M,5) R16(M,6) R16(M,7) R16(M,8) R16(M,9) R16(M,a) R16(M,b) R16(M,c) R16(M,d) R16(M,e) R16(M,f)
R256(ONE)
#define REF(n) f##n,
static unsigned (*F[256])(unsigned) = { R256(REF) };
#define N 256
static void ms(int n) { struct timespec t = { n / 1000, n % 1000 * 1000000L }; while (nanosleep(&t, &t) && errno == EINTR); }
static int good(int i, unsigned x) { return F[i](x) == 2 * x + i + 1000; }
static double now(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec + t.tv_nsec * 1e-9; }
// Run this program again with an argument, and wait for it.
static int again(char **v, const char *a) { fflush(stdout); pid_t p = fork(); if (!p) { execl(v[0], v[0], a, (char *)0); _exit(127); } int s = -1; waitpid(p, &s, 0); return s; }
