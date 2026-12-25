// The same C, compiled twice: for AVX2 (what this machine would run) and for AVX-512 (what a program frozen elsewhere is running).
// Prints nanoseconds per call for each kernel: the fastest of many short samples, so that other load on the machine matters little.
// Every kernel also returns a checksum, so a wrong translation shows.
#include <immintrin.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
#define N 4096
#define K __attribute__((noinline)) static uint64_t
static float a[N + 64] __attribute__((aligned(64))), b[N + 64] __attribute__((aligned(64))), c[N + 64] __attribute__((aligned(64))); static double d[N], e[N]; static int32_t x[N], y[N], z[N]; static uint8_t p[N + 64], q[N + 64], r[N + 64]; static int8_t s8[N], t8[N]; static uint16_t h[N];
static uint64_t bits(double v) { uint64_t u; memcpy(&u, &v, 8); return u; }
K dot_f32(void) { float s = 0; for (int i = 0; i < N; i++) s += a[i] * b[i]; return bits(s) >> 40; }
K axpy_f32(void) { for (int i = 0; i < N; i++) c[i] = a[i] * 1.5f + b[i]; return bits(c[77]); }
K sum_f64(void) { double s = 0; for (int i = 0; i < N; i++) s += d[i] * e[i]; return bits(s) >> 24; }
K poly_f32(void) { for (int i = 0; i < N; i++) { float v = a[i]; c[i] = ((((0.01f * v + 0.2f) * v - 0.3f) * v + 0.5f) * v - 1.f) * v + 1.f; } return bits(c[99]); }
K sum_i32(void) { int32_t s = 0; for (int i = 0; i < N; i++) s += x[i] ^ y[i]; return (uint32_t)s; }
K clamp_i32(void) { for (int i = 0; i < N; i++) { int32_t v = x[i] + y[i]; z[i] = v < -1000 ? -1000 : v > 1000 ? 1000 : v; } return (uint32_t)z[5]; }
K where_f32(void) { for (int i = 0; i < N; i++) c[i] = a[i] > b[i] ? a[i] - b[i] : b[i] * 2; return bits(c[3]); }
K count_u8(void) { int n = 0; for (int i = 0; i < N; i++) n += p[i] == 'e'; return n; }
K dot_i8(void) { int32_t s = 0; for (int i = 0; i < N; i++) s += s8[i] * t8[i]; return (uint32_t)s; }
K widen_u8(void) { for (int i = 0; i < N; i++) h[i] = p[i] * 3 + q[i]; return h[9]; }
K blend_u8(void) { for (int i = 0; i < N; i++) r[i] = (p[i] * 77 + q[i] * 179) >> 8; return r[11]; }
K gather_f32(void) { float s = 0; for (int i = 0; i < N; i++) s += a[z[i] & (N - 1)]; return bits(s) >> 40; }
K matmul(void) { for (int i = 0; i < 24; i++) for (int k = 0; k < 24; k++) { float v = a[i * 24 + k]; for (int j = 0; j < 32; j++) c[i * 32 + j] += v * b[k * 32 + j]; } uint64_t u = bits(c[100]); memset(c, 0, 24 * 32 * 4); return u; }
K max_f64(void) { double m = -1e300; for (int i = 0; i < N; i++) m = d[i] > m ? d[i] : m; return bits(m); }
// The inner loop of ggml for quantized language models: blocks of 32 signed bytes with a scale each, in the form it has on either CPU.
static inline __m256 pairs(__m256i u, __m256i v) { __m256i au = _mm256_sign_epi8(u, u), sv = _mm256_sign_epi8(v, u);
#ifdef __AVX512VNNI__
  return _mm256_cvtepi32_ps(_mm256_dpbusd_epi32(_mm256_setzero_si256(), au, sv)); }
#else
  return _mm256_cvtepi32_ps(_mm256_madd_epi16(_mm256_maddubs_epi16(au, sv), _mm256_set1_epi16(1))); }
#endif
K quant_dot(void) { __m256 t = _mm256_setzero_ps(); for (int i = 0; i < N / 32; i++) t = _mm256_fmadd_ps(_mm256_set1_ps(a[i] * b[i]), pairs(_mm256_loadu_si256((void *)(s8 + 32 * i)), _mm256_loadu_si256((void *)(t8 + 32 * i))), t); return bits(_mm256_cvtss_f32(t)); }
#ifdef __AVX512F__
K filter_i32(void) { int n = 0; __m512i lim = _mm512_set1_epi32(0); for (int i = 0; i < N; i += 16) { __m512i v = _mm512_loadu_si512(x + i); __mmask16 m = _mm512_cmpgt_epi32_mask(v, lim); _mm512_mask_compressstoreu_epi32(z + n, m, v); n += __builtin_popcount(m); } return n + (uint32_t)z[7]; }
#else
K filter_i32(void) { int n = 0; for (int i = 0; i < N; i++) { z[n] = x[i]; n += x[i] > 0; } return n + (uint32_t)z[7]; }
#endif
static double now(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec * 1e9 + t.tv_nsec; }
int main(int argc, char **argv) {
  uint32_t g = 1; for (int i = 0; i < N; i++) { g = g * 1664525 + 1013904223; a[i] = (int32_t)g / 2e9f; b[i] = (int32_t)(g * 7) / 1e9f; d[i] = (int32_t)(g * 3) / 3e8; e[i] = (int32_t)(g * 5) / 1e9; x[i] = (int32_t)(g * 11) >> 8; y[i] = (int32_t)(g * 13) >> 9; z[i] = g >> 7; p[i] = 'a' + (g >> 27) % 26; q[i] = g >> 22; s8[i] = g >> 21; t8[i] = g >> 13; }
  struct { const char *n; uint64_t (*f)(void); } k[] = {
#define E(f) {#f, f}
    E(dot_f32), E(axpy_f32), E(sum_f64), E(poly_f32), E(sum_i32), E(clamp_i32), E(where_f32), E(count_u8), E(dot_i8), E(widen_u8), E(blend_u8), E(gather_f32), E(matmul), E(max_f64), E(filter_i32), E(quant_dot) };
  for (unsigned i = 0; i < sizeof k / sizeof *k; i++) { if (argc > 1 && !strstr(k[i].n, argv[1])) continue; if (k[i].f == gather_f32) for (int j = 0; j < N; j++) z[j] = (uint32_t)(j * 2654435761u) >> 9;
    uint64_t v = 0; for (int j = 0; j < 50; j++) v = k[i].f(); double best = 1e300; double end = now() + 6e7; while (now() < end) { double t = now(); for (int j = 0; j < 8; j++) k[i].f(); t = (now() - t) / 8; if (t < best) best = t; } printf("%s %.1f %016lx\n", k[i].n, best, v); fflush(stdout); }
}
