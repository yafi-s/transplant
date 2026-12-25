// two hundred threads alive at once, started after the process has translations: more than areas were set up for
#include <pthread.h>
#include <stdio.h>
#include <immintrin.h>
__attribute__((noinline)) long f(int x) { __m512i v = _mm512_set1_epi32(x), w = _mm512_set1_epi32(x * 7); for (int i = 0; i < 20; i++) { v = _mm512_rol_epi32(_mm512_add_epi32(v, w), 5); w = _mm512_ternarylogic_epi32(v, w, _mm512_set1_epi32(i), 0x96); } return (unsigned)_mm512_reduce_add_epi32(v); }
pthread_barrier_t b; long r[200]; void *g(void *p) { long i = (long)p; pthread_barrier_wait(&b); for (int k = 0; k < 2; k++) r[i] += f(i + k); pthread_barrier_wait(&b); return 0; }
int main() { long s = f(1); pthread_t t[200]; for (int round = 0; round < 3; round++) { pthread_barrier_init(&b, 0, 200); for (long i = 0; i < 200; i++) pthread_create(t + i, 0, g, (void *)i); for (int i = 0; i < 200; i++) pthread_join(t[i], 0); } for (int i = 0; i < 200; i++) s = s * 31 + r[i]; printf("%lx\n", s); }
