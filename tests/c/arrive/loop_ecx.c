// a `loop` with an address-size prefix counts in ecx, not in rcx
// flags: -O1
#include <stdio.h>
unsigned long f_loopc(int); int f_loop(int);
int main(void) { setvbuf(stdout, 0, _IONBF, 0); unsigned long r = f_loopc(5); printf("rounds %lu, low half of rcx %x\n", r >> 32, (unsigned)r); printf("sum %d\n", f_loop(5)); return 0; }
