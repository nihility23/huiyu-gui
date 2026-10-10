# huiyu-gui Android build pipeline. Now EMBEDDED into the huiyu-gui-build crate
# (include_str!) and materialized to a temp file at runtime, so a `cargo install`ed
# binary no longer depends on an in-repo scripts/ file. Primary entry is:
#   cargo hygui android [crate] [--debug|--fast|--aab]
# which invokes this script with -RepoRoot <workspace-root> -Crate <crate>.
#
# Flow: cargo cross-compiles the cdylib .so -> copy into shell-project jniLibs -> gradle packaging.
# The NDK sysroot / libunwind -L search paths are injected here (NOT hardcoded in .cargo/config.toml).
#
# Manual usage (rare; from the repo root, or pass -RepoRoot explicitly):
#   .\huiyu-gui-build\assets\build_android.ps1 -RepoRoot <repoRoot>              # debug APK
#   ...\build_android.ps1 -RepoRoot <r> -Release                                 # release (signed if keystore.properties exists)
#   ...\build_android.ps1 -RepoRoot <r> -Aab -Release                             # AAB (Play Store format)
#   ...\build_android.ps1 -RepoRoot <r> -Crate my_app                             # build a different crate (shell project under my_app\android)
#   ...\build_android.ps1 -RepoRoot <r> -Release -Fast                            # release-fast profile (thin LTO; faster to build, bigger .so)
#   ...\build_android.ps1 -RepoRoot <r> -NdkHome D:\other\ndk                     # explicit NDK (default: $env:ANDROID_NDK_HOME)
#
# Prereqs: rustup target aarch64-linux-android installed. A pinned Gradle wrapper is injected into the
#   shell project by huiyu-gui-build, so a machine-installed gradle is NOT required (gradlew.bat / ./gradlew
#   downloads the pinned distribution on first run). JDK is AUTO-DISCOVERED (JAVA_HOME / PATH win if already
#   set; else found next to the android SDK dir -- from local.properties or ANDROID_HOME/ANDROID_SDK_ROOT --,
#   then Android Studio JBR).
#   The discovered NDK version is handed to gradle as -PndkVersion so scaffolded shell projects get AGP strip
#   without hardcoding a version (template reads project.ndkVersion when the property is present).
# NOTE: keep this file ASCII-only. Windows PowerShell 5.1 reads BOM-less files as ANSI (GBK on zh-CN
# hosts); non-ASCII bytes break parsing in ways that silently change/kill the script.
param(
    [string]$Crate = 'huiyu-gui-example',
    [string]$RepoRoot = '',
    [string]$NdkHome = $env:ANDROID_NDK_HOME,
    [switch]$Release,
    [switch]$Fast,
    [switch]$Aab
)

$ErrorActionPreference = 'Stop'
# Repo root is passed in by the build tool (running from a temp file makes $PSScriptRoot useless);
# manual runs fall back to the current directory.
$repoRoot = if ($RepoRoot) { $RepoRoot } else { (Get-Location).Path }
$androidDir = Join-Path $repoRoot "$Crate\android"
# cdylib artifact name: crate name with '-' replaced by '_'
$soName = "lib$($Crate -replace '-', '_').so"
$target = 'aarch64-linux-android'
$abi = 'arm64-v8a'

# --- 1. Locate NDK and inject linker -L search paths -----------------------
$SdkDir = $null
if ([string]::IsNullOrWhiteSpace($NdkHome)) {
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
}
if ([string]::IsNullOrWhiteSpace($NdkHome) -and $SdkDir) {
    # sdkmanager installs NDK under <sdk>\ndk\<version>; pick the newest so a fresh shell still builds.
    $ndkRoot = Join-Path $SdkDir 'ndk'
    if (Test-Path $ndkRoot) {
        $NdkHome = (Get-ChildItem $ndkRoot -Directory | Sort-Object Name -Descending | Select-Object -First 1).FullName
        Write-Host "NDK auto-discovered from '$NdkHome'"
    }
}

# --- 1a. Auto-discover JDK & Gradle (drop the manual JAVA_HOME / PATH prereq) ----------
# Precedence: a USABLE env value wins; else sibling folders of the SDK (sdk\..\jdk, sdk\..\gradle),
# then Android Studio JBR, then IDEA JBR, then whatever `java` resolves to on PATH.
# "Usable" matters: AGP 8.x needs JDK 17+, and a globally exported JAVA_HOME pointing at an old
# JDK (e.g. Java 8 for some other toolchain) otherwise makes gradle die deep inside dependency
# resolution with an opaque "...compatible with Java 8" variant-mismatch error. So every candidate
# is version-probed and the first one >= 17 wins; if none qualifies, JAVA_HOME is left as-is.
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
$toolsRoot = if ($SdkDir) { Split-Path -Parent $SdkDir } else { $null }
$jdkCandidates = @()
if (-not [string]::IsNullOrWhiteSpace($env:JAVA_HOME)) { $jdkCandidates += $env:JAVA_HOME }
if ($toolsRoot) {
    $jdkBase = Join-Path $toolsRoot 'jdk'
    if (Test-Path $jdkBase) {
        Get-ChildItem $jdkBase -Directory |
            Where-Object { Test-Path (Join-Path $_.FullName 'bin\java.exe') } |
            Sort-Object Name -Descending |
            ForEach-Object { $jdkCandidates += $_.FullName }
    }
}
foreach ($base in @($env:LOCALAPPDATA, $env:ProgramFiles, ${env:ProgramFiles(x86)})) {
    if (-not $base) { continue }
    foreach ($rel in @('Program Files\Android\Android Studio\jbr', 'JetBrains\IntelliJ IDEA\jbr')) {
        $jbr = Join-Path $base $rel
        if (Test-Path (Join-Path $jbr 'bin\java.exe')) { $jdkCandidates += $jbr }
    }
}
$javaOnPath = (Get-Command java -ErrorAction SilentlyContinue)
if ($javaOnPath) {
    # javapath shims (Oracle) hold java.exe directly, not a JAVA_HOME layout; only accept <dir>\bin\java.
    $pathHome = Split-Path -Parent (Split-Path -Parent $javaOnPath.Source)
    if (Test-Path (Join-Path $pathHome 'bin\java.exe')) { $jdkCandidates += $pathHome }
}
$picked = $null
foreach ($c in ($jdkCandidates | Select-Object -Unique)) {
    if ((Get-JavaMajor $c) -ge $MIN_JAVA) { $picked = $c; break }
}
if ($picked) {
    if ($picked -ne $env:JAVA_HOME) {
        Write-Host "JAVA_HOME <- $picked (Java $((Get-JavaMajor $picked)); AGP needs $MIN_JAVA+)"
        $env:JAVA_HOME = $picked
    }
} elseif (-not [string]::IsNullOrWhiteSpace($env:JAVA_HOME)) {
    Write-Warning "JAVA_HOME '$($env:JAVA_HOME)' is Java $((Get-JavaMajor $env:JAVA_HOME)); gradle + AGP need JDK $MIN_JAVA+. No newer JDK discovered (checked sdk-sibling jdk, Android Studio/IDEA jbr, PATH) - the gradle step will likely fail."
} else {
    Write-Warning "JAVA_HOME unset and no JDK $MIN_JAVA+ discovered; gradle needs java on PATH."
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
$ndkVersion = $null
if ($NdkHome -and $SdkDir) {
    $ndkRel = $NdkHome.Substring($SdkDir.Length).TrimStart('\', '/')
    if ($ndkRel -match '^ndk[\\/](.+)$') { $ndkVersion = $Matches[1] }
}
if ([string]::IsNullOrWhiteSpace($NdkHome)) {
    Write-Error "NDK not found: set ANDROID_NDK_HOME (or -NdkHome), or keep sdk.dir in local.properties, or set ANDROID_HOME / ANDROID_SDK_ROOT so it resolves under <sdk>\ndk."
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
    # cargo profile: Fast uses the thin-LTO release-fast profile, but gradle still builds a Release variant.
    $profile = if ($Release) { if ($Fast) { 'release-fast' } else { 'release' } } else { 'debug' }
    $cargoArgs = @('build', '-p', $Crate, '--target', $target)
    if ($Release -and $Fast) { $cargoArgs += @('--profile', 'release-fast') }
    elseif ($Release) { $cargoArgs += '--release' }
    Write-Host "==> cargo $($cargoArgs -join ' ')"
    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed (exit $LASTEXITCODE)" }

    # --- 3. copy .so into shell-project jniLibs ------------------------------
    $soSrc = Join-Path $repoRoot "target\$target\$profile\$soName"
    if (-not (Test-Path $soSrc)) { Write-Error "Artifact not found: $soSrc (did cargo build the $profile profile for $target?)" }
    # freshness guard: warn if the built .so predates the newest crate source (possible stale link).
    $crateDir = Join-Path $repoRoot $Crate
    $newest = Get-ChildItem $crateDir -Recurse -File -Include '*.rs','*.toml' -ErrorAction SilentlyContinue |
        Sort-Object LastWriteTime -Descending | Select-Object -First 1
    $soItem = Get-Item $soSrc
    if ($newest -and $newest.LastWriteTime -gt $soItem.LastWriteTime) {
        Write-Warning "target .so ($($soItem.LastWriteTime)) older than newest source '$($newest.Name)'; run 'cargo clean' for $target if unexpected."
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
    if ($ndkVersion) { $gradleArgs += "-PndkVersion=$ndkVersion"; Write-Host "==> AGP ndkVersion <- $ndkVersion" }
    Write-Host "==> $gradle $($gradleArgs -join ' ')"
    & $gradle @gradleArgs
    if ($LASTEXITCODE -ne 0) { throw "gradle $task failed (exit $LASTEXITCODE)" }
}
finally { Pop-Location }

Write-Host "==> Done. Artifacts under $Crate\android\app\build\outputs\ (apk or bundle)."
