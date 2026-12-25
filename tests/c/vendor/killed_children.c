// children that are killed while the supervisor is still putting its thousands of breakpoints into them
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>
__attribute__((noinline)) void f(void) { __asm__ volatile(".rept 20000\n rsqrtps %%xmm0,%%xmm0\n .endr" ::: "xmm0"); }
int main(int c, char **v) { if (c > 1) { f(); for (;;) pause(); }
    for (int i = 0; i < 40; i++) { pid_t p = fork(); if (!p) { execl(v[0], v[0], "child", (char *)0); _exit(1); } usleep(1000 * (i % 20)); kill(p, SIGKILL); waitpid(p, 0, 0); } puts("done"); }
