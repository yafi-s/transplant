// a blocking write, or a recv with MSG_WAITALL, is complete if no signal with a handler has come (pipe(7), recv(2)): not cut short by a child that ends or by our own work. With a handler it is cut short
// flags: -O2 -w
//> a child ends: write to a pipe complete, right; write to a socket complete, right; recv with MSG_WAITALL complete, right
//> new functions: write to a pipe complete, right; write to a socket complete, right; recv with MSG_WAITALL complete, right
//> a handler runs: write to a pipe cut short, right
//> not blocking: write to a pipe cut short, right
#include "many.h"
#include <sys/socket.h>
#define BIG (4 << 20)
static char *buf; static volatile int stop, hits; static void h(int s) { hits++; }
static void *fresh(void *p) { for (int n = 0; !stop && n < 200; n++) { if (!good(n, 1)) printf("wrong\n"); ms(5); } return 0; }
// What comes is numbered, so that something left out or sent twice shows. The reader says at the end how much it got, and whether that was right.
static void slow_reader(int fd, int tell) { static unsigned char b[65536]; long at = 0, bad = 0; ms(50); for (;;) { int n = read(fd, b, sizeof b); if (n <= 0) break; for (int i = 0; i < n; i++) bad += b[i] != (unsigned char)((at + i) * 7 >> 3); at += n; ms(1); } long r[2] = { at, bad }; write(tell, r, sizeof r); _exit(0); }
static void slow_writer(int fd) { static char b[65536]; for (long i = 0; i < BIG / 65536; i++) { for (long j = 0; j < sizeof b; j++) b[j] = (i * sizeof b + j) * 7 >> 3; char *p = b; int left = sizeof b; while (left > 0) { int n = write(fd, p, left); if (n <= 0) _exit(1); p += n; left -= n; } ms(2); } pause(); _exit(0); }
static void one(const char *name, int kind, int how) {
    int p[2], q[2], k; pipe(q); if (kind == 0) pipe(p); else { socketpair(AF_UNIX, SOCK_STREAM, 0, p); if (kind == 1) { int t = p[0]; p[0] = p[1]; p[1] = t; } }
    k = fork(); if (!k) { if (kind == 2) { close(p[0]); slow_writer(p[1]); } else { close(p[1]); slow_reader(p[0], q[1]); } }
    int quick = 0; pthread_t t; if (how == 1) { stop = 0; pthread_create(&t, 0, fresh, 0); } else { int me = getpid(); quick = fork(); if (!quick) { close(p[0]); close(p[1]); ms(80); if (how == 2) kill(me, SIGUSR1); _exit(0); } } if (how == 3) fcntl(p[1], F_SETFL, O_NONBLOCK);
    if (kind == 2) memset(buf, 1, BIG); else for (long i = 0; i < BIG; i++) buf[i] = i * 7 >> 3; long r = kind == 2 ? recv(p[0], buf, BIG, MSG_WAITALL) : write(p[1], buf, BIG), bad = 0; stop = 1; if (how == 1) pthread_join(t, 0); else waitpid(quick, 0, 0);
    if (kind == 2) for (long i = 0; i < r; i++) bad += buf[i] != (char)(i * 7 >> 3); else { close(p[1]); long got[2] = { 0, 1 }; read(q[0], got, sizeof got); bad = got[0] != r || got[1]; }
    close(p[0]); if (kind == 2) close(p[1]); close(q[0]); close(q[1]); kill(k, 9); waitpid(k, 0, 0); printf("%s %s, %s", name, r == BIG ? "complete" : r > 0 ? "cut short" : "failed", bad ? "WRONG" : "right"); }
int main(void) { signal(SIGPIPE, SIG_IGN); signal(SIGUSR1, h); buf = malloc(BIG); good(255, 1);
    for (int how = 0; how < 2; how++) { printf(how ? "new functions: " : "a child ends: "); one("write to a pipe", 0, how); printf("; "); one("write to a socket", 1, how); printf("; "); one("recv with MSG_WAITALL", 2, how); printf("\n"); fflush(stdout); }
    printf("a handler runs: "); one("write to a pipe", 0, 2); printf("\nnot blocking: "); one("write to a pipe", 0, 3); printf("\n"); return 0; }
