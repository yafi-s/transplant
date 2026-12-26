// four threads wait (epoll_wait, semop, sigwaitinfo, recv with a limit) while children of the process end and another thread is served: nothing ends their waits
// flags: -O2 -w
//> 0 0 0 0 waits interrupted
#include "many.h"
#include <sys/epoll.h>
#include <sys/sem.h>
#include <sys/socket.h>
#include <sys/time.h>
static volatile int hits, done; static int c[4], q; static __thread volatile int here; static void h(int s) { here++; }
static void *fresh(void *p) { for (int n = 0; n < N; n++) { if (!good(n, 1)) printf("wrong\n"); usleep(500); } done = 1; return 0; }
static void *w(void *p) { long k = (long)p; int e = epoll_create1(0), sk[2]; socketpair(AF_UNIX, SOCK_STREAM, 0, sk); struct timeval tv = { 100, 0 }; setsockopt(sk[0], SOL_SOCKET, SO_RCVTIMEO, &tv, sizeof tv); sigset_t s; sigemptyset(&s); sigaddset(&s, SIGUSR2);
    for (;;) { int r; char b; struct epoll_event v; struct sembuf o = { 0, -1, 0 }; int before = here; r = k == 0 ? epoll_wait(e, &v, 1, -1) : k == 1 ? semop(q, &o, 1) : k == 2 ? sigwaitinfo(&s, 0) : recv(sk[0], &b, 1, 0); if (r < 0 && errno == EINTR) c[k] += here == before; /* no handler has run in this thread */ else pause(); /* the semaphore is gone at the end */ } return 0; }
int main(int a, char **v) { sigset_t s; sigemptyset(&s); sigaddset(&s, SIGUSR2); sigprocmask(SIG_BLOCK, &s, 0); if (a > 1) signal(SIGUSR1, h); q = semget(IPC_PRIVATE, 1, 0600); pthread_t t[5]; for (long i = 0; i < 4; i++) pthread_create(t + i, 0, w, (void *)i); ms(20); pthread_create(t + 4, 0, fresh, 0); int me = getpid(), n = 0;
    if (a > 1) { int k = fork(); if (!k) { while (getppid() == me) { kill(me, SIGUSR1); usleep(700); } _exit(0); } while (!done) usleep(1000); kill(k, 9); waitpid(k, 0, 0); } else while (!done) { int k = fork(); if (!k) _exit(0); waitpid(k, 0, 0); n++; }
    printf("%d %d %d %d waits interrupted\n", c[0], c[1], c[2], c[3]); semctl(q, 0, IPC_RMID); fflush(stdout); _exit(0); }
