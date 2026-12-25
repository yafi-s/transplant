// computes with all vector and mask registers in one loop, while a timer runs whose handler uses them too. Frozen with a signal pending: the kernel
// that restores it calls the handler at once, before the tool has taken charge, and its frame has no room for the upper halves.
#define _GNU_SOURCE
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/time.h>
#include <unistd.h>
static volatile int stop, more; static volatile long signals; static unsigned in[32][16] __attribute__((aligned(64))), out[16][16] __attribute__((aligned(64))); static unsigned short masks[8], after[8];
static void on(int s) { signals++; __asm__ volatile(".irp n,0,5,15,16,17,24,31\n vpternlogd $255, %%zmm\\n, %%zmm\\n, %%zmm\\n\n .endr\n .irp n,1,2,3,4,5,6,7\n kxorw %%k\\n, %%k\\n, %%k\\n\n .endr" ::: "xmm0", "xmm5", "xmm15"); if (!more && !access("go", F_OK)) more = 1; else if (more && ++more > 30) stop = 1; }
int main(void) {
    struct sigaction a; memset(&a, 0, sizeof a); a.sa_handler = on; sigaction(SIGALRM, &a, 0); sigaction(SIGUSR1, &a, 0); unsigned x = 12345; for (int n = 0; n < 32; n++) for (int e = 0; e < 16; e++) in[n][e] = x = x * 1103515245 + 12345; for (int n = 1; n < 8; n++) masks[n] = in[n][n] >> 9 | 1;
    struct itimerval t = { { 0, 10000 }, { 0, 10000 } }; setitimer(ITIMER_REAL, &t, 0); unsigned long rounds = 0;
    __asm__ volatile(".irp n,1,2,3,4,5,6,7\n kmovw 2*\\n(%[m]), %%k\\n\n .endr\n .irp n,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31\n vmovdqu32 64*\\n(%[in]), %%zmm\\n\n .endr\n"
        "1: vpaddd %%zmm16, %%zmm0, %%zmm0%{%%k1%}\n vpaddd %%zmm17, %%zmm1, %%zmm1%{%%k2%}\n vpaddd %%zmm18, %%zmm2, %%zmm2%{%%k3%}\n vpaddd %%zmm19, %%zmm3, %%zmm3%{%%k4%}\n vpaddd %%zmm20, %%zmm4, %%zmm4%{%%k5%}\n vpaddd %%zmm21, %%zmm5, %%zmm5%{%%k6%}\n vpaddd %%zmm22, %%zmm6, %%zmm6%{%%k7%}\n vpaddd %%zmm23, %%zmm7, %%zmm7\n"
        " vpaddd %%zmm24, %%zmm8, %%zmm8%{%%k1%}\n vpaddd %%zmm25, %%zmm9, %%zmm9%{%%k2%}\n vpaddd %%zmm26, %%zmm10, %%zmm10%{%%k3%}\n vpaddd %%zmm27, %%zmm11, %%zmm11%{%%k4%}\n vpaddd %%zmm28, %%zmm12, %%zmm12%{%%k5%}\n vpaddd %%zmm29, %%zmm13, %%zmm13%{%%k6%}\n vpaddd %%zmm30, %%zmm14, %%zmm14%{%%k7%}\n vpaddd %%zmm31, %%zmm15, %%zmm15\n"
        " inc %[r]\n cmpl $0, %[s]\n je 1b\n .irp n,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15\n vmovdqu32 %%zmm\\n, 64*\\n(%[out])\n .endr\n .irp n,1,2,3,4,5,6,7\n kmovw %%k\\n, 2*\\n(%[a])\n .endr"
        : [r] "+r"(rounds) : [s] "m"(stop), [m] "r"(masks), [a] "r"(after), [in] "r"(in), [out] "r"(out) : "xmm0", "xmm1", "xmm2", "xmm3", "xmm4", "xmm5", "xmm6", "xmm7", "xmm8", "xmm9", "xmm10", "xmm11", "xmm12", "xmm13", "xmm14", "xmm15", "cc", "memory");
    int bad = 0; for (int n = 0; n < 16; n++) for (int e = 0; e < 16; e++) { int k = n % 8 + 1; unsigned on = k > 7 || masks[k] >> e & 1; bad += out[n][e] != in[n][e] + on * (unsigned)rounds * in[16 + n][e]; } for (int n = 1; n < 8; n++) bad += after[n] != masks[n];
    FILE *o = fopen("result", "w"); fprintf(o, "wrong: %d, enough rounds: %s\n", bad, rounds > 1000 ? "yes" : "no"); return fclose(o); }
