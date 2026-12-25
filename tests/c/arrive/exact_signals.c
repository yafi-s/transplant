// a timer interrupts a loop of AVX-512 instructions: the handler has to see the program's own address and registers, not those of the translation
// flags: -O1
//> outside the loop: 0
//> general registers changed: 0
//> xmm registers changed: 0
//> backtraces that do not reach main: 0
//> enough signals: yes
#define _GNU_SOURCE
#include <signal.h>
#include <stdio.h>
#include <sys/time.h>
#include <time.h>
#include <ucontext.h>
#include <unwind.h>
#ifndef LOOP
#define LOOP " vpaddb (%2), %%zmm17, %%zmm18%{%%k1%}\n vpcmpeqb %%zmm17, %%zmm18, %%k2\n vpermb %%zmm17, %%zmm18, %%zmm19\n vpcompressd %%zmm17, %%zmm18%{%%k1%}\n kortestq %%k2, %%k1\n"
#endif
extern char loop_a[], loop_b[]; static volatile int inside, seen, away, general, vector, lost; int main(void);
static const int R[8] = { REG_RAX, REG_RCX, REG_RDX, REG_RSI, REG_R8, REG_R9, REG_R10, REG_R11 };
static _Unwind_Reason_Code look(struct _Unwind_Context *c, void *p) { if (_Unwind_FindEnclosingFunction((void *)_Unwind_GetIP(c)) == (void *)main) { *(int *)p = 1; return _URC_END_OF_STACK; } return _URC_NO_REASON; }
static void on(int s, siginfo_t *i, void *v) { if (!inside) return; mcontext_t *m = &((ucontext_t *)v)->uc_mcontext; seen++; char *rip = (char *)m->gregs[REG_RIP]; away += rip < loop_a || rip > loop_b;
  int bad = 0; for (int k = 0; k < 8; k++) bad |= m->gregs[R[k]] != 0x7000 + k; bad |= m->gregs[REG_RDI] < 0 || m->gregs[REG_RDI] > 200; general += bad; bad = 0; for (int k = 0; k < 8; k++) for (int e = 0; e < 4; e++) bad |= m->fpregs->_xmm[k].element[e] != 0x7000 + k; vector += bad;
  int got = 0; _Unwind_Backtrace(look, &got); lost += !got; }
// `inside` is set by the instruction in front of loop_a and cleared by the one at loop_b
__attribute__((noinline, noclone)) static void spin(void) { static char buf[256] __attribute__((aligned(64))); register long r8 __asm__("r8") = 0x7004, r9 __asm__("r9") = 0x7005, r10 __asm__("r10") = 0x7006, r11 __asm__("r11") = 0x7007; long n = 200;
  __asm__ volatile("kmovd %%eax, %%k1\n vmovd %%eax, %%xmm0\n vmovd %%ecx, %%xmm1\n vmovd %%edx, %%xmm2\n vmovd %%esi, %%xmm3\n vmovd %%r8d, %%xmm4\n vmovd %%r9d, %%xmm5\n vmovd %%r10d, %%xmm6\n vmovd %%r11d, %%xmm7\n .irp n,0,1,2,3,4,5,6,7\n vpbroadcastd %%xmm\\n, %%xmm\\n\n .endr\n"
    " movl $1, %1\n .globl loop_a\n loop_a: 1:" LOOP " dec %0\n jnz 1b\n .globl loop_b\n loop_b: movl $0, %1" : "+D"(n), "+m"(inside) : "b"(buf), "a"(0x7000L), "c"(0x7001L), "d"(0x7002L), "S"(0x7003L), "r"(r8), "r"(r9), "r"(r10), "r"(r11) : "xmm0", "xmm1", "xmm2", "xmm3", "xmm4", "xmm5", "xmm6", "xmm7", "cc", "memory"); }
int main(void) { struct sigaction a = { 0 }; a.sa_sigaction = on; a.sa_flags = SA_SIGINFO; sigaction(SIGALRM, &a, 0); struct itimerval t = { { 0, 2000 }, { 0, 2000 } }; setitimer(ITIMER_REAL, &t, 0); for (time_t e = time(0) + 8; seen < 500 && time(0) < e;) for (int i = 0; i < 100; i++) spin();
  printf("outside the loop: %d\ngeneral registers changed: %d\nxmm registers changed: %d\nbacktraces that do not reach main: %d\nenough signals: %s\n", away, general, vector, lost, seen >= 100 ? "yes" : "no"); return 0; }
