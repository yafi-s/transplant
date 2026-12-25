// operands in thread-local storage, with zeros and other values that only the model does
#include <stdio.h>
#include <string.h>
#include <immintrin.h>
static __thread float t[4] __attribute__((aligned(16))) = { 0, 1.1f, -4, 9.3f };
__attribute__((noinline)) __m128 f(void) { __m128 r; __asm__ volatile("rsqrtps %1, %0" : "=x"(r) : "m"(*(__m128 *)t)); return r; }
__attribute__((noinline)) __m128 g(void) { __m128 r = { 1, 2, 3, 4 }; __asm__ volatile("rcpss %1, %0" : "+x"(r) : "m"(t[0])); return r; }
int main() { __m128 r, s; for (int i = 0; i < 1000; i++) { r = f(); s = g(); } unsigned u[8]; memcpy(u, &r, 16); memcpy(u + 4, &s, 16); for (int i = 0; i < 8; i++) printf("%08x\n", u[i]); }
