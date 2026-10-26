#!/usr/bin/env bash
# ============================================================================
# HuiYu GUI — iOS 打包 · macOS 一键出包（.app / .ipa）
# ----------------------------------------------------------------------------
# 在 Mac 上直接执行即可打包最终产物。支持两种来源：
#   A) Windows 交叉编译产物包（target/ios-bundle/）：其 ios-shell/rust/ 已含 libhuiyu_gui_example.a，
#      本脚本跳过 cargo build，直接进入 xcodegen + xcodebuild。
#        用法：cd ios-bundle && chmod +x package_ios_mac.sh && ./package_ios_mac.sh
#   B) Mac 本机源码（本仓 clone）：无预编译 .a，本脚本自动
#      cargo build --target aarch64-apple-ios --release --lib 产出 .a 再打包。
#        用法：bash scripts/ios/package_ios_mac.sh
#      repo 模式下壳模板会先物化到 <仓根>/target/ios-bundle/ 再在其中构建，
#      临时产物（build/DerivedData、xcodeproj、rust/.a）与最终产物（export/.app/.ipa）
#      统一落 target/ 下，不污染源码树 scripts/ios/。
#
# 前置（场景 B 或需要重编时）：Xcode + Command Line Tools、
#   rustup target add aarch64-apple-ios、brew install xcodegen。
#
# 可选环境变量：
#   CONFIG=Release|Debug        构建档位（默认 Release）
#   TEAM_ID=<AppleTeamID>       代码签名 Team；留空走 ad-hoc/无签名（仅设备越狱或本地跑）。
#   EXPORT=ipa|app              产物形态（默认 ipa；无签名/无 Team 时自动降为 app）。
#   CRATE=huiyu-gui-example     场景 B 下被打包 crate。
#   LIB_NAME=huiyu_gui_example  静态库名（lib<LIB_NAME>.a）。
# ============================================================================
set -euo pipefail

CONFIG="${CONFIG:-Release}"
TEAM_ID="${TEAM_ID:-}"
EXPORT="${EXPORT:-ipa}"
CRATE="${CRATE:-huiyu-gui-example}"
LIB_NAME="${LIB_NAME:-huiyu_gui_example}"
TARGET="aarch64-apple-ios"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# ---- 定位 workspace 根（向上找 Cargo.toml；bundle 模式拷到 Mac 后无仓时为空） ----
REPO_ROOT=""
probe="$SCRIPT_DIR"
while [[ "$probe" != "/" ]]; do
  if [[ -f "$probe/Cargo.toml" ]]; then REPO_ROOT="$probe"; break; fi
  probe="$(dirname "$probe")"
done

# ---- 定位 ios-shell 壳工程目录（bundle 模式优先 ./ios-shell） ----
if [[ -d "$PWD/ios-shell" ]]; then
  SHELL_DIR="$PWD/ios-shell"
  echo "==> 壳工程（bundle 模式）: $SHELL_DIR"
elif [[ -d "$SCRIPT_DIR/ios-shell" ]]; then
  if [[ -n "$REPO_ROOT" ]]; then
    # repo 模式：先把壳模板物化进 target/ios-bundle 再在其中工作——打包的临时产物
    # （xcodeproj/DerivedData/rust 静态库拷贝）与最终产物（export 的 .app/.ipa）统一
    # 落在 target/ 下，scripts/ios/ 仅作只读模板不被构建输出污染；bundle 结构与
    # Windows 侧产出同构。cp 为覆盖式，不清除目标已有内容（如上次编好的 rust/*.a，
    # 命中时仍可跳过 cargo build 直接 xcodebuild）。
    WORK="$REPO_ROOT/target/ios-bundle"
    mkdir -p "$WORK/ios-shell"
    cp -Rf "$SCRIPT_DIR/ios-shell/." "$WORK/ios-shell/"
    cp -f "${BASH_SOURCE[0]}" "$WORK/package_ios_mac.sh"
    SHELL_DIR="$WORK/ios-shell"
    echo "==> 壳工程（repo 模式）：模板已物化 → $SHELL_DIR（产物统一落 target/）"
  else
    SHELL_DIR="$SCRIPT_DIR/ios-shell"
    echo "==> 壳工程（repo 模式，未找到 workspace 根，就地工作）: $SHELL_DIR"
  fi
else
  echo "✗ 未找到 ios-shell/ 目录（应在 ios-bundle 内运行，或本脚本同级的 scripts/ios/ios-shell）。" >&2
  exit 1
fi

# ---- 确保静态库就位：无 .a 则 cargo build（要求能定位到 Cargo 源码） ----
RUST_DIR="$SHELL_DIR/rust"
LIB_A="$RUST_DIR/lib${LIB_NAME}.a"
if [[ ! -f "$LIB_A" ]]; then
  echo "==> 未发现预编译 $LIB_A，进入 cargo build（需 Mac 上有本仓源码 + Xcode SDK）..."
  if [[ -z "$REPO_ROOT" ]]; then
    echo "✗ 既无预编译 .a，也找不到 Cargo.toml（bundle 缺 .a 时无法在 Mac 重编）。" >&2
    echo "  请在 Windows 侧带 -SdkPath 交叉编译产出 .a，或在 Mac 上 clone 整仓后运行。" >&2
    exit 1
  fi
  rustup target list --installed | grep -q "$TARGET" || rustup target add "$TARGET"
  ( cd "$REPO_ROOT" && cargo build -p "$CRATE" --target "$TARGET" --lib $( [[ "$CONFIG" == Release ]] && echo --release ) )
  PROFILE_DIR=$( [[ "$CONFIG" == Release ]] && echo release || echo debug )
  SRC_A="$REPO_ROOT/target/$TARGET/$PROFILE_DIR/lib${LIB_NAME}.a"
  [[ -f "$SRC_A" ]] || { echo "✗ 未找到 cargo 产物 $SRC_A" >&2; exit 1; }
  mkdir -p "$RUST_DIR"
  cp -f "$SRC_A" "$LIB_A"
  echo "    ✓ 已复制 $SRC_A → $LIB_A"
else
  echo "==> 使用预编译静态库: $LIB_A"
fi

# ---- xcodegen 生成 .xcodeproj ----
command -v xcodegen >/dev/null || { echo "✗ 缺 xcodegen：brew install xcodegen" >&2; exit 1; }
echo "==> xcodegen generate ..."
( cd "$SHELL_DIR" && xcodegen generate )

# ---- 签名策略 ----
if [[ -z "$TEAM_ID" ]]; then
  echo "! 未设 TEAM_ID：走无签名/自动，EXPORT 降级为 app（无法产 device ipa）。"
  EXPORT="app"
  SIGN_ARGS=("CODE_SIGNING_ALLOWED=NO" "CODE_SIGN_IDENTITY=" "CODE_SIGN_STYLE=Manual")
else
  SIGN_ARGS=("DEVELOPMENT_TEAM=$TEAM_ID" "CODE_SIGN_STYLE=Automatic")
fi

DERIVED="$SHELL_DIR/build/DerivedData"
echo "==> xcodebuild build（CONFIG=$CONFIG, iphoneos）..."
( cd "$SHELL_DIR" && xcodebuild -project HuiyuApp.xcodeproj -scheme HuiyuApp \
    -configuration "$CONFIG" -sdk iphoneos -destination 'generic/platform=iOS' \
    -derivedDataPath "$DERIVED" build "${SIGN_ARGS[@]}" )

APP_PATH="$(find "$DERIVED/Build/Products/${CONFIG}-iphoneos" -maxdepth 1 -name 'HuiyuApp.app' | head -1)"
[[ -n "$APP_PATH" ]] || { echo "✗ 未定位到 .app 产物" >&2; exit 1; }

OUT_DIR="$SHELL_DIR/../export"
mkdir -p "$OUT_DIR"
cp -R "$APP_PATH" "$OUT_DIR/"
echo "==> .app: $OUT_DIR/$(basename "$APP_PATH")"

if [[ "$EXPORT" == "ipa" ]]; then
  echo "==> 打包 .ipa ..."
  PAYLOAD="$SHELL_DIR/build/ipa_payload/Payload"
  rm -rf "$SHELL_DIR/build/ipa_payload"; mkdir -p "$PAYLOAD"
  cp -R "$APP_PATH" "$PAYLOAD/"
  ( cd "$SHELL_DIR/build/ipa_payload" && zip -qry "$OUT_DIR/HuiyuApp.ipa" Payload )
  echo "==> .ipa: $OUT_DIR/HuiyuApp.ipa"
fi

printf '\n全部完成 ✔  产物目录: %s\n' "$OUT_DIR"
