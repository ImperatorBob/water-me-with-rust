<#
.SYNOPSIS
    Load the project-local Android toolchain into the current shell.

.EXAMPLE
    . ./scripts/android-env.ps1
    cargo ndk --version
    gradle --version
#>
$AndroidTools = (Resolve-Path (Join-Path $PSScriptRoot '..\.android-tools')).Path

$env:JAVA_HOME          = Join-Path $AndroidTools 'jdk'
$env:ANDROID_HOME       = Join-Path $AndroidTools 'sdk'
$env:ANDROID_SDK_ROOT   = $env:ANDROID_HOME
$env:ANDROID_USER_HOME  = Join-Path $AndroidTools '.android'
$env:ANDROID_PREFS_ROOT = $AndroidTools
$env:GRADLE_USER_HOME   = Join-Path $AndroidTools '.gradle'

$ndk = Get-ChildItem -Path (Join-Path $env:ANDROID_HOME 'ndk') -Directory -ErrorAction SilentlyContinue |
    Sort-Object Name -Descending | Select-Object -First 1
if ($ndk) {
    $env:ANDROID_NDK_HOME = $ndk.FullName
    $env:ANDROID_NDK_ROOT = $ndk.FullName
    $env:NDK_HOME         = $ndk.FullName
}

$env:PATH = @(
    (Join-Path $env:JAVA_HOME 'bin'),
    (Join-Path $env:ANDROID_HOME 'platform-tools'),
    (Join-Path $AndroidTools 'gradle\bin'),
    (Join-Path $AndroidTools 'cargo\bin'),
    $env:PATH
) -join ';'

Write-Host "Android toolchain: $AndroidTools"
Write-Host "  JAVA_HOME        = $env:JAVA_HOME"
Write-Host "  ANDROID_HOME     = $env:ANDROID_HOME"
Write-Host "  ANDROID_NDK_HOME = $env:ANDROID_NDK_HOME"
