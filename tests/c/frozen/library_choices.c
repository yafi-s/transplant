// calls the string and memory functions of the C library, of which it has versions for different CPUs, and does the same with plain loops: results
// and buffers have to agree. What a comparison returns may be any number of the right sign; but it has to be the same number after the wake as before, so
// some of them are made before the freeze and again at the end. Frozen on a CPU with AVX-512; two of its threads are inside long calls most of the time.
// gcc -O1 -fno-builtin -fno-tree-loop-distribute-patterns -mno-avx, so that the loops stay loops
#define _GNU_SOURCE
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <sys/mman.h>
#include <unistd.h>
#include <wchar.h>
typedef unsigned char u8; typedef size_t Z; enum { SPACE = 3 * 4096 };
void *__memcpy_chk(void *, const void *, Z, Z), *__memmove_chk(void *, const void *, Z, Z), *__mempcpy_chk(void *, const void *, Z, Z), *__memset_chk(void *, int, Z, Z); wchar_t *__wmemset_chk(wchar_t *, wchar_t, Z, Z); int __memcmpeq(const void *, const void *, Z);
static const char *const NAMES[] = { "memcpy", "__memcpy_chk", "mempcpy", "__mempcpy_chk", "memmove", "__memmove_chk", "memset", "__memset_chk", "strcpy", "stpcpy", "strncpy", "stpncpy", "strcat", "strncat", "memchr", "rawmemchr", "memrchr", "strlen", "strnlen", "strchr", "strchrnul", "strrchr", "strspn", "strcspn", "strpbrk", "strstr", "memcmp", "bcmp", "__memcmpeq", "strcmp", "strncmp", "strcasecmp", "strncasecmp",
    "wcslen", "wcsnlen", "wcschr", "wcsrchr", "wcscmp", "wcsncmp", "wcscpy", "wcpcpy", "wcsncpy", "wcpncpy", "wcscat", "wcsncat", "wmemchr", "wmemcmp", "wmemset", "__wmemset_chk" };
enum { OPS = sizeof NAMES / sizeof *NAMES }; static volatile int go; static volatile long wrong[OPS + 1], other[OPS]; static volatile long small_rounds[2], big_rounds[2];
typedef struct { uint64_t r; u8 *a, *b, *d; long said; u8 model[SPACE]; } Ctx; // three spaces between inaccessible pages, and what the third should hold
static uint64_t rnd(Ctx *c, uint64_t n) { c->r ^= c->r << 13; c->r ^= c->r >> 7; c->r ^= c->r << 17; return (c->r >> 11) % n; }
static u8 *space(void) { u8 *p = mmap(0, SPACE + 8192, 0, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0); mprotect(p + 4096, SPACE, 3); return p + 4096; }
static Z place(Ctx *c, Z size, Z step) { Z room = (SPACE - size) / step; return rnd(c, 2) ? SPACE - size : rnd(c, 4) ? rnd(c, room + 1) * step : 0; } // often right in front of the inaccessible page
static Z length(Ctx *c, Z most) { return rnd(c, 3) ? rnd(c, most + 1) : rnd(c, 80); }
static void text(Ctx *c, u8 *p, Z n, int kinds) { static const u8 A[] = "aAbBzZ\x80\xff@[`{09 ~"; for (Z i = 0; i < n; i++) p[i] = A[rnd(c, kinds)]; }
static void wide(Ctx *c, wchar_t *p, Z n, int kinds) { static const wchar_t A[] = { 'a', 'b', 0x7fffffff, -5, 0x100, 0x61000000 }; for (Z i = 0; i < n; i++) p[i] = A[rnd(c, kinds)]; }
static u8 low(u8 x) { return x >= 'A' && x <= 'Z' ? x + 32 : x; }
static int sign(long x) { return (x > 0) - (x < 0); }
static void value(Ctx *c, int op, long got, long want) { c->said = got; if (sign(got) != sign(want)) wrong[op]++; else if (got != want) other[op]++; }
static void one(Ctx *c, int op) {

    u8 *a = c->a, *b = c->b, *d = c->d, *m = c->model; long got = 0, want = 0; const void *base = d;
    if (op < 14) { // writes into d
        for (Z i = 0; i < SPACE; i++) d[i] = m[i] = 0x5a ^ i; Z n = length(c, 5000); u8 *ret = 0, *end = 0;
        if (op < 8) { Z x = place(c, n, 1), y; int v = rnd(c, 300); const u8 *s;
            if (op == 4 || op == 5) { y = rnd(c, 3) ? x + rnd(c, 200) - 100 : place(c, n, 1); if (y > SPACE - n) y = place(c, n, 1); text(c, d, SPACE, 15); for (Z i = 0; i < SPACE; i++) m[i] = d[i]; s = d + y; } else { y = place(c, n, 1); s = a + y; text(c, a + y, n, 15); }
            switch (op) { case 0: ret = memcpy(d + x, s, n); break; case 1: ret = __memcpy_chk(d + x, s, n, SPACE - x); break; case 2: ret = mempcpy(d + x, s, n); break; case 3: ret = __mempcpy_chk(d + x, s, n, SPACE - x); break; case 4: ret = memmove(d + x, s, n); break; case 5: ret = __memmove_chk(d + x, s, n, SPACE - x); break; case 6: ret = memset(d + x, v, n); break; default: ret = __memset_chk(d + x, v, n, SPACE - x); }
            if (op >= 6) for (Z i = 0; i < n; i++) m[x + i] = v; else if (op >= 4) { if (y > x) for (Z i = 0; i < n; i++) m[x + i] = m[y + i]; else for (Z i = n; i-- > 0;) m[x + i] = m[y + i]; } else for (Z i = 0; i < n; i++) m[x + i] = s[i];
            end = d + x + (op == 2 || op == 3 ? n : 0);
        } else { Z l = length(c, 5000), q = op >= 12 ? length(c, 5000) : 0, y = place(c, l + 1, 1), w = op == 10 || op == 11 ? n : l + 1 + q, x = place(c, w, 1); u8 *s = a + y; text(c, s, l, 15); s[l] = 0; if (op >= 12) { text(c, d + x, q, 15); d[x + q] = 0; for (Z i = 0; i <= q; i++) m[x + i] = d[x + i]; }
            switch (op) { case 8: ret = (u8 *)strcpy((char *)d + x, (char *)s); break; case 9: ret = (u8 *)stpcpy((char *)d + x, (char *)s); break; case 10: ret = (u8 *)strncpy((char *)d + x, (char *)s, n); break; case 11: ret = (u8 *)stpncpy((char *)d + x, (char *)s, n); break; case 12: ret = (u8 *)strcat((char *)d + x, (char *)s); break; default: ret = (u8 *)strncat((char *)d + x, (char *)s, n); }
            if (op == 10 || op == 11) for (Z i = 0; i < n; i++) m[x + i] = i < l ? s[i] : 0; else { Z k = op == 13 && n < l ? n : l; for (Z i = 0; i < k; i++) m[x + q + i] = s[i]; m[x + q + k] = 0; } end = d + x + (op == 9 ? l : op == 11 ? (n < l ? n : l) : 0); }
        got = ret - d; want = end - d; for (Z i = 0; i < SPACE; i++) if (d[i] != m[i]) { wrong[op]++; break; }
    } else if (op < 26) { // looks for something in a
        Z n = length(c, 5000), y = place(c, n + 1, 1); u8 *s = a + y; int kinds = 1 + rnd(c, 15); text(c, s, n, kinds); s[n] = 0; int v = rnd(c, 4) ? "aAbBzZ\x80\xff@[`{09 ~"[rnd(c, 16)] & 255 : rnd(c, 256); Z k = length(c, 5000); if (k > n) k = rnd(c, 2) ? n + 1 : n; const void *r = 0; Z i; base = s; long none = -1;
        u8 *t = b + place(c, 12, 1); Z tl = rnd(c, 10); text(c, t, tl, kinds); t[tl] = 0;
        switch (op) { case 14: r = memchr(s, v, k); for (i = 0; i < k && s[i] != (u8)v; i++); want = i < k ? (long)i : none; break; case 15: r = rawmemchr(s, 0); for (i = 0; s[i]; i++); want = i; break; case 16: r = memrchr(s, v, k); for (i = k; i > 0 && s[i - 1] != (u8)v; i--); want = (long)i - 1; break;
            case 17: got = strlen((char *)s); want = n; break; case 18: got = strnlen((char *)s, k); want = k < n ? k : n; break; case 19: r = strchr((char *)s, v); for (i = 0; s[i] && s[i] != (u8)v; i++); want = s[i] == (u8)v ? (long)i : none; break; case 20: r = strchrnul((char *)s, v); for (i = 0; s[i] && s[i] != (u8)v; i++); want = i; break;
            case 21: r = strrchr((char *)s, v); want = none; for (i = 0; i <= n; i++) if (s[i] == (u8)v) want = i; break;
            default: { u8 set[256] = { 0 }; for (i = 0; i < tl; i++) set[t[i]] = 1; if (op == 22) { got = strspn((char *)s, (char *)t); for (i = 0; s[i] && set[s[i]]; i++); want = i; } else if (op == 23) { got = strcspn((char *)s, (char *)t); for (i = 0; s[i] && !set[s[i]]; i++); want = i; } else if (op == 24) { r = strpbrk((char *)s, (char *)t); for (i = 0; s[i] && !set[s[i]]; i++); want = s[i] ? (long)i : none; }
                else { r = strstr((char *)s, (char *)t); want = none; for (i = 0; i + tl <= n; i++) { Z j = 0; while (j < tl && s[i + j] == t[j]) j++; if (j == tl) { want = i; break; } } } } }
        if (!(op == 17 || op == 18 || op == 22 || op == 23)) got = r ? (const u8 *)r - s : none;
    } else if (op < 33) { // compares: mostly equal, with a difference somewhere
        Z n = length(c, 5000), y = place(c, n + 1, 1), x = place(c, n + 1, 1); u8 *s = a + y, *t = b + x; text(c, s, n, 15); for (Z i = 0; i < n; i++) t[i] = op >= 31 && rnd(c, 2) ? low(s[i]) : s[i]; s[n] = t[n] = 0; if (n && rnd(c, 4)) t[rnd(c, n)] = op >= 29 && rnd(c, 4) == 0 ? 0 : 1 + rnd(c, 255); if (n && op < 29 && rnd(c, 4) == 0) s[rnd(c, n)] = 0;
        Z k = op < 29 ? n : op == 30 || op == 32 ? length(c, 5000) : (Z)-1, i; for (i = 0; i < k; i++) { int p = op >= 31 ? low(s[i]) : s[i], q = op >= 31 ? low(t[i]) : t[i]; if (p != q) { want = p - q; break; } if (op >= 29 && !p) break; }
        switch (op) { case 26: got = memcmp(s, t, n); break; case 27: got = !!bcmp(s, t, n); want = !!want; break; case 28: got = !!__memcmpeq(s, t, n); want = !!want; break; case 29: got = strcmp((char *)s, (char *)t); break; case 30: got = strncmp((char *)s, (char *)t, k); break; case 31: got = strcasecmp((char *)s, (char *)t); break; default: got = strncasecmp((char *)s, (char *)t, k); } value(c, op, got, want); return;
    } else { // the same with wide characters
        Z n = length(c, 1200), y = place(c, 4 * n + 4, 4), k = length(c, 1200), i; wchar_t *s = (wchar_t *)(a + y), *t = (wchar_t *)(b + place(c, 4 * n + 4, 4)); wide(c, s, n, 1 + rnd(c, 6)); s[n] = 0; wchar_t v = rnd(c, 5) ? (wchar_t[]){ 'a', 'b', 0x7fffffff, -5, 0x100 }[rnd(c, 5)] : 0; const wchar_t *r = 0; long none = -1;
        if (op < 37) { switch (op) { case 33: got = wcslen(s); want = n; break; case 34: got = wcsnlen(s, k); want = k < n ? k : n; break; case 35: r = wcschr(s, v); for (i = 0; s[i] && s[i] != v; i++); want = s[i] == v ? (long)i : none; got = r ? r - s : none; break; default: r = wcsrchr(s, v); want = none; for (i = 0; i <= n; i++) if (s[i] == v) want = i; got = r ? r - s : none; } }
        else if (op < 39 || op == 46) { for (i = 0; i <= n; i++) t[i] = s[i]; if (n && rnd(c, 4)) t[rnd(c, n)] = (wchar_t[]){ 'a', 'c', -7, 0x7ffffff0, op == 46 ? 9 : 0 }[rnd(c, 5)]; Z e = op == 46 ? n : op == 38 ? k : (Z)-1; for (i = 0; i < e; i++) { if (s[i] != t[i]) { want = s[i] > t[i] ? 1 : -1; break; } if (op != 46 && !s[i]) break; } got = op == 37 ? wcscmp(s, t) : op == 38 ? wcsncmp(s, t, k) : wmemcmp(s, t, n); value(c, op, got, want); return; }
        else if (op == 45) { if (k > n) k = n; r = wmemchr(s, v, k); for (i = 0; i < k && s[i] != v; i++); want = i < k ? (long)i : none; got = r ? r - s : none; }
        else { for (i = 0; i < SPACE; i++) d[i] = m[i] = 0x5a ^ i; Z q = op == 43 || op == 44 ? length(c, 1200) : 0, w = op == 41 || op == 42 || op >= 47 ? k : n + 1 + q, x = place(c, 4 * w, 4) / 4; wchar_t *o = (wchar_t *)d + x, *p = (wchar_t *)m + x, *z = 0; if (op == 43 || op == 44) { wide(c, o, q, 6); o[q] = 0; for (i = 0; i <= q; i++) p[i] = o[i]; }
            switch (op) { case 39: z = wcscpy(o, s); break; case 40: z = wcpcpy(o, s); break; case 41: z = wcsncpy(o, s, k); break; case 42: z = wcpncpy(o, s, k); break; case 43: z = wcscat(o, s); break; case 44: z = wcsncat(o, s, k); break; case 47: z = wmemset(o, v, k); break; default: z = __wmemset_chk(o, v, k, SPACE / 4 - x); }
            if (op >= 47) for (i = 0; i < k; i++) p[i] = v; else if (op == 41 || op == 42) for (i = 0; i < k; i++) p[i] = i < n ? s[i] : 0; else { Z e = op == 44 && k < n ? k : n; for (i = 0; i < e; i++) p[q + i] = s[i]; p[q + e] = 0; } got = z - o; want = op == 40 ? n : op == 42 ? (k < n ? k : n) : 0; for (i = 0; i < SPACE; i++) if (d[i] != m[i]) { wrong[op]++; break; } } }
    if (got != want) wrong[op]++;
}
static Ctx *context(uint64_t r);
static void *small(void *x) { long k = (long)x; Ctx *c = context(88172645463325252ull + k * 977); long after = 0; while (after < 40000) { for (int op = 0; op < OPS; op++) one(c, op); small_rounds[k]++; if (go) after += OPS; } return 0; }
// Long calls, so that a freeze finds the thread inside one. Every eighth is checked.
static void *big(void *x) { long k = (long)x; enum { L = 4 << 20 }; uint64_t *a = mmap(0, L + 4096, 3, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0), *b = mmap(0, L + 4096, 3, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0); uint64_t r = 7 + k; for (long i = 0; i < L / 8; i++) { r = r * 6364136223846793005ull + 1442695040888963407ull; a[i] = r | 0x0101010101010101ull; } int after = 0;
    while (after < 24) { Z off = 8 * (big_rounds[k] % 64), n = L - 1024; u8 *s = (u8 *)a + off, *t = (u8 *)b; int bad = 0; for (int i = 0; i < 8; i++) { if (k) { bad |= strlen((char *)a) < L; bad |= memcmp(s, s, n) != 0; bad |= memrchr(s, 0, n) != 0; } else { memset(t, i, n); memmove(t, s, n); } }
        if (!k) for (Z i = 0; i < n / 8; i++) if (((volatile uint64_t *)t)[i] != a[off / 8 + i]) { bad = 1; break; } wrong[OPS] += bad; big_rounds[k]++; if (go) after++; } return 0; }
static const int COMPARE[] = { 26, 29, 30, 31, 32, 37, 38, 46 }; enum { KINDS = 8, MANY = 4000 }; static int before[KINDS][MANY];
static Ctx *context(uint64_t r) { Ctx *c = malloc(sizeof *c); c->a = space(); c->b = space(); c->d = space(); c->r = r; return c; }
int main(void) { Ctx *c = context(1); for (int k = 0; k < KINDS; k++) for (int i = 0; i < MANY; i++) { c->r = 1000003ull * (i + 1); one(c, COMPARE[k]); before[k][i] = c->said; } // on the CPU before
    { FILE *o = fopen("values", "w"); for (int k = 0; k < KINDS; k++) for (int i = 0; i < MANY; i++) fprintf(o, "%s %d %d\n", NAMES[COMPARE[k]], i, before[k][i]); fclose(o); } // to compare runs with each other
    pthread_t t[4]; for (long i = 0; i < 4; i++) pthread_create(&t[i], 0, i < 2 ? small : big, (void *)(i % 2)); while (access("go", F_OK)) usleep(5000); go = 1; for (int i = 0; i < 4; i++) pthread_join(t[i], 0);
    long w = wrong[OPS], v = 0; FILE *e = fopen("detail", "w"); for (int k = 0; k < KINDS; k++) { long n = 0; for (int i = 0; i < MANY; i++) { c->r = 1000003ull * (i + 1); one(c, COMPARE[k]); if (before[k][i] != c->said && !n++) fprintf(e, "%s, comparison %d: %d before, %ld now\n", NAMES[COMPARE[k]], i, before[k][i], c->said); } if (n) fprintf(e, "%s: %ld of %d values changed\n", NAMES[COMPARE[k]], n, MANY); v += n; }
    fprintf(e, "rounds %ld %ld, long %ld %ld, wrong in long ones %ld\n", small_rounds[0], small_rounds[1], big_rounds[0], big_rounds[1], w); for (int i = 0; i < OPS; i++) { if (wrong[i] || other[i]) fprintf(e, "%s: %ld wrong, %ld that are not the plain difference\n", NAMES[i], wrong[i], other[i]); w += wrong[i]; } fclose(e);
    FILE *o = fopen("result", "w"); fprintf(o, "wrong: %ld, changed values: %ld\n", w, v); return fclose(o); }
