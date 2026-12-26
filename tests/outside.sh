#!/bin/bash
# Whoever starts a program with the tool instead of directly should not notice: signals reach it, its exit code comes back, and it inherits what it would inherit.
# usage: outside.sh TRANSPLANT
T=$(realpath "$1"); D=$(mktemp -d); trap 'rm -rf "$D"' EXIT; cd "$D" || exit 2; bad=0
say() { if [ "$2" = "$3" ]; then echo "ok    $1"; else bad=$((bad + 1)); echo "FAIL  $1: $(echo $2) instead of $(echo $3)"; fi; }
cat > orderly <<'X'
#!/bin/bash
trap 'echo "cleaned up after $(cat which)"; exit 5' TERM INT HUP USR1; echo ready > ready; while :; do sleep 0.05; done
X
chmod +x orderly
# Start it in a process group of its own, send a signal to what we have started, and see what comes back. (Without `set -m` a job in the background ignores SIGINT.)
set -m
sent() { echo $1 > which; rm -f ready; "${@:2}" > got 2> /dev/null & P=$!; for i in $(seq 100); do [ -e ready ] && break; sleep 0.05; done; kill -$1 $P; wait $P; e=$?; echo "$(cat got) exit $e"; }
for s in TERM INT HUP USR1; do say "a handler for SIG$s" "$(sent $s "$T" run -- ./orderly)" "$(sent $s ./orderly)"; done
cat > sleeper <<'X'
#!/bin/bash
echo ready > ready; exec sleep 20
X
chmod +x sleeper; say "ended by SIGTERM" "$(sent TERM "$T" run -- ./sleeper)" "$(sent TERM ./sleeper)"
# As with Ctrl-C on a terminal: the whole group gets it, and the program must not get it twice.
cat > counts.c <<'X'
#include <signal.h>
#include <stdio.h>
#include <unistd.h>
static volatile int n; static void h(int s) { n++; }
int main(void) { signal(SIGINT, h); fclose(fopen("ready", "w")); for (int i = 0; i < 40; i++) usleep(20000); printf("%d", n); return 0; }
X
gcc -O1 -o counts counts.c || exit 2
cat > terminal.py <<'X'
import os, pty, sys, time
p, f = pty.fork()
if p == 0: os.execv(sys.argv[1], sys.argv[1:])
while not os.path.exists("ready"): time.sleep(0.02)
time.sleep(0.1); os.write(f, b"\x03"); o = b""
while True:
    try: b = os.read(f, 999)
    except OSError: break
    if not b: break
    o += b
print(o.decode().replace("^C", ""), "exit", os.waitstatus_to_exitcode(os.waitpid(p, 0)[1]))
X
rm -f ready; a=$(python3 terminal.py "$PWD/counts"); rm -f ready; say "Ctrl-C arrives once" "$(python3 terminal.py "$T" run -- "$PWD/counts")" "$a"
say "ignored signals are inherited" "$(trap '' INT TERM PIPE HUP USR2; "$T" run -- grep SigIgn /proc/self/status)" "$(trap '' INT TERM PIPE HUP USR2; grep SigIgn /proc/self/status)"
say "nothing else is ignored" "$("$T" run -- grep SigIgn /proc/self/status)" "$(grep SigIgn /proc/self/status)"
blocked='import os, signal, sys; signal.pthread_sigmask(signal.SIG_BLOCK, [signal.SIGUSR1, signal.SIGWINCH]); os.execvp(sys.argv[1], sys.argv[1:])'
say "blocked signals are inherited" "$(python3 -c "$blocked" "$T" run -- grep SigBlk /proc/self/status)" "$(python3 -c "$blocked" grep SigBlk /proc/self/status)"
code() { "$@" > /dev/null 2>&1; echo $?; }; echo x > plain
say "exit code" "$(code "$T" run -- bash -c 'exit 7')" 7; say "ends by SIGSEGV" "$(code "$T" run -- bash -c 'kill -SEGV $$')" 139; say "no such program" "$(code "$T" run -- ./nothing)" 127; say "not executable" "$(code "$T" run -- ./plain)" 126
echo "$bad fail"; exit $((bad > 0))
