// a handler changes xmm1 in the context of the interrupted program: that goes into xmm1, and the rest of zmm1 stays what it was
// flags: -O2 -w
//> undisturbed: 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2
//> set at a page fault: 2000 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2
//> set at a division by zero: 2000 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2
#include "work.h"
#include <sys/mman.h>
static int *page; static void h(int s, siginfo_t *i, void *u) { mcontext_t *m = &((ucontext_t *)u)->uc_mcontext; mprotect(page, 4096, 3); m->fpregs->_xmm[1].element[0] = 1000; if (s == SIGFPE) m->gregs[REG_RCX] = 1; }
__attribute__((noinline)) static int f(int *p, int by, int *out) { int d = 7; __asm__ volatile("vpternlogd $255,%%zmm1,%%zmm1,%%zmm1\n vpsrld $31,%%zmm1,%%zmm1\n mov (%1),%%eax\n xor %%edx,%%edx\n mov $50,%%eax\n idivl %2\n vpaddd %%zmm1,%%zmm1,%%zmm2\n vmovdqu32 %%zmm2,(%3)\n vzeroupper" : "+r"(d) : "r"(p), "c"(by), "r"(out) : "rax", "rdx", "xmm1", "xmm2", "memory", "cc"); return d; }
static void show(const char *n, int *o) { printf("%s:", n); for (int i = 0; i < 16; i++) printf(" %d", o[i]); puts(""); }
int main(void) { int o[16], x = 1; page = mmap(0, 4096, 3, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0); for (int i = 0; i < 10; i++) f(&x, 1, o); show("undisturbed", o); on(SIGSEGV, h, 0); on(SIGFPE, h, 0); mprotect(page, 4096, 0); f(page, 1, o); show("set at a page fault", o); f(&x, 0, o); show("set at a division by zero", o); return 0; }
