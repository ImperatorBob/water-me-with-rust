<#
.SYNOPSIS
    Downloads a complete, project-local Android toolchain into .android-tools/.

.DESCRIPTION
    Nothing is installed system-wide (C:\). All binaries, caches and the
    Android SDK/NDK live inside .android-tools/, which is gitignored.
    Re-running the script is safe: each step checks whether it is already done.

    Contents after setup:
      .android-tools/jdk/                 Temurin JDK 17
      .android-tools/sdk/                 Android SDK (cmdline-tools, platform-tools,
                                         platforms/android-35, build-tools/35.0.0, ndk/27.*)
      .android-tools/gradle/             Gradle 8.11.1
      .android-tools/cargo/bin/cargo-ndk cargo-ndk
      .android-tools/.android/            SDK prefs / licenses
      .android-tools/.gradle/             Gradle cache

.NOTES
    The only C:\ footprint are the Rust Android std libraries added to the
    existing rustup home (~3 x 30 MB). Relocating rustc itself would mean
    duplicating the whole Rust toolchain into this repo; not done by default.
#>
param(
    [switch] $SkipSdkPackages,
    [switch] $KeepArchives,
    [switch] $SkipRustTargets
)

$ErrorActionPreference = 'Stop'

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$Tools    = Join-Path $RepoRoot '.android-tools'
$JdkDir   = Join-Path $Tools 'jdk'
$SdkDir   = Join-Path $Tools 'sdk'
$GradleDir= Join-Path $Tools 'gradle'
$CargoRoot= Join-Path $Tools 'cargo'
$CargoHome= Join-Path $Tools 'cargo-home'
$Downloads= Join-Path $Tools 'downloads'
$PrefsDir = Join-Path $Tools '.android'
$GradleHome = Join-Path $Tools '.gradle'

# --- Pinned versions -------------------------------------------------------
$JdkUrl      = 'https://api.adoptium.net/v3/binary/latest/17/ga/windows/x64/jdk/hotspot/normal/eclipse'
$CmdToolsUrl = 'https://dl.google.com/android/repository/commandlinetools-win-11076708_latest.zip'
$GradleUrl   = 'https://services.gradle.org/distributions/gradle-8.11.1-bin.zip'
$SdkPackages = @(
    'platform-tools',
    'platforms;android-35',
    'build-tools;35.0.0',
    'ndk;27.0.12077973'
)
$RustTargets = @('aarch64-linux-android', 'armv7-linux-androideabi', 'x86_64-linux-android')

foreach ($dir in @($Tools, $JdkDir, $SdkDir, $GradleDir, $CargoRoot, $CargoHome, $Downloads, $PrefsDir, $GradleHome)) {
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
}

# --- Helpers ---------------------------------------------------------------
function Get-RemoteFile {
    param([string] $Url, [string] $Out)
    if (Test-Path $Out) {
        Write-Host "  cached: $(Split-Path $Out -Leaf)"
        return
    }
    Write-Host "  downloading: $Url"
    & curl.exe -L --fail --silent --show-error --retry 3 --retry-delay 2 -o $Out $Url
    if ($LASTEXITCODE -ne 0) { throw "download failed: $Url" }
    Write-Host "  saved: $([math]::Round((Get-Item $Out).Length / 1MB, 1)) MB"
}

function Install-ZipContents {
    <# Extract a zip whose single top-level folder should be stripped. #>
    param([string] $Zip, [string] $Dest)
    $tmp = Join-Path $Downloads ("x-" + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Force -Path $tmp | Out-Null
    & tar.exe -xf $Zip -C $tmp
    if ($LASTEXITCODE -ne 0) { throw "extract failed: $Zip" }
    $children = @(Get-ChildItem -Force $tmp)
    $src = if ($children.Count -eq 1 -and $children[0].PSIsContainer) { $children[0].FullName } else { $tmp }
    New-Item -ItemType Directory -Force -Path $Dest | Out-Null
    Get-ChildItem -Force $src | ForEach-Object {
        Copy-Item -Recurse -Force -Path $_.FullName -Destination $Dest
    }
    Remove-Item -Recurse -Force $tmp
}

# --- 1. JDK 17 --------------------------------------------------------------
Write-Host '[1/6] JDK 17 (Temurin)'
if (Test-Path (Join-Path $JdkDir 'bin\java.exe')) {
    Write-Host '  already installed'
} else {
    $zip = Join-Path $Downloads 'jdk17.zip'
    Get-RemoteFile $JdkUrl $zip
    Install-ZipContents $zip $JdkDir
    if (-not $KeepArchives) { Remove-Item -Force $zip }
}

# --- 2. Android command line tools -----------------------------------------
Write-Host '[2/6] Android command line tools'
$CmdToolsLatest = Join-Path $SdkDir 'cmdline-tools\latest'
if (Test-Path (Join-Path $CmdToolsLatest 'bin\sdkmanager.bat')) {
    Write-Host '  already installed'
} else {
    $zip = Join-Path $Downloads 'cmdline-tools.zip'
    Get-RemoteFile $CmdToolsUrl $zip
    Install-ZipContents $zip $CmdToolsLatest
    if (-not $KeepArchives) { Remove-Item -Force $zip }
}

# --- 3. Gradle --------------------------------------------------------------
Write-Host '[3/6] Gradle 8.11.1'
if (Test-Path (Join-Path $GradleDir 'bin\gradle.bat')) {
    Write-Host '  already installed'
} else {
    $zip = Join-Path $Downloads 'gradle.zip'
    Get-RemoteFile $GradleUrl $zip
    Install-ZipContents $zip $GradleDir
    if (-not $KeepArchives) { Remove-Item -Force $zip }
}

# --- Environment for all child processes ------------------------------------
$env:JAVA_HOME          = $JdkDir
$env:ANDROID_HOME       = $SdkDir
$env:ANDROID_SDK_ROOT   = $SdkDir
$env:ANDROID_USER_HOME  = $PrefsDir
$env:ANDROID_PREFS_ROOT = $Tools
$env:GRADLE_USER_HOME   = $GradleHome
$env:PATH = @(
    (Join-Path $JdkDir 'bin'),
    (Join-Path $SdkDir 'platform-tools'),
    (Join-Path $GradleDir 'bin'),
    (Join-Path $CargoRoot 'bin'),
    $env:PATH
) -join ';'

# --- 4. SDK packages (platform, build-tools, NDK) --------------------------
Write-Host '[4/6] Android SDK packages'
$sdkmanager = Join-Path $CmdToolsLatest 'bin\sdkmanager.bat'
if ($SkipSdkPackages) {
    Write-Host '  skipped (-SkipSdkPackages)'
} else {
    # Accept licenses non-interactively.
    $yesFile = Join-Path $Downloads 'licenses-yes.txt'
    Set-Content -Path $yesFile -Value (1..80 | ForEach-Object { 'y' })
    Get-Content $yesFile | & $sdkmanager "--sdk_root=$SdkDir" '--licenses' | Out-Null
    Remove-Item -Force $yesFile

    foreach ($pkg in $SdkPackages) {
        Write-Host "  installing $pkg"
        & $sdkmanager "--sdk_root=$SdkDir" $pkg
        if ($LASTEXITCODE -ne 0) { throw "sdkmanager failed for $pkg" }
    }
}

# Point env at the installed NDK.
$ndkDir = Get-ChildItem -Path (Join-Path $SdkDir 'ndk') -Directory -ErrorAction SilentlyContinue |
    Sort-Object Name -Descending | Select-Object -First 1
if ($ndkDir) {
    $env:ANDROID_NDK_HOME = $ndkDir.FullName
    $env:ANDROID_NDK_ROOT = $ndkDir.FullName
    $env:NDK_HOME = $ndkDir.FullName
    Write-Host "  NDK: $($ndkDir.FullName)"
}

# --- 5. cargo-ndk ------------------------------------------------------------
Write-Host '[5/6] cargo-ndk'
if (Test-Path (Join-Path $CargoRoot 'bin\cargo-ndk.exe')) {
    Write-Host '  already installed'
} else {
    $cargoExe = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
    if (-not (Test-Path $cargoExe)) { throw "cargo not found at $cargoExe" }
    # Keep the crates.io cache for this install in the project too.
    $previousCargoHome = $env:CARGO_HOME
    $env:CARGO_HOME = $CargoHome
    & $cargoExe install cargo-ndk --root $CargoRoot --locked
    $installExit = $LASTEXITCODE
    if ($previousCargoHome) { $env:CARGO_HOME = $previousCargoHome }
    else { Remove-Item Env:\CARGO_HOME -ErrorAction SilentlyContinue }
    if ($installExit -ne 0) { throw 'cargo install cargo-ndk failed' }
}

# --- 6. Rust Android targets ------------------------------------------------
Write-Host '[6/6] Rust Android targets'
$rustupExe = Join-Path $env:USERPROFILE '.cargo\bin\rustup.exe'
if ($SkipRustTargets) {
    Write-Host '  skipped (-SkipRustTargets)'
} else {
    foreach ($target in $RustTargets) {
        Write-Host "  rustup target add $target"
        & $rustupExe target add $target
        if ($LASTEXITCODE -ne 0) { throw "rustup target add $target failed" }
    }
}

# --- Verification -----------------------------------------------------------
# java/gradle/adb write version info to stderr; relax error handling here so
# PowerShell 5.1 does not treat NativeCommandError as a terminating error.
$previousPreference = $ErrorActionPreference
$ErrorActionPreference = 'Continue'
Write-Host ''
Write-Host '=== Verification ==='
& java -version 2>&1 | Select-Object -First 1
& (Join-Path $GradleDir 'bin\gradle.bat') --version 2>&1 | Select-String '^Gradle ' | Select-Object -First 1
& (Join-Path $SdkDir 'platform-tools\adb.exe') version 2>&1 | Select-Object -First 1
$ErrorActionPreference = $previousPreference
Write-Host "NDK: $env:ANDROID_NDK_HOME"
Write-Host "cargo-ndk: $(Join-Path $CargoRoot 'bin\cargo-ndk.exe')"
Write-Host ''
Write-Host 'Fertig. Umgebung laden mit:  . ./scripts/android-env.ps1'
