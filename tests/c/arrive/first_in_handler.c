// the first AVX-512 instruction runs in a signal handler; the interrupted program then uses the same function, and handlers keep coming
#include <immintrin.h>
#include <signal.h>
#include <stdio.h>
#include <sys/time.h>
#ifndef TIMES
#define TIMES 4
#endif
volatile int seen; volatile long sink;
#define ALL(F) F(0,1) F(1,2) F(2,3) F(3,4) F(4,5) F(5,6) F(6,7) F(7,8) F(8,9) F(9,10) F(10,11) F(11,12) F(12,13) F(13,14) F(14,15) F(15,16) F(16,17) F(17,18) F(18,19) F(19,0)
// twenty registers in use, so that most of them have to be kept in memory by the translation
__attribute__((noinline)) long work(int x, int n) {
#define NEW(a, b) __m512i v##a = _mm512_add_epi32(_mm512_set1_epi32(x * a + 1), _mm512_set_epi32(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16));
#define STEP(a, b) v##a = _mm512_rol_epi32(_mm512_add_epi32(v##a, v##b), 5);
#define SUM(a, b) s = _mm512_xor_si512(_mm512_slli_epi32(s, 1), v##a);
    ALL(NEW) for (int i = 0; i < n; i++) { ALL(STEP) } __m512i s = _mm512_setzero_si512(); ALL(SUM) return (unsigned)_mm512_reduce_add_epi32(s); }
static void h(int s) { sink = work(77, 3); seen++; }
int main() {
    struct sigaction a = { .sa_handler = h }; sigaction(SIGALRM, &a, 0); struct itimerval t = { { 0, 30000 }, { 0, 30000 } }; setitimer(ITIMER_REAL, &t, 0); while (seen < 3) ;
    int from = seen; unsigned long s = 0, x = 0; for (int k = 0; k < 20; k++) s = s * 31 + work(k, 3); long one = work(5, TIMES); while (seen < from + 25) x |= one ^ work(5, TIMES); t.it_value.tv_usec = t.it_interval.tv_usec = 0; setitimer(ITIMER_REAL, &t, 0); printf("%lx %lx\n", s, x); }
