// a thread that is not the first one calls execve: the new program has to be translated like any other, not interpreted
// flags: -O1
//> wrong: 0, fast: yes
#include <pthread.h>
#include <stdio.h>
#include <time.h>
#include <unistd.h>
#include "fresh.h"
static char **V; static void *th(void *p) { char *a[] = { V[0], "go", 0 }; execv(V[0], a); return p; }
int main(int c, char **v) { V = v; if (c < 2) { pthread_t t; pthread_create(&t, 0, th, 0); for (;;) pause(); }
  struct timespec a, b; clock_gettime(CLOCK_MONOTONIC, &a); long bad = 0; for (int i = 0; i < 20000; i++) bad += fresh[i % 5](i) != WANT(i % 5, i); clock_gettime(CLOCK_MONOTONIC, &b);
  double ms = (b.tv_sec - a.tv_sec) * 1e3 + (b.tv_nsec - a.tv_nsec) / 1e6; printf("wrong: %ld, fast: ", bad); if (ms < 1000) puts("yes"); else printf("no, %.0f ms for 20000 calls\n", ms); return 0; }
