#!/usr/bin/env bash
# Regenerate the Kotlin/Swift UniFFI bindings (macOS / Linux).
set -euo pipefail

cargo build -p water-me-ffi

case "$(uname -s)" in
    Darwin) LIB="target/debug/libwater_me_ffi.dylib" ;;
    *)     LIB="target/debug/libwater_me_ffi.so" ;;
esac

cargo run -q -p water-me-ffi --bin uniffi-bindgen -- generate "$LIB" -l kotlin -o bindings/kotlin -n
cargo run -q -p water-me-ffi --bin uniffi-bindgen -- generate "$LIB" -l swift  -o bindings/swift  -n

echo "Done. Output: bindings/"
