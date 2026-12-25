// a child with a memory of its own that its parent waits for, while another thread of the parent has functions translated
// flags: -O2 -w
//> thread: 0 wrong
//> child 0
#include "many.h"
static void *b(void *_) { ms(60); int w = 0; for (int i = 0; i < 100; i++) w += !good(i, 5); printf("thread: %d wrong\n", w); fflush(stdout); return 0; }
int main(void) { good(200, 1); pthread_t t; pthread_create(&t, 0, b, 0); ms(20); int p = syscall(SYS_clone, CLONE_VFORK | SIGCHLD, 0, 0, 0, 0); if (!p) { ms(150); int w = 0; for (int i = 0; i < N; i++) w += !good(i, 5); _exit(w != 0); } int s; waitpid(p, &s, 0); pthread_join(t, 0); printf("child %x\n", s); return 0; }
