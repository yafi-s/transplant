// a signal that is let through only while a thread waits in epoll_pwait has to end the wait, also if it arrives while another thread is being served
// flags: -O2 -w
//> waits that went on after the handler: 0, 0 wrong
#include "many.h"
#include <sys/epoll.h>
static volatile int flag, stop, lost, *rounds, wtid; static void h(int s) { flag = 1; }
static void *wt(void *_) { wtid = syscall(SYS_gettid); sigset_t b, e; sigemptyset(&e); sigemptyset(&b); sigaddset(&b, SIGUSR1); pthread_sigmask(SIG_BLOCK, &b, 0); int ep = epoll_create1(0); struct epoll_event ev; while (!stop) { flag = 0; __atomic_add_fetch(rounds, 1, __ATOMIC_SEQ_CST); while (!flag) { int r = epoll_pwait(ep, &ev, 1, 300, &e); if (r == 0 && flag) lost++; } } return 0; }
int main(void) { rounds = mmap(0, 4096, 3, MAP_SHARED | MAP_ANONYMOUS, -1, 0); signal(SIGUSR1, h); pthread_t w; pthread_create(&w, 0, wt, 0); while (!wtid); int me = getpid(), k = fork(); if (!k) { int last = 0; for (;;) { while (*rounds == last) if (getppid() != me) _exit(0); last = *rounds; double e = now() + last * 7919 % 600 * 1e-6; while (now() < e); if (syscall(SYS_tgkill, me, wtid, SIGUSR1)) _exit(0); } }
    good(0, 1); ms(20); int wrong = 0; for (int i = 1; i < N; i++) wrong += !good(i, 5); ms(50); stop = 1; pthread_join(w, 0); kill(k, 9); printf("waits that went on after the handler: %d, %d wrong\n", lost, wrong); return 0; }
