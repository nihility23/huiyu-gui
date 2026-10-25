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

产物：`target/ios-bundle/export/HuiyuApp.app` 与（设了 `TEAM_ID` 时）`HuiyuApp.ipa`。
> repo 模式下脚本会先把壳模板物化到 `target/ios-bundle/` 再在其中构建：临时产物
> （`build/DerivedData`、`HuiyuApp.xcodeproj`、`rust/*.a`）与最终产物统一落 `target/` 下，
> `scripts/ios/` 仅作只读模板、不被构建输出污染（结构与场景 B 的 bundle 同构）。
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

## iOS 后端现状与待验证项

`huiyu-gui-platform-ios` 的后端代码**已落地**，已在 Windows 通过 `cargo check --target aarch64-apple-ios`（类型/接线正确）。
以下各项均为**代码就绪、运行期待 Mac + 真机/模拟器验证**（本仓无 Apple 设备与签名，从未跑过 iOS 进程）：

1. **Metal 呈现**（`metal_surface.rs`）：已完整实装——`CAMetalLayer` 作子层挂在 winit `WinitView` 的
   backing layer 上，每帧 `render_to_buffer` → `nextDrawable` → `replaceRegion`（BGRA8Unorm）→ `present`。
   objc2 的 `MainThreadOnly` 与 core `PresentSurface: Send` 的冲突已由 `MainThreadLayer` 的
   `unsafe impl Send` 封装解决（`resize`/`present` 只在主事件循环线程被调，`Mutex` 保证独占）。
   ⚠ 拿不到脏区收益：drawable 池化、内容未定义，故**始终整幅上传**，仅在渲染层报「本帧无变化」时跳过 present。
2. **handler 建窗 + 触摸/IME**（`handler.rs`）：已从 android handler 迁移完毕（全屏建窗、`Touch`→鼠标语义、
   双击判定、`Resized`/`ScaleFactorChanged`/旋转、软键盘 IME）。
3. **平台能力**（`ios_platform.rs`）：`UIPasteboard` 剪贴板与 `UIDocumentPickerViewController` 文件选择均已实装
   （选择经主线程 dispatch 呈现 + 动态注册的 delegate 子类回投结果）。
4. **摄像头**（`ios_camera.rs`）：AVFoundation 会话 + 推帧回调已实装；壳工程 `Resources/Info.plist` **已声明**
   `NSCameraUsageDescription`（缺它 `requestAccessForMediaType` 直接返回 `Denied`，且进程会被判违规使用摄像头），自写壳勿漏。
5. **Html 叠加**（`webview.rs`，feature `sys-webview`）：wry/WKWebView 后端与桌面同构。⚠ wry 在 iOS 的子窗口/边界
   能力弱于桌面，真机若 `build_as_child` 不被支持会 warn 后退为占位底色（不 panic）。
6. **生命周期接线**：`main.m`/`AppDelegate` 采用「ObjC 持 `UIApplicationMain`、`didFinishLaunching` 建全屏 window
   后 `dispatch_async` 到下一轮再调 Rust `huiyu_ios_main`」（避免嵌套 runloop 抢占）。若实测 winit 需自持
   `UIApplicationMain`，切换为 `main.m` 直接调 `huiyu_ios_main()`（见 `main.m` 注释）。
7. **日志**（`logging.rs`）：tracing → `NSLog` 桥已实装（iOS 无控制台），Xcode Console / Console.app 可见。

**已知的硬缺口（不补就跑不出文字）**：

- **资源未内嵌**：`build.rs` 只对 `wasm32` 与 `android` 目标生成 `include_bytes!` 资源表，**iOS 不在其列**，
  壳工程也不搬 `assets/`。而 `load_msyh_font()` 经 `AssetProvider` 取 `assets/fonts/msyh.ttc`，iOS 上默认的
  `FsAssetProvider` 按 cwd（`/`）读不到 → 无中文字体（也无图片）。两条补齐路子：
  (a) `build.rs` 把 ios 归入内嵌档（与 Android 同，最省事）；
  (b) 给壳工程 `Resources` 加 `assets/` 目录，并把资源根指向 `[NSBundle mainBundle]`。

> 结论：**打包流水线（本目录）端到端可用**；`cargo check` 保证 Rust→iOS 编译通路，脚本保证 Mac 一键出包。
> 画面真正渲染出来依赖上述缺口的补齐与 1–7 的真机联调，属运行时联调范畴（对应路线图 M6「iOS 真机可交付」）。
