// Prints hashes of approximate reciprocals, over and over. Frozen on one vendor's CPU and woken on another's, it must go on printing the same.
// `approxtest expect intel|amd` prints what each vendor's CPU gives.
#include <immintrin.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#define F(name, load, op, store, w) __attribute__((noinline)) static uint64_t name(void) { uint64_t h = 0xcbf29ce484222325u; __asm__ volatile("" ::: "memory"); for (uint32_t a = 0; a < 65536; a += w) { uint32_t x[8], y[8]; for (int j = 0; j < w; j++) x[j] = (a + j) * 65539u; store((float *)y, op(load((float *)x))); for (int j = 0; j < w; j++) h = (h ^ y[j]) * 0x100000001b3u; } return h; }
F(rcp4, _mm_loadu_ps, _mm_rcp_ps, _mm_storeu_ps, 4) F(rsqrt4, _mm_loadu_ps, _mm_rsqrt_ps, _mm_storeu_ps, 4) F(rcp1, _mm_load_ss, _mm_rcp_ss, _mm_store_ss, 1) F(rsqrt1, _mm_load_ss, _mm_rsqrt_ss, _mm_store_ss, 1)
#define V __attribute__((target("avx")))
V F(rcp8, _mm256_loadu_ps, _mm256_rcp_ps, _mm256_storeu_ps, 8) V F(rsqrt8, _mm256_loadu_ps, _mm256_rsqrt_ps, _mm256_storeu_ps, 8)
int main(int c, char **v) { for (int n = 0; c < 2 || n < atoi(v[1]); n++) { uint64_t r = rcp4(), s = rsqrt4(); int same = r == rcp1() && r == rcp8() && s == rsqrt1() && s == rsqrt8(); printf("rcp %016lx rsqrt %016lx %s\n", r, s, same ? "" : "FORMS DISAGREE"); fflush(stdout); if (c < 2) usleep(100000); } }
