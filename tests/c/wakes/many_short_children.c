// After the wake it uses 256 functions and then starts 300 children, one after the other, as a server does that forks for every request. What is kept for the next wake must not grow with their number
#include "../arrive/many.h"
int main(void) { while (access("go", F_OK)) usleep(50000); int right = 0, w = 0; for (int i = 0; i < N; i++) w |= !good(i, 5); for (int k = 0; k < 300; k++) { int p = fork(); if (!p) _exit(!good(k & 255, k)); int s = -1; waitpid(p, &s, 0); right += s == 0; }
    FILE *o = fopen("out", "w"); fprintf(o, w ? "wrong\n" : "%d of 300 children right\n", right); fclose(o); return 0; }
