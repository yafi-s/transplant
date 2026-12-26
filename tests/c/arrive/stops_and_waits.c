// four threads wait while the process is stopped and continued 20 times: each wait ends with EINTR each time (signal(7)), and only then, whatever else goes on
// flags: -O2 -w
//> epoll_wait: 20 EINTR, 0 other
//> recv: 20 EINTR, 0 other
//> semtimedop: 20 EINTR, 0 other
//> sigtimedwait: 20 EINTR, 0 other
#include "many.h"
#include <sys/epoll.h>
#include <sys/sem.h>
#include <sys/socket.h>
#include <sys/time.h>
static volatile int stop; static int c[4], other[4], q; static void *fresh(void *p) { for (int n = 0; !stop && n < N; n++) { good(n, 1); ms(3); } return 0; }
static void *w(void *p) { long k = (long)p; int e = epoll_create1(0), sk[2]; socketpair(AF_UNIX, SOCK_STREAM, 0, sk); struct timeval tv = { 10, 0 }; setsockopt(sk[0], SOL_SOCKET, SO_RCVTIMEO, &tv, sizeof tv); sigset_t s; sigemptyset(&s); sigaddset(&s, SIGUSR2);
    while (!stop) { int r; char b; struct epoll_event v; struct sembuf o = { 0, -1, 0 }; struct timespec t = { 10, 0 }; r = k == 0 ? epoll_wait(e, &v, 1, 10000) : k == 1 ? recv(sk[0], &b, 1, 0) : k == 2 ? semtimedop(q, &o, 1, &t) : sigtimedwait(&s, 0, &t); if (r < 0 && errno == EINTR) c[k]++; else other[k]++; } return 0; }
int main(void) { sigset_t s; sigemptyset(&s); sigaddset(&s, SIGUSR2); sigprocmask(SIG_BLOCK, &s, 0); q = semget(IPC_PRIVATE, 1, 0600); pthread_t t[5]; for (long i = 0; i < 4; i++) pthread_create(t + i, 0, w, (void *)i); pthread_create(t + 4, 0, fresh, 0); ms(100); int me = getpid(), k = fork(); if (!k) { for (int i = 0; i < 20; i++) { kill(me, SIGSTOP); ms(20); kill(me, SIGCONT); ms(20); kill(me, SIGWINCH); ms(5); } _exit(0); } waitpid(k, 0, 0); ms(50);
    for (int i = 0; i < 4; i++) printf("%s: %d EINTR, %d other\n", (char *[]){ "epoll_wait", "recv", "semtimedop", "sigtimedwait" }[i], c[i], other[i]); semctl(q, 0, IPC_RMID); fflush(stdout); _exit(0); }
