// like exact_signals, for a loop that is reached on two ways after which the tool knows different things about a register
// flags: -O1
//> way 0: outside the program 0, registers changed 0, enough signals inside: yes
//> way 1: outside the program 0, registers changed 0, enough signals inside: yes
#define _GNU_SOURCE
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <sys/time.h>
#include <time.h>
#include <ucontext.h>
extern char __executable_start, etext, f_loop, f_end; static volatile long inside, outside, changed; void f(void *in, void *out, long way, long times), g(void *in, void *out, long way, long times);
static void h(int s, siginfo_t *i, void *u) { mcontext_t *m = &((ucontext_t *)u)->uc_mcontext; char *ip = (char *)m->gregs[REG_RIP]; if (ip >= &f_loop && ip < &f_end) inside++; else if (ip >= &__executable_start && ip < &etext || !m->gregs[REG_R11]) return; else outside++; changed += m->gregs[REG_RAX] != 0x1234567 || m->fpregs->_xmm[14].element[0] != 0x77777777; }
uint32_t in[16] __attribute__((aligned(64))), out[16] __attribute__((aligned(64)));
asm(".text\n.globl f\n.type f,@function\nf: .cfi_startproc\n mov $0x1234567,%eax\n vmovdqu64 (%rdi),%zmm1\n vpxor %xmm0,%xmm0,%xmm0\n vmovdqu64 (%rdi),%zmm2\n test %rdx,%rdx\n jz 1f\n vpaddd %zmm2,%zmm1,%zmm1\n1:\n.globl f_loop\nf_loop:\n"
    "2: vpmulld %zmm1,%zmm2,%zmm3\n vpaddd %zmm3,%zmm0,%zmm0\n vprold $7,%zmm0,%zmm0\n vpconflictd %zmm0,%zmm3\n vpaddd %zmm3,%zmm0,%zmm0\n dec %rcx\n jnz 2b\n.globl f_end\nf_end: vextracti64x4 $1,%zmm0,%ymm1\n vpaddd %ymm1,%ymm0,%ymm0\n vmovdqu %ymm0,(%rsi)\n vzeroupper\n ret\n .cfi_endproc\n.size f,.-f\n"
    ".type g,@function\ng: .cfi_startproc\n mov $0x77777777,%eax\n vmovd %eax,%xmm14\n vpbroadcastd %xmm14,%xmm14\n mov $1,%r11d\n call f\n xor %r11d,%r11d\n ret\n .cfi_endproc\n.size g,.-g\n");
int main(void) { struct sigaction a = { 0 }; a.sa_sigaction = h; a.sa_flags = SA_SIGINFO | SA_RESTART; sigaction(SIGALRM, &a, 0); for (int i = 0; i < 16; i++) in[i] = i * 77 + 1;
    for (int way = 0; way < 2; way++) { inside = outside = changed = 0; g(in, out, way, 10); struct itimerval t = { { 0, 2000 }, { 0, 2000 } }, z = { 0 }; setitimer(ITIMER_REAL, &t, 0); for (time_t e = time(0) + 4; inside + outside < 200 && time(0) < e;) g(in, out, way, 20000); setitimer(ITIMER_REAL, &z, 0);
        printf("way %d: outside the program %ld, registers changed %ld, enough signals inside: %s\n", way, outside, changed, inside >= 50 ? "yes" : "no"); } return 0; }
