#!/usr/bin/env bash
# Builds the component, checks and tests the package and packs wall-mounts.zip (without tests).
# Needs: Rust with wasm32-unknown-unknown, wasm-tools, solidcraft-cli (on PATH or in $SOLIDCRAFT_CLI).
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/wall_mounts.wasm -o wall-mounts/wall-mounts.wasm
"$CLI" plugin check wall-mounts
"$CLI" plugin test wall-mounts --require-cases
SOLIDCRAFT_CLI="$CLI" node scripts/check-reuse.mjs wall-mounts
rm -f wall-mounts.zip
(cd wall-mounts && zip -rq ../wall-mounts.zip plugin.json wall-mounts.wasm icons choices)
echo "done: wall-mounts.zip"
