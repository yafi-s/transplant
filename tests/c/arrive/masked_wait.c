// epoll_pwait with a signal mask in a program with 64 threads: the handler runs once, during the wait, and the mask is right afterwards
// flags: -O2 -w
//> epoll_pwait -1, handler ran 1 times
//> epoll_pwait 0, handler ran 1 times
#include "work.h"
#include <pthread.h>
#include <sys/epoll.h>
static volatile int got; static void h(int s, siginfo_t *i, void *u) { got++; } static void *t(void *x) { for (;;) pause(); }
int main(void) { for (int i = 0; i < 10; i++) work(1, 10); on(SIGUSR1, h, 0); sigset_t s, o; sigemptyset(&s); sigaddset(&s, SIGUSR1); pthread_sigmask(SIG_BLOCK, &s, &o); int e = epoll_create1(0); pthread_t p; for (int i = 0; i < 63; i++) pthread_create(&p, 0, t, 0); usleep(50000);
    pid_t me = getpid(), c = fork(); if (!c) { usleep(100000); kill(me, SIGUSR1); _exit(0); } struct epoll_event x; for (int i = 0; i < 2; i++) { int r = epoll_pwait(e, &x, 1, 500, &o); printf("epoll_pwait %d, handler ran %d times\n", r, got); } fflush(stdout); _exit(0); }
