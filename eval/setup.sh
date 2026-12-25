#!/usr/bin/env bash
# CRIU and the prefix on a fresh runner. Expects prefix.tar.zst and criu.tar in the current directory.
set -euxo pipefail
tar xf criu.tar; for n in 1 2 3 4 5; do sudo apt-get install -y -qq ./criu/*.deb >/dev/null && break; sleep 15; sudo apt-get update -qq || true; done; sudo criu --version; command -v zstd
sudo rm -rf /opt/t; sudo tar -C / --zstd -xf prefix.tar.zst; rm prefix.tar.zst; sudo chown -R root /opt/t; df -h / /mnt
