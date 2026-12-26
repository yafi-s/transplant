// a program that is linked statically to a fixed address grows its heap by itself, by 800 MB: nothing of ours is in the way
// flags: -O2 -w -static -no-pie
//> 25 of 25 steps, right
#include "many.h"
int main(void) { int w = 0, n = 0; for (int i = 0; i < 20; i++) w |= !good(i, 1); for (int i = 0; i < 25; i++) { char *p = sbrk(32 << 20); if (p == (char *)-1) break; p[0] = 1; p[(32 << 20) - 1] = 1; n++; w |= !good(20 + i, 1); } printf("%d of 25 steps, %s\n", n, w ? "WRONG" : "right"); return 0; }
