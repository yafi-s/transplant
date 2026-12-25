// constants in generated code are replaced later, as HotSpot's garbage collector does with compressed object addresses in cmp and mov
// flags: -O1
#define _GNU_SOURCE
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include <sys/mman.h>
int main(void) { unsigned char *p = mmap(0, 4096, 7, MAP_PRIVATE|MAP_ANONYMOUS, -1, 0); extern unsigned char jit_code[], jit_end[], jit_cmp[], jit_mov[], jit_load[]; memcpy(p, jit_code, jit_end - jit_code); int out = 0; uint32_t (*f)(uint32_t, int *) = (void *)p;
  for (uint32_t obj = 0x11110000; obj < 0x11110005; obj++) { memcpy(p + (jit_load - jit_code) - 4, &obj, 4); memcpy(p + (jit_cmp - jit_code) - 4, &obj, 4); memcpy(p + (jit_mov - jit_code) - 4, &obj, 4); out = 0; uint32_t r = f(obj, &out); printf("object %x: loaded %s, found equal: %s, stored %x\n", obj, r >> 1 == (obj & 0x7fffffff) ? "right" : "wrong", r & 1 ? "yes" : "no", out); } return 0; }
