// handlers that are left with siglongjmp never return: what was set aside for them has to be used again
// flags: -O1
//> memory stays bounded: yes
#include <setjmp.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "fresh.h"
static sigjmp_buf jb; static void on(int s) { siglongjmp(jb, s); }
static long size(void) { FILE *f = fopen("/proc/self/status", "r"); char l[200]; long v = 0; while (fgets(l, 200, f)) if (!strncmp(l, "VmSize:", 7)) v = atol(l + 7); fclose(f); return v; }
int main(void) { fresh[0](1); signal(SIGUSR1, on); long first = 0; for (int r = 0; r < 4; r++) { for (volatile int i = 0; i < 3000; i++) if (!sigsetjmp(jb, 1)) raise(SIGUSR1); if (!r) first = size(); }
  long more = size() - first; if (more < 8192) puts("memory stays bounded: yes"); else printf("memory stays bounded: no, %ld kB more after 9000 handlers\n", more); return 0; }
