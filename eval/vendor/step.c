// Run a program one instruction at a time between its first and second SIGUSR1, and list every approximate reciprocal instruction it executes, with module and
// offset. step PROGRAM ARGS...     gcc -O2 step.c -o step
#define _GNU_SOURCE
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ptrace.h>
#include <sys/uio.h>
#include <sys/user.h>
#include <sys/wait.h>
#include <unistd.h>
static struct { uint64_t ip, n; char s[24]; } H[4096]; static int nh;
static const char *kind(const uint8_t *b) {
  static const char *n[2][2] = {{"rsqrtps", "rcpps"}, {"rsqrtss", "rcpss"}}; int i = 0, s = 0;
  if (b[0] == 0xc5 && (b[2] == 0x52 || b[2] == 0x53)) return (b[1] & 3) == 2 ? (b[2] & 1 ? "vrcpss" : "vrsqrtss") : (b[1] & 3) == 0 ? (b[2] & 1 ? "vrcpps" : "vrsqrtps") : 0;
  if (b[0] == 0xc4 && (b[1] & 31) == 1 && (b[3] == 0x52 || b[3] == 0x53)) return (b[2] & 3) == 2 ? (b[3] & 1 ? "vrcpss" : "vrsqrtss") : (b[2] & 3) == 0 ? (b[3] & 1 ? "vrcpps" : "vrsqrtps") : 0;
  if (b[0] == 0x62 && (b[1] & 7) == 2 && (b[2] & 3) == 1) { static const char *e[] = {"vrcp14p", "vrcp14s", "vrsqrt14p", "vrsqrt14s"}; if (b[4] >= 0x4c && b[4] <= 0x4f) return e[b[4] - 0x4c]; if (b[4] == 0xca || b[4] == 0xcb) return "vrcp28"; if (b[4] == 0xcc || b[4] == 0xcd) return "vrsqrt28"; }
  if (b[i] == 0xf3) s = 1, i++; if ((b[i] & 0xf0) == 0x40) i++; if (b[i] == 0x0f && (b[i + 1] == 0x52 || b[i + 1] == 0x53)) return n[s][b[i + 1] & 1]; return 0;
}
int main(int c, char **v) {
  pid_t p = fork(); if (!p) { ptrace(PTRACE_TRACEME, 0, 0, 0); execvp(v[1], v + 1); _exit(127); }
  int st, on = 0; uint64_t steps = 0; waitpid(p, &st, 0);
  for (;;) {
    int sig = WSTOPSIG(st); if (sig == SIGTRAP) sig = 0;
    if (sig == SIGUSR1) { sig = 0; if (on) break; on = 1; }
    if (on) { struct user_regs_struct r; ptrace(PTRACE_GETREGS, p, 0, &r); uint8_t b[16] = {0}; struct iovec l = {b, 16}, m = {(void *)r.rip, 16}; if (process_vm_readv(p, &l, 1, &m, 1, 0) < 16) { m.iov_len = l.iov_len = 6; process_vm_readv(p, &l, 1, &m, 1, 0); } steps++; const char *k = kind(b);
      if (k) { int i = 0; while (i < nh && H[i].ip != r.rip) i++; if (i == nh && nh < 4096) { H[nh].ip = r.rip; strcpy(H[nh++].s, k); } if (i < 4096) H[i].n++; } }
    ptrace(on ? PTRACE_SINGLESTEP : PTRACE_CONT, p, 0, sig); if (waitpid(p, &st, 0) < 0 || WIFEXITED(st) || WIFSIGNALED(st)) { printf("ended early\n"); return 1; }
  }
  printf("steps %lu\n", steps); char q[64]; snprintf(q, 64, "/proc/%d/maps", p); char line[600]; FILE *f = fopen(q, "r");
  while (fgets(line, 600, f)) { uint64_t a, b, o; char path[512] = "anonymous"; if (sscanf(line, "%lx-%lx %*s %lx %*s %*s %511s", &a, &b, &o, path) < 3) continue; for (int i = 0; i < nh; i++) if (H[i].ip >= a && H[i].ip < b) printf("%s x%lu %s file+0x%lx\n", H[i].s, H[i].n, path, H[i].ip - a + o); }
  kill(p, SIGKILL);
}
