// Frozen in a function that `around` has called. On the stack of `around` lies a number that is an address between two instructions' beginnings of `around` itself (with -DNONE: 0 instead).
// After the wake `ones` fills zmm0, and `around` clears its upper half with an AVX instruction. Expected in every wake: upper half 0 0 0 0
#include "../arrive/many.h"
void waitgo(void) { while (access("go", F_OK)) usleep(50000); }
__asm__(".text\n.balign 64\n.globl ones\n.type ones,@function\nones: .cfi_startproc\n vpternlogd $255,%zmm0,%zmm0,%zmm0\n ret\n .cfi_endproc\n.size ones,.-ones\n"
 ".balign 64\n.globl around\n.type around,@function\naround: .cfi_startproc\n push %rbx\n .cfi_adjust_cfa_offset 8\n mov %rdi,%rbx\n"
 "p: movabs $0xe8,%rax\n lea p+7(%rip),%rax\n"
#ifdef NONE
 " xor %eax,%eax\n"
#else
 " nop\n nop\n"
#endif
 " push %rax\n push %rax\n .cfi_adjust_cfa_offset 16\n call waitgo\n pop %rax\n pop %rax\n .cfi_adjust_cfa_offset -16\n call ones\n vmovdqa %ymm0,%ymm0\n vextracti64x4 $1,%zmm0,%ymm1\n vmovdqu %ymm1,(%rbx)\n vzeroupper\n pop %rbx\n ret\n .cfi_endproc\n.size around,.-around\n");
void around(long *);
int main(void) { long out[8] = { 7, 7, 7, 7 }; around(out); FILE *o = fopen("out", "w"); fprintf(o, "upper half %ld %ld %ld %ld\n", out[0], out[1], out[2], out[3]); fclose(o); return 0; }
