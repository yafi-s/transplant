// a handler runs on the smallest alternate stack this CPU allows, with data of the program right below it: that must not change
// flags: -O2 -w
//> 0 bytes below the stack changed, handler ran inside it
//> 0 bytes below the stack changed, handler ran inside it
#include "many.h"
#include <sys/auxv.h>
#ifndef AT_MINSIGSTKSZ
#define AT_MINSIGSTKSZ 51
#endif
static __attribute__((aligned(64))) unsigned char room[4096 + 65536]; static volatile long depth; static void n(int s) { } static void h(int s) { char c; depth = (unsigned char *)&c - (room + 4096); }
static void one(void) { memset(room, 0x5a, 4096); depth = -1; raise(SIGUSR1); int bad = 0; for (int i = 0; i < 4096; i++) bad += room[i] != 0x5a; printf("%d bytes below the stack changed, handler ran %s it\n", bad, depth > 0 ? "inside" : "outside"); fflush(stdout); }
int main(void) { size_t need = getauxval(AT_MINSIGSTKSZ); stack_t t = { .ss_sp = room + 4096, .ss_size = need > 2048 ? need + 256 : 2048 }; if (sigaltstack(&t, 0)) perror("sigaltstack"); signal(SIGILL, n); signal(SIGTRAP, n); struct sigaction a = { .sa_handler = h, .sa_flags = SA_ONSTACK }; sigfillset(&a.sa_mask); sigaction(SIGUSR1, &a, 0); one(); good(0, 1); one(); return 0; }
