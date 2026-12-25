// a thread waits in epoll_wait while another one is stopped for a translation: the wait must not end early with EINTR
// flags: -O1
//> epoll_wait: 0 Success
#include <errno.h>
#include <pthread.h>
#include <stdio.h>
#include <string.h>
#include <sys/epoll.h>
#include <unistd.h>
#include "fresh.h"
static void *th(void *p) { usleep(300000); fresh[0](1); return p; }
int main(void) { pthread_t t; pthread_create(&t, 0, th, 0); int e = epoll_create1(0); struct epoll_event v; errno = 0; int r = epoll_wait(e, &v, 1, 1000); printf("epoll_wait: %d %s\n", r, strerror(errno)); return 0; }
