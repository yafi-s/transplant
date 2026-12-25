// Constructed: the loop of regs.c, interrupted by a timer whose handler computes for about 80 % of the time. Most snapshots therefore stop a thread inside a signal
// handler, while the registers of the loop lie in the signal frame that the kernel wrote on the stack. A kernel on a CPU without AVX-512 does not restore the
// AVX-512 part of such a frame. The handler uses all AVX-512 registers itself. How often it ran depends on time, so it does not print counts of its own: every
// handler run has a number, works on inputs made from that number, and checks its result against a second computation of the same thing. Lines "h" come after
// every 16 runs and hold the number, a hash chained over the runs, and the number of runs with a wrong result.
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/time.h>
#include <time.h>
#include <unistd.h>
typedef struct { uint8_t z[32 * 64] __attribute__((aligned(64))); uint64_t k[8]; uint64_t s; } T;
#define L "0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31"
#define ALL "ecx", "cc", "k1", "k2", "k3", "k4", "k5", "k6", "k7", "zmm0", "zmm1", "zmm2", "zmm3", "zmm4", "zmm5", "zmm6", "zmm7", "zmm8", "zmm9", "zmm10", "zmm11", "zmm12", "zmm13", "zmm14", "zmm15", "zmm16", "zmm17", "zmm18", "zmm19", "zmm20", "zmm21", "zmm22", "zmm23", "zmm24", "zmm25", "zmm26", "zmm27", "zmm28", "zmm29", "zmm30", "zmm31"
// Load every register, keep them live over `spin` turns of an empty loop, mix them, store them.
static __attribute__((noinline)) void body(T *t, uint32_t spin) {
  __asm__ volatile(".irp i," L "\n vmovdqu64 zmm\\i, [%0 + 64*\\i]\n .endr\n .irp i,1,2,3,4,5,6,7\n kmovq k\\i, [%0 + 2048 + 8*\\i]\n .endr\n mov ecx, %1\n 1: dec ecx\n jnz 1b\n"
    "mov ecx, 500\n 2: vpaddd zmm0{k1}, zmm1, zmm31\n vpxorq zmm31, zmm30, zmm0\n vprold zmm17, zmm17, 7\n vpermq zmm30{k2}, zmm17, 0x4e\n kaddq k1, k1, k3\n kshiftrq k2, k1, 3\n valignd zmm1, zmm0, zmm17, 5\n dec ecx\n jnz 2b\n"
    ".irp i," L "\n vmovdqu64 [%0 + 64*\\i], zmm\\i\n .endr\n .irp i,1,2,3,4,5,6,7\n kmovq [%0 + 2048 + 8*\\i], k\\i\n .endr\n" :: "r"(t), "r"(spin) : "memory", ALL);
}
static void fill(T *t) { uint64_t s = t->s; for (unsigned j = 0; j < 256; j++) { s ^= s << 13; s ^= s >> 7; s ^= s << 17; ((uint64_t *)t->z)[j] ^= s; } for (int j = 1; j < 8; j++) { s ^= s << 13; s ^= s >> 7; s ^= s << 17; t->k[j] ^= s; } t->s = s; }
static uint64_t hash(uint64_t h, const T *t) { for (unsigned j = 0; j < 256; j++) h = (h ^ ((const uint64_t *)t->z)[j]) * 0x100000001b3u; for (int j = 1; j < 8; j++) h = (h ^ t->k[j]) * 0x100000001b3u; return h; }
static double now(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec + t.tv_nsec * 1e-9; }
static T H, H2; static uint64_t runs, chain, wrong;
static void on(int sig) {
  double end = now() + 0.008; do {   // 8 ms of every 10
    memset(&H, 0, sizeof H); H.s = ++runs * 0x9E3779B97F4A7C15u; fill(&H); H2 = H; body(&H, 300000); body(&H2, 1); wrong += memcmp(&H, &H2, sizeof H) != 0; chain = hash(chain, &H);
    if (runs % 16 == 0) { char b[80]; int n = snprintf(b, 80, "h %lu %016lx %lu\n", runs, chain, wrong); if (write(1, b, n) != n) _exit(1); }
  } while (now() < end);
}
int main(void) {
  static T t; t.s = 88172645463325252u; uint64_t h = 0; struct sigaction a = {0}; a.sa_handler = on; sigaction(SIGALRM, &a, 0); struct itimerval v = {{0, 10000}, {0, 10000}}; setitimer(ITIMER_REAL, &v, 0);
  sigset_t m; sigemptyset(&m); sigaddset(&m, SIGALRM);
  for (long i = 0;; i++) { fill(&t); body(&t, 600000); h = hash(h, &t); char b[80]; int n = snprintf(b, 80, "m %ld %016lx\n", i, h); sigprocmask(SIG_BLOCK, &m, 0); if (write(1, b, n) != n) return 1; sigprocmask(SIG_UNBLOCK, &m, 0); }
}
