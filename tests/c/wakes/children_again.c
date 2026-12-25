// Frozen before it does anything. After the wake it starts eighty children, one after the other, that use AVX-512: they go on themselves, become another program (by way of fork or
// vfork), or have threads. From the middle on it uses AVX-512 itself. In the next wake the children have the same process numbers, and what the tool has kept about them is there from
// their beginning. In every other wake the kinds are shifted by one: then what has been kept is about something else.
#include "../arrive/many.h"
static int some(int k) { int w = 0; for (int i = 0; i < 6; i++) w |= !good((k % 4) * 6 + i, i); return w; }
static void *thread(void *p) { return (void *)(long)some((long)p); }
int main(int c, char **v) { if (c > 1) return some(atoi(v[1])); while (access("go", F_OK)) usleep(50000); int right = 0, shift = 0; FILE *f = fopen("shift", "r"); if (f) { fscanf(f, "%d", &shift); fclose(f); } f = fopen("shift", "w"); fprintf(f, "%d", !shift); fclose(f);
    for (int k = 0; k < 80; k++) { FILE *n = fopen("/proc/sys/kernel/ns_last_pid", "w"); fprintf(n, "%d", 5000 + 4 * k); fclose(n); char a[9]; sprintf(a, "%d", k); int kind = (k + shift) % 4, p = kind == 2 ? vfork() : fork();
        if (!p) { if (kind == 1 || kind == 2) { execl("./prog", "prog", a, (char *)0); _exit(99); } long w = 0; if (kind == 3) { pthread_t t; pthread_create(&t, 0, thread, (void *)(long)(k + 1)); w = some(k); void *r; pthread_join(t, &r); w |= (long)r; } else w = some(k); _exit(w); }
        int s = -1; waitpid(p, &s, 0); right += s == 0; if (k >= 40) right -= some(k); }
    FILE *o = fopen("out", "w"); fprintf(o, "%d of 80 children right\n", right); fclose(o); return 0; }
