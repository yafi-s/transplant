// a thread calls execve while the first thread, whose number it takes over, is being served: what was meant for that one must not reach the new program
// flags: -O2 -w
//> fixed addresses: 24 of 24 new programs right
//> random addresses: 24 of 24 new programs right
#include "many.h"
#include <sys/personality.h>
static int us; static char *me;
static void *w(void *_) { double t = now(); while (now() < t + us * 1e-6); execl(me, me, "new", (char *)0); return 0; }
static void some(const char *what) { int ok = 0; for (int k = 0; k < 24; k++) { us = rand() % 15000; int p = fork(); if (!p) { alarm(60); pthread_t t; pthread_create(&t, 0, w, 0); for (int i = 0; i < N; i++) good(i, 5); for (;;) pause(); } int s = -1; waitpid(p, &s, 0); ok += s == 0; }
    printf("%s addresses: %d of 24 new programs right\n", what, ok); fflush(stdout); }
int main(int c, char **v) { me = v[0]; if (c > 1 && !strcmp(v[1], "new")) { int r = 0; for (int i = 0; i < 20; i++) r |= !good(i, 9); return r; } srand(getpid());
    if (c == 1) { personality(ADDR_NO_RANDOMIZE); some("fixed"); personality(0); execl(me, me, "random", (char *)0); } some("random"); return 0; }
