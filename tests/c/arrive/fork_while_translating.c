// one thread uses new functions while another forks: every child has to find translations that belong to its memory
// flags: -O2 -w
//> 0 of 60 children wrong
#include "many.h"
static void *b(void *_) { for (int i = 0; i < N; i++) if (!good(i, i)) puts("thread wrong"); return 0; }
int main(void) { good(0, 1); pthread_t t; int bad = 0, sig = 0, n; pthread_create(&t, 0, b, 0);
    for (n = 0; n < 60; n++) { pid_t p = fork(); if (!p) { int w = 0; for (int i = 0; i < N; i++) w += !good(i, 5); _exit(w != 0); } int s; waitpid(p, &s, 0); if (WIFSIGNALED(s)) sig = WTERMSIG(s); bad += s != 0; }
    pthread_join(t, 0); printf("%d of %d children wrong", bad, n); if (sig) printf(", signal %d", sig); puts(""); return 0; }
