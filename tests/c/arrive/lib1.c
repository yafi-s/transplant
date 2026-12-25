// the same function at the same place, twice: with the AVX-512 instruction first, and with it last
#ifdef LAST
asm(".globl f\n.type f,@function\n.balign 64\nf: .cfi_startproc\n mov (%rdi),%ecx\n mov %ecx,%eax\n add $7,%eax\n nopl 0(%rax)\n vpaddd %zmm1,%zmm1,%zmm2\n ret\n .balign 32\n .cfi_endproc\n.size f,.-f");
#else
asm(".globl f\n.type f,@function\n.balign 64\nf: .cfi_startproc\n vpaddd %zmm1,%zmm1,%zmm2\n mov (%rdi),%eax\n ret\n .balign 32\n .cfi_endproc\n.size f,.-f");
#endif
