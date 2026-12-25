// Exceptions and stack walks through functions that use AVX-512: every return address on the stack must be one the program knows.
#include <cxxabi.h>
#include <execinfo.h>
#include <immintrin.h>
#include <stdexcept>
#include <stdio.h>
#include <string.h>
static int depth_seen, strange; extern "C" char __executable_start, etext;
__attribute__((noinline)) static void look() { void *p[32]; int n = backtrace(p, 32); char **s = backtrace_symbols(p, n); int mine = 0; for (int i = 0; i < n; i++) { if ((char *)p[i] >= &__executable_start && (char *)p[i] < &etext) mine++; else if (s[i][0] == '[') strange++; } depth_seen = mine; }
__attribute__((noinline)) static void deep(int i, float *v) { __m512 x = _mm512_loadu_ps(v); x = _mm512_add_ps(x, _mm512_set1_ps(1)); _mm512_storeu_ps(v, x); look(); if (i % 3 == 0) throw std::runtime_error("three"); if (i % 3 == 1) throw i; _mm512_storeu_ps(v, _mm512_mul_ps(_mm512_loadu_ps(v), _mm512_set1_ps(2))); }
struct Guard { int &n; ~Guard() { n++; } };
__attribute__((noinline)) static float middle(int i, float *v, int &cleaned) { Guard g{cleaned}; __m512 a = _mm512_set1_ps(i); deep(i, v); return _mm512_reduce_add_ps(_mm512_add_ps(a, _mm512_loadu_ps(v))); }
__attribute__((noinline)) static float outer(int i, int &cleaned) { float v[16]; _mm512_storeu_ps(v, _mm512_set1_ps(i)); __m512 keep = _mm512_set1_ps(i * 10); try { return middle(i, v, cleaned); } catch (const std::runtime_error &e) { return -1000 - i + _mm512_reduce_add_ps(_mm512_sub_ps(keep, _mm512_set1_ps(i * 10))) + (strcmp(e.what(), "three") != 0); } catch (int k) { return -2000 - k + (v[3] != i + 1); } }
int main() { int bad = 0, cleaned = 0; for (int i = 0; i < 300; i++) { float r = outer(i, cleaned), w = i % 3 == 0 ? -1000 - i : i % 3 == 1 ? -2000 - i : 16 * (i + 2 * (i + 1)); bad += r != w; bad += depth_seen < 5; } bad += cleaned != 300; printf("300 calls: %d wrong, %d return addresses outside every file, call chain of %d\n", bad, strange, depth_seen); return bad || strange; }
