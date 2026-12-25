// a handler that blocks everything takes back what the program had set for SIGILL: that stays as the handler has left it
// flags: -O2 -w
//> SIGILL is default
//> ended by signal 4
//> SIGILL is ignored
//> alive, handler ran 0 times
//> ended with 0
#include "many.h"
static volatile int ill; static void i(int s) { ill++; } static void (*to)(int); static void h(int s) { signal(SIGILL, to); }
int main(int c, char **v) { if (c < 2) { for (int k = 0; k < 2; k++) { int s = again(v, k ? "ignore" : "default"); printf("ended %s %d\n", WIFSIGNALED(s) ? "by signal" : "with", WIFSIGNALED(s) ? WTERMSIG(s) : WEXITSTATUS(s)); } return 0; }
    to = v[1][0] == 'i' ? SIG_IGN : SIG_DFL; signal(SIGILL, i); struct sigaction a = { .sa_handler = h }; sigfillset(&a.sa_mask); sigaction(SIGUSR1, &a, 0); raise(SIGUSR1); struct sigaction q; sigaction(SIGILL, 0, &q); printf("SIGILL is %s\n", q.sa_handler == i ? "still handled" : q.sa_handler == SIG_DFL ? "default" : q.sa_handler == SIG_IGN ? "ignored" : "something else"); fflush(stdout); raise(SIGILL); printf("alive, handler ran %d times\n", ill); return 0; }
