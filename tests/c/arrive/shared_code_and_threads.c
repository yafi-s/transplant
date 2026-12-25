// code in memory that is shared and cannot be written here, in a program with threads: first as the very first code that is translated, then while
// another thread runs
// flags: -O2 -w
//> f(21) = 42
//> thread done
//> the other functions are right
//> f(21) = 42
//> the other thread runs
//> the other functions are right
#include "many.h"
static const unsigned char code[] = { 0x62, 0xf2, 0x7d, 0x48, 0x7c, 0xcf, /* vpbroadcastd %edi,%zmm1 */ 0x62, 0xf1, 0x75, 0x48, 0xfe, 0xd1, /* vpaddd %zmm1,%zmm1,%zmm2 */ 0xc5, 0xf9, 0x7e, 0xd0, /* vmovd %xmm2,%eax */ 0xc3 };
static volatile long ticks; static void *ticking(void *_) { for (;;) { ticks++; usleep(1000); } } static void *user(void *_) { for (int i = 0; i < 10; i++) if (!good(3, i)) puts("wrong"); return 0; }
int main(int c, char **v) { if (c < 2) { for (int k = 0; k < 2; k++) if (again(v, k ? "ticking" : "first")) puts("it did not end well"); return 0; } int tick = v[1][0] == 't'; pthread_t t; if (tick) pthread_create(&t, 0, ticking, 0);
    int fd = memfd_create("jit", 0); ftruncate(fd, 4096); unsigned char *w = mmap(0, 4096, 3, MAP_SHARED, fd, 0), *x = mmap(0, 4096, PROT_READ | PROT_EXEC, MAP_SHARED, fd, 0); memcpy(w, code, sizeof code); unsigned (*f)(unsigned) = (void *)x; if (tick) ms(50); printf("f(21) = %u\n", f(21)); fflush(stdout);
    if (tick) { long a = ticks; ms(300); printf("the other thread %s\n", ticks > a + 10 ? "runs" : "stands still"); } else { pthread_create(&t, 0, user, 0); pthread_join(t, 0); puts("thread done"); } printf("the other functions are %s\n", good(3, 4) ? "right" : "wrong"); fflush(stdout); _exit(0); }
