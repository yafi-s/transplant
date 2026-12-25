// a signal handler sends the thread to an address that only a table in the program knows (as JITs, wasm runtimes and kernels' extables do)
#define _GNU_SOURCE
#include <signal.h>
#include <stdio.h>
#include <ucontext.h>
asm(".globl f\n.type f,@function\nf: .cfi_startproc\n sub $8,%rsp\n .cfi_adjust_cfa_offset 8\n vpaddd %zmm1,%zmm1,%zmm2\n call g\n mov (%rdi),%eax\n.globl fix\nfix: add $1,%eax\n vpaddd %zmm1,%zmm1,%zmm2\n add $8,%rsp\n .cfi_adjust_cfa_offset -8\n ret\n .cfi_endproc\n.size f,.-f\n.type g,@function\ng: ret\n");
int f(int*); extern char fix[]; static void h(int s, siginfo_t *i, void *u) { ucontext_t *c = u; c->uc_mcontext.gregs[REG_RIP] = (long)fix; c->uc_mcontext.gregs[REG_RAX] = 40; }
int main() { int x = 6, r; struct sigaction a = { .sa_sigaction = h, .sa_flags = SA_SIGINFO }; sigaction(SIGSEGV, &a, 0); for (int i = 0; i < 20; i++) r = f(&x); printf("%d\n", r); r = f(0); printf("%d\n", r); }
