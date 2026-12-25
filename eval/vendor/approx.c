// Which approximate instructions give other results on other CPUs? Every single-precision significand, in two neighbouring binades (the reciprocal square
// root depends on the parity of the exponent), plus special values. Prints one hash per instruction and writes the results as steps.
// gcc -O1 approx.c -o approx && ./approx OUTDIR
#include <cpuid.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#define N (1u << 24)
static uint32_t in[16] __attribute__((aligned(64))), out[16] __attribute__((aligned(64)));
#define OP(name, ins) static void name(void) { __asm__ volatile(ins : : "S"(in), "D"(out) : "memory", "xmm0", "xmm1"); }
OP(rcpps, "movaps (%%rsi), %%xmm1; rcpps %%xmm1, %%xmm0; movaps %%xmm0, (%%rdi)") OP(rsqrtps, "movaps (%%rsi), %%xmm1; rsqrtps %%xmm1, %%xmm0; movaps %%xmm0, (%%rdi)")
OP(rcpss, "movss (%%rsi), %%xmm1; rcpss %%xmm1, %%xmm0; movss %%xmm0, (%%rdi)") OP(rsqrtss, "movss (%%rsi), %%xmm1; rsqrtss %%xmm1, %%xmm0; movss %%xmm0, (%%rdi)")
OP(vrcpps, "vmovaps (%%rsi), %%ymm1; vrcpps %%ymm1, %%ymm0; vmovaps %%ymm0, (%%rdi); vzeroupper") OP(vrsqrtps, "vmovaps (%%rsi), %%ymm1; vrsqrtps %%ymm1, %%ymm0; vmovaps %%ymm0, (%%rdi); vzeroupper")
OP(vrcpss, "vmovss (%%rsi), %%xmm1; vrcpss %%xmm1, %%xmm1, %%xmm0; vmovss %%xmm0, (%%rdi)") OP(vrsqrtss, "vmovss (%%rsi), %%xmm1; vrsqrtss %%xmm1, %%xmm1, %%xmm0; vmovss %%xmm0, (%%rdi)")
OP(vrcp14ps, "vmovaps (%%rsi), %%zmm1; vrcp14ps %%zmm1, %%zmm0; vmovaps %%zmm0, (%%rdi); vzeroupper") OP(vrsqrt14ps, "vmovaps (%%rsi), %%zmm1; vrsqrt14ps %%zmm1, %%zmm0; vmovaps %%zmm0, (%%rdi); vzeroupper")
OP(sqrtps, "vmovaps (%%rsi), %%ymm1; vsqrtps %%ymm1, %%ymm0; vmovaps %%ymm0, (%%rdi); vzeroupper")
int main(int c, char **v) {
  unsigned a, b = 0, cx, d; __get_cpuid_count(7, 0, &a, &b, &cx, &d); int z = b >> 16 & 1;
  struct { const char *n; void (*f)(void); int w, z; } T[] = {{"rcpps", rcpps, 4, 0}, {"vrcpps", vrcpps, 8, 0}, {"rcpss", rcpss, 1, 0}, {"vrcpss", vrcpss, 1, 0}, {"rsqrtps", rsqrtps, 4, 0}, {"vrsqrtps", vrsqrtps, 8, 0}, {"rsqrtss", rsqrtss, 1, 0}, {"vrsqrtss", vrsqrtss, 1, 0}, {"vsqrtps", sqrtps, 8, 0}, {"vrcp14ps", vrcp14ps, 16, 1}, {"vrsqrt14ps", vrsqrt14ps, 16, 1}};
  static uint32_t tab[2][N]; // rcpps, rsqrtps
  static const uint32_t S[] = {0, 0x80000000, 1, 0x807fffff, 0x00800000, 0x7f7fffff, 0x7f800000, 0xff800000, 0x7fc00001, 0x7f800001, 0xbf800000, 0x7e800001, 0x7effffff, 0xfe800001, 0x00800001, 0x3f800001};
  for (unsigned t = 0; t < sizeof T / sizeof *T; t++) {
    if (T[t].z && !z) { printf("%s absent\n", T[t].n); continue; } uint64_t h = 0xcbf29ce484222325u; uint32_t last = 0, steps = 0; char p[300]; snprintf(p, 300, "%s/%s.steps", v[1], T[t].n); FILE *f = c > 1 ? fopen(p, "wb") : 0;
    for (uint32_t i = 0; i < N; i += T[t].w) { for (int j = 0; j < T[t].w; j++) in[j] = 0x3f800000 + i + j; T[t].f(); for (int j = 0; j < T[t].w; j++) { h = (h ^ out[j]) * 0x100000001b3u; if (T[t].f == rcpps) tab[0][i + j] = out[j]; if (T[t].f == rsqrtps) tab[1][i + j] = out[j]; if (!(i + j) || out[j] != last) { last = out[j]; uint32_t r[2] = {i + j, last}; if (f && T[t].f != sqrtps) fwrite(r, 8, 1, f); steps++; } } }
    uint64_t g = 0xcbf29ce484222325u; for (int i = 0; i < 16; i += T[t].w) { memcpy(in, S + i, 4 * T[t].w); T[t].f(); for (int j = 0; j < T[t].w; j++) g = (g ^ out[j]) * 0x100000001b3u; }
    printf("%s %016lx special %016lx steps %u\n", T[t].n, h, g, steps); if (f) fclose(f);
  }
  // Is the result for any other exponent the same one, scaled? step.c relies on it.
  uint64_t x = 88172645463325252u, bad[2] = {0}; for (int n = 0; n < 4000000; n++) {
    x ^= x << 13; x ^= x >> 7; x ^= x << 17; uint32_t a = (uint32_t)(x >> 9) & 0x7fffff | (uint32_t)(3 + (x >> 40) % 249) << 23; int e = (int)(a >> 23) - 127; for (int j = 0; j < 4; j++) in[j] = a;
    rcpps(); bad[0] += out[0] != tab[0][a & 0x7fffff] - ((uint32_t)e << 23); rsqrtps(); bad[1] += out[0] != tab[1][(uint32_t)(e & 1) << 23 | (a & 0x7fffff)] - ((uint32_t)(e >> 1) << 23);
  }
  printf("not a scaled copy, of 4000000 random inputs: rcpps %lu, rsqrtps %lu\n", bad[0], bad[1]);
}
