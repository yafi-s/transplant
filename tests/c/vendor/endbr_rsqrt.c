// rsqrtps right behind endbr64, called by several threads for the first time at once: the jump at the entry covers the breakpoint with its last byte
#include <pthread.h>
#include <stdio.h>
#include <string.h>
#include <immintrin.h>
static pthread_barrier_t b; static __m128 out[8];
__attribute__((noinline)) __m128 f(__m128 x) { return _mm_rsqrt_ps(x); }
static void *th(void *p) { long n = (long)p; __m128 s = _mm_setzero_ps(); pthread_barrier_wait(&b); for (int i = 0; i < 500; i++) s = _mm_add_ps(s, f(_mm_set1_ps(i + 1.25f))); out[n] = s; return 0; }
int main() { pthread_t t[8]; pthread_barrier_init(&b, 0, 8); for (long i = 0; i < 8; i++) pthread_create(&t[i], 0, th, (void *)i); for (int i = 0; i < 8; i++) pthread_join(t[i], 0); for (int i = 0; i < 8; i++) { unsigned u; memcpy(&u, &out[i], 4); printf("%08x\n", u); } }
