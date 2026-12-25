#!/bin/sh
# Builds the Omarchy Icon Colors panel with the palettes of the themes installed now.
set -eu
cd "$(dirname "$0")"
../bin/omarchy-icon-palettes > ../palettes.json
RUSTFLAGS= cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/omarchy_icon_colors.wasm ../omarchy-icon-colors.wasm
echo "built ../omarchy-icon-colors.wasm ($(wc -c < ../omarchy-icon-colors.wasm) bytes)"
