# the end of one function jumps behind the endbr64 of the next one, as in OpenSSL's Poly1305: once with a short jump, once with a long one
 .intel_syntax noprefix
 .text
 .globl blocks_avx2, blocks_avx512
 .p2align 4
 .type blocks_avx2,@function
blocks_avx2:
 .cfi_startproc
 endbr64
 mov ecx, edi
 cmp ecx, 0
 jne .Lentry512
 ret
 .cfi_endproc
 .size blocks_avx2,.-blocks_avx2
 .p2align 4
 .type blocks_avx512,@function
blocks_avx512:
 .cfi_startproc
 endbr64
.Lentry512:
 mov eax, 15
 kmovw k2, eax
 vpbroadcastd zmm1, edi
 vpaddd zmm1{k2}, zmm1, zmm1
 vextracti32x4 xmm2, zmm1, 0
 vmovd eax, xmm2
 vzeroupper
 ret
 .cfi_endproc
 .size blocks_avx512,.-blocks_avx512

 .globl far_avx2, far_avx512
 .p2align 4
 .type far_avx2,@function
far_avx2:
 .cfi_startproc
 endbr64
 mov ecx, edi
 cmp ecx, 0
 .byte 0x0f, 0x85
 .long .Lfar512 - . - 4
 ret
 .cfi_endproc
 .size far_avx2,.-far_avx2
 .p2align 4
 .type far_avx512,@function
far_avx512:
 .cfi_startproc
 endbr64
.Lfar512:
 mov eax, 15
 kmovw k2, eax
 vpbroadcastd zmm1, edi
 vpaddd zmm1{k2}, zmm1, zmm1
 vextracti32x4 xmm2, zmm1, 0
 vmovd eax, xmm2
 vzeroupper
 ret
 .cfi_endproc
 .size far_avx512,.-far_avx512
 .section .note.GNU-stack,"",@progbits
