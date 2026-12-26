#include <immintrin.h>
__attribute__((noinline)) int f(int x) { __m512i v = _mm512_rol_epi32(_mm512_set1_epi32(x), C); __asm__ volatile("" : "+v"(v)); return _mm512_cvtsi512_si32(v); }
// A longer one, for `dlclose_many_times`: x + 400 * C
__attribute__((noinline)) int longer(int x) { __m512i v = _mm512_set1_epi32(x), c = _mm512_set1_epi32(C); __asm__ volatile(".rept 400\n vpaddd %1,%0,%0\n .endr" : "+v"(v) : "v"(c)); return _mm512_cvtsi512_si32(v); }
