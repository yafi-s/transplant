// generated code whose generator changes an instruction in the middle, as inline caches do, but not the entry
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
int main() {
    unsigned char c[] = { 0x89, 0xf8, 0x0f, 0x1f, 0x44, 0, 0, 0x62, 0xf1, 0x75, 0x48, 0xfe, 0xd1, /* mov %edi,%eax; nop; vpaddd %zmm1,%zmm1,%zmm2 */ 0x83, 0xc0, 0x01, 0xc3 }; // add $1,%eax; ret
    unsigned char *p = mmap(0, 4096, 7, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0); memcpy(p, c, sizeof c); int (*f)(int) = (void*)p; int r = 0;
    for (int i = 0; i < 20; i++) r = f(10); printf("%d\n", r); p[15] = 5; for (int i = 0; i < 20; i++) r = f(10); printf("%d\n", r); }
