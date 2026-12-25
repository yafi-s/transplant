// Constructed worst case: all 32 zmm registers and 7 masks hold live values across a long loop, so most snapshots fall inside it.
// With an argument, a VEX instruction inside the loop rewrites a register with the value it already has, which on real hardware
// clears the upper half although the lower half does not change.
#include <stdint.h>
#include <stdio.h>
#include <string.h>
static uint8_t z[32 * 64] __attribute__((aligned(64))); static uint64_t k[8];
#define L "0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31"
#define BODY(EXTRA) __asm__ volatile( \
  ".irp i," L "\n vmovdqu64 zmm\\i, [%0 + 64*\\i]\n .endr\n .irp i,1,2,3,4,5,6,7\n kmovq k\\i, [%1 + 8*\\i]\n .endr\n mov ecx, 3000000\n 1: dec ecx\n jnz 1b\n" EXTRA \
  "mov ecx, 2000\n 2: vpaddd zmm0{k1}, zmm1, zmm31\n vpxorq zmm31, zmm30, zmm0\n vprold zmm17, zmm17, 7\n vpermq zmm30{k2}, zmm17, 0x4e\n kaddq k1, k1, k3\n kshiftrq k2, k1, 3\n valignd zmm1, zmm0, zmm17, 5\n dec ecx\n jnz 2b\n" \
  ".irp i," L "\n vmovdqu64 [%0 + 64*\\i], zmm\\i\n .endr\n .irp i,1,2,3,4,5,6,7\n kmovq [%1 + 8*\\i], k\\i\n .endr\n" \
  :: "r"(z), "r"(k) : "memory", "ecx", "cc", "k1", "k2", "k3", "k4", "k5", "k6", "k7", "zmm0", "zmm1", "zmm2", "zmm3", "zmm4", "zmm5", "zmm6", "zmm7", "zmm8", "zmm9", "zmm10", "zmm11", "zmm12", "zmm13", "zmm14", "zmm15", "zmm16", "zmm17", "zmm18", "zmm19", "zmm20", "zmm21", "zmm22", "zmm23", "zmm24", "zmm25", "zmm26", "zmm27", "zmm28", "zmm29", "zmm30", "zmm31")
int main(int c, char **v) {
  uint64_t s = 88172645463325252u, h = 0; setvbuf(stdout, 0, _IOLBF, 0);
  for (long i = 0;; i++) {
    for (unsigned j = 0; j < sizeof z / 8; j++) { s ^= s << 13; s ^= s >> 7; s ^= s << 17; ((uint64_t *)z)[j] ^= s; } for (int j = 1; j < 8; j++) { s ^= s << 13; s ^= s >> 7; s ^= s << 17; k[j] ^= s; }
    if (c > 1) BODY("vmovdqa ymm5, ymm5\n vmovdqa ymm9, ymm9\n"); else BODY("");
    for (unsigned j = 0; j < sizeof z / 8; j++) h = (h ^ ((uint64_t *)z)[j]) * 0x100000001b3u; for (int j = 1; j < 8; j++) h = (h ^ k[j]) * 0x100000001b3u; printf("%ld %016lx\n", i, h);
  }
}
