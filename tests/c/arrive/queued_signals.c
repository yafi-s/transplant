// signals with a value, many of them while the model is at work: each has to arrive with its value, and as what it was sent as
// flags: -O2
#include <signal.h>
#include <stdio.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>
static volatile int got, wrong; enum { N = 3000 };
static void h(int s, siginfo_t *i, void *u) { if (i->si_code != SI_QUEUE || i->si_value.sival_int != got) wrong++; got++; }
__attribute__((noinline)) static unsigned g(unsigned x) { unsigned u; __asm__ volatile("vpbroadcastd %1,%%zmm1\n vgf2p8mulb %%zmm1,%%zmm1,%%zmm2\n vmovd %%xmm2,%0" : "=r"(u) : "r"(x) : "xmm1", "xmm2"); return u; }
int main() { struct sigaction a = { .sa_sigaction = h, .sa_flags = SA_SIGINFO }; sigaction(SIGRTMIN, &a, 0); pid_t me = getpid(), p = fork();
    if (!p) { for (int i = 0; i < N; i++) { union sigval v = { i }; while (sigqueue(me, SIGRTMIN, v)) usleep(1000); if (i % 8 == 0) usleep(300); } _exit(0); }
    unsigned s = 0; for (time_t t = time(0); got < N && time(0) < t + 15;) for (int k = 0; k < 100; k++) s += g(k); waitpid(p, 0, 0); printf("%d signals, %d of them not as they were sent\n", got, wrong); }
