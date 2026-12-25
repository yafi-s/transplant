// fresh_choice NAME OFFSET ...: is this (an offset in libc) what a program started here gets for NAME? For the pairs that the tool prints: "strlen 0xA -> 0xB"
#define _GNU_SOURCE
#include <dlfcn.h>
#include <link.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static unsigned long base; static int cb(struct dl_phdr_info *i, size_t s, void *d) { if (strstr(i->dlpi_name, "libc.so")) base = i->dlpi_addr; return 0; }
int main(int c, char **v) { dl_iterate_phdr(cb, 0); int bad = 0, n = 0; for (int k = 1; k + 1 < c; k += 2) { void *p = dlsym(RTLD_DEFAULT, v[k]); if (!p) { printf("%s not found\n", v[k]); continue; } n++; if ((unsigned long)p - base != strtoul(v[k + 1], 0, 16)) { bad++; printf("%s: exchanged for %s, a fresh program uses %#lx\n", v[k], v[k + 1], (unsigned long)p - base); } } printf("%d of %d as in a fresh program\n", n - bad, n); }
