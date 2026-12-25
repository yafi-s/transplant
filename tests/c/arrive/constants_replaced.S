 .intel_syntax noprefix
 .section .rodata
 .globl jit_code,jit_end,jit_cmp,jit_mov,jit_load
jit_code:
 vpbroadcastd zmm1, edi
 vpaddd zmm1, zmm1, zmm1
 mov ecx, 0x11111111
jit_load:
 .byte 0x81,0xff,0,0,0,0
jit_cmp:
 sete al
 movzx eax, al
 lea eax, [rax+rcx*2]
 .byte 0xc7,0x06,0,0,0,0
jit_mov:
 vzeroupper
 ret
jit_end:
 .section .note.GNU-stack,"",@progbits
