#!/bin/sh
# Builds the browser game into web/dist, ready to upload to any static host.
set -eu
cd "$(dirname "$0")"
rustup target add wasm32-unknown-unknown >/dev/null 2>&1 || true
cargo build --release --locked --target wasm32-unknown-unknown
rm -rf dist
mkdir dist
cp static/* dist/
cp target/wasm32-unknown-unknown/release/stirling-samurai.wasm dist/
echo "Built $(pwd)/dist"
