#!/bin/bash
# Corre cargo para el runtime zrrt dentro de la VM de Lima "zerulean" (Rust no vive en el Mac).
# La VM ve el repo en solo lectura: se copia el crate a la VM y se compila ahí.
# Uso: compiler/internal/zrrt/run-vm.sh test --release -- --nocapture
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
VM="${ZERULEAN_LIMA_VM:-zerulean}"
limactl shell "$VM" -- bash -lc "mkdir -p ~/zrrt-dev && rsync -a --delete --exclude target '$HERE/' ~/zrrt-dev/zrrt/ && cd ~/zrrt-dev/zrrt && cargo $*"
