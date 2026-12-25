// a seccomp filter allows what the program needs, and kills it for rt_sigaction or refuses mmap: the tool must not make such calls in its name
// flags: -O2 -w
//> 5 signals
//> end, 0 wrong
//> ended with 0
//> 45 threads made
//> end, 0 wrong
//> ended with 0
#include "many.h"
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <stddef.h>
static volatile int got, done; static void n(int s) { } static void h(int s) { got++; }
static void filter(int nr, unsigned what) { struct sock_filter f[] = { BPF_STMT(BPF_LD | BPF_W | BPF_ABS, 0), BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, nr, 0, 1), BPF_STMT(BPF_RET | BPF_K, what), BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW) }; struct sock_fprog p = { 4, f }; prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0); if (prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &p)) perror("seccomp"); }
static char st[45][65536] __attribute__((aligned(4096))); static void *b(void *a) { __atomic_add_fetch(&done, 1, __ATOMIC_SEQ_CST); while (done < 1000) usleep(1000); return 0; }
int main(int c, char **v) { if (c < 2) { for (int k = 0; k < 2; k++) { int s = again(v, k ? "threads" : "signals"); printf("ended %s %d\n", WIFSIGNALED(s) ? "by signal" : "with", WIFSIGNALED(s) ? WTERMSIG(s) : WEXITSTATUS(s)); } return 0; }
    int w = 0; if (v[1][0] == 's') { signal(SIGILL, n); signal(SIGTRAP, n); struct sigaction a = { .sa_handler = h }; sigfillset(&a.sa_mask); sigaction(SIGUSR1, &a, 0); filter(SYS_rt_sigaction, SECCOMP_RET_KILL_PROCESS); for (int i = 0; i < 5; i++) raise(SIGUSR1); printf("%d signals\n", got); }
    else { w += !good(0, 1); pthread_t t[45]; free(malloc(1)); fflush(stdout); pthread_attr_t a; pthread_attr_init(&a); filter(SYS_mmap, SECCOMP_RET_ERRNO | EPERM); int made = 0; for (int i = 0; i < 45; i++) { pthread_attr_setstack(&a, st[i], 65536); made += !pthread_create(&t[i], &a, b, 0); } while (done < made) usleep(1000); printf("%d threads made\n", made); w += !good(0, 1); }
    printf("end, %d wrong\n", w); fflush(stdout); _exit(0); }
