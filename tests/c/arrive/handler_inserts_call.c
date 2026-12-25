// what the Go runtime does to stop a goroutine: the handler makes the interrupted place look like a call of another function. That one lets others
// run, for as long as they like, and returns to where the program was interrupted, which may be any instruction
// flags: -O2 -w
//> 42 100
//> 42
#include "work.h"
#include <sys/mman.h>
asm(".globl f\n.type f,@function\nf: .cfi_startproc\n nop\n.globl f1\nf1: mov (%rdi),%eax\n nop\n nop\n vpbroadcastd %eax,%zmm16\n vpaddd %zmm16,%zmm16,%zmm17\n vmovdqa32 %zmm17,%zmm1\n vmovd %xmm1,%eax\n vzeroupper\n ret\n .cfi_endproc\n.size f,.-f\n"
    ".type away,@function\naway: pushfq\n push %rax\n push %rcx\n push %rdx\n push %rsi\n push %rdi\n push %r8\n push %r9\n push %r10\n push %r11\n push %rbp\n mov %rsp,%rbp\n and $-16,%rsp\n call others\n mov %rbp,%rsp\n pop %rbp\n pop %r11\n pop %r10\n pop %r9\n pop %r8\n pop %rdi\n pop %rsi\n pop %rdx\n pop %rcx\n pop %rax\n popfq\n ret\n.size away,.-away\n");
int f(int *); extern char away[]; static int *page, sum;
static void h(int s, siginfo_t *i, void *u) { static int n; if (++n > 2) { printf("a fault at f%+ld that should not be\n", (long)((ucontext_t *)u)->uc_mcontext.gregs[REG_RIP] - (long)f); fflush(stdout); _exit(1); } mprotect(page, 4096, 3); greg_t *g = ((ucontext_t *)u)->uc_mcontext.gregs; long *sp = (long *)g[REG_RSP]; *--sp = g[REG_RIP]; g[REG_RSP] = (long)sp; g[REG_RIP] = (long)away; }
void others(void) { int x = 5; for (int i = 0; i < 10; i++) sum += f(&x); }
int main(void) { page = mmap(0, 4096, 3, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0); *page = 21; mprotect(page, 4096, PROT_NONE); on(SIGSEGV, h, 0); int r = f(page); printf("%d %d\n", r, sum); fflush(stdout); printf("%d\n", f(page)); return 0; }
