// a library is loaded where another one was, and its code begins inside a jump that was written into the first; later it is run from the original
#define _GNU_SOURCE
#include <dlfcn.h>
#include <signal.h>
#include <stdio.h>
#include <sys/mman.h>
static int *p; static void h(int s, siginfo_t *i, void *u) { mprotect(p, 4096, 3); }
int main() {
    p = mmap(0, 4096, 3, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0); *p = 5; struct sigaction a = { .sa_sigaction = h, .sa_flags = SA_SIGINFO }; sigaction(SIGSEGV, &a, 0); const char *n[] = { "./libc1.so", "./libd1.so" };
    for (int k = 0; k < 2; k++) { void *l = dlopen(n[k], RTLD_NOW); int (*f)(int *) = dlsym(l, "f"); int r = 0; for (int i = 0; i < 20; i++) r = f(p); mprotect(p, 4096, 0); r += f(p); for (int i = 0; i < 20; i++) r += f(p); printf("%s at %lx: %d\n", n[k], (long)f & 4095, r); fflush(stdout); dlclose(l); } }
