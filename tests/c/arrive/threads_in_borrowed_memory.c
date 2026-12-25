// a process with the memory of another one has threads of its own, and one of them calls execve: the program it starts runs, and the other process goes on, right
// flags: -O2 -w
//> 15 of 15 new programs right, 15 of 15 others right
#include "many.h"
static char st[1 << 18], t1[1 << 16], t2[1 << 16]; static int us; static char *me; static volatile int wrong;
static int w1(void *_) { for (int i = 0; i < N; i += 3) wrong |= !good(i, 5); for (;;) syscall(SYS_pause); }
static int w2(void *_) { double t = now(); while (now() < t + us * 1e-6) wrong |= !good(rand() % N, 5); execl(me, me, "x", "y", (char *)0); return 0; }
#define TH (CLONE_VM | CLONE_FS | CLONE_FILES | CLONE_SIGHAND | CLONE_THREAD | CLONE_SYSVSEM)
static int kid(void *_) { clone(w1, t1 + sizeof t1 - 64, TH, 0); clone(w2, t2 + sizeof t2 - 64, TH, 0); for (int i = 1; i < N; i += 3) wrong |= !good(i, 5); for (;;) syscall(SYS_pause); }
int main(int c, char **v) { if (c > 2) { int w = 0; for (int i = 0; i < 20; i++) w |= !good(i, 9); return w; } me = v[0]; srand(getpid()); int fine = 0, right = 0; for (int n = 0; n < 15; n++) { us = rand() % 20000; int p = fork(); if (p) { int s = -1; waitpid(p, &s, 0); if (WIFEXITED(s)) { fine += !(WEXITSTATUS(s) & 1); right += !(WEXITSTATUS(s) & 2); } continue; }
        alarm(60); int k = clone(kid, st + sizeof st - 64, CLONE_VM | SIGCHLD, 0); for (int r = 0; r < 4; r++) for (int i = 2; i < N; i += r ? 1 : 3) wrong |= !good(i, 5); int s = -1; waitpid(k, &s, 0); for (int i = 0; i < N; i++) wrong |= !good(i, 7); _exit((s != 0) | (wrong ? 2 : 0)); }
    printf("%d of 15 new programs right, %d of 15 others right\n", fine, right); return 0; }
