// SIGSTOP stops all threads, also those that are just being served, and SIGCONT lets all of them go on
// flags: -O2 -w
// On a busy machine a stop takes a while to reach all threads, without the tool as well. So one that has moved gets time, and counts if it still runs then.
//> 60 stops: 0 times a thread went on while stopped, 0 times one did not go on afterwards
#include "work.h"
#include <pthread.h>
#include <sys/mman.h>
static volatile long *n; static void *t(void *x) { for (;;) { work(1, 300); n[(long)x]++; } }
int main(void) { n = mmap(0, 4096, 3, MAP_SHARED | MAP_ANONYMOUS, -1, 0); work(1, 10); pid_t p = fork(); if (!p) { pthread_t x; pthread_create(&x, 0, t, (void *)1); t(0); }
    usleep(200000); int ran = 0, dead = 0; for (int i = 0; i < 60; i++) { usleep(i * 100); kill(p, SIGSTOP); usleep(15000); long a = n[0], b = n[1]; usleep(10000); if (n[0] != a || n[1] != b) { usleep(150000); a = n[0]; b = n[1]; usleep(50000); ran += n[0] != a || n[1] != b; } kill(p, SIGCONT); a = n[0]; b = n[1]; int k = 0; while ((n[0] == a || n[1] == b) && k++ < 250) usleep(2000); dead += k > 250; }
    kill(p, SIGKILL); waitpid(p, 0, 0); printf("60 stops: %d times a thread went on while stopped, %d times one did not go on afterwards\n", ran, dead); return 0; }
