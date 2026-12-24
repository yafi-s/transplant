export LC_ALL=C PYTHONPATH=/opt/t/w PYTHONHASHSEED=0 PYTHONDONTWRITEBYTECODE=1 LD_LIBRARY_PATH=/opt/t/lib OMP_NUM_THREADS=2 OPENBLAS_NUM_THREADS=2 HOME=/opt/t PATH=/opt/t/bin:$PATH
ALL="bash_loop perl_text py_idle py_json py_sqlite np_blas np_sort torch_mlp node_json"
cmd() { case $1 in bash_loop) echo /opt/t/bin/bash /opt/t/w/bash_loop.sh;; perl_text) echo /opt/t/bin/perl /opt/t/w/perl_text.pl;; node_json) echo /opt/t/lib/ld-linux-x86-64.so.2 --library-path /opt/t/lib /opt/t/bin/node /opt/t/w/node_json.js;; *) echo /opt/t/python/bin/python3.12 /opt/t/w/$1.py;; esac; }
criu_install() { sudo add-apt-repository -y ppa:criu/ppa >/dev/null 2>&1; sudo apt-get update -qq; sudo apt-get install -y -qq criu zstd >/dev/null; sudo criu --version; }
has512() { grep -q avx512f /proc/cpuinfo; }
model() { grep -m1 'model name' /proc/cpuinfo | sed 's/.*: //; s/ *$//'; }
pid_of() { for p in $(pgrep -f "/opt/t/w/$1"); do case "$(sudo readlink /proc/$p/exe)" in /opt/t/*) echo $p; return;; esac; done; }
