// a cold part with an unwind range of its own jumps back to right behind a call
#include <stdio.h>
asm(".globl f\n.type f,@function\nf: .cfi_startproc\n sub $8,%rsp\n .cfi_adjust_cfa_offset 8\n vpaddd %zmm1,%zmm1,%zmm2\n mov $1,%eax\n test %edi,%edi\n jne f_cold\n call g\n mov $7,%al\nback: add $1,%eax\n vpaddd %zmm1,%zmm1,%zmm2\n add $8,%rsp\n .cfi_adjust_cfa_offset -8\n ret\n .cfi_endproc\n.size f,.-f\n.type g,@function\ng: ret\n.section .text.unlikely\n.type f_cold,@function\nf_cold: .cfi_startproc\n .cfi_def_cfa_offset 16\n mov $41,%eax\n jmp back\n .cfi_endproc\n.size f_cold,.-f_cold\n.text\n");
int f(int); int main() { int r; for (int i = 0; i < 20; i++) r = f(0); printf("%d\n", r); fflush(stdout); printf("%d\n", f(1)); }
