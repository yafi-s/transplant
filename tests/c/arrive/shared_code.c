// generated code in memory that is mapped twice, writable here and executable there, as .NET and OpenJDK can do
// flags: -O1
//> calls: 10, wrong: 0
#define _GNU_SOURCE
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>
extern char s[], e[]; __asm__(".text\n s: vpbroadcastd %edi, %zmm17\n vpaddd %zmm17, %zmm17, %zmm19\n vextracti32x4 $3, %zmm19, %xmm0\n vmovd %xmm0, %eax\n ret\n e:");
int main(void) { int fd = memfd_create("doublemapper", 0); if (ftruncate(fd, 4096)) return 9; char *w = mmap(0, 4096, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0), *x = mmap(0, 4096, PROT_READ | PROT_EXEC, MAP_SHARED, fd, 0); memcpy(w, s, e - s);
  int (*f)(int) = (int (*)(int))x, bad = 0, n = 0; for (int i = 0; i < 10; i++) { bad += f(i) != 2 * i; n++; } printf("calls: %d, wrong: %d\n", n, bad); return 0; }
