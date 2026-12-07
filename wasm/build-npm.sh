#!/usr/bin/env bash
# Build the npm package content of wasm/js/: the wasm32-unknown-unknown module and the licence
# files. The copied files are git-ignored; never commit a built .wasm file.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
cargo build --release --locked --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_dimensional_wasm.wasm" wasm/js/dimensional.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "npm package content ready in wasm/js/"
