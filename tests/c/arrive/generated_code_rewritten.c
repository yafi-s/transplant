// a generated function with calls, loops and branches; while it runs, the functions it calls rewrite instructions in it, ahead, behind and beside the call
//> ac12c2d389d27980 120
//> deab3bf7523e2620 280
//> 6850dcd72d991191 525
//> e0e83aa51954ad65 548
//> 3ec9ef9cfb603a5e 732
//> 6f02c04acf9217ee 772
//> 205e1c4dd92a659b 1052
//> cc473df7cc5f5b54 1117
//> f821da2e725772af 1277
//> 52abb4efb31119a2 1397
//> c7e3eb92b7971d0f 1621
//> 3a247ea2f3dc9ac6 1885
#include <immintrin.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
enum { PLACES = 256 };
static uint8_t *code, *p, *place[PLACES]; static int places, rounds; static uint32_t seed = 12345; static uint64_t sum;
static uint32_t rnd(void) { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; return seed; }
static const uint8_t kinds[5] = { 0xfe, 0xfa, 0xef, 0xeb, 0xdb }; // vpaddd, vpsubd, vpxord, vpord, vpandd
static void put(int n, const uint8_t *b) { memcpy(p, b, n); p += n; }
#define PUT(...) do { const uint8_t b[] = { __VA_ARGS__ }; put(sizeof b, b); } while (0)
static void put32(uint32_t v) { memcpy(p, &v, 4); p += 4; }
// zmm0 = zmm0 op zmm1 or zmm0 op zmm2; the byte with the operation is noted
static void vector(void) { int r = rnd() % 2; PUT(0x62, 0xf1, 0x7d, 0x48); if (places < PLACES) place[places++] = p; PUT(kinds[rnd() % 5], 0xc0 | (1 + r)); }
static void some(void) { for (int n = 1 + rnd() % 9; n--;) vector(); }
static void helper(void) { // called from the generated code
    rounds++; if (rnd() % 3 == 0) for (int n = 1 + rnd() % 3; n--;) *(volatile uint8_t *)place[rnd() % places] = kinds[rnd() % 5];
}
static void call(void) { // vector registers do not survive a call
    PUT(0x62, 0xf1, 0x7c, 0x48, 0x11, 0x06);                       // vmovups [rsi], zmm0
    PUT(0x56, 0x48, 0x83, 0xec, 0x08, 0x48, 0xb8); uint64_t f = (uint64_t)helper; memcpy(p, &f, 8); p += 8; PUT(0xff, 0xd0, 0x48, 0x83, 0xc4, 0x08, 0x5e); // push rsi; sub rsp, 8; mov rax, helper; call rax; add rsp, 8; pop rsi
    PUT(0x62, 0xf1, 0x7c, 0x48, 0x10, 0x06, 0x62, 0xf1, 0x7c, 0x48, 0x10, 0x4e, 0x01, 0x62, 0xf1, 0x7c, 0x48, 0x10, 0x56, 0x02); // vmovups zmm0, [rsi]; zmm1, [rsi + 64]; zmm2, [rsi + 128]
}
static void branch(void) { // if (ebx >> n & 1) one side else the other, one of them with a call
    PUT(0x0f, 0xba, 0xe3, rnd() % 5, 0x0f, 0x83); uint8_t *a = p; put32(0); some(); if (rnd() % 2) call(); some(); PUT(0xe9); uint8_t *b = p; put32(0); // bt ebx, n; jnc ...
    int32_t d = p - a - 4; memcpy(a, &d, 4); some(); if (rnd() % 3 == 0) call(); d = p - b - 4; memcpy(b, &d, 4);
}
typedef void (*Fn)(int, void *);
static Fn make(int parts) {
    p = code; places = 0; PUT(0x53, 0x89, 0xfb); // push rbx; mov ebx, edi
    PUT(0x62, 0xf1, 0x7c, 0x48, 0x10, 0x06, 0x62, 0xf1, 0x7c, 0x48, 0x10, 0x4e, 0x01, 0x62, 0xf1, 0x7c, 0x48, 0x10, 0x56, 0x02);
    for (int i = 0; i < parts; i++) switch (rnd() % 4) { case 0: some(); break; case 1: call(); break; case 2: branch(); break; default: {
        // a loop of three rounds
        PUT(0x55, 0x48, 0x83, 0xec, 0x08, 0xbd); put32(3); uint8_t *top = p; some(); if (rnd() % 2) call(); some(); PUT(0xff, 0xcd, 0x0f, 0x85); int32_t d = top - p - 4; put32(d); PUT(0x48, 0x83, 0xc4, 0x08, 0x5d); } } // push rbp; sub rsp, 8; mov ebp, 3; ...; dec ebp; jnz top; add rsp, 8; pop rbp
    PUT(0x62, 0xf1, 0x7c, 0x48, 0x11, 0x06, 0xc5, 0xf8, 0x77, 0x5b, 0xc3); // vmovups [rsi], zmm0; vzeroupper; pop rbx; ret
    return (Fn)code;
}
int main() {
    code = mmap(0, 1 << 20, PROT_READ | PROT_WRITE | PROT_EXEC, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0); static uint32_t v[48] __attribute__((aligned(64)));
    for (int f = 0; f < 12; f++) { Fn g = make(2 + rnd() % 8); code = (uint8_t *)(((uintptr_t)p + 4095) & ~4095ul); if (!places) continue;
        for (int i = 0; i < 48; i++) v[i] = rnd(); for (int n = 0; n < 40; n++) { g(rnd(), v); for (int i = 0; i < 16; i++) sum = sum * 31 + v[i]; v[rnd() % 48] += rnd(); } printf("%016lx %d\n", sum, rounds); fflush(stdout); }
}
