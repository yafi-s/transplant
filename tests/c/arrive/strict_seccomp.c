// a worker that has allowed itself nothing but read, write and exit, and then computes: the tool must not make other system calls in its name
// flags: -O2 -w
//> computed
//> worker status 0
//> computed
//> worker status 0
#include "many.h"
#include <linux/seccomp.h>
static void one(int warm) { int p = fork(); if (!p) { if (warm) good(3, 1); prctl(PR_SET_SECCOMP, SECCOMP_MODE_STRICT); int r = good(5, 4); write(1, r ? "computed\n" : "wrong\n", r ? 9 : 6); syscall(SYS_exit, 0); } int s; waitpid(p, &s, 0); printf("worker status %x\n", s); fflush(stdout); }
int main(void) { one(0); one(1); return 0; }
