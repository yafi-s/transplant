// waits to be frozen, and does something once the file `go` exists.   usage: asleep jit|model|lib|zombie RESULT
#include <dlfcn.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/wait.h>
#include <unistd.h>
__attribute__((noinline)) static unsigned g(unsigned x) { unsigned u; __asm__ volatile("vpbroadcastd %1,%%zmm1\n vgf2p8mulb %%zmm1,%%zmm1,%%zmm2\n vmovd %%xmm2,%0" : "=r"(u) : "r"(x) : "xmm1", "xmm2"); return u; }
static void await(const char *f) { while (access(f, F_OK)) usleep(10000); }
int main(int c, char **v) {
    unsigned char code[] = { 0xf3, 0x0f, 0x52, 0xc0, 0xc3 }; float (*f)(float) = 0; // rsqrtss %xmm0,%xmm0; ret
    if (!strcmp(v[1], "jit")) { f = mmap(0, 4096, 7, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0); memcpy((void *)f, code, 5); }
    if (!strcmp(v[1], "lib")) { await("load"); f = dlsym(dlopen("./libr.so", RTLD_NOW), "r"); fclose(fopen("loaded", "w")); }
    if (!strcmp(v[1], "zombie")) { pid_t p = fork(); if (!p) _exit(3); usleep(100000); fclose(fopen("loaded", "w")); await("go"); int st = -1; waitpid(p, &st, 0); FILE *o = fopen(v[2], "w"); fprintf(o, "the child ended with %d\n", WEXITSTATUS(st)); return fclose(o); } // dead, and nobody has asked for it yet
    await("go"); FILE *o = fopen(v[2], "w"); for (int i = 0; i < 40; i++) { unsigned u; if (f) { float x = f(1.5f + i * 0.001f); memcpy(&u, &x, 4); } else u = g(i * 77); fprintf(o, "%d %08x\n", i, u); } fclose(o); }
