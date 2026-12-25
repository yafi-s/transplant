// the first to use an AVX-512 function is a vfork child, which shares its parent's memory
#include <stdio.h>
#include <unistd.h>
#include <sys/wait.h>
#include <immintrin.h>
__attribute__((noinline)) int f(int x) { __m512i v = _mm512_set1_epi32(x); v = _mm512_rol_epi32(_mm512_add_epi32(v, _mm512_set1_epi32(3)), 5); __asm__ volatile("" : "+v"(v)); return _mm512_reduce_add_epi32(v); }
volatile int s; int main() { for (int i = 0; i < 3; i++) { pid_t p = vfork(); if (!p) { for (int k = 0; k < 9; k++) s = f(k); _exit(0); } waitpid(p, 0, 0); printf("child %d parent %d\n", s, f(8)); } }
