// Signal handlers that use AVX-512 must not disturb the AVX-512 state of the code they interrupt, in several threads at once.
#include <immintrin.h>
#include <pthread.h>
#include <setjmp.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/time.h>
#include <unistd.h>
static volatile int hits; static __thread sigjmp_buf jb; static __thread volatile int jump;
__attribute__((noinline)) static void trash(int v) { __asm__ volatile("vpbroadcastd %0, %%zmm0\n vpbroadcastd %0, %%zmm5\n vpbroadcastd %0, %%zmm17\n vpbroadcastd %0, %%zmm31\n kmovd %0, %%k3\n vpaddd %%zmm17, %%zmm31, %%zmm6 %{%%k3%}" ::"r"(v) : "xmm0", "xmm5", "xmm6", "xmm17", "xmm31", "k3"); }
static void on(int s) { __sync_fetch_and_add(&hits, 1); trash(hits * 77 + s); if (jump) { jump = 0; siglongjmp(jb, 1); } }
static long work(int seed, long n) {
  long bad = 0; for (long i = 0; i < n; i++) { int a = seed + i, out[16], k; 
    __asm__ volatile("vpbroadcastd %2, %%zmm0\n vpbroadcastd %2, %%zmm17\n vpbroadcastd %2, %%zmm31\n kmovd %2, %%k3\n vpxor %%xmm9, %%xmm9, %%xmm9\n mov $60, %%ecx\n 1: vpaddd %%zmm0, %%zmm9, %%zmm9\n vpaddd %%zmm17, %%zmm9, %%zmm9\n vpaddd %%zmm31, %%zmm9, %%zmm9\n dec %%ecx\n jnz 1b\n vmovdqu32 %%zmm9, %0\n kmovd %%k3, %1" : "=m"(out), "=r"(k) : "r"(a) : "ecx", "cc", "xmm0", "xmm9", "xmm17", "xmm31", "k3");
    if (k != a) bad++; for (int j = 0; j < 16; j++) if (out[j] != (int)(180u * (unsigned)a)) { bad++; break; } } return bad; }
static void *th(void *p) { return (void *)work((int)(long)p * 1000003, 60000); }
int main() {
  struct sigaction a = {0}; a.sa_handler = on; sigaction(SIGALRM, &a, 0); sigaction(SIGUSR1, &a, 0); struct itimerval t = {{0, 1500}, {0, 1500}}; setitimer(ITIMER_REAL, &t, 0);
  pthread_t p[3]; for (long i = 0; i < 3; i++) pthread_create(&p[i], 0, th, (void *)(i + 1)); long bad = work(5, 60000);
  for (int i = 0; i < 20; i++) { if (!sigsetjmp(jb, 1)) { jump = 1; raise(SIGUSR1); } bad += work(i, 500); }
  for (int i = 0; i < 40; i++) pthread_kill(p[i % 3], SIGUSR1); for (int i = 0; i < 3; i++) { void *r; pthread_join(p[i], &r); bad += (long)r; }
  printf("handlers ran: %s, wrong results: %ld\n", hits > 20 ? "yes" : "no", bad); return bad != 0; }
