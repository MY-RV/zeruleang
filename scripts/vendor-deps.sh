#!/bin/sh
# Descarga (una vez, con red) los crates que puede usar el Rust generado por zer y los deja
# en una carpeta local para compilar sin red (cargo --offline + source replacement).
# Uso: scripts/vendor-deps.sh [carpeta]   (por defecto ~/.cache/zerulean/vendor; ZERULEAN_VENDOR la cambia)
set -eu
DEST="${1:-${ZERULEAN_VENDOR:-$HOME/.cache/zerulean/vendor}}"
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
TOML
echo 'fn main() {}' > "$TMP/src/main.rs"
cargo vendor --quiet --manifest-path "$TMP/Cargo.toml" "$DEST" > /dev/null
echo "listo: $DEST"
