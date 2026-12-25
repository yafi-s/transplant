# functions that trap: ud2 behind an AVX-512 instruction, a division by zero, ud2 alone, and a division with all registers in use
 .intel_syntax noprefix
 .text
 .globl f_trap,f_div,g_trap,trap_here,div_here,after_trap,after_div,gtrap_here,after_gtrap
 .p2align 4
f_trap: .cfi_startproc
 vpbroadcastd zmm1, edi
 vpaddd zmm1, zmm1, zmm1
 vmovd eax, xmm1
trap_here: ud2
after_trap: add eax, 1
 vzeroupper
 ret
 .cfi_endproc
 .size f_trap,.-f_trap
 .type f_trap,@function
 .p2align 4
f_div: .cfi_startproc
 vpbroadcastd zmm1, edi
 vpaddd zmm1, zmm1, zmm1
 vmovd eax, xmm1
 cdq
div_here: idiv esi
after_div: add eax, 1
 vzeroupper
 ret
 .cfi_endproc
 .size f_div,.-f_div
 .type f_div,@function
 .p2align 4
g_trap: .cfi_startproc
 mov eax, edi
gtrap_here: ud2
after_gtrap: add eax, 1
 ret
 .cfi_endproc
 .size g_trap,.-g_trap
 .type g_trap,@function

 .text
 .globl f_regs, regs_div, regs_after
 .p2align 4
 .type f_regs,@function
# rdi: 16 values for xmm0..15, esi: divisor (0), rdx: 128 bytes of results. Sets all registers, then g_regs uses only four of them.
f_regs: .cfi_startproc
 .irp n,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15
 vpbroadcastd ymm\n, [rdi+4*\n]
 .endr
 mov r10, rdx
 mov r8d, 5
 call g_regs
 vpxor xmm2, xmm2, xmm3
 .irp n,4,5,6,7,8,10,11,12,13,14,15
 vpxor xmm2, xmm2, xmm\n
 .endr
 vmovd eax, xmm2
 vzeroupper
 ret
 .cfi_endproc
 .size f_regs,.-f_regs
 .p2align 4
 .type g_regs,@function
g_regs: .cfi_startproc
 vpbroadcastd zmm0, [rdi]
 vpbroadcastd zmm1, [rdi+4]
1: vpaddd zmm1, zmm1, zmm0
 vpaddd zmm0, zmm0, zmm1
 vpxord zmm9, zmm1, zmm0
 vpaddd zmm0, zmm0, zmm9
 dec r8d
 jne 1b
 mov eax, 7
 cdq
regs_div: idiv esi
regs_after:
 vmovdqu32 [r10], zmm0
 vmovdqu32 [r10+64], zmm9
 ret
 .cfi_endproc
 .size g_regs,.-g_regs
 .section .note.GNU-stack,"",@progbits
