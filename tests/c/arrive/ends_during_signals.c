// the first thread computes and gets signals from a timer, and another one ends the program with a status, which has to arrive
// flags: -O2 -w
//> 120 of 120 ended with 3
#include "work.h"
#include <pthread.h>
static volatile unsigned long sink; static void h(int s, siginfo_t *i, void *u) { sink++; } static void *t(void *x) { usleep(20000 + (long)x); _exit(3); }
int main(void) { int n = 0; for (long k = 0; k < 120; k++) { pid_t c = fork(); if (!c) { on(SIGALRM, h, 0); sigset_t s; sigemptyset(&s); sigaddset(&s, SIGALRM); pthread_sigmask(SIG_BLOCK, &s, 0); pthread_t p; pthread_create(&p, 0, t, (void *)(k * 37 % 1000)); pthread_sigmask(SIG_UNBLOCK, &s, 0); every(500); for (;;) sink += work(1, 1000); }
    int s = -1; waitpid(c, &s, 0); n += WIFEXITED(s) && WEXITSTATUS(s) == 3; } printf("%d of 120 ended with 3\n", n); return 0; }
