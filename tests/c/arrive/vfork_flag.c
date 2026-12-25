// a child that its parent waits for, as after vfork, but with a memory of its own
// flags: -O2 -w
//> child 0, x is 1, parent right
//> child 0, x is 1, parent right
#include "many.h"
static int x = 1; static void one(void) { int p = syscall(SYS_clone, CLONE_VFORK | SIGCHLD, 0, 0, 0, 0); if (!p) { x = 2; int w = 0; unsigned a[16] = { 0 }; for (int i = 0; i < N; i++) w += !good(i, 5);
    __asm__ volatile("vpternlogd $255,%%zmm5,%%zmm5,%%zmm5\n vmovdqu32 %%zmm5,%0" : "=m"(a) :: "xmm5"); w += a[15] != ~0u; _exit(w != 0); } int s; waitpid(p, &s, 0); printf("child %x, x is %d, parent %s\n", s, x, good(7, 7) && good(9, 1) ? "right" : "wrong"); }
int main(int c, char **v) { if (c < 2) { again(v, "cold"); again(v, "warm"); return 0; } if (v[1][0] == 'w') good(0, 1); one(); return 0; }
