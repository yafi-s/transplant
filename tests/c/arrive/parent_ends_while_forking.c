// a process ends in the middle of a fork that another of its threads is making: a child that has come into being must live on and end by itself
// flags: -O2 -w
//> all children have ended
#include "many.h"
static volatile int go; static int spin; static void *x(void *_) { while (!go); for (volatile int i = 0; i < spin; i++); _exit(0); }
int main(void) { prctl(PR_SET_CHILD_SUBREAPER, 1); for (int k = 0; k < 200; k++) { int p = fork(); if (!p) { spin = 1000 * (k % 100); pthread_t a; pthread_create(&a, 0, x, 0); ms(1); go = 1; if (!fork()) { ms(1); _exit(3); } for (;;) pause(); } alarm(5); int s; while (wait(&s) > 0); } puts("all children have ended"); return 0; }
