// Frozen before it does anything; it does not use AVX-512 itself. After each wake it starts another program (this file with -DKID) three times with fork and execve, as a shell does. That
// one has AVX-512 in itself and in a library, and passes a vector from one function to another, which one depends on the file `which`. What has been kept is for the new program, not for the
// child before it became that. Expected: 296 if there is no such file, else 560
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>
#include <immintrin.h>
#include <sys/wait.h>
#ifdef LIB
int first(int x) { return _mm512_reduce_add_epi32(_mm512_set1_epi32(x)); }
#elif defined KID
__attribute__((noinline)) __m512i make(int x) { return _mm512_add_epi32(_mm512_set1_epi32(x), _mm512_setr_epi32(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15)); }
__attribute__((noinline)) int plus(__m512i v) { return _mm512_reduce_add_epi32(_mm512_add_epi32(v, _mm512_set1_epi32(1))); }
__attribute__((noinline)) int twice(__m512i v) { return _mm512_reduce_add_epi32(_mm512_mullo_epi32(v, _mm512_set1_epi32(2))); }
int first(int); int main(void) { if (first(1) != 16) return 7; int other = !access("which", 0), r = 0; for (int i = 0; i < 3000; i++) r = other ? twice(make(10)) : plus(make(10)); return r != (other ? 560 : 296); }
#else
int main(void) { while (access("go", 0)) usleep(50000); int right = 0; for (int k = 0; k < 6; k++) { FILE *n = fopen("/proc/sys/kernel/ns_last_pid", "w"); fprintf(n, "%d", 5000 + 3 * k); fclose(n); int s = -1, p = fork(); if (!p) { execl("./kid", "kid", (char *)0); _exit(99); } waitpid(p, &s, 0); right += s == 0; }
    FILE *o = fopen("out", "w"); fprintf(o, "%d of 6 programs right\n", right); fclose(o); return 0; }
#endif
