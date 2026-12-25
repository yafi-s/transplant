// Where XSAVE puts each part of the vector state on this CPU, in the standard format that the kernel uses for signal frames. gcc -O1 xsave.c -o xsave && ./xsave
#include <cpuid.h>
#include <stdio.h>
int main(void) {
  static const char *n[] = {"x87", "SSE", "AVX", "BNDREGS", "BNDCSR", "opmask", "ZMM_Hi256", "Hi16_ZMM", "PT", "PKRU", "PASID", "CET_U", "CET_S", "HDC", "UINTR", "LBR", "HWP", "TILECFG", "TILEDATA", "APX"}; unsigned a, b, c, d;
  __cpuid_count(13, 0, a, b, c, d); unsigned long m = a | (unsigned long)d << 32; printf("size enabled %u, supported %u, parts %lx\n", b, c, m);
  for (int i = 2; i < 20; i++) if (m >> i & 1) { __cpuid_count(13, i, a, b, c, d); printf("%-10s offset %5u size %5u\n", n[i], b, a); }
}
