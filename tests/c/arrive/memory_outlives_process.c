// a process that shares the memory of the one that has made it, and goes on when that one has ended
// flags: -O2 -w
//> kid done, 0 wrong
#include "many.h"
static char st[1 << 18]; static int out[2]; static int kid(void *_) { ms(200); int w = 0; for (int i = 0; i < N; i++) w += !good(i, 5); char b[40]; int n = sprintf(b, "kid done, %d wrong\n", w); write(out[1], b, n); syscall(SYS_exit, 0); return 0; }
int main(void) { pipe(out); int p = fork(); if (!p) { good(0, 1); clone(kid, st + sizeof st - 64, CLONE_VM, 0); syscall(SYS_exit_group, 0); } close(out[1]); char b[99]; int n = read(out[0], b, 99); if (n > 0) printf("%.*s", n, b); else puts("nothing from the kid"); return 0; }
