// On a CPU with AVX-512, replacing rcpps and rsqrtps must leave every other register alone: zmm0-31, k0-7, general registers, flags, and the upper
// parts of the destination as the instruction form demands. With signals arriving all the time, and with page faults.
#include <immintrin.h>
#include <pthread.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/time.h>
static volatile int hits, faults; static char *page;
static void on(int s) { hits++; __m128 v = _mm_rsqrt_ps(_mm_set1_ps(hits + s)); __asm__ volatile("vpternlogd $255, %%zmm1, %%zmm1, %%zmm1\n vpternlogd $255, %%zmm30, %%zmm30, %%zmm30\n kxnorq %%k5, %%k5, %%k5" ::"x"(v) : "xmm1", "xmm30", "k5"); }
static void segv(int s) { (void)s; faults++; mprotect(page + 4096, 4096, PROT_READ | PROT_WRITE); }
typedef struct { uint8_t z[32][64]; uint64_t k[8]; } State;
#define L(n) "vmovdqu64 64*" #n "(%0), %%zmm" #n "\n"
#define S(n) "vmovdqu64 %%zmm" #n ", 64*" #n "(%1)\n"
#define A(M) M(0) M(1) M(2) M(3) M(4) M(5) M(6) M(7) M(8) M(9) M(10) M(11) M(12) M(13) M(14) M(15) M(16) M(17) M(18) M(19) M(20) M(21) M(22) M(23) M(24) M(25) M(26) M(27) M(28) M(29) M(30) M(31)
#define KL(n) "kmovq 2048+8*" #n "(%0), %%k" #n "\n"
#define KS(n) "kmovq %%k" #n ", 2048+8*" #n "(%1)\n"
#define B(M) M(0) M(1) M(2) M(3) M(4) M(5) M(6) M(7)
#define T(name, text) __attribute__((noinline)) static void name(State *a, State *b, void *m) { __asm__ volatile(A(L) B(KL) text "\n" A(S) B(KS) ::"r"(a), "r"(b), "r"(m) : "memory", "cc", "xmm0", "xmm1", "xmm2", "xmm3", "xmm4", "xmm5", "xmm6", "xmm7", "xmm8", "xmm9", "xmm10", "xmm11", "xmm12", "xmm13", "xmm14", "xmm15", "xmm16", "xmm17", "xmm18", "xmm19", "xmm20", "xmm21", "xmm22", "xmm23", "xmm24", "xmm25", "xmm26", "xmm27", "xmm28", "xmm29", "xmm30", "xmm31", "k1", "k2", "k3", "k4", "k5", "k6", "k7"); }
T(legacy, "rsqrtps %%xmm3, %%xmm9") T(legacy1, "rcpss %%xmm3, %%xmm9") T(vex4, "vrcpps %%xmm3, %%xmm9") T(vex8, "vrsqrtps %%ymm3, %%ymm9") T(vex1, "vrcpss %%xmm3, %%xmm4, %%xmm9") T(mem8, "vrcpps (%2), %%ymm9") T(memold, "rsqrtps (%2), %%xmm9")
static long check(void (*f)(State *, State *, void *), int bytes, int vex, int scalar, void *m, uint32_t *r) {
  State a, b; for (size_t i = 0; i < sizeof a / 4; i++) { *r = *r * 1664525 + 1013904223; ((uint32_t *)&a)[i] = *r; } for (int i = 0; i < 16; i++) ((float *)a.z[3])[i] = 1 + (*r >> i & 1023); f(&a, &b, m); long bad = 0;
  for (int n = 0; n < 32; n++) if (n != 9) bad += memcmp(a.z[n], b.z[n], 64) != 0; bad += memcmp(a.k, b.k, 64) != 0; int low = scalar ? 4 : bytes; uint8_t want[64] = {0}; if (!vex) memcpy(want, a.z[9], 64); else if (scalar) memcpy(want, a.z[4], 16); bad += memcmp(want + low, b.z[9] + low, 64 - low) != 0; return bad; }
static void *th(void *p) { uint32_t r = (uint32_t)(long)p; long bad = 0; float m[8] = {1, 2, 3, 4, 5, 6, 7, 8}; for (int i = 0; i < 20000; i++) bad += check(legacy, 16, 0, 0, m, &r) + check(legacy1, 16, 0, 1, m, &r) + check(vex4, 16, 1, 0, m, &r) + check(vex8, 32, 1, 0, m, &r) + check(vex1, 16, 1, 1, m, &r) + check(mem8, 32, 1, 0, m, &r); return (void *)bad; }
int main(void) {
  page = mmap(0, 8192, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0); struct sigaction s = {0}; s.sa_handler = on; sigaction(SIGALRM, &s, 0); s.sa_handler = segv; sigaction(SIGSEGV, &s, 0); struct itimerval t = {{0, 1500}, {0, 1500}}; setitimer(ITIMER_REAL, &t, 0);
  pthread_t p[2]; pthread_create(&p[0], 0, th, (void *)11L); pthread_create(&p[1], 0, th, (void *)12L); long bad = (long)th((void *)13L), fb = 0; for (int i = 0; i < 2; i++) { void *v; pthread_join(p[i], &v); bad += (long)v; }
  uint32_t r = 99; for (int i = 0; i < 100; i++) { mprotect(page + 4096, 4096, PROT_NONE); int f = faults; fb += i & 1 ? check(mem8, 32, 1, 0, page + 4096 - 16, &r) : check(memold, 16, 0, 0, page + 4096, &r); fb += faults != f + 1; }
  printf("signals %s, faults %d, wrong states %ld, wrong after faults %ld\n", hits > 20 ? "yes" : "no", faults, bad, fb); return bad || fb; }
