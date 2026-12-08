#!/bin/sh
# Descarga (una vez, con red) los crates que puede usar el Rust generado por zer y los deja en
# ~/.cache/zerulean/vendor para compilar sin red (cargo --offline + source replacement).
# cargo corre DENTRO de la VM de Lima "zerulean" (Rust no vive en el Mac). La VM ve el vendor en solo
# lectura, así que descarga a ~/.cache/zerulean/build/.vendor-new y el Mac lo mueve a su lugar.
# Uso: scripts/vendor-deps.sh
set -eu
VM="${ZERULEAN_LIMA_VM:-zerulean}"
DEST="$HOME/.cache/zerulean/vendor"
STAGE="$HOME/.cache/zerulean/build/.vendor-new"
rm -rf "$STAGE"
limactl shell "$VM" -- bash -s "$STAGE" <<'SCRIPT'
set -eu
STAGE="$1"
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
"$HOME/.cargo/bin/cargo" vendor --quiet --manifest-path "$TMP/Cargo.toml" "$STAGE" > /dev/null
SCRIPT
# Actualiza el contenido sin reemplazar la carpeta: la VM la tiene montada (si se reemplaza,
# la VM sigue viendo la vieja).
mkdir -p "$DEST"
rsync -a --delete "$STAGE/" "$DEST/"
rm -rf "$STAGE"
echo "listo: $DEST"
