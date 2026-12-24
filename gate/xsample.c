// Stop every thread of a process at random moments and look at the AVX-512 state it holds.
#define _GNU_SOURCE
#include <dirent.h>
#include <elf.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ptrace.h>
#include <sys/uio.h>
#include <sys/wait.h>
#include <unistd.h>
#include <cpuid.h>
static unsigned off(int c) { unsigned a, b, cx, d; __cpuid_count(13, c, a, b, cx, d); return b; }
static int nz(const uint8_t *p, int n) { while (n--) if (*p++) return 1; return 0; }
int main(int argc, char **argv) {
  int pid = atoi(argv[1]), n = atoi(argv[2]); unsigned ok = off(5), hz = off(6), h16 = off(7); long s = 0, inuse = 0, lk = 0, lh = 0, l16 = 0, any = 0; static uint8_t x[65536];
  for (int i = 0; i < n; i++) {
    char p[64]; snprintf(p, 64, "/proc/%d/task", pid); DIR *d = opendir(p); if (!d) break; struct dirent *e;
    while ((e = readdir(d))) { int t = atoi(e->d_name); if (!t || ptrace(PTRACE_SEIZE, t, 0, 0)) continue; int st; ptrace(PTRACE_INTERRUPT, t, 0, 0); waitpid(t, &st, __WALL);
      struct iovec io = {x, sizeof x}; if (!ptrace(PTRACE_GETREGSET, t, NT_X86_XSTATE, &io)) { uint64_t bv; memcpy(&bv, x + 512, 8); s++; inuse += !!(bv & 0xe0);
        int a = (bv & 0x20) && nz(x + ok, 64), b = (bv & 0x40) && nz(x + hz, 512), c = (bv & 0x80) && nz(x + h16, 1024); lk += a; lh += b; l16 += c; any += a || b || c; }
      ptrace(PTRACE_DETACH, t, 0, 0); }
    closedir(d); usleep(500 + rand() % 3000);
  }
  printf("{\"samples\":%ld,\"in_use\":%ld,\"nonzero_mask\":%ld,\"nonzero_zmm_hi256\":%ld,\"nonzero_zmm16_31\":%ld,\"nonzero_any\":%ld}\n", s, inuse, lk, lh, l16, any);
}
