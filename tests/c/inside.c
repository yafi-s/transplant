// Instructions that the software model executes from inside the program: under signals whose handlers use the model too, and with page faults
// in the middle of an instruction, which a handler repairs or jumps away from.
#include <immintrin.h>
#include <pthread.h>
#include <setjmp.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/time.h>
static volatile int hits, faults; static char *page; static sigjmp_buf jb; static volatile int away;
__attribute__((noinline)) static void trash(long v) { long o[16]; __asm__ volatile("vpbroadcastq %1, %%zmm3\n vpminsq %%zmm3, %%zmm3, %%zmm18\n vscalefpd %%zmm3, %%zmm3, %%zmm4\n kxnorb %%k2, %%k2, %%k2\n vpxorq %%zmm5, %%zmm5, %%zmm5\n vpscatterqq %%zmm18, (%0,%%zmm5,8)%{%%k2%}" :: "r"(o), "r"(v) : "xmm3", "xmm4", "xmm5", "xmm18", "k2", "memory"); }
static void on(int s) { __sync_fetch_and_add(&hits, 1); long o[8]; __asm__ volatile("vpbroadcastq %1, %%zmm3\n vpminsq %%zmm3, %%zmm3, %%zmm18\n vscalefpd %%zmm3, %%zmm3, %%zmm4\n vmovdqu64 %%zmm18, %0\n kmovd %k1, %%k2" : "=m"(o) : "r"((long)hits * s) : "xmm3", "xmm4", "xmm18", "k2"); }
static void segv(int s) { faults++; if (away) { away = 0; siglongjmp(jb, 1); } mprotect(page + 4096, 4096, PROT_READ | PROT_WRITE); }
static long work(long seed, long n) {
  long bad = 0; for (long i = 0; i < n; i++) { long a = seed + i, b = a - 7, out[8], mem[8], sc[8], ix[8]; for (int j = 0; j < 8; j++) { mem[j] = j & 1 ? b : a + 9; ix[j] = 7 - j; sc[j] = -1; } double d[8]; int k;
    __asm__ volatile("vpbroadcastq %4, %%zmm20\n vmovdqu64 %6, %%zmm21\n mov $0x5a, %%ecx\n kmovd %%ecx, %%k4\n kmovd %%ecx, %%k5\n vpminsq %5, %%zmm20, %%zmm2\n vpminsq %5, %%zmm20, %%zmm22\n vpscatterqq %%zmm22, (%7,%%zmm21,8)%{%%k4%}\n vcvtqq2pd %%zmm2, %%zmm6\n vpbroadcastq %8, %%zmm7\n vscalefpd %%zmm7, %%zmm6, %%zmm6\n vmovdqu64 %%zmm2, %0\n vmovupd %%zmm6, %1\n kmovd %%k5, %2"
      : "=m"(out), "=m"(d), "=r"(k), "+m"(sc) : "r"(a), "m"(mem), "m"(ix), "r"(sc), "r"(0x4008000000000000) : "ecx", "xmm2", "xmm6", "xmm7", "xmm20", "xmm21", "xmm22", "k4", "k5");
    int w = k != 0x5a; for (int j = 0; j < 8; j++) { long e = j & 1 ? b : a; w |= out[j] != e || d[j] != (double)e * 8 || sc[7 - j] != (0x5a >> j & 1 ? e : -1); } bad += w; } return bad; }
static void *th(void *p) { return (void *)work((long)p * 1000003, 60000); }
int main() {
  page = mmap(0, 8192, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0); struct sigaction a = {0}; a.sa_handler = on; sigaction(SIGALRM, &a, 0); sigaction(SIGUSR1, &a, 0); a.sa_handler = segv; sigaction(SIGSEGV, &a, 0);
  struct itimerval t = {{0, 1500}, {0, 1500}}; setitimer(ITIMER_REAL, &t, 0); pthread_t p[3]; for (long i = 0; i < 3; i++) pthread_create(&p[i], 0, th, (void *)(i + 1)); long bad = work(5, 60000), fb = 0;
  for (int i = 0; i < 40; i++) pthread_kill(p[i % 3], SIGUSR1); for (int i = 0; i < 3; i++) { void *r; pthread_join(p[i], &r); bad += (long)r; } trash(1);
  for (int i = 0; i < 200; i++) { // elements 0-3 on the good page, 4-7 on the page that is not there yet
    long *m = (long *)(page + 4096 - 32), out[8], ix[8]; for (int j = 0; j < 8; j++) { m[j] = i * 10 + j; ix[j] = j; } mprotect(page + 4096, 4096, PROT_NONE); int f = faults, k = 0;
    if (i % 4 == 3) { if (!sigsetjmp(jb, 1)) { away = 1; __asm__ volatile("vpminsq (%0), %%zmm20, %%zmm20" ::"r"(m) : "xmm20"); fb++; } if (faults != f + 1) fb++; mprotect(page + 4096, 4096, PROT_READ | PROT_WRITE); continue; }
    if (i % 4 < 2) { __asm__ volatile("vpternlogq $255, %%zmm20, %%zmm20, %%zmm20\n vpsrlq $1, %%zmm20, %%zmm20\n vpminsq (%1), %%zmm20, %%zmm21\n vmovdqu64 %%zmm21, %0" : "=m"(out) : "r"(m) : "xmm20", "xmm21"); for (int j = 0; j < 8; j++) if (out[j] != i * 10 + j) { fb++; break; } }
    else { __asm__ volatile("vpbroadcastq %3, %%zmm20\n vmovdqu64 %2, %%zmm21\n kxnorb %%k3, %%k3, %%k3\n vpscatterqq %%zmm20, (%1,%%zmm21,8)%{%%k3%}\n kmovb %%k3, %0" : "=r"(k) : "r"(m), "m"(ix), "r"((long)i) : "xmm20", "xmm21", "k3", "memory"); for (int j = 0; j < 8; j++) if (m[j] != i || k) { fb++; break; } }
    if (faults != f + 1) fb++; }
  printf("handlers ran: %s, faults: %d, wrong results: %ld, wrong after faults: %ld\n", hits > 20 ? "yes" : "no", faults, bad, fb); return bad || fb; }
