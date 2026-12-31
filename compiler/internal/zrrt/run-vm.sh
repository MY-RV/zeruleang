#!/bin/bash
# Runs cargo for the zrrt runtime inside the optional "zerulean" Lima VM. With Rust installed, run cargo here directly.
# The VM sees the repository read-only: the crate is copied into the VM and built there.
# Usage: compiler/internal/zrrt/run-vm.sh test --release -- --nocapture
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
VM="${ZERULEAN_LIMA_VM:-zerulean}"
limactl shell "$VM" -- bash -lc "mkdir -p ~/zrrt-dev && rsync -a --delete --exclude target '$HERE/' ~/zrrt-dev/zrrt/ && cd ~/zrrt-dev/zrrt && cargo $*"
