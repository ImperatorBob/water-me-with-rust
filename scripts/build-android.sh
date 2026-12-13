#!/usr/bin/env bash
# Cross-compile water-me-ffi for all Android ABIs (Linux / macOS).
# Counterpart of scripts/build-android.ps1; used by the Android CI workflow.
set -euo pipefail

OUT="mobile/android/app/src/main/jniLibs"
ABIS=(arm64-v8a armeabi-v7a x86_64)

args=()
for abi in "${ABIS[@]}"; do
    args+=(-t "$abi")
done

cargo ndk "${args[@]}" -o "$OUT" build -p water-me-ffi --release
