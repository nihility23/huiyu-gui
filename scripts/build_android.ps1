# huiyu-gui Android build pipeline (in-repo script, replaces scattered ad-hoc commands).
#
# Flow: cargo cross-compiles the cdylib .so -> copy into shell-project jniLibs -> gradle packaging.
# The NDK sysroot / libunwind -L search paths are injected here (NOT hardcoded in .cargo/config.toml).
#
# Usage (from repo root or anywhere):
#   .\scripts\build_android.ps1                       # debug APK (default)
#   .\scripts\build_android.ps1 -Release              # release (signed only if keystore.properties exists)
#   .\scripts\build_android.ps1 -Aab -Release         # AAB (Play Store format)
#   .\scripts\build_android.ps1 -NdkHome D:\other\ndk # explicit NDK (default: $env:ANDROID_NDK_HOME)
#
# Prereqs: rustup target aarch64-linux-android installed; Gradle 8.x on PATH (or gradlew in shell project).
# NOTE: keep this file ASCII-only. Windows PowerShell 5.1 reads BOM-less files as ANSI (GBK on zh-CN
# hosts); non-ASCII bytes break parsing in ways that silently change/kill the script.
param(
    [string]$NdkHome = $env:ANDROID_NDK_HOME,
    [switch]$Release,
    [switch]$Aab
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$androidDir = Join-Path $repoRoot 'huiyu-gui-example\android'
$target = 'aarch64-linux-android'
$abi = 'arm64-v8a'

# --- 1. Locate NDK and inject linker -L search paths -----------------------
if ([string]::IsNullOrWhiteSpace($NdkHome)) {
    # Auto-discover fallback: shell project local.properties sdk.dir -> <sdk>\ndk\<newest version>.
    # (sdkmanager installs NDK there by default, so a fresh shell without ANDROID_NDK_HOME still builds.)
    $lp = Join-Path $androidDir 'local.properties'
    if (Test-Path $lp) {
        $sdkLine = Get-Content $lp | Where-Object { $_ -match '^\s*sdk\.dir\s*=' } | Select-Object -First 1
        if ($sdkLine) {
            # .properties escaping: doubled backslashes and \: -> single backslash / colon
            $sdkDir = ($sdkLine -replace '^\s*sdk\.dir\s*=', '').Trim() -replace '\\\\', '\' -replace '\\:', ':'
            $ndkRoot = Join-Path $sdkDir 'ndk'
            if (Test-Path $ndkRoot) {
                $NdkHome = (Get-ChildItem $ndkRoot -Directory | Sort-Object Name -Descending | Select-Object -First 1).FullName
                Write-Host "NDK auto-discovered from local.properties: $NdkHome"
            }
        }
    }
}
if ([string]::IsNullOrWhiteSpace($NdkHome)) {
    Write-Error "NDK not found: set ANDROID_NDK_HOME, pass -NdkHome <path>, or keep it under sdk.dir\\ndk (local.properties)."
}
# NDK prebuilt folder name for the current host platform
$hostTag = switch ([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture) {
    'X64' {
        if ($IsWindows -or $env:OS -eq 'Windows_NT') { 'windows-x86_64' }
        elseif ($IsMacOS) { 'darwin-x86_64' }
        else { 'linux-x86_64' }
    }
    default { throw "Unsupported host architecture: $([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture)" }
}
$toolchainDir = Join-Path $NdkHome "toolchains\llvm\prebuilt\$hostTag"
if (-not (Test-Path $toolchainDir)) {
    Write-Error "NDK layout mismatch: $toolchainDir does not exist (check -NdkHome points at the android-ndk-rXX root)"
}
# API-21 stub libs (cover all symbols needed by minSdk 24) + API-31 dir as fallback for newer libs
# (libaaudio for cpal/sys-audio only exists from API 29+; linked .so needs device API>=29 at runtime)
# + clang runtime libs (libunwind; version dir by wildcard).
$sysrootBase = Join-Path $toolchainDir 'sysroot\usr\lib\aarch64-linux-android'
$sysrootLib = Join-Path $sysrootBase '21'
$apiFallback = Get-ChildItem $sysrootBase -Directory | Where-Object { [int]$_.Name -ge 31 } | Sort-Object { [int]$_.Name } | Select-Object -First 1
$clangDir = Get-ChildItem (Join-Path $toolchainDir 'lib\clang') -Directory | Select-Object -First 1
if (-not $clangDir) { Write-Error "NDK missing lib\clang\<ver>\lib\linux\aarch64 under: $toolchainDir" }
$clangLib = Join-Path $clangDir.FullName "lib\linux\aarch64"
# rust-lld search order comes from -L; injected via env var so it only affects this script process.
# CAUTION: env vars are parsed as plain strings; on Windows the quotes in `-L "path"` are NOT
# stripped and reach lld verbatim, making EVERY system library (-lc/-ldl/-lm/...) unresolvable.
# Therefore use the single-argument `-L<path>` form: no spaces, no quotes (paths have no spaces).
# Search order: API-21 first (bionic basics), then API>=31 stubs (aaudio), then clang runtime.
$rflags = "-L$($sysrootLib -replace '\\','/')"
if ($apiFallback) { $rflags += " -L$($apiFallback.FullName -replace '\\','/')" }
$rflags += " -L$($clangLib -replace '\\','/')"
$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS = $rflags
Write-Host "RUSTFLAGS <- $($env:CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS)"

# --- 2. cargo cross build (cdylib entry lives in the example crate) --------
Push-Location $repoRoot
try {
    $cargoArgs = @('build', '-p', 'huiyu-gui-example', '--target', $target)
    if ($Release) { $cargoArgs += '--release' }
    Write-Host "==> cargo $($cargoArgs -join ' ')"
    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed (exit $LASTEXITCODE)" }

    # --- 3. copy .so into shell-project jniLibs ------------------------------
    $profile = if ($Release) { 'release' } else { 'debug' }
    $soSrc = Join-Path $repoRoot "target\$target\$profile\libhuiyu_gui_example.so"
    if (-not (Test-Path $soSrc)) { Write-Error "Artifact not found: $soSrc" }
    $jniDir = Join-Path $androidDir "app\src\main\jniLibs\$abi"
    New-Item -ItemType Directory -Force -Path $jniDir | Out-Null
    Copy-Item $soSrc (Join-Path $jniDir 'libhuiyu_gui_example.so') -Force
    Write-Host "==> .so copied -> $jniDir"
}
finally { Pop-Location }

# --- 4. gradle packaging (APK or AAB) --------------------------------------
Push-Location $androidDir
try {
    $task = if ($Aab) { 'bundle' } else { 'assemble' }
    $task += if ($Release) { 'Release' } else { 'Debug' }
    if (Test-Path '.\gradlew.bat') { $gradle = '.\gradlew.bat' } else { $gradle = 'gradle' }
    Write-Host "==> $gradle $task"
    & $gradle $task
    if ($LASTEXITCODE -ne 0) { throw "gradle $task failed (exit $LASTEXITCODE)" }
}
finally { Pop-Location }

Write-Host '==> Done. Artifacts under huiyu-gui-example\android\app\build\outputs\ (apk or bundle).'
