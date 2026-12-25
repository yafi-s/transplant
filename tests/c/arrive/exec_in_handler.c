// a handler replaces the program by itself, as servers do on SIGHUP; the new one has handlers too, and nothing of the old one may reach its memory
// flags: -O2 -w
//> second program: 100 signals, 0 wrong, 0 words of its fresh memory are not zero
#include "work.h"
#include <sys/mman.h>
static volatile int got; static char **V; static void h(int s, siginfo_t *i, void *u) { char *a[] = { V[0], "2", 0 }; execv(V[0], a); } static void g(int s, siginfo_t *i, void *u) { got++; if (s == SIGUSR2) raise(SIGUSR1); work(3, 10); }
int main(int n, char **v) { V = v; unsigned long *big = 0; enum { B = 64 << 20 }; if (n > 1) big = mmap(0, B, 3, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0); unsigned a = work(1, 1000); for (int i = 0; i < 20; i++) work(1, 1000); if (!big) { on(SIGUSR2, h, 0); raise(SIGUSR2); return 7; }
    sigset_t e; sigemptyset(&e); sigprocmask(SIG_SETMASK, &e, 0); on(SIGUSR1, g, 0); on(SIGUSR2, g, 0); int bad = 0; for (int i = 0; i < 50; i++) { raise(SIGUSR2); bad += work(1, 1000) != a; } long dirty = 0; for (long i = 0; i < B / 8; i++) dirty += big[i] != 0;
    printf("second program: %d signals, %d wrong, %ld words of its fresh memory are not zero\n", got, bad, dirty); return 0; }
