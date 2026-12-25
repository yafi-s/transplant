// Frozen before it has loaded its library. After the wake it loads the one named in the file `which`. Expected in every wake: upper half 0 0 0 0
#include "../arrive/many.h"
#include <dlfcn.h>
#include <ucontext.h>
static void *to; static void h(int s, siginfo_t *i, void *u) { ((ucontext_t *)u)->uc_mcontext.gregs[REG_RIP] = (long)to; }
int main(void) { char dir[4096]; getcwd(dir, sizeof dir); while (access("go", F_OK)) usleep(50000); good(0, 1); char name[64] = { 0 }; int f = open("which", O_RDONLY); read(f, name, 9); close(f);
    void *l = dlopen(name, RTLD_NOW); void (*start)(void *, long *) = dlsym(l, "start"); to = dlsym(l, "landing"); struct sigaction a = { .sa_sigaction = h, .sa_flags = SA_SIGINFO }; sigaction(SIGSEGV, &a, 0);
    long out[8] = { 7, 7, 7, 7 }; start(0, out); FILE *o = fopen("out", "w"); fprintf(o, "upper half %ld %ld %ld %ld\n", out[0], out[1], out[2], out[3]); fclose(o); return 0; }
