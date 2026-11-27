#!/bin/sh
# Builds dist/ (index.html + favicon.svg + app.wasm). Installs rustup + wasm32 target if missing.
set -e

if [ -f "$HOME/.cargo/env" ]; then
  . "$HOME/.cargo/env"
fi

if ! command -v cargo >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
  . "$HOME/.cargo/env"
fi

if command -v rustup >/dev/null 2>&1 && ! rustup target list --installed | grep -qx wasm32-unknown-unknown; then
  rustup target add wasm32-unknown-unknown
fi

cargo build --release --target wasm32-unknown-unknown
mkdir -p dist
cp target/wasm32-unknown-unknown/release/sidterm.wasm dist/app.wasm
cp web/index.html dist/index.html
cp web/favicon.svg dist/favicon.svg
# optional, if binaryen is installed: wasm-opt -Oz dist/app.wasm -o dist/app.wasm
ls -l dist
