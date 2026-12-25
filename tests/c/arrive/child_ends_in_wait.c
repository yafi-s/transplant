// a child ends while its parent waits in epoll_wait: SIGCHLD is ignored, so the wait goes on until its time is up
// flags: -O2 -w
//> epoll_wait: 0 after its time
#include "many.h"
#include <sys/epoll.h>
int main(void) { int e = epoll_create1(0); if (!fork()) { ms(100); _exit(0); } struct epoll_event v; double a = now(); int r = epoll_wait(e, &v, 1, 400); int er = errno; double t = now() - a; printf("epoll_wait: %d %s\n", r, r < 0 ? strerror(er) : t > 0.39 ? "after its time" : "too early"); return 0; }
