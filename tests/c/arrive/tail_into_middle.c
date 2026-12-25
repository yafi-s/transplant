// a function goes on in the middle of another one: our jump at the other one's entry must not cover the place
// flags: -O1
#include <stdio.h>
int blocks_avx2(int), far_avx2(int);
int main(void) { setvbuf(stdout, 0, _IONBF, 0); for (int i = 1; i <= 4; i++) printf("%d\n", blocks_avx2(i)); for (int i = 1; i <= 4; i++) printf("%d\n", far_avx2(i)); return 0; }
