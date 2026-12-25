// the same as exact_signals for a loop that does not touch memory. Not in the default list: whether this has to be exact is an open decision
// flags: -O1
//> outside the loop: 0
//> general registers changed: 0
//> xmm registers changed: 0
//> backtraces that do not reach main: 0
//> enough signals: yes
#define LOOP " vpaddb %%zmm16, %%zmm17, %%zmm18%{%%k1%}\n vpcmpeqb %%zmm17, %%zmm18, %%k2\n vpaddd %%zmm17, %%zmm18, %%zmm19\n vpcompressd %%zmm17, %%zmm18%{%%k1%}\n kortestq %%k2, %%k1\n"
#include "exact_signals.c"
