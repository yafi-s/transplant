// Five hundred small functions with AVX-512 instructions, each to be translated when it is called for the first time. fresh[k](a) is WANT(k, a).
#define G1(n) __attribute__((noinline)) static int g##n(int a) { int r; __asm__ volatile("vpbroadcastd %1, %%zmm17\n vpaddd %%zmm17, %%zmm17, %%zmm19\n vextracti32x4 $3, %%zmm19, %%xmm0\n vmovd %%xmm0, %0\n add $" #n ", %0" : "=r"(r) : "r"(a) : "xmm0", "cc"); return r; }
#define T10(M, p) M(p##0) M(p##1) M(p##2) M(p##3) M(p##4) M(p##5) M(p##6) M(p##7) M(p##8) M(p##9)
#define T100(M, p) T10(M, p##0) T10(M, p##1) T10(M, p##2) T10(M, p##3) T10(M, p##4) T10(M, p##5) T10(M, p##6) T10(M, p##7) T10(M, p##8) T10(M, p##9)
#define ALL(M) T100(M, 1) T100(M, 2) T100(M, 3) T100(M, 4) T100(M, 5)
ALL(G1)
#define P1(n) g##n,
static int (*const fresh[])(int) = { ALL(P1) };
#define NF 500
#define WANT(k, a) (2 * (a) + 100 + (k))
