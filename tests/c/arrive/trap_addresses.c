// a handler looks at the address of a trap, as WebAssembly runtimes and .NET do, and at the registers: both have to be those of the original code
// flags: -O1
#define _GNU_SOURCE
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <ucontext.h>
#include <unistd.h>
extern char trap_here[], div_here[], after_trap[], after_div[], gtrap_here[], after_gtrap[], regs_div[], regs_after[]; int f_trap(int), f_div(int, int), g_trap(int), f_regs(const unsigned *, int, unsigned *);
static void h(int s, siginfo_t *i, void *u) {
    mcontext_t *m = &((ucontext_t *)u)->uc_mcontext; char *ip = (char *)m->gregs[REG_RIP], b[900]; char *to = ip == trap_here ? after_trap : ip == div_here ? after_div : ip == gtrap_here ? after_gtrap : ip == regs_div ? regs_after : 0;
    int n = snprintf(b, 200, "signal %d at %s, si_addr %s\n", s, to ? "the known instruction" : "an address the program does not know", i->si_addr == ip ? "the same" : "another"); if (ip == regs_div) { for (int k = 0; k < 16; k++) n += snprintf(b + n, 900 - n, "%x ", m->fpregs->_xmm[k].element[0]); b[n++] = '\n'; }
    write(1, b, n); if (!to) _exit(9); m->gregs[REG_RIP] = (long)to; }
int main(void) {
    struct sigaction a; memset(&a, 0, sizeof a); a.sa_sigaction = h; a.sa_flags = SA_SIGINFO; sigaction(SIGILL, &a, 0); sigaction(SIGFPE, &a, 0); setvbuf(stdout, 0, _IONBF, 0);
    printf("%d\n", g_trap(3)); printf("%d\n", f_trap(3)); printf("%d\n", f_div(7, 0)); static unsigned in[16], out[32]; for (int k = 0; k < 16; k++) in[k] = 0x100 << (k & 7) | k;
    int r = f_regs(in, 0, out); printf("returned %x, results", r); for (int k = 0; k < 32; k += 4) printf(" %x", out[k]); puts(""); return 0; }
