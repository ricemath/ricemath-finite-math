#!/usr/bin/env bash
# Build the npm package content of wasm/js/: the wasm32-unknown-unknown module and the licence files.
# The copied files are git-ignored. Usage: wasm/build-npm.sh
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
cargo build --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_finite_math_wasm.wasm" wasm/js/finite-math.wasm
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$f" "wasm/js/$f"; done
echo "build-npm: wasm/js/finite-math.wasm LICENSE-MIT LICENSE-APACHE NOTICE"
