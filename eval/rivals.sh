#!/usr/bin/env bash
# The other tools. Dr.avx (BSD, parts LGPL 2.1; built from commit 5ad5201 in the prefix job) is always used.
# Intel SDE is off unless SDE_ACCEPTED=1. Its licence (Intel Simplified Software License) has an indemnity clause, so whoever runs this decides for
# themselves. It would come straight from Intel's server and must never enter an artifact, a cache or the repository.
set -euxo pipefail
sudo mkdir -p /opt/rivals; sudo tar -C / --zstd -xf dravx.tar.zst; ls /opt/rivals/dravx; find /opt/rivals/dravx -name 'libdynamorio*' -o -name 'libdrpreload*'
if [ "${SDE_ACCEPTED:-}" = 1 ]; then
  sudo mkdir -p /opt/rivals/sde; curl -fsSL -o /tmp/sde.txz https://downloadmirror.intel.com/934942/sde-external-10.17.0-2026-12-02-lin.tar.xz; echo "3e09681a4580a9385fb9446b949797ac2a36478aa0af6486ccab96481361035c  /tmp/sde.txz" | sha256sum -c; sudo tar -C /opt/rivals/sde --strip-components=1 -xJf /tmp/sde.txz; rm /tmp/sde.txz
fi
echo 0 | sudo tee /proc/sys/kernel/yama/ptrace_scope
