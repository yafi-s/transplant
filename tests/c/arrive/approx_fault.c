// rcpps behind a one-byte instruction at a function's entry; its operand faults once the entry has been patched
#define _GNU_SOURCE
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
asm(".globl f\n.type f,@function\nf: .cfi_startproc\n push %rbx\n .cfi_adjust_cfa_offset 8\n rcpps (%rdi),%xmm0\n movups %xmm0,(%rsi)\n vpaddd %zmm1,%zmm1,%zmm2\n pop %rbx\n .cfi_adjust_cfa_offset -8\n ret\n .cfi_endproc\n.size f,.-f");
void f(float*, float*); float *p;
static void h(int s, siginfo_t *i, void *u) { mprotect(p, 4096, 3); }
int main() {
    p = mmap(0, 4096, 3, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0); for (int i = 0; i < 4; i++) p[i] = 1.1f + i; struct sigaction a = { .sa_sigaction = h, .sa_flags = SA_SIGINFO }; sigaction(SIGSEGV, &a, 0);
    unsigned r[8]; for (int i = 0; i < 20; i++) f(p, (float*)r); printf("before: %08x %08x\n", r[0], r[1]);
    mprotect(p, 4096, 0); f(p, (float*)r); printf("fault:  %08x %08x\n", r[0], r[1]); for (int i = 0; i < 20; i++) f(p, (float*)r); printf("after:  %08x %08x\n", r[0], r[1]); }
