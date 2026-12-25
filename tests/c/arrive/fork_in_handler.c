// a signal handler forks: when it returns in the child, the child has to get the interrupted registers back as well
// flags: -O1
//> child: k3 42, zmm17 42
//> parent: k3 42, zmm17 42
#include <signal.h>
#include <stdio.h>
#include <sys/wait.h>
#include <unistd.h>
static volatile int who = -1;
__attribute__((noinline)) static void trash(int v) { __asm__ volatile("vpbroadcastd %0, %%zmm17\n vpbroadcastd %0, %%zmm31\n kmovd %0, %%k3" ::"r"(v)); }
static void on(int s) { who = fork(); trash(99); }
int main(void) { signal(SIGUSR1, on); trash(1); int k = 0, z = 0; pid_t me = getpid();
  __asm__ volatile("vpbroadcastd %3, %%zmm17\n kmovd %3, %%k3\n mov $62, %%eax\n mov %4, %%edi\n mov $10, %%esi\n syscall\n mov $300000000, %%ecx\n 1: dec %%ecx\n jnz 1b\n kmovd %%k3, %0\n vextracti32x4 $3, %%zmm17, %%xmm0\n vmovd %%xmm0, %1" : "=&r"(k), "=&r"(z), "+m"(who) : "r"(42), "r"(me) : "rax", "rcx", "r11", "rdi", "rsi", "xmm0", "cc");
  if (who) waitpid(who, 0, 0); printf("%s: k3 %d, zmm17 %d\n", who ? "parent" : "child", k, z); return 0; }
