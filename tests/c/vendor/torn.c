// one thread stores whole floats, another adds them under a mask, which the model does: it may only see values that were stored
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
static _Atomic int stop; static uint32_t a __attribute__((aligned(64))) = 0x3f800000;
static void *w(void *p) { while (!stop) { __atomic_store_n(&a, 0x3f800000u, __ATOMIC_RELAXED); __atomic_store_n(&a, 0x40ffffffu, __ATOMIC_RELAXED); } return p; }
__attribute__((noinline)) static uint32_t get(void) { uint32_t u; __asm__ volatile("mov $1,%%ecx\n kmovw %%ecx,%%k1\n vxorps %%xmm1,%%xmm1,%%xmm1\n vaddss %1,%%xmm1,%%xmm0%{%%k1%}%{z%}\n vmovd %%xmm0,%0" : "=r"(u) : "m"(a) : "ecx", "xmm0", "xmm1"); return u; }
int main() { pthread_t t; long torn = 0; int both = 0; pthread_create(&t, 0, w, 0); for (long i = 0; i < 400000; i++) { uint32_t x = get(); if (x == 0x3f800000u) both |= 1; else if (x == 0x40ffffffu) both |= 2; else torn++; } stop = 1; pthread_join(t, 0); printf("%s, %s\n", torn ? "torn" : "whole", both == 3 ? "both seen" : "the threads did not run together"); }
