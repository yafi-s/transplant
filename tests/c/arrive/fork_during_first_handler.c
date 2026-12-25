// the first handler of a process runs in one thread while another one forks; in the child, handlers with AVX-512 interrupt a loop with AVX-512
// flags: -O2 -w
//> 0 of 30 children wrong, enough signals: yes
#include "work.h"
#include <pthread.h>
static volatile int go, n; static void h(int s, siginfo_t *i, void *u) { n++; work(77, 20); } static void *b(void *_) { while (!go); raise(SIGUSR1); return 0; } enum { L = 6000000 };
static int one(void) { unsigned want = work(3, L); on(SIGUSR1, h, 0); on(SIGALRM, h, 0); pthread_t t; pthread_create(&t, 0, b, 0); usleep(30000); go = 1; double e = now() + 200e-6; while (now() < e); int k = fork(); if (!k) { n = 0; every(2000); unsigned g = work(3, L); _exit(g != want ? 3 : n ? 0 : 4); } int s; waitpid(k, &s, 0); return s; }
int main(void) { int bad = 0, none = 0; for (int i = 0; i < 30; i++) { int p = fork(); if (!p) { int s = one(); _exit(s == 0 ? 0 : s == 4 << 8 ? 2 : 1); } int s; waitpid(p, &s, 0); if (s == 2 << 8) none++; else bad += s != 0; } printf("%d of 30 children wrong, enough signals: %s\n", bad, none < 15 ? "yes" : "no"); return 0; }
