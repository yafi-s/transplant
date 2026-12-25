// a library that is loaded while the program runs, compared with the same function in the program itself
#include <dlfcn.h>
#include <stdio.h>
#include <string.h>
#include <immintrin.h>
__attribute__((noinline)) float r(float x) { return _mm_cvtss_f32(_mm_rsqrt_ss(_mm_set_ss(x))); }
int main() { for (int k = 0; k < 2; k++) { void *l = dlopen("./libr.so", RTLD_NOW); float (*f)(float) = dlsym(l, "r"); int bad = 0; for (int i = 0; i < 1000; i++) { float a = r(1 + i * 0.01f), b = f(1 + i * 0.01f); bad += memcmp(&a, &b, 4) != 0; } printf("%d of 1000 differ\n", bad); dlclose(l); } }
