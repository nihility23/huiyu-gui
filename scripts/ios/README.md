# HuiYu GUI — iOS 打包

本目录提供 **Windows 侧交叉编译/校验 + 生成脚本** 与 **Mac 侧一键出 `.app`/`.ipa`** 两段式打包流水线。

## 为什么必须分两段

Rust 为 `aarch64-apple-ios` 生成机器码 / 链接静态库时，`rustc` **强制依赖 Apple 的 `iPhoneOS.sdk`**
（内部调用 `xcrun --sdk iphoneos --show-sdk-path` 获取 SDK，且需要支持该 target 的 `clang` 作链接器）。
SDK 为 Apple 专有、不随 Xcode 之外分发。因此：

| 环境 | 能做到的 | 做不到 |
|------|----------|--------|
| **Windows** | `cargo check --target aarch64-apple-ios`（全量类型检查，**无需 SDK**）；准备好壳工程、资产、脚本 bundle；（可选）在你自备抽出的 `iPhoneOS.sdk` + clang 时真正交叉编译出 `.a` | 默认无法 cargo build 出 iOS 产物（缺 SDK） |
| **macOS** | 一键 `cargo build` + `xcodegen` + `xcodebuild` 出 `.app`/`.ipa` | — |

---

## 目录结构

```
scripts/ios/
├─ build_ios_windows.ps1     Windows：类型检查 →（可选交叉编译）→ 生成 target/ios-bundle/
├─ package_ios_mac.sh        Mac：一键出包（自动识别 bundle / repo 两种来源）
├─ ios-shell/                Xcode 壳工程模板（XcodeGen）
│  ├─ project.yml            目标/框架链接/签名配置
│  ├─ Sources/main.m         UIApplicationMain 入口
│  ├─ Sources/AppDelegate.{h,m}  建全屏 window + 派发 Rust huiyu_ios_main
│  ├─ Resources/Info.plist
│  └─ Huiyu.entitlements
└─ README.md                 本文件
```

---

## 场景 A：Mac 直接打包（有 Mac，最简）

Mac 上 clone 本仓（含 `scripts/ios/`），一次执行到底：

```bash
# 前置（一次性）
xcode-select --install                       # Command Line Tools
brew install xcodegen                        # 壳工程生成器
rustup target add aarch64-apple-ios          # Rust iOS 目标

# 打包（脚本自动 cargo build --target aarch64-apple-ios → xcodegen → xcodebuild）
cd <仓根>
TEAM_ID=<你的AppleTeamID> bash scripts/ios/package_ios_mac.sh
```

产物：`scripts/ios/export/HuiyuApp.app` 与（设了 `TEAM_ID` 时）`HuiyuApp.ipa`。
> 未设 `TEAM_ID` 时脚本自动降级为仅出无签名 `.app`（真机安装需签名）。

---

## 场景 B：Windows 交叉编译 → 拷到 Mac 执行

### B1. Windows 侧

**默认（不带 SDK）**——只做类型检查 + 生成 Mac 包（Mac 端再编译）：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\ios\build_ios_windows.ps1
```

- 跑 `cargo check --target aarch64-apple-ios` 验证 iOS 后端代码通路；
- 生成 `target\ios-bundle\`（含 `ios-shell/` 模板 + `package_ios_mac.sh`，**不含** `.a`）。

**进阶（自备抽出的 iOS SDK）**——在 Windows 真正交叉编译出 `.a`：

```powershell
# 需：从 Xcode 抽取的 iPhoneOS.sdk 目录 + 支持 arm64-apple-ios 的 clang（如 LLVM 发行版）
$env:IOS_SDK_PATH="D:\ios_sdk\iPhoneOS.sdk"
$env:IOS_CLANG="D:\llvm\bin\clang.exe"        # 可选，留空取 PATH 上 clang
powershell -ExecutionPolicy Bypass -File scripts\ios\build_ios_windows.ps1
```

成功时 `target\ios-bundle\ios-shell\rust\libhuiyu_gui_example.a` 就位。

### B2. 拷贝到 Mac

```
把整个 target\ios-bundle\ 目录 → 传到 Mac（如 ~/ios-bundle/）
```

### B3. Mac 侧一键出包

```bash
cd ~/ios-bundle
chmod +x package_ios_mac.sh
TEAM_ID=<你的AppleTeamID> ./package_ios_mac.sh
```

- **若 bundle 内已含 `.a`（B1 进阶成功）**：跳过 cargo build，直接 `xcodegen` + `xcodebuild`；
- **若 bundle 内无 `.a`（B1 默认）**：脚本尝试向上找 `Cargo.toml` 重编——此时须把**整仓**（非仅 bundle）拷到 Mac，
  或直接在 Mac 走「场景 A」。

产物：`ios-bundle/export/HuiyuApp.app`（`/` 设 Team 时 `HuiyuApp.ipa`）。

---

## iOS 后端现状与已知限制（须 Mac 侧最终验证）

本仓 iOS 后端为**新建骨架**，已在 Windows 通过 `cargo check --target aarch64-apple-ios`（类型/接线正确），
但以下**运行期**部分受「Windows 无 SDK / 无法跑 iOS」限制，需在 Mac + 真机/模拟器上补全与验证：

1. **Metal 呈现**（`huiyu-gui-platform-ios/src/metal_surface.rs`）：当前为结构化占位，
   `CAMetalLayer` 的 `nextDrawable → replaceRegion(上传 CPU &[u32]) → present` 尚未落地；
   `MetalSurface::new` 需从 winit 窗口的 `rootViewController.view.layer` 挂 `CAMetalLayer`。
   ⚠ `CAMetalLayer`/`UIView` 在 objc2 里多为 `MainThreadOnly`（非 `Send`），而 core `Window` 需 `Send`——
   接线时需以主线程隔离或安全封装解决。
2. **handler 建窗 + 触摸/IME**（`handler.rs`）：`resumed` 内 `load_ui` + 建全屏窗 + 首帧、
   `window_event` 的 `Touch`/`RedrawRequested`/`ScaledResize`/软键盘 IME 映射待自 android handler 迁移。
3. **文件选择**（`ios_platform.rs`）：`UIDocumentPickerViewController` 需 objc2 定义 delegate 子类并经
   `didFinishPicking` 回投，暂以能力槽未注入优雅降级（文件选择不可用）；剪贴板 `UIPasteboard` 已实装。
4. **生命周期接线**：`main.m`/`AppDelegate` 采用「ObjC 持 `UIApplicationMain`、`didFinishLaunching`
   后异步派发 Rust `huiyu_ios_main`」模型。若实测 winit 需自持 `UIApplicationMain`，切换为
   `main.m` 直接调 `huiyu_ios_main()`（见 `main.m` 注释）。
5. **日志**（`logging.rs`）：占位 no-op；iOS 无控制台，应桥接 `os_log`/`NSLog` 方可见诊断。

> 结论：**打包流水线（本目录）端到端可用**；`cargo check` 保证 Rust→iOS 编译通路，脚本保证 Mac 一键出包。
> 画面真正渲染出来依赖上述 1–4 的 Mac 侧补全，属运行时联调范畴。
