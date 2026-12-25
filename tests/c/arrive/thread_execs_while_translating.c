// a thread that is not the first one replaces the program while another one uses new functions
// flags: -O2 -w
//> 40 of 40 went on as the other program
#include "many.h"
static volatile int go; static int us; static void *x(void *_) { go = 1; for (;;) for (int i = 0; i < N; i++) good(i, 1); } static void *t(void *_) { while (!go); usleep(us); execl("/bin/true", "true", (char *)0); _exit(9); }
int main(void) { int good_ones = 0; for (int k = 0; k < 40; k++) { int p = fork(); if (!p) { us = 300 * k; pthread_t a, b; pthread_create(&b, 0, t, 0); pthread_create(&a, 0, x, 0); for (;;) pause(); } int s = -1; waitpid(p, &s, 0); good_ones += s == 0; } printf("%d of 40 went on as the other program\n", good_ones); return 0; }
