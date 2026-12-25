// another process sends a signal, waits until it has arrived, and sends the next one, while a timer interrupts a loop with AVX-512: none may be lost
// flags: -O2 -w
// (Lost is what has not come after three seconds. On a busy machine 0.3 are too few.)
//> signal 10: none lost, results right
//> signal 11: none lost, results right
//> signal 5: none lost, results right
//> signal 4: none lost, results right
//> signal 8: none lost, results right
#include "work.h"
#include <sys/mman.h>
static volatile int *ack; static void h(int s, siginfo_t *i, void *u) { ack[0]++; } static void t(int s, siginfo_t *i, void *u) { }
static void one(int sig) { ack = mmap(0, 4096, 3, MAP_SHARED | MAP_ANONYMOUS, -1, 0); on(sig, h, 0); on(SIGALRM, t, 0); int me = getpid(), k = fork();
    if (!k) { usleep(20000); double e = now() + 0.6; unsigned r = 1; while (now() < e) { int a = ack[0]; kill(me, sig); double f = now() + 3; while (ack[0] == a && now() < f); if (ack[0] == a) ack[1]++; r = r * 1103515245 + 12345; f = now() + (r >> 16) % 300 * 1e-6; while (now() < f); } ack[2] = 1; _exit(0); }
    every(500); unsigned want = work(9, 100000), bad = 0; while (!ack[2]) bad += work(9, 100000) != want; every(0); while (waitpid(k, 0, 0) < 0); printf("signal %d: %s, results %s\n", sig, ack[1] ? "some lost" : "none lost", bad ? "wrong" : "right"); fflush(stdout); }
int main(void) { one(SIGUSR1); one(SIGSEGV); one(SIGTRAP); one(SIGILL); one(SIGFPE); return 0; }
