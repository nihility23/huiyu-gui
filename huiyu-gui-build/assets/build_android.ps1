# huiyu-gui Android build pipeline. Now EMBEDDED into the huiyu-gui-build crate
# (include_str!) and materialized to a temp file at runtime, so a `cargo install`ed
# binary no longer depends on an in-repo scripts/ file. Primary entry is:
#   cargo hygui android [crate] [--debug|--fast|--aab] [--orientation <dir>]
# which invokes this script with -RepoRoot <workspace-root> -Crate <crate>.
#
# Flow: cargo cross-compiles the cdylib .so -> copy into shell-project jniLibs -> gradle packaging.
# The NDK sysroot / libunwind -L search paths are injected here (NOT hardcoded in .cargo/config.toml),
# and so is the cc-rs toolchain (CC/CXX/AR/RANLIB for aarch64-linux-android), so dependencies that
# compile C/assembly (ring, openssl, zstd, ...) build without the NDK bin dir being on PATH.
#
# Manual usage (rare; from the repo root, or pass -RepoRoot explicitly):
#   .\huiyu-gui-build\assets\build_android.ps1 -RepoRoot <repoRoot>              # debug APK
#   ...\build_android.ps1 -RepoRoot <r> -Release                                 # release (signed if keystore.properties exists)
#   ...\build_android.ps1 -RepoRoot <r> -Aab -Release                             # AAB (Play Store format)
#   ...\build_android.ps1 -RepoRoot <r> -Crate my_app                             # build a different crate (shell project under target\android\my_app)
#   ...\build_android.ps1 -RepoRoot <r> -Release -Fast                            # release-fast profile (thin LTO; faster to build, bigger .so)
#   ...\build_android.ps1 -RepoRoot <r> -NdkHome D:\other\ndk                     # explicit NDK (default: $env:ANDROID_NDK_HOME)
#   ...\build_android.ps1 -RepoRoot <r> -Orientation landscape                    # lock the Activity orientation
#   ...\build_android.ps1 -RepoRoot <r> -Release -Features wgpu,3d                # extra cargo features (comma separated)
#
# Prereqs: rustup target aarch64-linux-android installed. A pinned Gradle wrapper is injected into the
#   shell project by huiyu-gui-build, so a machine-installed gradle is NOT required (gradlew.bat / ./gradlew
#   downloads the pinned distribution on first run).
#   JDK and NDK are AUTO-DISCOVERED and version-checked: gradle + AGP 8.x need JDK 17+, so a JAVA_HOME
#   pointing at an older JDK is overridden by the first discovered JDK >= 17 (search order: HYGUI_JAVA_HOME
#   override, JAVA_HOME, <sdk-sibling>\jdk\*, IDE runtimes -- Android Studio / JetBrains jbr -- vendor JDK
#   install dirs, then any PATH entry shaped like <JAVA_HOME>\bin). This runs whether the NDK came from
#   ANDROID_NDK_HOME/-NdkHome or was resolved under the SDK, so no manual JAVA_HOME is ever required.
#   The discovered NDK version is handed to gradle as -PndkVersion so scaffolded shell projects get AGP strip
#   without hardcoding a version (template reads project.ndkVersion when the property is present).
#   -Orientation is handed over as -PscreenOrientation; the shell manifest reads it through the
#   ${screenOrientation} placeholder (absent/unset means the template default 'unspecified').
# Preflight: section 1c resolves everything BEFORE the first cargo/gradle process, prints one report
#   (cargo + rustup std, SDK, NDK path + Pkg.Revision, link API level + shell minSdk, cc wrapper,
#   JDK path + version, gradle launcher) and hard-fails with exit code 1 plus the exact fix when a
#   prerequisite is missing (cargo, rustup std for the target, JDK 17+, gradle launcher, NDK
#   clang/llvm-ar/llvm-ranlib). Without it the same gaps surface as opaque errors hundreds of lines
#   deep inside gradle, or (JDK too old) as an AGP "variant ... Java 8" mismatch.
# NOTE: keep this file ASCII-only. Windows PowerShell 5.1 reads BOM-less files as ANSI (GBK on zh-CN
# hosts); non-ASCII bytes break parsing in ways that silently change/kill the script.
param(
    [string]$Crate = 'huiyu-gui-example',
    [string]$RepoRoot = '',
    # Source dir of the packed crate. Empty = <RepoRoot>\<Crate> (workspace layout). For a
    # standalone (non-workspace) crate the crate IS the repo root, so huiyu-gui-build passes it
    # explicitly; the legacy shell dir and the freshness guard below follow the same value.
    [string]$CrateDir = '',
    [string]$NdkHome = $env:ANDROID_NDK_HOME,
    [switch]$Release,
    [switch]$Fast,
    [switch]$Aab,
    [string]$Orientation = '',
    # Extra cargo features, comma separated (forwarded as `--features`). Empty = crate defaults only.
    [string]$Features = '',
    # Drop the crate's default feature set (forwarded as `--no-default-features`).
    [switch]$NoDefaultFeatures,
    # Extra cargo build flags handed over by huiyu-gui-build (CLI `--cargo "..."` / `--`
    # passthrough), space separated and appended AFTER the managed profile/feature flags. The
    # CLI already rejects tool-managed ones (--target / --profile / --target-dir / ...), so
    # anything arriving here is safe to forward. Values containing spaces must use `key=value`.
    [string]$ExtraCargoArgs = ''
)

$ErrorActionPreference = 'Stop'
# Fatal stop for environment problems found BEFORE cargo/gradle run: one readable block (what is
# wrong + how to fix it) and exit code 1, instead of a PowerShell exception dump or - worse - a
# warning that lets the build continue into an opaque failure further down.
function Stop-Build {
    param([string]$Problem, [string]$Fix)
    Write-Host ''
    Write-Host '==> environment preflight FAILED'
    Write-Host ''
    Write-Host $Problem
    if ($Fix) {
        Write-Host ''
        Write-Host "fix: $Fix"
    }
    exit 1
}
# Repo root is passed in by the build tool (running from a temp file makes $PSScriptRoot useless);
# manual runs fall back to the current directory.
$repoRoot = if ($RepoRoot) { $RepoRoot } else { (Get-Location).Path }
# Crate source dir: <repoRoot>\<Crate> in a workspace, or the repo root itself for a standalone
# (non-workspace) crate. Never assume the subdirectory layout: a wrong guess silently disables the
# legacy-shell fallback and makes the stale-artifact guard scan nothing.
$crateDir = if ($CrateDir) { $CrateDir } else { Join-Path $repoRoot $Crate }
# Shell project location: target\android\<crate> (same layout as the web/iOS pipelines, so the
# source crate dir stays clean). A legacy <crate>\android dir is used AS-IS when present (never
# migrated / never overwritten) because it may hold a hand-customized shell; huiyu-gui-build prints
# the same precedence (android_shell_dir), so both paths agree for CLI and manual runs.
$androidDir = Join-Path $repoRoot "target\android\$Crate"
$legacyDir = Join-Path $crateDir 'android'
if (Test-Path $legacyDir) {
    $androidDir = $legacyDir
    Write-Host "Using legacy shell project at $legacyDir (new location: target\android\$Crate)"
}
# cdylib artifact name: crate name with '-' replaced by '_'
$soName = "lib$($Crate -replace '-', '_').so"
$target = 'aarch64-linux-android'
$abi = 'arm64-v8a'

# --- 1. Resolve the Android SDK dir, then the NDK -----------------------------------------
# The SDK dir is resolved UNCONDITIONALLY, ahead of the NDK gate, because it roots the JDK and
# gradle searches in section 1a too. Gating it on an empty $NdkHome used to disable JDK discovery
# whenever ANDROID_NDK_HOME was exported (the usual Android dev-machine setup), which forced a
# manual JAVA_HOME.
$SdkDir = $null
# Auto-discover SDK dir from shell-project local.properties (single source for NDK/JDK/Gradle).
$lp = Join-Path $androidDir 'local.properties'
if (Test-Path $lp) {
    $sdkLine = Get-Content $lp | Where-Object { $_ -match '^\s*sdk\.dir\s*=' } | Select-Object -First 1
    if ($sdkLine) {
        # .properties escaping: doubled backslashes and \: -> single backslash / colon
        $SdkDir = ($sdkLine -replace '^\s*sdk\.dir\s*=', '').Trim() -replace '\\\\', '\' -replace '\\:', ':'
    }
}
# Fallback when local.properties is absent (e.g. a freshly scaffolded shell project):
# standard Android SDK env vars, ANDROID_HOME preferred (ANDROID_SDK_ROOT is the legacy alias).
if ([string]::IsNullOrWhiteSpace($SdkDir)) {
    if (-not [string]::IsNullOrWhiteSpace($env:ANDROID_HOME)) { $SdkDir = $env:ANDROID_HOME }
    elseif (-not [string]::IsNullOrWhiteSpace($env:ANDROID_SDK_ROOT)) { $SdkDir = $env:ANDROID_SDK_ROOT }
}
# Last-resort discovery for plain terminals (no env vars, no local.properties) and for machines
# where the first-known SDK holds no NDK: probe every SDK-shaped dir in the common install
# locations (Android Studio default %LOCALAPPDATA%\Android\Sdk, plus <X>\Android\Sdk at drive
# roots and %ProgramFiles%\Android\Sdk). A candidate counts as an SDK when platform-tools or an
# ndk lives in it; candidates WITH a complete NDK win so a second SDK rescues a first one that
# lacks the NDK (e.g. an SDK-only Android Studio install next to a full tools SDK).
function Resolve-NdkUnderSdk {
    param([string]$Sdk)
    if ([string]::IsNullOrWhiteSpace($Sdk) -or -not (Test-Path $Sdk)) { return $null }
    $ndkRoot = Join-Path $Sdk 'ndk'
    if (Test-Path $ndkRoot) {
        # Newest COMPLETE version folder (a cancelled sdkmanager install can leave one without toolchains).
        $hit = Get-ChildItem $ndkRoot -Directory -ErrorAction SilentlyContinue |
            Where-Object { Test-Path (Join-Path $_.FullName 'toolchains\llvm\prebuilt') } |
            Sort-Object Name -Descending | Select-Object -First 1
        if ($hit) { return $hit.FullName }
    }
    # Legacy layout: a single unversioned NDK at <sdk>\ndk-bundle.
    if (Test-Path (Join-Path $Sdk 'ndk-bundle\toolchains\llvm\prebuilt')) { return (Join-Path $Sdk 'ndk-bundle') }
    return $null
}
$sdkCandidates = @()
if ($env:LOCALAPPDATA) { $sdkCandidates += (Join-Path $env:LOCALAPPDATA 'Android\Sdk') }
if ($env:ProgramFiles) { $sdkCandidates += (Join-Path $env:ProgramFiles 'Android\Sdk') }
foreach ($d in (Get-PSDrive -PSProvider FileSystem -ErrorAction SilentlyContinue)) {
    if ($d.Root) { $sdkCandidates += (Join-Path $d.Root 'Android\Sdk') }
}
$sdkCandidates = $sdkCandidates | Where-Object { $_ } | Select-Object -Unique
# An explicit ANDROID_NDK_HOME that does not point at a real NDK root (stale export, moved or
# half-deleted folder) must not block auto-discovery; validate the layout marker first.
if (-not [string]::IsNullOrWhiteSpace($NdkHome) -and -not (Test-Path (Join-Path $NdkHome 'toolchains\llvm\prebuilt'))) {
    Write-Warning "ANDROID_NDK_HOME '$NdkHome' is not an NDK root (no toolchains\llvm\prebuilt); ignoring it and auto-discovering"
    $NdkHome = $null
}
if ([string]::IsNullOrWhiteSpace($NdkHome)) {
    # Prefer the resolved SDK (local.properties / env); then any candidate that has an NDK.
    $hit = Resolve-NdkUnderSdk $SdkDir
    if (-not $hit) {
        foreach ($c in $sdkCandidates) {
            $hit = Resolve-NdkUnderSdk $c
            if ($hit) { $SdkDir = $c; break }
        }
    }
    if ($hit) {
        $NdkHome = $hit
        Write-Host "NDK auto-discovered from '$NdkHome'"
    } elseif ([string]::IsNullOrWhiteSpace($SdkDir)) {
        # No NDK anywhere; still adopt a platform-tools-shaped SDK so the JDK/tools-root search and
        # the error message below have a concrete dir to name.
        foreach ($c in $sdkCandidates) {
            if (Test-Path (Join-Path $c 'platform-tools\adb.exe')) { $SdkDir = $c; break }
        }
        if ($SdkDir) { Write-Host "SDK auto-discovered from '$SdkDir' (no NDK inside; set ANDROID_HOME to override)" }
    }
}

# --- 1a. Auto-discover JDK & Gradle (drop the manual JAVA_HOME / PATH prereq) ----------
# Precedence: an explicit HYGUI_JAVA_HOME, then a USABLE JAVA_HOME, then the SDK-sibling jdk folder,
# then IDE runtimes (Android Studio / JetBrains jbr), then vendor JDK dirs, then <JAVA_HOME>\bin shapes
# found on PATH. "Usable" matters: AGP 8.x needs JDK 17+, and a globally exported JAVA_HOME pointing at
# an old JDK (e.g. Java 8 for some other toolchain) otherwise makes gradle die deep inside dependency
# resolution with an opaque "...compatible with Java 8" variant-mismatch error. So every candidate is
# version-probed and the first one >= 17 wins; if none qualifies, JAVA_HOME is left as-is and the
# warning names what was probed.
function Get-JavaMajor {
    param([string]$Dir)
    if ([string]::IsNullOrWhiteSpace($Dir)) { return $null }
    $exe = Join-Path $Dir 'bin\java.exe'
    if (-not (Test-Path $exe)) { $exe = Join-Path $Dir 'bin\java' }
    if (-not (Test-Path $exe)) { return $null }
    $ver = $null
    $relFile = Join-Path $Dir 'release'
    if (Test-Path $relFile) {
        $m = Select-String -Path $relFile -Pattern 'JAVA_VERSION="?([^"\s]+)"?' | Select-Object -First 1
        if ($m) { $ver = $m.Matches[0].Groups[1].Value }
    }
    if (-not $ver) {
        $out = (& $exe -version 2>&1 | Out-String)
        if ($out -match 'version "?([^"\s]+)') { $ver = $Matches[1] }
    }
    if (-not $ver) { return $null }
    # Legacy scheme 1.8.0_452 -> 8, modern 17.0.10 / 21 -> leading number.
    if ($ver -match '^1\.(\d+)') { return [int]$Matches[1] }
    if ($ver -match '^(\d+)') { return [int]$Matches[1] }
    return $null
}
$MIN_JAVA = 17

# A "tools root" is the SDK's sibling folder that keeps jdk\ / gradle\ (this repo's layout:
# <tools>\{sdk,jdk,gradle}). Fall back to the NDK's location (<tools>\ndk\<ver> -> <tools>) so an
# explicit ANDROID_NDK_HOME still yields a JDK; only return the SDK's parent if no jdk\ exists.
function Find-ToolsRoot {
    param([string]$SdkDir, [string]$NdkHome)
    $seeds = @()
    if ($SdkDir) { $seeds += (Split-Path -Parent $SdkDir) }
    if ($NdkHome) { $seeds += (Split-Path -Parent (Split-Path -Parent $NdkHome)) }
    foreach ($s in ($seeds | Where-Object { $_ } | Select-Object -Unique)) {
        if (Test-Path (Join-Path $s 'jdk')) { return $s }
    }
    if ($SdkDir) { return (Split-Path -Parent $SdkDir) }
    return $null
}

# JAVA_HOME-shaped dirs at $Root: itself (...\Android Studio\jbr) and, with -Children, its immediate
# subfolders (...\Java\jdk-17). Missing roots yield nothing, so callers may pass every plausible spot.
function Add-JdkHomes {
    param([string]$Root, [switch]$Children)
    $out = @()
    if (-not $Root -or -not (Test-Path $Root)) { return $out }
    if (Test-Path (Join-Path $Root 'bin\java.exe')) { $out += $Root }
    if ($Children) {
        Get-ChildItem $Root -Directory -ErrorAction SilentlyContinue | ForEach-Object {
            if (Test-Path (Join-Path $_.FullName 'bin\java.exe')) { $out += $_.FullName }
        }
    }
    return $out
}

$toolsRoot = Find-ToolsRoot -SdkDir $SdkDir -NdkHome $NdkHome
$jdkCandidates = @()
# Group order encodes precedence: an explicit override, then the exported JAVA_HOME (kept if it
# qualifies), then auto-discovered JDKs. First candidate >= $MIN_JAVA wins.
if (-not [string]::IsNullOrWhiteSpace($env:HYGUI_JAVA_HOME)) { $jdkCandidates += $env:HYGUI_JAVA_HOME }
if (-not [string]::IsNullOrWhiteSpace($env:JAVA_HOME)) { $jdkCandidates += $env:JAVA_HOME }
if ($toolsRoot) {
    $jdkBase = Join-Path $toolsRoot 'jdk'
    Get-ChildItem $jdkBase -Directory -ErrorAction SilentlyContinue |
        Where-Object { Test-Path (Join-Path $_.FullName 'bin\java.exe') } |
        Sort-Object Name -Descending |
        ForEach-Object { $jdkCandidates += $_.FullName }
}
foreach ($base in @($env:LOCALAPPDATA, $env:ProgramFiles, ${env:ProgramFiles(x86)})) {
    if (-not $base) { continue }
    # IDE runtimes that bundle a usable JDK: Android Studio's jbr, and every JetBrains product's jbr.
    $jdkCandidates += (Add-JdkHomes (Join-Path $base 'Android\Android Studio\jbr'))
    Get-ChildItem (Join-Path $base 'JetBrains') -Directory -ErrorAction SilentlyContinue |
        ForEach-Object { $jdkCandidates += (Add-JdkHomes (Join-Path $_.FullName 'jbr')) }
    # Vendor install dirs: Program Files\Java\jdk-17, Eclipse Adoptium\..., Microsoft\...
    foreach ($vendor in @('Java', 'Eclipse Adoptium', 'Microsoft')) {
        $jdkCandidates += (Add-JdkHomes (Join-Path $base $vendor) -Children)
    }
}
# PATH entries shaped like <JAVA_HOME>\bin contribute their parent, which covers a JDK exported to
# PATH while JAVA_HOME still points elsewhere. Shims holding java.exe directly (Oracle javapath) are
# rejected because they are not a JAVA_HOME layout.
foreach ($seg in (($env:Path -split ';') | Where-Object { $_ -match '(?i)[\\/]bin$' })) {
    $pathHome = Split-Path -Parent $seg
    $jdkCandidates += (Add-JdkHomes $pathHome)
}
$picked = $null
$probed = @()
foreach ($c in ($jdkCandidates | Select-Object -Unique)) {
    $major = Get-JavaMajor $c
    if ($null -eq $major) { continue }
    $probed += "$c (Java $major)"
    if ($major -ge $MIN_JAVA) { $picked = $c; break }
}
if ($picked) {
    if ($picked -ne $env:JAVA_HOME) {
        Write-Host "JAVA_HOME <- $picked (Java $((Get-JavaMajor $picked)); gradle + AGP need $MIN_JAVA+)"
        $env:JAVA_HOME = $picked
    } else {
        Write-Host "JAVA_HOME ok: $picked (Java $((Get-JavaMajor $picked)))"
    }
} else {
    # Nothing >= $MIN_JAVA anywhere. Deliberately NOT warned-and-continued here: section 1c prints
    # the full probe list in one report and hard-fails, because letting gradle start anyway reports
    # it as an AGP "variant ... Java 8" mismatch that says nothing about the JDK.
    # (Unchanged JAVA_HOME is left as-is so the report can show what was actually tried.)
}
if (-not (Get-Command gradle -ErrorAction SilentlyContinue) -and -not (Test-Path (Join-Path $androidDir 'gradlew.bat'))) {
    if ($toolsRoot) {
        $gradleBase = Join-Path $toolsRoot 'gradle'
        if (Test-Path $gradleBase) {
            $g = Get-ChildItem $gradleBase -Directory |
                Where-Object { Test-Path (Join-Path $_.FullName 'bin\gradle.bat') } |
                Sort-Object Name -Descending | Select-Object -First 1
            if ($g) {
                $env:Path = (Join-Path $g.FullName 'bin') + [IO.Path]::PathSeparator + $env:Path
                Write-Host "gradle auto-discovered: $($g.FullName)"
            }
        }
    }
}
# Derive the sdkmanager-style NDK version (folder name under <sdk>\ndk) for AGP's ndkVersion (strip).
# Layouts: <sdk>\ndk\27.2.12897773 (versioned, what sdkmanager installs) or android-ndk-r27c (legacy).
# Requires NdkHome to actually live under SdkDir (Substring would throw on an unrelated explicit NDK).
$ndkVersion = $null
if ($NdkHome -and $SdkDir -and $NdkHome.StartsWith($SdkDir, [StringComparison]::OrdinalIgnoreCase)) {
    $ndkRel = $NdkHome.Substring($SdkDir.Length).TrimStart('\', '/')
    if ($ndkRel -match '^ndk[\\/](.+)$') { $ndkVersion = $Matches[1] }
}
if ([string]::IsNullOrWhiteSpace($NdkHome)) {
    $why = if ($SdkDir) {
        "No usable NDK found under the SDK at '$SdkDir' (checked <sdk>\ndk\* and <sdk>\ndk-bundle)."
    } else {
        'No Android SDK was discovered (checked local.properties sdk.dir, ANDROID_HOME / ANDROID_SDK_ROOT and common install locations).'
    }
    $msg = "NDK not found. $why`r`n`r`n" +
        "Install the Android NDK, then rerun this build:`r`n" +
        "  (a) Android Studio: SDK Manager > SDK Tools > tick 'NDK (Side by side)' > Apply.`r`n" +
        "  (b) Command line:   <sdk>\cmdline-tools\latest\bin\sdkmanager.bat `"ndk;27.2.12479018`"`r`n" +
        "  (c) Manual:         download from https://developer.android.com/ndk/downloads, unzip and`r`n" +
        "                      set ANDROID_NDK_HOME to the android-ndk-rXX root (or pass -NdkHome).`r`n" +
        "If no SDK is installed at all, install one first (Android Studio or cmdline-tools), or point`r`n" +
        "ANDROID_HOME / local.properties sdk.dir at an existing SDK directory."
    Stop-Build $msg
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
    Stop-Build "NDK layout mismatch: $toolchainDir does not exist (check -NdkHome points at the android-ndk-rXX root)" "point ANDROID_NDK_HOME or -NdkHome at a complete NDK root, or reinstall it: sdkmanager --install ndk;<version>"
}
# Sysroot stub-lib search dirs. rust-lld resolves `-l<name>` against the FIRST -L dir that has the
# file, and each NDK per-API dir is a *symbol-filtered* stub set: a lib present in an older dir may
# simply not export the newer symbols yet. Hence the minSdk dir must lead (see $apiMin below), then
# API-21 as legacy fallback, then the lowest API>=31 dir for newer-only libs (libaaudio for
# cpal/sys-audio exists from API 29+; the linked .so then needs device API>=29 at runtime), then
# clang runtime libs (libunwind; version dir by wildcard).
$sysrootBase = Join-Path $toolchainDir 'sysroot\usr\lib\aarch64-linux-android'
if (-not (Test-Path $sysrootBase)) {
    Stop-Build "NDK sysroot missing: $sysrootBase" "the NDK at '$NdkHome' looks partial (cancelled sdkmanager install?) - reinstall it: sdkmanager --install ndk;<version>"
}
$sysrootLib = Join-Path $sysrootBase '21'
$apiFallback = Get-ChildItem $sysrootBase -Directory | Where-Object { [int]$_.Name -ge 31 } | Sort-Object { [int]$_.Name } | Select-Object -First 1
# The lowest API dir that covers minSdk 24 (app/build.gradle). FIRST in the search order, on two
# counts proven against NDK r27 (llvm-readelf on the stubs):
#   * libcamera2ndk.so does not exist below API 24 at all -> `-lcamera2ndk` would be "library not
#     found" if only the 21 / >=31 dirs were reachable before it;
#   * libmediandk.so DOES exist in the API-21 dir but exports no AImage*/AImageReader* (added in
#     API 24). Picking that stub leaves the symbols undefined, and because a shared object permits
#     undefined symbols lld stays silent and (--as-needed) drops DT_NEEDED for libmediandk.so ->
#     the APK only dies at dlopen with "cannot locate symbol AImageReader_new". Leading with the
#     API-24 stub resolves them and records both DT_NEEDED entries.
$apiMin = Get-ChildItem $sysrootBase -Directory |
    Where-Object { $_.Name -match '^\d+$' -and [int]$_.Name -ge 24 } |
    Sort-Object { [int]$_.Name } | Select-Object -First 1
if (-not $apiMin) {
    Stop-Build "NDK sysroot has no API>=24 lib dir under $sysrootBase (needed for libcamera2ndk.so / AImage*)" "this NDK is too old or partial - install NDK r27: sdkmanager --install ndk;<version>"
}
$clangRoot = Join-Path $toolchainDir 'lib\clang'
if (-not (Test-Path $clangRoot)) {
    Stop-Build "NDK missing lib\clang under $toolchainDir" "the NDK at '$NdkHome' looks partial - reinstall it: sdkmanager --install ndk;<version>"
}
$clangDir = Get-ChildItem $clangRoot -Directory | Select-Object -First 1
if (-not $clangDir) { Stop-Build "NDK has no lib\clang\<version> dir under $clangRoot" "the NDK at '$NdkHome' looks partial - reinstall it: sdkmanager --install ndk;<version>" }
$clangLib = Join-Path $clangDir.FullName "lib\linux\aarch64"
# rust-lld search order comes from -L; injected via env var so it only affects this script process.
# CAUTION: env vars are parsed as plain strings; on Windows the quotes in `-L "path"` are NOT
# stripped and reach lld verbatim, making EVERY system library (-lc/-ldl/-lm/...) unresolvable.
# Therefore use the single-argument `-L<path>` form: no spaces, no quotes (paths have no spaces).
# Search order: minSdk(API-24) stubs first (AImage*/camera2ndk), then API-21 fallback (bionic
# basics), then API>=31 stubs (aaudio), then clang runtime.
$rflags = "-L$($apiMin.FullName -replace '\\','/')"
$rflags += " -L$($sysrootLib -replace '\\','/')"
if ($apiFallback) { $rflags += " -L$($apiFallback.FullName -replace '\\','/')" }
$rflags += " -L$($clangLib -replace '\\','/')"
$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS = $rflags
Write-Host "RUSTFLAGS <- $($env:CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS)"

# --- 1b. C / assembly toolchain for cc-rs -------------------------------------------------
# Dependencies that compile C or assembly (ring for a TLS backend, openssl, zstd, ...) do it
# through cc-rs, which needs a CROSS clang. The rust-lld setup above covers rustc's final link
# only, so without this block such a crate dies with:
#   error: failed to find tool "aarch64-linux-android-clang": program not found
# The NDK ships no un-suffixed wrapper name, only <triple><api>-clang, so point cc-rs straight
# at the API-matched wrapper ('<name>.cmd' on Windows) and hand over AR/RANLIB from the same
# LLVM. Both env var spellings are exported: cc-rs probes CC_<triple> first, then
# CC_<triple_with_underscores>, and a host compiler (MSVC cl.exe) must never win over these.
$ndkBin = Join-Path $toolchainDir 'bin'
$isWindowsHost = $IsWindows -or $env:OS -eq 'Windows_NT'
$androidApi = [int]$apiMin.Name
$ccTool = Join-Path $ndkBin "aarch64-linux-android$androidApi-clang$(if ($isWindowsHost) { '.cmd' })"
$cxxTool = Join-Path $ndkBin "aarch64-linux-android$androidApi-clang++$(if ($isWindowsHost) { '.cmd' })"
$ccTarget = ''
if (-not (Test-Path $ccTool)) {
    # Unusual NDK layout (no API-suffixed wrapper): plain driver + an explicit --target instead.
    $exe = if ($isWindowsHost) { '.exe' } else { '' }
    $ccTool = Join-Path $ndkBin "clang$exe"
    $cxxTool = Join-Path $ndkBin "clang++$exe"
    $ccTarget = "--target=aarch64-linux-android$androidApi"
}
$binExe = if ($isWindowsHost) { '.exe' } else { '' }
$ccEnv = @{
    'CC_aarch64-linux-android' = $ccTool
    'CC_aarch64_linux_android' = $ccTool
    'CXX_aarch64-linux-android' = $cxxTool
    'CXX_aarch64_linux_android' = $cxxTool
    'AR_aarch64-linux-android' = (Join-Path $ndkBin "llvm-ar$binExe")
    'AR_aarch64_linux_android' = (Join-Path $ndkBin "llvm-ar$binExe")
    'RANLIB_aarch64-linux-android' = (Join-Path $ndkBin "llvm-ranlib$binExe")
    'RANLIB_aarch64_linux_android' = (Join-Path $ndkBin "llvm-ranlib$binExe")
}
if ($ccTarget) {
    $ccEnv['CFLAGS_aarch64-linux-android'] = $ccTarget
    $ccEnv['CFLAGS_aarch64_linux_android'] = $ccTarget
    $ccEnv['CXXFLAGS_aarch64-linux-android'] = $ccTarget
    $ccEnv['CXXFLAGS_aarch64_linux_android'] = $ccTarget
}
foreach ($k in $ccEnv.Keys) { [System.Environment]::SetEnvironmentVariable($k, $ccEnv[$k]) }
# Build scripts that do their own NDK discovery (bindgen, cmake-driven crates) read these.
if ([string]::IsNullOrWhiteSpace($env:ANDROID_NDK_HOME)) { $env:ANDROID_NDK_HOME = $NdkHome }
if ([string]::IsNullOrWhiteSpace($env:ANDROID_NDK_ROOT)) { $env:ANDROID_NDK_ROOT = $NdkHome }
Write-Host "CC <- $ccTool"

# --- 1c. environment preflight (one report; fail BEFORE cargo/gradle) ----------------------
# Everything a build needs is validated here in one pass, so a broken environment produces a short
# actionable block instead of a gradle/rustc stack hundreds of lines deep. The report is printed
# FIRST (including the values that WERE resolved), then the missing pieces fail hard with exit 1.
# On top of what sections 1/1a/1b discovered, this checks:
#   * cargo on PATH, and rustup's prebuilt std for the target (else every dependency dies with
#     "can't find crate for `core`");
#   * a JDK >= $MIN_JAVA actually present (gradle would report it as an AGP variant mismatch);
#   * a gradle launcher (wrapper or PATH) so packaging cannot fail on "gradle not recognized";
#   * the cc-rs tools (clang wrapper / llvm-ar / llvm-ranlib) the 1b block points at.
function Assert-Tool {
    param([string]$Path, [string]$What, [string]$Fix)
    if (-not (Test-Path $Path)) { Stop-Build "$What not found: $Path" $Fix }
}
$cargoCmd = Get-Command cargo -ErrorAction SilentlyContinue
if (-not $cargoCmd) {
    Stop-Build 'cargo is not on PATH.' 'install Rust from https://rustup.rs, then reopen the terminal (PATH is captured when the shell starts).'
}
$cargoVer = 'unknown'
try { $cargoVer = (& cargo --version 2>&1 | Out-String).Trim() } catch { }
$rustcCmd = Get-Command rustc -ErrorAction SilentlyContinue
$stdDir = $null
if ($rustcCmd) {
    $rustSysroot = ''
    try { $rustSysroot = (& rustc --print sysroot 2>&1 | Out-String).Trim() } catch { }
    if ($rustSysroot -and (Test-Path (Join-Path $rustSysroot "lib\rustlib\$target"))) {
        $stdDir = Join-Path $rustSysroot "lib\rustlib\$target"
    }
}
$jdkDir = $env:JAVA_HOME
$jdkMajor = if ($jdkDir) { Get-JavaMajor $jdkDir } else { $null }
# Full version for the report (Get-JavaMajor only keeps the major, e.g. 17.0.20.1 -> 17).
$jdkVer = if ($jdkMajor) { "Java $jdkMajor" } else { 'unreadable' }
if ($jdkDir -and (Test-Path (Join-Path $jdkDir 'release'))) {
    $jm = Select-String -Path (Join-Path $jdkDir 'release') -Pattern 'JAVA_VERSION="?([^"\s]+)"?' | Select-Object -First 1
    if ($jm) { $jdkVer = "Java $($jm.Matches[0].Groups[1].Value)" }
}
$jdkState = if (-not $jdkDir) { 'unset' } else { "'$jdkDir' ($jdkVer)" }
# NDK revision straight from the NDK itself (folder names vary: 27.2.x, android-ndk-r27c).
$ndkRev = 'unknown'
$ndkPropsFile = Join-Path $NdkHome 'source.properties'
if (Test-Path $ndkPropsFile) {
    $revLine = Get-Content $ndkPropsFile | Where-Object { $_ -match '^\s*Pkg\.Revision' } | Select-Object -First 1
    if ($revLine) { $ndkRev = ($revLine -split '=', 2)[1].Trim() }
}
# minSdk as declared by the shell project, to cross-check against the stub API used for linking.
$minSdk = 'unknown'
$appGradleFile = Join-Path $androidDir 'app\build.gradle'
if (Test-Path $appGradleFile) {
    $m = Select-String -Path $appGradleFile -Pattern 'minSdk(?:Version)?\s*=?\s*(\d+)' | Select-Object -First 1
    if ($m) { $minSdk = $m.Matches[0].Groups[1].Value }
}
$gradlewName = if ($isWindowsHost) { 'gradlew.bat' } else { 'gradlew' }
$gradlewPath = Join-Path $androidDir $gradlewName
$hasGradle = $true
$gradleOnPath = Get-Command gradle -ErrorAction SilentlyContinue
if (Test-Path $gradlewPath) {
    $gradleText = "wrapper $gradlewName"
    $wrapperProps = Join-Path $androidDir 'gradle\wrapper\gradle-wrapper.properties'
    if (Test-Path $wrapperProps) {
        $urlLine = Get-Content $wrapperProps | Where-Object { $_ -match '^\s*distributionUrl' } | Select-Object -First 1
        if ($urlLine -match 'gradle-([0-9][^-]+?)-\w+\.zip') {
            $distVer = $Matches[1]
            $dists = if ($env:GRADLE_USER_HOME) { Join-Path $env:GRADLE_USER_HOME 'wrapper\dists' }
                elseif ($env:USERPROFILE) { Join-Path $env:USERPROFILE '.gradle\wrapper\dists' }
                else { $null }
            if ($dists -and -not (Test-Path (Join-Path $dists "gradle-$distVer-bin"))) {
                $gradleText += " ($distVer, NOT cached yet - first run downloads it)"
            } else {
                $gradleText += " ($distVer, distribution cached)"
            }
        }
    }
} elseif ($gradleOnPath) {
    $gradleText = "PATH $($gradleOnPath.Source)"
} else {
    $hasGradle = $false
    $gradleText = 'MISSING'
}
Write-Host ''
Write-Host '--- environment preflight --------------------------------------------------------------'
Write-Host "  cargo        $cargoVer"
Write-Host "  rust std     $(if ($stdDir) { $stdDir } else { "MISSING for $target" })"
Write-Host "  SDK          $(if ($SdkDir) { $SdkDir } else { 'not resolved (relies on local.properties)' })"
Write-Host "  NDK          $NdkHome (Pkg.Revision $ndkRev, host $hostTag)"
Write-Host "  API          link stubs API $androidApi, shell minSdk $minSdk, clang $($clangDir.Name)"
Write-Host "  cc-rs        $ccTool"
Write-Host "  JDK          $(if ($jdkDir) { "$jdkDir ($jdkVer, min $MIN_JAVA)" } else { 'MISSING (JAVA_HOME unset)' })"
Write-Host "  gradle       $gradleText"
Write-Host "  artifact     $target / $abi -> $soName"
Write-Host ''
# Hard failures last, so the report above always shows what was (and was not) resolved.
if (-not $stdDir) {
    Stop-Build "Rust std for target '$target' is not installed ($(if ($rustcCmd) { 'rustc found, but its toolchain lacks the target' } else { 'rustc is not on PATH' }))." "rustup target add $target"
}
if (-not $jdkDir -or -not $jdkMajor -or $jdkMajor -lt $MIN_JAVA) {
    Stop-Build ("no JDK $MIN_JAVA+ for gradle. JAVA_HOME=$jdkState`r`n  probed: $(if ($probed) { $probed -join '; ' } else { 'nothing usable' })") ("point HYGUI_JAVA_HOME (wins over JAVA_HOME) or JAVA_HOME at a JDK $MIN_JAVA+, or install one under $(if ($toolsRoot) { Join-Path $toolsRoot 'jdk' } else { '<tools-root>\jdk' })")
}
if (-not $hasGradle) {
    Stop-Build "no Gradle launcher for the shell project '$androidDir' (no $gradlewName, no gradle on PATH)." "run through 'cargo hygui android' (the tool injects the pinned wrapper), or install Gradle and put it on PATH."
}
Assert-Tool $ccTool 'C compiler (NDK clang wrapper)' "the NDK at '$NdkHome' looks partial - reinstall it: sdkmanager --install ndk;<version>"
Assert-Tool (Join-Path $ndkBin "llvm-ar$binExe") 'llvm-ar (NDK bin)' "the NDK at '$NdkHome' looks partial - reinstall it: sdkmanager --install ndk;<version>"
Assert-Tool (Join-Path $ndkBin "llvm-ranlib$binExe") 'llvm-ranlib (NDK bin)' "the NDK at '$NdkHome' looks partial - reinstall it: sdkmanager --install ndk;<version>"

# --- 2. cargo cross build (cdylib entry lives in the example crate) --------
Push-Location $repoRoot
try {
    # cargo profile: Fast uses the thin-LTO release-fast profile, but gradle still builds a Release variant.
    $profile = if ($Release) { if ($Fast) { 'release-fast' } else { 'release' } } else { 'debug' }
    # --lib: only the crate library (the cdylib .so) is needed. The app's own bins are host
    # programs that make no sense for android -- linking them only costs time and warns about a
    # missing _start entry symbol.
    $cargoArgs = @('build', '-p', $Crate, '--lib', '--target', $target)
    if ($Release -and $Fast) { $cargoArgs += @('--profile', 'release-fast') }
    elseif ($Release) { $cargoArgs += '--release' }
    # Feature selection: same flags cargo takes, so the CLI's `--features a,b` maps 1:1 here.
    if ($NoDefaultFeatures) { $cargoArgs += '--no-default-features' }
    if ($Features) { $cargoArgs += @('--features', $Features) }
    # Extra flags from the CLI: keep them last so cargo sees them after the managed ones.
    if ($ExtraCargoArgs) { $cargoArgs += @($ExtraCargoArgs -split '\s+' | Where-Object { $_ }) }
    Write-Host "==> cargo $($cargoArgs -join ' ')"
    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed (exit $LASTEXITCODE)" }

    # --- 3. copy .so into shell-project jniLibs ------------------------------
    $soSrc = Join-Path $repoRoot "target\$target\$profile\$soName"
    if (-not (Test-Path $soSrc)) { Write-Error "Artifact not found: $soSrc (did cargo build the $profile profile for $target?)" }
    # freshness guard: warn if the built .so predates the newest crate source (possible stale link).
    # In a standalone (non-workspace) crate $crateDir IS the repo root, so target\ is skipped (its
    # output is newer by definition, and a populated target dir makes the scan crawl); only *.rs
    # plus the crate's own manifest count -- an unrelated *.toml (e.g. .cargo\config.toml) would
    # otherwise report a bogus "stale .so".
    $buildRoot = Join-Path $repoRoot 'target'
    $newest = (@(Get-Item (Join-Path $crateDir 'Cargo.toml')) + @(
        Get-ChildItem $crateDir -Recurse -File -Include '*.rs' -ErrorAction SilentlyContinue |
            Where-Object { -not $_.FullName.StartsWith($buildRoot, [System.StringComparison]::OrdinalIgnoreCase) }
    )) | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    $soItem = Get-Item $soSrc
    if ($newest -and $newest.LastWriteTime -gt $soItem.LastWriteTime) {
        Write-Warning "target .so ($($soItem.LastWriteTime)) older than newest source '$($newest.Name)'; run 'cargo clean -p $Crate --target $target' if unexpected (a full 'cargo clean' also drops the shell project under target\android)."
    }
    $jniDir = Join-Path $androidDir "app\src\main\jniLibs\$abi"
    New-Item -ItemType Directory -Force -Path $jniDir | Out-Null
    Copy-Item $soSrc (Join-Path $jniDir $soName) -Force
    Write-Host "==> .so copied -> $jniDir"
}
finally { Pop-Location }

# --- 4. gradle packaging (APK or AAB) --------------------------------------
Push-Location $androidDir
try {
    $task = if ($Aab) { 'bundle' } else { 'assemble' }
    $task += if ($Release) { 'Release' } else { 'Debug' }
    # Gradle wrapper is injected by huiyu-gui-build into the shell project; prefer the OS-appropriate
    # wrapper launcher (pinned distribution) so a machine-installed gradle is NOT required. Only fall
    # back to a PATH `gradle` when no wrapper launcher is present (rare/manual runs).
    if ($IsWindows -or $env:OS -eq 'Windows_NT') {
        if (Test-Path '.\gradlew.bat') { $gradle = '.\gradlew.bat' } else { $gradle = 'gradle' }
    } else {
        if (Test-Path './gradlew') { $gradle = './gradlew' } else { $gradle = 'gradle' }
    }
    # Pass the discovered NDK version as -PndkVersion so the shell project can set AGP ndkVersion
    # (strips the Rust .so) WITHOUT hardcoding a version; manual gradle runs without the property
    # keep their existing behavior (hardcoded ndkVersion or no strip).
    $gradleArgs = @($task)
    # Speed-up flags for repeated packaging (zero-regression, shell project is tiny):
    #   --parallel        build the (few) Gradle modules concurrently
    #   --build-cache     reuse up-to-date task outputs across runs (config-cache left OFF: AGP +
    #                     dynamic -PndkVersion / file() keystore reads can churn it for no gain here)
    # Daemon stays enabled (default) so consecutive invocations skip JVM startup.
    $gradleArgs += @('--parallel', '--build-cache')
    if ($ndkVersion) { $gradleArgs += "-PndkVersion=$ndkVersion"; Write-Host "==> AGP ndkVersion <- $ndkVersion" }
    # Screen orientation: the shell manifest declares android:screenOrientation="${screenOrientation}" and
    # app/build.gradle maps the placeholder from -PscreenOrientation (default 'unspecified', i.e. follow
    # the system). Passed only when requested, so a plain run keeps the shell's own default.
    if ($Orientation) { $gradleArgs += "-PscreenOrientation=$Orientation"; Write-Host "==> screenOrientation <- $Orientation" }
    Write-Host "==> $gradle $($gradleArgs -join ' ')"
    & $gradle @gradleArgs
    if ($LASTEXITCODE -ne 0) { throw "gradle $task failed (exit $LASTEXITCODE)" }
}
finally { Pop-Location }

Write-Host "==> Done. Artifacts under $androidDir\app\build\outputs\ (apk or bundle)."
