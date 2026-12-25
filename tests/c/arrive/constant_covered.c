// generated code that loads a constant where a call returns, which is where our jump goes
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
int main() {
    unsigned char c[] = { 0x62, 0xf1, 0x75, 0x48, 0xfe, 0xd1, 0xe8, 14, 0, 0, 0, /* vpaddd %zmm1,%zmm1,%zmm2; call g */ 0xb8, 5, 0, 0, 0, /* mov $5,%eax */ 0x62, 0xf1, 0x75, 0x48, 0xfe, 0xd1, 0x01, 0xf8, 0xc3, /* vpaddd; add %edi,%eax; ret */ 0xc3 }; // g: ret
    unsigned char *p = mmap(0, 4096, 7, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0); memcpy(p, c, sizeof c); int (*f)(int) = (void*)p; int r = 0;
    for (int i = 0; i < 20; i++) r = f(10); printf("%d\n", r); }
