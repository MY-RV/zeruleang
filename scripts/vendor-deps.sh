#!/bin/sh
# Descarga (una vez, con red) los crates que puede usar el Rust generado por zer y los deja en
# ~/.cache/zerulean/vendor para compilar sin red (cargo --offline + source replacement).
# cargo corre DENTRO de la VM de Lima "zerulean" (Rust no vive en el Mac). La VM ve el vendor en solo
# lectura: descarga en su propio disco y lo manda al Mac como tar por stdout.
# Uso: scripts/vendor-deps.sh
set -eu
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
tokio = { version = "1", features = ["rt", "rt-multi-thread", "macros", "sync", "time"] }
# crates de prueba para la interop (rust:semver, rust:heck)
semver = "1"
heck = "0.5"
# cliente HTTP de preview/llm.zr: rustls, sin OpenSSL
reqwest = { version = "0.12", default-features = false, features = ["rustls-tls", "stream"] }
bytes = "1"
TOML
echo 'fn main() {}' > "$TMP/src/main.rs"
"$HOME/.cargo/bin/cargo" vendor --quiet --manifest-path "$TMP/Cargo.toml" "$TMP/vendor" > /dev/null
tar -c -f - -C "$TMP/vendor" .
SCRIPT
# Actualiza el contenido sin reemplazar la carpeta: la VM la tiene montada (si se reemplaza,
# la VM sigue viendo la vieja).
mkdir -p "$DEST"
rsync -a --delete "$STAGE/" "$DEST/"
echo "listo: $DEST"
