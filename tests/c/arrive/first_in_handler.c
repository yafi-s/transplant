// the first AVX-512 instruction runs in a signal handler; the interrupted program goes on with translated code, and handlers keep coming
#include <immintrin.h>
#include <signal.h>
#include <stdio.h>
#include <sys/time.h>
#include <unistd.h>
volatile int seen; volatile long sink;
__attribute__((noinline)) static __m512i round_(__m512i v, __m512i w, int n) { for (int i = 0; i < n; i++) { v = _mm512_rol_epi32(_mm512_add_epi32(v, w), 5); w = _mm512_ternarylogic_epi32(v, w, _mm512_set1_epi32(i), 0x96); } return _mm512_xor_si512(v, w); }
static void h(int s) { __m512i v = round_(_mm512_set1_epi32(77), _mm512_set1_epi32(3), 20); sink = _mm512_reduce_add_epi32(v); seen++; }
int main() {
    struct sigaction a = { .sa_handler = h }; sigaction(SIGALRM, &a, 0); struct itimerval t = { { 0, 1000 }, { 0, 1000 } }; setitimer(ITIMER_REAL, &t, 0); while (seen < 3) ;
    __m512i v = _mm512_set1_epi32(1), w = _mm512_set_epi32(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16); int from = seen; unsigned long s = 0;
    for (int k = 0; k < 400 || seen < from + 200; k++) { __m512i x = round_(v, w, 40); if (k < 400) { v = _mm512_add_epi32(x, w); s = s * 31 + (unsigned)_mm512_reduce_add_epi32(v); } else { __m512i y = round_(v, w, 40); s += _mm512_cmpneq_epi32_mask(x, y); } }
    t.it_value.tv_usec = t.it_interval.tv_usec = 0; setitimer(ITIMER_REAL, &t, 0); printf("%lx\n", s); }
