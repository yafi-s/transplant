// blocked signals do not end a wait, even those that a handler of ours would leave open. Being stopped and continued ends epoll_wait (signal(7))
// flags: -O2 -w
//> SIGUSR2 while blocked: epoll_wait returns 0 at its limit, arrived 1
//> SIGTRAP while blocked: epoll_wait returns 0 at its limit, arrived 1
//> SIGILL while blocked: epoll_wait returns 0 at its limit, arrived 1
//> stopped and continued: epoll_wait returns EINTR
//> continued without having been stopped: epoll_wait returns 0
#include "many.h"
#include <sys/epoll.h>
static int e; static volatile int r, er, got; static double d; static void t(int s) { got++; }
static void h(int s) { struct epoll_event v; double a = now(); errno = 0; r = epoll_wait(e, &v, 1, 300); er = errno; d = now() - a; }
int main(void) { good(0, 1); e = epoll_create1(0); struct sigaction a = { .sa_handler = t }; sigaction(SIGTRAP, &a, 0); sigaction(SIGILL, &a, 0); sigaction(SIGUSR2, &a, 0); a.sa_handler = h; sigfillset(&a.sa_mask); sigaction(SIGUSR1, &a, 0);
    int S[] = { SIGUSR2, SIGTRAP, SIGILL }; const char *name[] = { "SIGUSR2", "SIGTRAP", "SIGILL" }; for (int i = 0; i < 3; i++) { got = 0; int k = fork(); if (!k) { ms(100); kill(getppid(), S[i]); _exit(0); } raise(SIGUSR1); waitpid(k, 0, 0); printf("%s while blocked: epoll_wait returns %s %s, arrived %d\n", name[i], r == 0 ? "0" : r < 0 && er == EINTR ? "EINTR" : "?", d > .295 ? "at its limit" : "before its limit", got); fflush(stdout); }
    for (int i = 0; i < 2; i++) { int k = fork(); if (!k) { ms(100); if (!i) kill(getppid(), SIGSTOP); ms(200); kill(getppid(), SIGCONT); _exit(0); } struct epoll_event v; errno = 0; r = epoll_wait(e, &v, 1, 1500); er = errno; waitpid(k, 0, 0); printf("%s: epoll_wait returns %s\n", i ? "continued without having been stopped" : "stopped and continued", r == 0 ? "0" : r < 0 && er == EINTR ? "EINTR" : "?"); fflush(stdout); } return 0; }
