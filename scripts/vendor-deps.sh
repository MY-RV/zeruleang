#!/bin/bash
# Descarga (una vez, con red) los crates que puede usar el Rust generado por zer y los deja en
# ~/.cache/zerulean/vendor para compilar sin red (cargo --offline + source replacement).
# cargo corre DENTRO de la VM de Lima "zerulean" (Rust no vive en el Mac). La VM ve el vendor en solo
# lectura: descarga en su propio disco y lo manda al Mac como tar por stdout.
# Uso: scripts/vendor-deps.sh
set -euo pipefail
VM="${ZERULEAN_LIMA_VM:-zerulean}"
DEST="$HOME/.cache/zerulean/vendor"
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
limactl shell "$VM" -- bash -s <<'SCRIPT' | tar -x -f - -C "$STAGE"
set -eu
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
mkdir -p "$TMP/src"
cat > "$TMP/Cargo.toml" <<'TOML'
[package]
name = "zr_vendor"
version = "0.0.0"
edition = "2021"

[dependencies]
tokio = { version = "1", features = ["rt-multi-thread", "net"] }
axum = "0.8"
strsim = "0.11"
TOML
echo 'fn main() {}' > "$TMP/src/main.rs"
"$HOME/.cargo/bin/cargo" vendor --quiet --manifest-path "$TMP/Cargo.toml" "$TMP/vendor" > /dev/null
tar -c -f - -C "$TMP/vendor" .
SCRIPT
# Actualiza el contenido sin reemplazar la carpeta: la VM la tiene montada (si se reemplaza,
# la VM sigue viendo la vieja).
mkdir -p "$DEST"
rsync -a --checksum --delete "$STAGE/" "$DEST/"
echo "listo: $DEST"
