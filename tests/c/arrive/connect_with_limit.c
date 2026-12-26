// connect with a time limit (SO_SNDTIMEO) waits until there is room, whatever we do meanwhile, and says what it always says when the limit has passed
// flags: -O2 -w
//> unix, limit 20 s: connected
//> tcp, limit 20 s: connected
//> unix, limit 0.2 s: Resource temporarily unavailable
//> tcp, limit 0.2 s: Operation now in progress
#include "many.h"
#include <sys/socket.h>
#include <sys/un.h>
#include <sys/time.h>
#include <netinet/in.h>
#include <arpa/inet.h>
static volatile int stop; static void *fresh(void *p) { for (int n = 0; !stop && n < 200; n++) { good(n, 1); ms(10); } return 0; }
static void test(const char *name, struct sockaddr *a, socklen_t n, int limited) {
    struct timeval tv = { limited ? 0 : 20, limited ? 200000 : 0 }; int l = socket(a->sa_family, SOCK_STREAM, 0); bind(l, a, n); listen(l, 0); getsockname(l, a, &n); int f[4]; f[0] = socket(a->sa_family, SOCK_STREAM, 0); connect(f[0], a, n); // the queue is full now
    int k = fork(); if (!k) { ms(limited ? 3000 : 300); for (int i = 0; i < 2; i++) accept(l, 0, 0); pause(); }
    int s = socket(a->sa_family, SOCK_STREAM, 0); setsockopt(s, SOL_SOCKET, SO_SNDTIMEO, &tv, sizeof tv); stop = 0; pthread_t t; pthread_create(&t, 0, fresh, 0); double b = now(); errno = 0; int r = connect(s, a, n); int e = errno; double d = now() - b; stop = 1; pthread_join(t, 0);
    printf("%s, limit %s s: %s%s\n", name, limited ? "0.2" : "20", r == 0 ? "connected" : strerror(e), limited && (d < .199 || d > 2) ? ", at the wrong time" : ""); fflush(stdout); kill(k, 9); waitpid(k, 0, 0); close(l); close(s); close(f[0]); }
int main(void) { good(255, 1); for (int lim = 0; lim < 2; lim++) { struct sockaddr_un u = { AF_UNIX }; u.sun_path[0] = 0; sprintf(u.sun_path + 1, "rev4-%d-%d", getpid(), lim); test("unix", (void *)&u, sizeof(sa_family_t) + 1 + strlen(u.sun_path + 1), lim);
    struct sockaddr_in i = { AF_INET, 0, { htonl(INADDR_LOOPBACK) } }; test("tcp", (void *)&i, sizeof i, lim); } return 0; }
