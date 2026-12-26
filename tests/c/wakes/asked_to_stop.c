// Frozen while it runs. After the wake the tool is sent SIGTERM, as by `docker stop`: that is meant for the program, which cleans up and ends with 5
#include "../arrive/many.h"
static void h(int s) { int w = !good(3, 4); FILE *o = fopen("out", "w"); fprintf(o, w ? "wrong\n" : "cleaned up\n"); fclose(o); _exit(5); }
int main(void) { signal(SIGTERM, h); while (access("go", F_OK)) usleep(50000); good(1, 2); fclose(fopen("ready", "w")); for (;;) pause(); }
