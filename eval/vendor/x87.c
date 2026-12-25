// Other instructions whose result may depend on the vendor. One hash per instruction over many inputs; same inputs everywhere.
//   value  the documented result        undefined  what the manuals leave open: flags, or registers called undefined
// gcc -O1 -masm=intel -mno-red-zone x87.c -o x87 -lm && ./x87
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
static uint64_t s; static uint64_t rnd(void) { s ^= s << 13; s ^= s >> 7; s ^= s << 17; return s * 0x2545F4914F6CDD1Du; }
uint64_t F0;
static uint64_t hash(uint64_t h, const void *p, int n) { const uint8_t *b = p; while (n--) h = (h ^ *b++) * 0x100000001b3u; return h; }
// x87: inputs with random sign and 64-bit significand, exponent from lo to hi
static long double in(int lo, int hi, int sign) { uint64_t m = rnd() | 1ull << 63; int e = lo + (int)(rnd() >> 33) % (hi - lo + 1); long double v = ldexpl((long double)m, e - 63); return sign && rnd() >> 63 ? -v : v; }
#define N 3000000
static FILE *out; // the first 20000 results of every x87 instruction, 10 bytes each, for counting how many differ and by how much
#define KEEP(x) if (out && i < 20000) fwrite(&x, 10, 1, out);
#define F1(name, lo, hi, sign, code) { s = 88172645463325252u; uint64_t h = 0xcbf29ce484222325u; for (int i = 0; i < N; i++) { long double a = in(lo, hi, sign), r = 0, q = 0; __asm__ volatile(code : "+m"(r), "+m"(q) : "m"(a) : "st", "st(1)", "st(2)", "cc"); h = hash(h, &r, 10); h = hash(h, &q, 10); KEEP(r) } printf("value %-22s %016lx\n", name, h); }
#define F2(name, lo, hi, sx, lo2, hi2, code) { s = 88172645463325252u; uint64_t h = 0xcbf29ce484222325u; for (int i = 0; i < N; i++) { long double a = in(lo, hi, sx), b = in(lo2, hi2, 1), r = 0; __asm__ volatile(code : "+m"(r) : "m"(a), "m"(b) : "st", "st(1)", "st(2)", "cc"); h = hash(h, &r, 10); KEEP(r) } printf("value %-22s %016lx\n", name, h); }
// Integer: rax and rcx random (also small and zero), rdx = 0. The flags before are random too, so "left unchanged" and "cleared" differ.
#define G(name, undef, und_reg, code) { s = 88172645463325252u; uint64_t h = 0xcbf29ce484222325u, u = h; for (int i = 0; i < 400000; i++) { uint64_t a = rnd(), c = rnd(), d = 0, f; F0 = 0x202 | rnd() & 0x8d5; int k = i % 4; if (k == 1) a &= 0xff; if (k == 2) c &= 63; if (k == 3) { a >>= rnd() & 63; c >>= rnd() & 63; } \
  __asm__ volatile("push qword ptr F0[rip]; popfq\n" code "\n pushfq; pop rsi" : "+a"(a), "+c"(c), "+d"(d), "=S"(f) : : "cc", "memory", "r8"); uint64_t df = f & 0x8d5 & ~(uint64_t)(undef), uf = f & (undef); if (und_reg) { u = hash(u, &a, 8); } else h = hash(h, &a, 8); h = hash(h, &d, 8); h = hash(h, &df, 8); u = hash(u, &uf, 8); } printf("value %-22s %016lx   undefined %016lx\n", name, h, u); }
int main(int c, char **v) {
  if (c > 1) out = fopen(v[1], "wb");
  F1("fsqrt (control)", -60, 60, 0, "fld tbyte ptr %2; fsqrt; fstp tbyte ptr %0") F1("fsin small", -30, 1, 1, "fld tbyte ptr %2; fsin; fstp tbyte ptr %0") F1("fsin large", 2, 62, 1, "fld tbyte ptr %2; fsin; fstp tbyte ptr %0")
  F1("fcos small", -30, 1, 1, "fld tbyte ptr %2; fcos; fstp tbyte ptr %0") F1("fcos large", 2, 62, 1, "fld tbyte ptr %2; fcos; fstp tbyte ptr %0") F1("fsincos small", -30, 1, 1, "fld tbyte ptr %2; fsincos; fstp tbyte ptr %0; fstp tbyte ptr %1") F1("fsincos large", 2, 62, 1, "fld tbyte ptr %2; fsincos; fstp tbyte ptr %0; fstp tbyte ptr %1")
  F1("fptan small", -30, 1, 1, "fld tbyte ptr %2; fptan; fstp tbyte ptr %1; fstp tbyte ptr %0") F1("fptan large", 2, 62, 1, "fld tbyte ptr %2; fptan; fstp tbyte ptr %1; fstp tbyte ptr %0") F1("f2xm1", -40, -1, 1, "fld tbyte ptr %2; f2xm1; fstp tbyte ptr %0")
  F2("fpatan", -30, 30, 1, -30, 30, "fld tbyte ptr %2; fld tbyte ptr %1; fpatan; fstp tbyte ptr %0") F2("fyl2x", -60, 60, 0, -10, 10, "fld tbyte ptr %2; fld tbyte ptr %1; fyl2x; fstp tbyte ptr %0") F2("fyl2x near 1", -30, -3, 1, -10, 10, "fld tbyte ptr %2; fld tbyte ptr %1; fld1; faddp; fyl2x; fstp tbyte ptr %0")
  F2("fyl2xp1", -40, -3, 1, -10, 10, "fld tbyte ptr %2; fld tbyte ptr %1; fyl2xp1; fstp tbyte ptr %0") F2("fprem", -20, 40, 1, -20, 20, "fld tbyte ptr %2; fld tbyte ptr %1; 1: fprem; fnstsw ax; test ah, 4; jnz 1b; fstp tbyte ptr %0; fstp st(0)") F2("fprem1", -20, 40, 1, -20, 20, "fld tbyte ptr %2; fld tbyte ptr %1; 1: fprem1; fnstsw ax; test ah, 4; jnz 1b; fstp tbyte ptr %0; fstp st(0)")
  G("add (control)", 0, 0, "add rax, rcx") G("and", 0x10, 0, "and rax, rcx") G("imul", 0xd4, 0, "imul rax, rcx") G("mul", 0xd4, 0, "mul rcx") G("div", 0x8d5, 0, "or rcx, 1; push qword ptr F0[rip]; popfq; div rcx")
  G("bsf", 0x895, 0, "or rcx, 0x100000; push qword ptr F0[rip]; popfq; bsf rax, rcx") G("bsr", 0x895, 0, "or rcx, 1; push qword ptr F0[rip]; popfq; bsr rax, rcx") G("bsf of zero", 0x895, 1, "xor ecx, ecx; push qword ptr F0[rip]; popfq; bsf rax, rcx") G("bsf of zero, 32 bit", 0x895, 1, "xor ecx, ecx; push qword ptr F0[rip]; popfq; bsf eax, ecx")
  G("shl", 0x810, 0, "shl rax, cl") G("shr", 0x810, 0, "shr rax, cl") G("sar", 0x810, 0, "sar rax, cl") G("rol", 0x800, 0, "rol rax, cl") G("ror", 0x800, 0, "ror rax, cl") G("rcl", 0x800, 0, "rcl rax, cl") G("rcr", 0x800, 0, "rcr rax, cl") G("shld", 0x810, 0, "mov r8, 0x123456789abcdef; shld rax, r8, cl") G("shrd", 0x810, 0, "mov r8, 0x123456789abcdef; shrd rax, r8, cl")
  G("shl 8 bit", 0x811, 0, "shl al, cl") G("shld 16 bit", 0x8d5, 1, "mov r8, 0x123456789abcdef; shld ax, r8w, cl") G("bt", 0x894, 0, "bt rax, rcx") G("tzcnt", 0x894, 0, "tzcnt rax, rcx") G("lzcnt", 0x894, 0, "lzcnt rax, rcx") G("bextr", 0x94, 0, "bextr rax, rax, rcx") G("bzhi", 0x14, 0, "bzhi rax, rax, rcx") G("blsr", 0x14, 0, "blsr rax, rcx") G("andn", 0x14, 0, "andn rax, rax, rcx") G("bswap 16 bit", 0, 1, ".byte 0x66, 0x0f, 0xc8")
}
