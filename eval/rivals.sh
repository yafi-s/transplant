#!/usr/bin/env bash
# The other tools. Intel SDE comes straight from Intel's public download server and is never stored or passed on by this project.
# Its manual says: "free of charge for any type of use, under the terms of the Intel Simplified Software License". Dr.avx (BSD) is built in the prefix job.
set -euxo pipefail
sudo mkdir -p /opt/rivals/sde; curl -fsSL -o /tmp/sde.txz https://downloadmirror.intel.com/934942/sde-external-10.17.0-2026-12-02-lin.tar.xz; echo "3e09681a4580a9385fb9446b949797ac2a36478aa0af6486ccab96481361035c  /tmp/sde.txz" | sha256sum -c; sudo tar -C /opt/rivals/sde --strip-components=1 -xJf /tmp/sde.txz; rm /tmp/sde.txz
sudo tar -C / --zstd -xf dravx.tar.zst; ls /opt/rivals/dravx
echo 0 | sudo tee /proc/sys/kernel/yama/ptrace_scope
