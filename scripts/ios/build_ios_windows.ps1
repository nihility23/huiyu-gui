# ============================================================================
# HuiYu GUI — iOS 打包 · Windows 侧（交叉编译 + 生成 Mac 一键包）
# ----------------------------------------------------------------------------
# 职责：
#   1) cargo check --target aarch64-apple-ios —— 在 Windows 上做全量类型检查（无需 SDK），
#      快速验证 iOS 后端代码通路（本仓唯一可在 Windows 完成的 Rust→iOS 验证回环）。
#   2) 交叉编译静态库 libhuiyu_gui_example.a ——【需 iOS SDK】。rustc 为 apple 目标代码生成
#      必须调用 iPhoneOS.sdk（经 xcrun 或 SDKROOT）。Windows 无 Xcode，故仅当你手动准备了
#      一份从 Xcode 抽取的 iPhoneOS.sdk 并配置 clang 时才能成功（见下 -SdkPath / 环境变量）。
#      若未提供 SDK：跳过第 2 步（不报错），改由 Mac 端脚本自行 cargo build。
#   3) 生成「Mac 一键包」target/ios-bundle/：含 ios-shell 壳工程模板 + package_ios_mac.sh +
#      （若第 2 步成功）已交叉编译好的 rust/libhuiyu_gui_example.a。整包拷到 Mac 即可出 .app/.ipa。
#
# 用法（PowerShell）：
#   powershell -ExecutionPolicy Bypass -File scripts\ios\build_ios_windows.ps1
#   # 提供 SDK 以启用真正的 Windows 交叉编译：
#   ... -SdkPath D:\ios_sdk\iPhoneOS.sdk
#   # 或设环境变量：$env:IOS_SDK_PATH="D:\ios_sdk\iPhoneOS.sdk"
# ============================================================================

[CmdletBinding()]
param(
    # 从 Xcode 抽取的 iPhoneOS.sdk 目录（含 SDKSettings.plist）。留空则跳过 Windows 交叉编译。
    [string]$SdkPath = $env:IOS_SDK_PATH,
    # 交叉链接用 clang 可执行文件（需支持 --target=arm64-apple-ios）。留空取 PATH 上的 clang。
    [string]$Clang = $env:IOS_CLANG,
    # 被打包 crate 名与库名（默认 example）。
    [string]$Crate = "huiyu-gui-example",
    [string]$LibName = "huiyu_gui_example",
    # release 档（默认 release；-Dev 走 dev 便于联调）。命名避开内置公共参数 -Debug。
    [switch]$Dev
)

$ErrorActionPreference = "Stop"
$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$RepoRoot = Resolve-Path (Join-Path $ScriptDir "..\..")
$Target = "aarch64-apple-ios"
$Profile = if ($Dev) { "debug" } else { "release" }
$ProfileFlag = if ($Dev) { @() } else { @("--release") }
$Bundle = Join-Path $RepoRoot "target\ios-bundle"

Write-Host "==> 仓根: $RepoRoot"
Write-Host "==> 目标: $Target ($Profile)"

# ---------- 1) 全量类型检查（无需 SDK） ----------
Write-Host "`n[1/3] cargo check --target $Target （Windows 可完成的 iOS 类型检查）..."
& cargo check -p $Crate --target $Target --lib
if ($LASTEXITCODE -ne 0) { throw "cargo check（$Target）失败：修复 iOS 后端编译错误后再打包。" }
Write-Host "    ✓ iOS 代码类型检查通过。"

# ---------- 2) 交叉编译静态库（需 SDK + clang，可选） ----------
$CrossBuilt = $false
$ObjA = $null
if ($SdkPath -and (Test-Path $SdkPath)) {
    if (-not $Clang) { $Clang = "clang" }
    Write-Host "`n[2/3] 交叉编译 staticlib（SDK=$SdkPath, linker=$Clang）..."
    # 让 rustc 跳过 xcrun：显式给出 SDKROOT；并配置 clang 交叉链接器 + isysroot。
    $env:SDKROOT = $SdkPath
    $env:IPHONEOS_DEPLOYMENT_TARGET = "13.0"
    $env:CARGO_TARGET_AARCH64_APPLE_IOS_LINKER = $Clang
    $env:CARGO_TARGET_AARCH64_APPLE_IOS_RUSTFLAGS = "-C link-arg=-isysroot -C link-arg=$SdkPath -C link-arg=-target -C link-arg=arm64-apple-ios"
    & cargo build -p $Crate --target $Target --lib @ProfileFlag
    if ($LASTEXITCODE -ne 0) {
        Write-Host "    ✗ 交叉编译失败（常见于 SDK 版本与 toolchain 不匹配 / clang 不支持该 target）。" -ForegroundColor Yellow
        Write-Host "      改由 Mac 端 package_ios_mac.sh 自行 cargo build。"
    } else {
        $ObjA = Join-Path $RepoRoot "target\$Target\$Profile\lib$LibName.a"
        if (Test-Path $ObjA) { $CrossBuilt = $true; Write-Host "    ✓ 产出: $ObjA" }
        else { Write-Host "    ! 未找到 $ObjA（crate-type 是否含 staticlib？），改由 Mac 编译。" -ForegroundColor Yellow }
    }
} else {
    Write-Host "`n[2/3] 未提供 iOS SDK（-SdkPath / `$env:IOS_SDK_PATH）——跳过 Windows 交叉编译。" -ForegroundColor Yellow
    Write-Host "      iOS 代码生成必须由 Apple SDK 完成；Mac 端脚本会自动 cargo build。"
}

# ---------- 3) 生成 Mac 一键包 ----------
Write-Host "`n[3/3] 生成 Mac 一键包: $Bundle"
if (Test-Path $Bundle) { Remove-Item -Recurse -Force $Bundle }
New-Item -ItemType Directory -Force -Path $Bundle | Out-Null
$ShellDest = Join-Path $Bundle "ios-shell"
Copy-Item -Recurse -Force (Join-Path $ScriptDir "ios-shell") $ShellDest
Copy-Item -Force (Join-Path $ScriptDir "package_ios_mac.sh") (Join-Path $Bundle "package_ios_mac.sh")
if ($CrossBuilt) {
    New-Item -ItemType Directory -Force -Path (Join-Path $ShellDest "rust") | Out-Null
    Copy-Item -Force $ObjA (Join-Path $ShellDest "rust\lib$LibName.a")
    Write-Host "    ✓ 已内嵌交叉编译的 lib$LibName.a（Mac 端可跳过 cargo build，直接 xcodebuild）。"
} else {
    Write-Host "    · 包内未含 .a：Mac 端 package_ios_mac.sh 会先 cargo build（需 Mac 上有本仓源码/或整仓拷贝）。"
}

Write-Host "`n================= 下一步（Mac） =================" -ForegroundColor Cyan
if ($CrossBuilt) {
    Write-Host @"
1) 把整个目录拷到 Mac：
     target\ios-bundle\   →  (Mac) ~/ios-bundle/
2) 在 Mac 上执行：
     cd ~/ios-bundle && chmod +x package_ios_mac.sh && ./package_ios_mac.sh
   即产出 build/HuiyuApp.app 与 export/HuiyuApp.ipa。
"@
} else {
    Write-Host @"
1) 在 Mac 上准备本仓源码（git clone 本仓库，或把整个仓库拷到 Mac）。
2) 拷脚本包（可选）：target\ios-bundle\ 里的 ios-shell + package_ios_mac.sh 已在仓内，
   Mac clone 后同样存在于 scripts\ios\ 与 target\ios-bundle\。
3) 在 Mac 上执行（脚本会自动 cargo build --target $Target 再链接打包）：
     cd <仓根> && bash scripts/ios/package_ios_mac.sh
   产物：target/ios-bundle/export（.app/.ipa）；临时产物（build/DerivedData、xcodeproj、rust/.a）
   同样落 target/ios-bundle/ 下，不污染源码树 scripts/ios/。
   前置：Mac 已装 Xcode + Command Line Tools + rustup target add $Target + brew install xcodegen。
"@
}
Write-Host "`n完成 ✔" -ForegroundColor Green
