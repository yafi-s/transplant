// a process ends while the supervisor is translating for one of its threads: the supervisor must not wait for that thread for ever
// flags: -O1
//> 60 of 60 ended as they should
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/wait.h>
#include <unistd.h>
#include "fresh.h"
static void *th(void *p) { for (int k = 0; k < NF; k++) fresh[k](k); for (;;) pause(); return p; }
int main(int c, char **v) { if (c > 1) { pthread_t t; pthread_create(&t, 0, th, 0); usleep(atoi(v[1])); exit(7); }
  int good = 0; for (int i = 0; i < 60; i++) { char us[20]; sprintf(us, "%d", 3000 + i * 700); pid_t p = fork(); if (!p) { execl(v[0], v[0], us, (char *)0); _exit(1); } int st; waitpid(p, &st, 0); good += WIFEXITED(st) && WEXITSTATUS(st) == 7; } printf("%d of 60 ended as they should\n", good); return 0; }
