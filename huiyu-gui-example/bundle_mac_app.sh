#!/usr/bin/env bash
# M19·N5：把已构建的 macOS 裸二进制打包成 .app bundle。
#
# 为什么需要：现代 macOS 对「非 .app 的裸二进制、且从 IDE/终端直接 exec 启动」的 GUI 程序，
# WindowServer 常不合成其窗口（进程健康、Dock 图标在、winit 侧 is_visible=true，但屏幕上看不到）。
# .app bundle 经 LaunchServices 启动才是 GUI 的正解——窗口可靠显示、激活/程序坞/多实例语义正确。
#
# 用法：
#   ./bundle_mac_app.sh            # 若 target/release 二进制缺失/比源码旧会先 cargo build --release
#   ./bundle_mac_app.sh --no-build # 跳过构建，直接用现有二进制组包
# 产物： target/release/HuiyuExample.app —— 用 `open` 启动或在访达双击即可（勿再用 RustRover 直接 Run 裸二进制）。
set -euo pipefail

BIN_NAME="huiyu-gui-example"            # cargo 产出的可执行文件名（= crate [[bin]] 名）
APP_NAME="HuiyuExample"                 # .app 显示名
BUNDLE_ID="com.huiyu.gui.example"
CRATE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TARGET_DIR="$CRATE_DIR/../target/release"
SRC_BIN="$TARGET_DIR/$BIN_NAME"
APP_DIR="$TARGET_DIR/$APP_NAME.app"

# 1) 确保二进制存在（缺失或源码更新则重编）
if [[ "${1:-}" != "--no-build" ]]; then
  echo "== cargo build --release =="
  ( cd "$CRATE_DIR/.." && cargo build --release -p "$BIN_NAME" --bin "$BIN_NAME" )
fi
[[ -f "$SRC_BIN" ]] || { echo "!! 找不到二进制 $SRC_BIN（先去掉 --no-build 构建）"; exit 1; }

# 2) 组 .app 目录结构
echo "== 组装 $APP_NAME.app =="
rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"
cp "$SRC_BIN" "$APP_DIR/Contents/MacOS/$BIN_NAME"
chmod +x "$APP_DIR/Contents/MacOS/$BIN_NAME"

# 3) Info.plist（NSHighResolutionCapable=Retina；NSPrincipalClass=标准 Cocoa 主类）
cat > "$APP_DIR/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleExecutable</key><string>$BIN_NAME</string>
    <key>CFBundleIdentifier</key><string>$BUNDLE_ID</string>
    <key>CFBundleName</key><string>$APP_NAME</string>
    <key>CFBundleDisplayName</key><string>$APP_NAME</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>0.1.0</string>
    <key>CFBundleVersion</key><string>1</string>
    <key>LSMinimumSystemVersion</key><string>10.13</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSPrincipalClass</key><string>NSApplication</string>
</dict>
</plist>
PLIST

# 4) ad-hoc 签名：给 LaunchServices 一个稳定代码身份，进一步稳化窗口/激活（本机自研无 quarantine，不签也能跑）
codesign --force --sign - "$APP_DIR" 2>/dev/null || echo "   （codesign 跳过，本机运行不影响）"

# 5) PkgInfo（可选，锦上添花）
printf 'APPL????' > "$APP_DIR/Contents/PkgInfo"

# 清掉旧的临时诊断文件，本次起以 .app 启动即可
rm -f /tmp/hy_n5_shot.png /tmp/hy_n5_shot2.png /tmp/hy_n5_diag.log 2>/dev/null || true

echo "== 完成 =="
echo "启动（任选其一）："
echo "  open \"$APP_DIR\""
echo "  或在访达中双击 $APP_NAME.app"
