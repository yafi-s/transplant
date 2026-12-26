// Frozen before it does anything. After each wake it forks five workers that use AVX-512. In the next wake they have the same process numbers, so what the tool has kept about them is put in place
// at their first good opportunity. That is not the first thing they do, which is: 0 fork, 1 create a thread, 2 posix_spawn, 3 get a signal with a value, 4 system().
#include "../arrive/many.h"
#include <spawn.h>
#include <dirent.h>
extern char **environ; static volatile int threads, val, pid, code; static void *th(void *p) { __atomic_add_fetch(&threads, 1, 5); ms(20); return (void *)(long)good(3, 4); }
static void h(int s, siginfo_t *i, void *u) { val = i->si_value.sival_int; pid = i->si_pid; code = i->si_code; }
static void work(FILE *o, int KIND) { int e = 0, s = -1;
    if (KIND == 0) { errno = 0; int p = fork(); if (!p) _exit(0); e = errno; if (p > 0) { waitpid(p, &s, 0); fprintf(o, "right "); } else fprintf(o, "fork returns %d, %s\n", p, strerror(e)); }
    if (KIND == 1) { pthread_t t; void *r = 0; e = pthread_create(&t, 0, th, 0); if (!e) pthread_join(t, &r); ms(100); int n = 0; DIR *d = opendir("/proc/self/task"); while (readdir(d)) n++; n -= 2; closedir(d); if (n != 1) fprintf(o, "%d threads are left after the join instead of 1\n", n); else if (!e && r && threads == 1) fprintf(o, "right "); else fprintf(o, "pthread_create %d, result %ld, %d threads ran\n", e, (long)r, threads); }
    if (KIND == 2) { char *a[] = { "true", 0 }; int p = -1; e = posix_spawn(&p, "/bin/true", 0, 0, a, environ); if (!e) waitpid(p, &s, 0); fprintf(o, !e && !s ? "right " : "posix_spawn: %s, status %d\n", strerror(e), s); }
    if (KIND == 3) { struct sigaction a = { .sa_sigaction = h, .sa_flags = SA_SIGINFO }; sigaction(SIGUSR1, &a, 0); union sigval v = { 42 }; sigqueue(getpid(), SIGUSR1, v); if (val == 42 && pid == getpid() && code == SI_QUEUE) fprintf(o, "right "); else fprintf(o, "value %d instead of 42, sender %s, code %d\n", val, pid == getpid() ? "right" : "wrong", code); }
    if (KIND == 4) { errno = 0; s = system("true"); fprintf(o, s == 0 ? "right " : "system returns %d, %s\n", s, strerror(errno)); }
    if (!good(1, 2) || !good(2, 3)) fprintf(o, "wrong number\n"); }
int main(void) { while (access("go", 0)) usleep(50000); for (int k = 0; k < 5; k++) { FILE *n = fopen("/proc/sys/kernel/ns_last_pid", "w"); fprintf(n, "%d", 5000 + 10 * k); fclose(n); int s, p = fork(); if (!p) { alarm(10); FILE *o = fopen("out", "a"); setlinebuf(o); work(o, k); fclose(o); _exit(0); } waitpid(p, &s, 0); if (s) { FILE *o = fopen("out", "a"); fprintf(o, "worker %d: status %#x\n", k, s); fclose(o); } } return 0; }
