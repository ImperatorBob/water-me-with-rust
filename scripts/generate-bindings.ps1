param(
    [string] $Library = "target/debug/water_me_ffi.dll",
    [string] $OutDir = "bindings"
)

$ErrorActionPreference = "Stop"

Write-Host "Building water-me-ffi ..."
cargo build -p water-me-ffi
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "Generating Kotlin bindings ..."
cargo run -q -p water-me-ffi --bin uniffi-bindgen -- generate $Library -l kotlin -o (Join-Path $OutDir "kotlin") -n
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "Generating Swift bindings ..."
cargo run -q -p water-me-ffi --bin uniffi-bindgen -- generate $Library -l swift -o (Join-Path $OutDir "swift") -n
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "Done. Output: $OutDir"
