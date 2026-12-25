// another library is loaded where one was unloaded
#include <dlfcn.h>
#include <stdio.h>
int main() { const char *n[] = { "./liba.so", "./libb.so" }; for (int k = 0; k < 4; k++) { void *l = dlopen(n[k & 1], RTLD_NOW); int (*f)(int) = dlsym(l, "f"); int r = 0; for (int i = 0; i < 20; i++) r = f(1); printf("%s at %p: %d\n", n[k & 1], f, r); dlclose(l); } }
