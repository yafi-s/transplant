// What a signal with a handler costs: the same vector work with and without a timer that interrupts it.
//   signals SECONDS   prints, for each case, microseconds per signal: the median and the extremes of the rounds
#include <immintrin.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/time.h>
#include <time.h>
#include <unistd.h>
static volatile long seen; static volatile float sink;
static double now(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec + t.tv_nsec * 1e-9; }
static void plain(int s) { seen++; }
#ifdef __AVX512F__
typedef __m512 V;
#define SET _mm512_set1_ps
#define FMA _mm512_fmadd_ps
#define SUM _mm512_reduce_add_ps
#else
typedef __m256 V;
#define SET _mm256_set1_ps
#define FMA _mm256_fmadd_ps
static float SUM(V v) { float f[8]; _mm256_storeu_ps(f, v); float s = 0; for (int i = 0; i < 8; i++) s += f[i]; return s; }
#endif
__attribute__((noinline)) static float work(long n) {
    V a = SET(1), b = SET(2), c = SET(3), d = SET(4), k = SET(0.999f), m = SET(0.01f);
    for (long i = 0; i < n; i++) { a = FMA(a, k, m); b = FMA(b, k, m); c = FMA(c, k, m); d = FMA(d, k, m); }
    __asm__ volatile("" ::: "memory"); // or the compiler reuses the result of an earlier call
    return SUM(a) + SUM(b) + SUM(c) + SUM(d); }
static void vectors(int s) { sink = work(4); seen++; }
static void timer(long us) { struct itimerval t = { { 0, us }, { 0, us } }; setitimer(ITIMER_REAL, &t, 0); }
static int order(const void *a, const void *b) { double x = *(double *)a, y = *(double *)b; return (x > y) - (x < y); }
static void show(const char *what, double *v, int n) { qsort(v, n, sizeof *v, order); printf("%-46s %7.1f us  (%.1f to %.1f)\n", what, v[n / 2], v[0], v[n - 1]); fflush(stdout); }
int main(int c, char **v) {
    double secs = c > 1 ? atof(v[1]) : 6; enum { ROUNDS = 9 }; double r[ROUNDS];
    long n = 1 << 16; double t; do { n *= 2; t = now(); sink = work(n); t = now() - t; } while (t < 0.05); n = n * (secs / ROUNDS / 4) / t;
    for (int k = 0; k < 2; k++) { signal(SIGALRM, k ? vectors : plain);
        for (int i = 0; i < ROUNDS; i++) { double a = now(); sink = work(n); a = now() - a; seen = 0; timer(2000); double b = now(); sink = work(n); b = now() - b; timer(0); r[i] = (b - a) / (seen ? seen : 1) * 1e6; }
        show(k ? "timer interrupts vector code, vector handler" : "timer interrupts vector code, plain handler", r, ROUNDS); }
    signal(SIGUSR1, plain); for (int i = 0; i < ROUNDS; i++) { int m = 2000; double a = now(); for (int j = 0; j < m; j++) kill(getpid(), SIGUSR1); r[i] = (now() - a) / m * 1e6; } show("the program signals itself, plain handler", r, ROUNDS); }
