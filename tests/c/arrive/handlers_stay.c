// handlers for SIGTRAP and SIGILL have to stay in place while another handler runs with these signals blocked
// flags: -O2 -w
//> start: SIGTRAP handler there, SIGILL handler there
//> after a handler that blocks everything: SIGTRAP handler there, SIGILL handler there
#include "work.h"
static void ht(int s, siginfo_t *i, void *u) { } static void hi(int s, siginfo_t *i, void *u) { } static void ha(int s, siginfo_t *i, void *u) { }
static void show(const char *w) { struct sigaction a; sigaction(SIGTRAP, 0, &a); int x = a.sa_sigaction == ht; sigaction(SIGILL, 0, &a); printf("%s: SIGTRAP handler %s, SIGILL handler %s\n", w, x ? "there" : "gone", a.sa_sigaction == hi ? "there" : "gone"); fflush(stdout); }
int main(void) { on(SIGTRAP, ht, 0); on(SIGILL, hi, 0); struct sigaction a = { .sa_sigaction = ha, .sa_flags = SA_SIGINFO }; sigfillset(&a.sa_mask); sigaction(SIGUSR1, &a, 0); show("start"); raise(SIGUSR1); show("after a handler that blocks everything"); return 0; }
