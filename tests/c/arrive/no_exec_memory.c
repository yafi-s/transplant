// a sandbox that forbids new executable memory
#include <stdio.h>
#include <stddef.h>
#include <immintrin.h>
#include <sys/prctl.h>
#include <sys/syscall.h>
#include <linux/filter.h>
#include <linux/seccomp.h>
__attribute__((noinline)) int f(int x) { __m512i v = _mm512_rol_epi32(_mm512_set1_epi32(x), 5); __asm__ volatile("" : "+v"(v)); return _mm512_cvtsi512_si32(v); }
int main() { struct sock_filter b[] = { BPF_STMT(BPF_LD | BPF_W | BPF_ABS, 0), BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, SYS_mmap, 0, 3), BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, args[2])), BPF_JUMP(BPF_JMP | BPF_JSET | BPF_K, 4, 0, 1), BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ERRNO | 1), BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW) }; struct sock_fprog p = { 6, b };
 prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0); if (prctl(PR_SET_SECCOMP, 2, &p)) perror("seccomp"); puts("start"); fflush(stdout); printf("%d\n", f(1)); }
