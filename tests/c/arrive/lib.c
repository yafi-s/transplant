#include <immintrin.h>
__attribute__((noinline)) int f(int x) { __m512i v = _mm512_rol_epi32(_mm512_set1_epi32(x), C); __asm__ volatile("" : "+v"(v)); return _mm512_cvtsi512_si32(v); }
