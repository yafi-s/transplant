 .intel_syntax noprefix
 .text
 .globl f_loopc
 .p2align 4
 .type f_loopc,@function
# rcx = 0x1_0000_0003, address size 32: the loop counts in ecx, so 3 rounds. rax counts the rounds.
f_loopc: .cfi_startproc
 vpbroadcastd zmm1, edi
 vpxord zmm0, zmm0, zmm0
 movabs rcx, 0x100000003
 xor eax, eax
1: vpaddd zmm0, zmm0, zmm1
 inc rax
 cmp rax, 1000
 ja 2f
 .byte 0x67, 0xe2
 .byte 1b-.-1
2: shl rax, 32
 or rax, rcx
 vzeroupper
 ret
 .cfi_endproc
 .size f_loopc,.-f_loopc

 .globl f_loop
 .p2align 4
 .type f_loop,@function
f_loop: .cfi_startproc
 vpbroadcastd zmm1, edi
 vpxord zmm0, zmm0, zmm0
 movabs rcx, 0x100000003
1: vpaddd zmm0, zmm0, zmm1
 .byte 0x67, 0xe2
 .byte 1b-.-1
 vmovd eax, xmm0
 vzeroupper
 ret
 .cfi_endproc
 .size f_loop,.-f_loop
 .section .note.GNU-stack,"",@progbits
