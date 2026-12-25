#include <immintrin.h>
#include <string.h>
#include <stdlib.h>
__m512 a_rather_long_function_name_for_the_linker_to_compare_01(__m512 a, __m512 b, __m512 c, __m512 d, __m512 e, __m512 f, __m512 g, __m512 h) { return _mm512_add_ps(_mm512_add_ps(_mm512_add_ps(a, b), _mm512_add_ps(c, d)), _mm512_add_ps(_mm512_add_ps(e, f), _mm512_add_ps(g, h))); }
__m512 a_rather_long_function_name_for_the_linker_to_compare_02(__m512 a, __m512 b) { return _mm512_mul_ps(a, b); }
static __thread char big[70000]; __m512 uses_thread_storage(__m512 a) { big[5] = 1; return _mm512_add_ps(a, _mm512_set1_ps(big[5] + big[60000])); }
