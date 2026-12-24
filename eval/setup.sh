#!/usr/bin/env bash
# CRIU and the prefix on a fresh runner. Expects prefix.tar.zst in the current directory.
set -euxo pipefail
sudo add-apt-repository -y ppa:criu/ppa >/dev/null 2>&1; sudo apt-get update -qq; sudo apt-get install -y -qq criu zstd >/dev/null; sudo criu --version
sudo rm -rf /opt/t; sudo tar -C / --zstd -xf prefix.tar.zst; rm prefix.tar.zst; sudo chown -R root /opt/t; df -h / /mnt
