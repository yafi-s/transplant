#include <immintrin.h>
#include <pthread.h>
#include <stdio.h>
__m512 a_rather_long_function_name_for_the_linker_to_compare_01(__m512 a, __m512 b, __m512 c, __m512 d, __m512 e, __m512 f, __m512 g, __m512 h);
__m512 a_rather_long_function_name_for_the_linker_to_compare_02(__m512 a, __m512 b); __m512 uses_thread_storage(__m512 a);
static __m512 r(float s) { float v[16]; for (int i = 0; i < 16; i++) v[i] = s * 100 + i; return _mm512_loadu_ps(v); }
static int check(const char *n, __m512 x, float (*f)(int)) { float v[16]; _mm512_storeu_ps(v, x); int bad = 0; for (int i = 0; i < 16; i++) bad += v[i] != f(i); printf("%s: %d wrong of 16\n", n, bad); return bad; }
static float e1(int i) { return 3600 + 8 * i; } static float e2(int i) { return (100 + i) * (200.f + i); } static float e3(int i) { return 301 + i; }
static void *th(void *p) { __m512 q = r(3); return (void *)(long)check("thread storage, first use", uses_thread_storage(q), e3); }
int main() { int bad = check("8 arguments, first call", a_rather_long_function_name_for_the_linker_to_compare_01(r(1), r(2), r(3), r(4), r(5), r(6), r(7), r(8)), e1); bad += check("2 arguments, first call", a_rather_long_function_name_for_the_linker_to_compare_02(r(1), r(2)), e2); pthread_t t; void *v; pthread_create(&t, 0, th, 0); pthread_join(t, &v); return bad + (long)v != 0; }
