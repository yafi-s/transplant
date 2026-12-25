// waits with a time limit that ignored signals or our own work interrupt again and again: they end, not too early, and with the result of a wait that has run out
// flags: -O2 -w
//> epoll_wait: returns 0, ends, never early
//> semtimedop: returns EAGAIN, ends, never early
//> sigtimedwait: returns EAGAIN, ends, never early
//> recv with a limit: returns EAGAIN, ends, never early
//> recv in another thread: returns EAGAIN, ends, never early
//> epoll_wait, new functions meanwhile: returns 0, ends, never early
//> a signal with a handler ends it: returns EINTR, handled 1
#include "many.h"
#include <sys/epoll.h>
#include <sys/sem.h>
#include <sys/socket.h>
#include <sys/time.h>
#define L 60 // ms
static int e, sem, sk[2]; static volatile int stop, hits; static void h(int s) { hits++; }
static int w_epoll(void) { struct epoll_event v; return epoll_wait(e, &v, 1, L); }
static int w_sem(void) { struct sembuf b = { 0, -1, 0 }; struct timespec t = { 0, L * 1000000 }; return semtimedop(sem, &b, 1, &t); }
static int w_sig(void) { sigset_t s; sigemptyset(&s); sigaddset(&s, SIGUSR2); struct timespec t = { 0, L * 1000000 }; return sigtimedwait(&s, 0, &t); }
static int w_recv(void) { char c; return recv(sk[0], &c, 1, 0); }
static void *fresh(void *p) { for (int n = 0; !stop && n < N; n++) { good(n, 1); ms(10); } return 0; }
// Twelve waits, one after the other: one that is over must not shorten the next. The disturbance comes every 20 ms for longer than any of them may take.
static void test(const char *name, int (*f)(void), int functions) { int r = 9, er = 0, early = 0; double most = 0; pthread_t t; int kid = 0; stop = 0; if (functions) pthread_create(&t, 0, fresh, 0); else { kid = fork(); if (!kid) { prctl(PR_SET_PDEATHSIG, SIGKILL); for (;;) { ms(20); kill(getppid(), SIGWINCH); } } }
    for (int i = 0; i < 12; i++) { double a = now(); errno = 0; r = f(); er = errno; double d = now() - a; early += d < L * 1e-3 - 1e-3; if (d > most) most = d; if (r > 0 || r < 0 && er != EAGAIN) break; } stop = 1; if (functions) pthread_join(t, 0); else { kill(kid, SIGKILL); waitpid(kid, 0, 0); }
    char x[99]; sprintf(x, "takes %.0f ms", most * 1e3); printf("%s: returns %s, %s, %s\n", name, r == 0 ? "0" : er == EAGAIN ? "EAGAIN" : er == EINTR ? "EINTR" : "?", most > 1.5 ? x : "ends", early ? "TOO EARLY" : "never early"); fflush(stdout); }
static void *second(void *p) { test("recv in another thread", w_recv, 0); return 0; }
int main(void) { sigset_t s; sigemptyset(&s); sigaddset(&s, SIGUSR2); sigprocmask(SIG_BLOCK, &s, 0); good(0, 1); e = epoll_create1(0); sem = semget(IPC_PRIVATE, 1, 0600); socketpair(AF_UNIX, SOCK_STREAM, 0, sk); struct timeval tv = { 0, L * 1000 }; setsockopt(sk[0], SOL_SOCKET, SO_RCVTIMEO, &tv, sizeof tv);
    test("epoll_wait", w_epoll, 0); test("semtimedop", w_sem, 0); test("sigtimedwait", w_sig, 0); test("recv with a limit", w_recv, 0); /* the signals are to interrupt that one */ pthread_t t; pthread_create(&t, 0, second, 0); sigemptyset(&s); sigaddset(&s, SIGWINCH); sigprocmask(SIG_BLOCK, &s, 0); pthread_join(t, 0); sigprocmask(SIG_UNBLOCK, &s, 0);
    test("epoll_wait, new functions meanwhile", w_epoll, 1); semctl(sem, 0, IPC_RMID);
    struct sigaction a = { .sa_handler = h }; sigaction(SIGUSR1, &a, 0); int k = fork(); if (!k) { for (int i = 0; i < 5; i++) { ms(20); kill(getppid(), SIGWINCH); } kill(getppid(), SIGUSR1); _exit(0); } struct epoll_event v; errno = 0; int r = epoll_wait(e, &v, 1, 20000); int er = errno; printf("a signal with a handler ends it: returns %s, handled %d\n", r < 0 && er == EINTR ? "EINTR" : "something else", hits); waitpid(k, 0, 0); return 0; }
