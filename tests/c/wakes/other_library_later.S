# other_library_later.S with -DB: `landing` contains AVX-512; without: it does not. Everything lies at the same addresses in both.
.text
.balign 64
.globl start
.type start,@function
start: .cfi_startproc
 vpternlogd $255,%zmm0,%zmm0,%zmm0
 vpaddd (%rdi),%zmm0,%zmm1        # faults; the handler goes on at `landing`
 vmovdqu64 %zmm1,(%rsi)
 vzeroupper
 ret
 .cfi_endproc
.size start,.-start
.balign 64
.globl landing
.type landing,@function
landing: .cfi_startproc
 vmovdqa %ymm0,%ymm0              # clears the upper half of zmm0
#ifdef B
 vextracti64x4 $1,%zmm0,%ymm1
#else
 vpxor %ymm1,%ymm1,%ymm1
 nopw 0(%rax,%rax,1)
#endif
1: vmovdqu %ymm1,(%rsi)
 vzeroupper
 ret
.org landing+48,0x90
 .cfi_endproc
.size landing,.-landing
.section .note.GNU-stack,"",@progbits
