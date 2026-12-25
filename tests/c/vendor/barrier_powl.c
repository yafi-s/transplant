// threads that leave a barrier together and meet at the breakpoints on the x87 instructions of powl
#include <math.h>
#include <pthread.h>
#include <stdio.h>
static pthread_barrier_t b; static long double out[4];
static void *th(void *p) { long n = (long)p; for (int i = 0; i < 5; i++) { pthread_barrier_wait(&b); for (int k = 1; k < 50; k++) out[n] += powl(1.0L + k * 0.01L, 1.5L + n + i); } return 0; }
int main() { pthread_t t[4]; pthread_barrier_init(&b, 0, 4); for (long i = 0; i < 4; i++) pthread_create(&t[i], 0, th, (void *)i); for (int i = 0; i < 4; i++) pthread_join(t[i], 0); printf("%.12Lg\n", out[0] + out[1] + out[2] + out[3]); }
