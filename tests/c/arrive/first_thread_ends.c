// the first thread of a process ends while others go on: they still have to be served, whether there are translations already or not
// flags: -O2 -w
//> worker done, 0 wrong
//> worker done, 0 wrong
#include "many.h"
static void *b(void *_) { ms(200); int w = 0; for (int i = 0; i < N; i++) w += !good(i, 5); printf("worker done, %d wrong\n", w); fflush(stdout); _exit(0); }
int main(int c, char **v) { if (c < 2) { for (int k = 0; k < 2; k++) if (again(v, k ? "warm" : "cold")) puts("it did not end well"); return 0; } if (v[1][0] == 'w') good(0, 1); pthread_t t; pthread_create(&t, 0, b, 0); pthread_exit(0); }
