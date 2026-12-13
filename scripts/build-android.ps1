<#
.SYNOPSIS
    Cross-compile water-me-ffi into the Android app's jniLibs folder.

.EXAMPLE
    ./scripts/build-android.ps1
    ./scripts/build-android.ps1 -Abis arm64-v8a
#>
param(
    [string[]] $Abis = @('arm64-v8a', 'armeabi-v7a', 'x86_64')
)
# Native cargo writes progress to stderr; with 'Stop' PowerShell 5.1 would
# treat that as a terminating error even on success. The exit code is checked
# explicitly below.
$ErrorActionPreference = 'Continue'

. (Join-Path $PSScriptRoot 'android-env.ps1')

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$OutDir = Join-Path $RepoRoot 'mobile\android\app\src\main\jniLibs'

$args = @()
foreach ($abi in $Abis) { $args += @('-t', $abi) }
$args += @('-o', $OutDir, 'build', '-p', 'water-me-ffi', '--release')

Write-Host "cargo ndk $($args -join ' ')"
& cargo ndk @args
if ($LASTEXITCODE -ne 0) { throw 'cargo ndk build failed' }

Write-Host ''
Write-Host 'Erzeugte Libraries:'
Get-ChildItem -Recurse -Filter '*.so' $OutDir | Select-Object FullName, Length | Format-Table -AutoSize
