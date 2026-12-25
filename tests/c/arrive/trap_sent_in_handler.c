// SIGTRAP is sent while a handler runs that blocks it: it has to arrive when that one returns
// flags: -O2 -w
//> 20 of 20 arrived
//> 20 of 20 arrived
#include "many.h"
static volatile int got; static void t(int s) { got++; } static void h(int s) { raise(SIGTRAP); }
static void one(void) { got = 0; for (int i = 0; i < 20; i++) raise(SIGUSR1); printf("%d of 20 arrived\n", got); fflush(stdout); }
int main(void) { struct sigaction a = { .sa_handler = t }; sigaction(SIGTRAP, &a, 0); a.sa_handler = h; sigfillset(&a.sa_mask); sigaction(SIGUSR1, &a, 0); one(); good(0, 1); one(); return 0; }
