// waits to be frozen, and does something once the file `go` exists.   usage: asleep jit|model|lib|zombie|idle-main|idle-second RESULT
#define _GNU_SOURCE
#include <dlfcn.h>
#include <linux/futex.h>
#include <pthread.h>
#include <sys/syscall.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/wait.h>
#include <unistd.h>
__attribute__((noinline)) static unsigned g(unsigned x) { unsigned u; __asm__ volatile("vpbroadcastd %1,%%zmm1\n vgf2p8mulb %%zmm1,%%zmm1,%%zmm2\n vmovd %%xmm2,%0" : "=r"(u) : "r"(x) : "xmm1", "xmm2"); return u; }
static void await(const char *f) { while (access(f, F_OK)) usleep(10000); }
// Two threads are frozen inside `busy`, one spinning and one in a function it has called. A third sleeps until both are through, and only then calls
// `busy` for the first time, when that has been translated and our jump stands at its beginning.
static volatile int going, through;
static void wait_here(void) { await("go"); going = 1; }
__attribute__((noinline)) static int busy(int x, int calls) { if (calls) wait_here(); while (!going) ; int r; __asm__ volatile("vpbroadcastd %1,%%zmm1\n vpaddd %%zmm1,%%zmm1,%%zmm2\n vmovd %%xmm2,%0" : "=r"(r) : "r"(x) : "xmm1", "xmm2"); return r; }
static void *awake(void *p) { long n = (long)p, bad = 0; for (int i = 0; i < 50; i++) bad += busy(i, n && !i) != 2 * i; __atomic_add_fetch(&through, 1, __ATOMIC_SEQ_CST); syscall(SYS_futex, &through, FUTEX_WAKE, 9, 0, 0, 0); return (void *)bad; }
static void *idle(void *p) { for (int n; (n = through) < 2;) syscall(SYS_futex, &through, FUTEX_WAIT, n, 0, 0, 0); long bad = 0; for (int i = 0; i < 50; i++) bad += busy(i, 0) != 2 * i; return (void *)bad; }
static int threads(int second, const char *out) { pthread_t t[3]; void *b; long bad = 0; for (long i = 0; i < 2; i++) pthread_create(&t[i], 0, awake, (void *)i); if (second) pthread_create(&t[2], 0, idle, 0); else bad += (long)idle(0);
    for (int i = 0; i < 2 + second; i++) { pthread_join(t[i], &b); bad += (long)b; } FILE *o = fopen(out, "w"); fprintf(o, "wrong: %ld\n", bad); return fclose(o); }
int main(int c, char **v) {
    if (!strncmp(v[1], "idle-", 5)) return threads(!strcmp(v[1], "idle-second"), v[2]);
    unsigned char code[] = { 0xf3, 0x0f, 0x52, 0xc0, 0xc3 }; float (*f)(float) = 0; // rsqrtss %xmm0,%xmm0; ret
    if (!strcmp(v[1], "jit")) { f = mmap(0, 4096, 7, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0); memcpy((void *)f, code, 5); }
    if (!strcmp(v[1], "lib")) { await("load"); f = dlsym(dlopen("./libr.so", RTLD_NOW), "r"); fclose(fopen("loaded", "w")); }
    if (!strcmp(v[1], "zombie")) { pid_t p = fork(); if (!p) _exit(3); usleep(100000); fclose(fopen("loaded", "w")); await("go"); int st = -1; waitpid(p, &st, 0); FILE *o = fopen(v[2], "w"); fprintf(o, "the child ended with %d\n", WEXITSTATUS(st)); return fclose(o); } // dead, and nobody has asked for it yet
    await("go"); FILE *o = fopen(v[2], "w"); for (int i = 0; i < 40; i++) { unsigned u; if (f) { float x = f(1.5f + i * 0.001f); memcpy(&u, &x, 4); } else u = g(i * 77); fprintf(o, "%d %08x\n", i, u); } fclose(o); }
