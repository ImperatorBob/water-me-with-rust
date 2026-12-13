param(
    [string] $Library = "target/debug/water_me_ffi.dll",
    [string] $OutDir = "bindings"
)

# Native cargo writes its progress to stderr. With "Stop", PowerShell 5.1
# treats that as a terminating error even on success. Failures are checked
# explicitly via $LASTEXITCODE below.
$ErrorActionPreference = "Continue"

Write-Host "Building water-me-ffi ..."
cargo build -p water-me-ffi
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "Generating Kotlin bindings ..."
cargo run -q -p water-me-ffi --bin uniffi-bindgen -- generate $Library -l kotlin -o (Join-Path $OutDir "kotlin") -n
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "Done. Output: $OutDir"
