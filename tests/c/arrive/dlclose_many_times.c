// a library is loaded and unloaded again 800 times, as programs with plug-ins do: what the tool knows about it goes each time, and does not pile up
// flags: -O2 -w
//> 800 of 800 right, the tool has not grown by more than 40 MB
#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
static long line(int p, const char *k) { char b[256]; sprintf(b, "/proc/%d/status", p); FILE *f = fopen(b, "r"); long v = 0; while (f && fgets(b, sizeof b, f)) if (!strncmp(b, k, strlen(k))) v = atol(b + strlen(k)); if (f) fclose(f); return v; }
int main(void) { int tool = line(getpid(), "TracerPid:"), right = 0; long before = 0; for (int k = 0; k < 800; k++) { void *l = dlopen(k & 1 ? "./liba.so" : "./libb.so", RTLD_NOW); int (*f)(int) = dlsym(l, "longer"); int r = 0; for (int i = 0; i < 3; i++) r = f(1); right += r == 1 + 400 * (k & 1 ? 3 : 7); dlclose(l); if (k == 100 && tool) before = line(tool, "VmRSS:"); }
    long now = tool ? line(tool, "VmRSS:") : 0; char x[60]; sprintf(x, "grown by %ld MB", (now - before) / 1024); printf("%d of 800 right, the tool has %s\n", right, now - before <= 40960 ? "not grown by more than 40 MB" : x); return 0; }
