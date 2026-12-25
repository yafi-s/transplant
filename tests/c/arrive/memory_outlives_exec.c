// two processes share their memory. The one that has made it becomes another program, or ends while the other one is at work: that one goes on
// flags: -O2 -w
//> exec, cold: kid done, 0 wrong
//> exec, warm: kid done, 0 wrong
//> end: 10 of 10 done, 0 wrong
#include "many.h"
static char st[1 << 18]; static int out[2], wait_first;
static int kid(void *_) { if (wait_first) ms(200); char w = 0; for (int i = 0; i < N; i++) w |= !good(i, 5); write(out[1], &w, 1); syscall(SYS_exit, 0); return 0; }
static int one(int warm, int exec) { pipe(out); wait_first = exec; int p = fork(); if (!p) { if (warm) good(0, 1); clone(kid, st + sizeof st - 64, CLONE_VM, 0); if (exec) execl("/bin/sleep", "sleep", "0.5", (char *)0); syscall(SYS_exit_group, 0); } close(out[1]); char b = 9; int n = read(out[0], &b, 1); close(out[0]); waitpid(p, 0, 0); return n == 1 ? b : -1; }
int main(void) { for (int warm = 0; warm < 2; warm++) { int r = one(warm, 1); printf("exec, %s: ", warm ? "warm" : "cold"); if (r < 0) puts("nothing from the kid"); else printf("kid done, %d wrong\n", r); fflush(stdout); }
    int done = 0, wrong = 0; for (int i = 0; i < 10; i++) { int r = one(1, 0); done += r >= 0; wrong += r > 0; } printf("end: %d of 10 done, %d wrong\n", done, wrong); return 0; }
