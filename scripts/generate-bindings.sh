#!/usr/bin/env bash
# Regenerate the Kotlin UniFFI bindings for Android (Linux / macOS).
set -euo pipefail

cargo build -p water-me-ffi

LIB="target/debug/libwater_me_ffi.so"
cargo run -q -p water-me-ffi --bin uniffi-bindgen -- generate "$LIB" -l kotlin -o bindings/kotlin -n

echo "Done. Output: bindings/kotlin/"
