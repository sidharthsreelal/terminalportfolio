#!/bin/sh
# Builds dist/ (index.html + app.wasm). Needs: rustup target add wasm32-unknown-unknown
set -e
cargo build --release --target wasm32-unknown-unknown
mkdir -p dist
cp target/wasm32-unknown-unknown/release/sidterm.wasm dist/app.wasm
cp web/index.html dist/index.html
# optional, if binaryen is installed: wasm-opt -Oz dist/app.wasm -o dist/app.wasm
ls -l dist
