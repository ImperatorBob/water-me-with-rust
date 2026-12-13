<#
.SYNOPSIS
    Build the Android debug APK with the project-local toolchain.

.DESCRIPTION
    Loads scripts/android-env.ps1, writes mobile/android/local.properties
    (gitignored) with the project-local sdk.dir and runs gradle assembleDebug.

.EXAMPLE
    ./scripts/build-android-app.ps1
    ./scripts/build-android-app.ps1 -Release
#>
param(
    [switch] $Release
)
# Native gradle writes progress to stderr; with 'Stop' PowerShell 5.1 would
# treat that as a terminating error even on success. The exit code is checked
# explicitly below.
$ErrorActionPreference = 'Continue'

. (Join-Path $PSScriptRoot 'android-env.ps1')

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$Project = Join-Path $RepoRoot 'mobile\android'

# AGP needs the SDK path; keep the generated file out of git.
$sdkPath = $env:ANDROID_HOME.Replace('\', '\\').Replace(':', '\:')
Set-Content -Path (Join-Path $Project 'local.properties') `
    -Value "sdk.dir=$sdkPath" -NoNewline

$task = if ($Release) { 'assembleRelease' } else { 'assembleDebug' }
Write-Host "gradle -p $Project $task"
& gradle -p $Project $task
if ($LASTEXITCODE -ne 0) { throw "Gradle $task failed" }

$apkDir = Join-Path $Project 'app\build\outputs\apk'
$apk = Get-ChildItem -Recurse -Filter '*.apk' $apkDir -ErrorAction SilentlyContinue |
    Sort-Object LastWriteTime -Descending | Select-Object -First 1
if ($apk) {
    Write-Host ''
    Write-Host "APK: $($apk.FullName)"
    Write-Host ("Größe: {0:N1} MB" -f ($apk.Length / 1MB))
} else {
    Write-Warning 'Kein APK gefunden.'
}
