#!/bin/bash
# Descarga (una vez, con red) los crates que puede usar el Rust generado por zer y los deja en
# ~/.cache/zerulean/vendor para compilar sin red (cargo --offline + source replacement).
# cargo corre DENTRO de la VM de Lima "zerulean" (Rust no vive en el Mac). La VM ve el vendor en solo
# lectura: descarga en su propio disco y lo manda al Mac como tar por stdout.
# Uso: tools/lima/vendor-deps.sh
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
tokio = { version = "1", features = ["rt-multi-thread", "net", "fs", "time"] }
axum = "0.8"
strsim = "0.11"
reqwest = { version = "0.12", default-features = false, features = ["rustls-tls"] }
TOML
echo 'fn main() {}' > "$TMP/src/main.rs"
"$HOME/.cargo/bin/cargo" vendor --quiet --manifest-path "$TMP/Cargo.toml" "$TMP/vendor" > /dev/null
# Stable toolchains provide the source of core. Prepare its public API for
# re-exports, e.g. Duration from tokio::time, on the same target as Cargo.
sysroot=$("$HOME/.cargo/bin/rustc" --print sysroot)
revision=$("$HOME/.cargo/bin/rustc" -vV | sed -n 's/^commit-hash: //p')
cache="$HOME/.cache/zerulean/rustdoc/$revision"
if [ ! -s "$sysroot/share/doc/rust/json/core.json" ] && [ ! -s "$cache/core.json" ]; then
    "$HOME/.cargo/bin/rustup" component add rust-src >&2
    RUSTC_BOOTSTRAP=1 "$HOME/.cargo/bin/rustdoc" --edition=2024 --crate-name core \
        --crate-type lib -Zunstable-options --output-format json -o "$TMP/doc" \
        "$sysroot/lib/rustlib/src/rust/library/core/src/lib.rs" >&2
    mkdir -p "$cache"
    mv "$TMP/doc/core.json" "$cache/core.json"
fi
tar -c -f - -C "$TMP/vendor" .
SCRIPT
# Actualiza el contenido sin reemplazar la carpeta: la VM la tiene montada (si se reemplaza,
# la VM sigue viendo la vieja).
mkdir -p "$DEST"
rsync -a --checksum --delete "$STAGE/" "$DEST/"
echo "listo: $DEST"
