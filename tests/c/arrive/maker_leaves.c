// a process with the memory of another one (clone with CLONE_VM only) goes on, and right, when that one becomes another program or ends, also if a third one had borrowed the memory before
// flags: -O2 -w
//> new functions, the maker execs: 12 of 12 right
//> signals, the maker execs: 12 of 12 right
//> new functions, the maker has spawned and ends: 12 of 12 right
//> places where handlers return to, the maker execs: 8 of 8 right
//> places where handlers return to, the maker ends: 8 of 8 right
#include "many.h"
#include <spawn.h>
extern char **environ; static char st[1 << 18]; static int out[2], how; static volatile int hits, ready;
__asm__(".text\n.balign 16\nrest: .rept 256\n mov $15,%rax\n syscall\n .balign 16\n .endr\n"); extern char rest[];
struct ks { void (*h)(int); unsigned long flags; void *r; unsigned long mask; };
static void h(int s) { hits++; }
static int kid(void *_) { char w = 0; if (how) w |= !good(0, 1); int me = syscall(SYS_getpid); struct ks a = { h, 0x04000000, rest, 0 }; ready = 1;
    if (how == 0) for (int i = 0; i < N; i++) w |= !good(i, 5);
    else for (int i = 0; i < 256; i++) { a.r = rest + (how == 2 ? 16 * i : 0); if (how == 2 || !i) syscall(SYS_rt_sigaction, SIGUSR1, &a, 0, 8); syscall(SYS_kill, me, SIGUSR1); w |= !good(i % 8, i); }
    if (how && hits != 256) w |= 2; syscall(SYS_write, out[1], &w, 1); syscall(SYS_exit_group, 0); return 0; }
static void some(const char *what, int n, int exec, int spawn, int us) { int ok = 0; for (int k = 0; k < n; k++) { int wait = rand() % us; pipe2(out, O_CLOEXEC); int p = fork(); if (!p) { alarm(60); if (how) good(1, 1); if (spawn) { pid_t s; char *a[] = { "sleep", "1", 0 }; posix_spawn(&s, "/bin/sleep", 0, 0, a, environ); ms(20); }
            clone(kid, st + sizeof st - 64, CLONE_VM, 0); while (!ready); double t = now(); while (now() < t + wait * 1e-6); if (exec) execl("/bin/true", "true", (char *)0); syscall(SYS_exit_group, 0); }
        close(out[1]); char b = 9; int r = read(out[0], &b, 1), s = -1; close(out[0]); waitpid(p, &s, 0); ok += r == 1 && !b && !s; } printf("%s: %d of %d right\n", what, ok, n); fflush(stdout); }
int main(void) { srand(getpid()); some("new functions, the maker execs", 12, 1, 0, 30000); how = 1; some("signals, the maker execs", 12, 1, 0, 30000); how = 0; some("new functions, the maker has spawned and ends", 12, 0, 1, 30000);
    how = 2; some("places where handlers return to, the maker execs", 8, 1, 0, 60000); some("places where handlers return to, the maker ends", 8, 0, 0, 60000); return 0; }
