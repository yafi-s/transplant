#!/usr/bin/env bash
# Fetch CRIU's packages once, so that every machine of a run uses the same build and the package server can fail only here.
set -euxo pipefail
for n in 1 2 3 4 5 6; do rm -rf criu; mkdir criu; sudo rm -f /var/cache/apt/archives/*.deb
  if sudo add-apt-repository -y ppa:criu/ppa >/dev/null 2>&1 && sudo apt-get update -qq && sudo apt-get install -y -qq --download-only criu >/dev/null && cp /var/cache/apt/archives/*.deb criu/ && ls criu/criu_*.deb; then tar cf criu.tar criu; ls -la criu; exit 0; fi; sleep $((n * 20)); done; exit 1
