// the first two threads have ended when the third one loads libraries and uses new functions: what the tool does in the name of the process must not depend on them
// flags: -O2 -w
//> second done, 0 wrong
//> libraries loaded: 2
//> third done, 0 wrong
#include "many.h"
#include <dlfcn.h>
static pthread_t two; static void *c(void *_) { pthread_join(two, 0); ms(50); int w = 0; printf("libraries loaded: %d\n", !!dlopen("libutil.so.1", RTLD_NOW) + !!dlopen("libresolv.so.2", RTLD_NOW)); for (int i = 100; i < N; i++) w += !good(i, 5); printf("third done, %d wrong\n", w); fflush(stdout); _exit(0); }
static void *b(void *_) { ms(100); int w = 0; for (int i = 0; i < 100; i++) w += !good(i, 5); printf("second done, %d wrong\n", w); fflush(stdout); return 0; }
int main(void) { pthread_t t; pthread_create(&two, 0, b, 0); pthread_create(&t, 0, c, 0); pthread_exit(0); }
