// a thread that is not the first one calls execve: the new program has to be translated like any other, not interpreted
// flags: -O1
//> wrong: 0, fast: yes
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include <unistd.h>
#include "fresh.h"
static char **V, limit[30]; static void *th(void *p) { char *a[] = { V[0], limit, 0 }; execv(V[0], a); return p; }
static long bad;
static double best(void) { double t = 1e9; for (int k = 0; k < 3; k++) { struct timespec a, b; clock_gettime(CLOCK_MONOTONIC, &a); for (int i = 0; i < 20000; i++) bad += fresh[i % 5](i) != WANT(i % 5, i); clock_gettime(CLOCK_MONOTONIC, &b); double ms = (b.tv_sec - a.tv_sec) * 1e3 + (b.tv_nsec - a.tv_nsec) / 1e6; if (ms < t) t = ms; } return t; }
// The same loop, before and after: one trap for every call takes a hundred times as long.
int main(int c, char **v) { V = v; double ms = best(); if (c < 2) { sprintf(limit, "%f", ms * 10 + 5); pthread_t t; pthread_create(&t, 0, th, 0); for (;;) pause(); }
  printf("wrong: %ld, fast: ", bad); if (ms < atof(v[1])) puts("yes"); else printf("no, %.1f ms for 20000 calls, at most %s expected\n", ms, v[1]); return 0; }
