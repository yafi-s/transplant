// two user threads on one kernel thread, switched by a timer: the handler of one goes on with the other, so handlers do not return in order
// flags: -O2 -w
//> wrong: 0, enough switches: yes
#include "work.h"
static ucontext_t c[2], m; static volatile int cur, swaps, stop; static unsigned want[2]; static volatile int bad; static double end;
static void h(int s, siginfo_t *i, void *u) { int old = cur; cur = 1 - old; swaps++; swapcontext(&c[old], &c[cur]); }
static void run(int k) { while (swaps < 100 && now() < end) bad += work(k + 1, 5000) != want[k]; every(0); stop = 1; setcontext(&m); }
int main(void) { for (int k = 0; k < 2; k++) want[k] = work(k + 1, 5000); static char st[2][1 << 18]; for (int k = 0; k < 2; k++) { getcontext(&c[k]); c[k].uc_stack.ss_sp = st[k]; c[k].uc_stack.ss_size = sizeof st[k]; makecontext(&c[k], (void (*)())run, 1, k); }
    on(SIGALRM, h, 0); end = now() + 6; getcontext(&m); if (!stop) { every(3000); setcontext(&c[0]); } printf("wrong: %d, enough switches: %s\n", bad, swaps >= 50 ? "yes" : "no"); return 0; }
