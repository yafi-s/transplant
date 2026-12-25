// Call MKL's generic square root kernel, the one it uses on AMD, on any CPU. kernel LIBTORCH_CPU ADDRESS
#define _GNU_SOURCE
#include <dlfcn.h>
#include <link.h>
#include <math.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static uintptr_t base; static const char *lib;
static int find(struct dl_phdr_info *i, size_t s, void *d) { if (strstr(i->dlpi_name, "libtorch_cpu.so")) base = i->dlpi_addr; return 0; }
int main(int c, char **v) {
  lib = v[1]; if (!dlopen(lib, RTLD_NOW | RTLD_GLOBAL)) { puts(dlerror()); return 1; } dl_iterate_phdr(find, 0); uintptr_t k = base + strtoull(v[2], 0, 16); int n = 20000; static float a[20000], r[20000]; uint64_t x = 88172645463325252u;
  for (int i = 0; i < n; i++) { x ^= x << 13; x ^= x >> 7; x ^= x << 17; a[i] = ldexpf(1 + (float)(x >> 41) / 8388608, (int)(x % 40) - 30); }
  raise(10); ((void (*)(int, const float *, float *))k)(n, a, r); raise(10); uint64_t h = 0xcbf29ce484222325u; int wrong = 0; for (int i = 0; i < n; i++) { uint32_t u; memcpy(&u, r + i, 4); h = (h ^ u) * 0x100000001b3u; wrong += r[i] != sqrtf(a[i]); }
  printf("kernel hash %016lx, %d of %d not correctly rounded\n", h, wrong, n);
}
