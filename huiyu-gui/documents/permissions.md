# Permissions 运行期权限

## 概述

运行期权限（Permissions）是**按平台分叉的权限门面**：查询某项系统权限是否已授予、发起系统授权弹框。
它与 [Camera](camera.md) / [Microphone](microphone.md) / [Network](network.md) / [Usb](usb.md) 同属
「非 DSL 组件」——没有 widget 实例、不参与布局与绘制，只提供一组静态方法。

**只有 Android 需要运行期权限**：`CAMERA` / `RECORD_AUDIO` 属 dangerous 权限，安装后必须弹框授予；
`INTERNET` 属普通权限，**清单声明后安装即授予**，无法也无法再弹框。其余平台没有这条通路，
`permission_available()` 恒 `false`——页面应据此展示「无需运行期授权」，而不是「权限被拒绝」。

| 平台 | 后端 | 说明 |
|------|------|------|
| Android | core 能力槽 `platform::PermissionOps`，由 `huiyu-gui-platform-android` 注入 | 查询走 JNI `Context.checkSelfPermission`；弹框走壳 Activity 静态桥 `requestRuntimePermissions`（`runOnUiThread` 投递） |
| 桌面（Windows / macOS / Linux） | 未注入 | 安装即生效；macOS 的 TCC 提示由系统在首次访问时自己弹，无查询 API |
| iOS | 未注入 | 由壳工程 `Info.plist` 的 `*UsageDescription` 承担，系统在调用时弹框 |
| Web | 未注入 | 由浏览器在 `getUserMedia` 等调用时自己弹框（需 HTTPS 安全上下文） |

::: warning Permissions 不是 DSL 组件
`Permissions` 标签不会被 `create_widget` 解析——它是**纯静态 API 门面**，在 Rust 回调中命令式调用；
DSL 侧用普通 `Label` 承接结果即可（示例页 `ac/permissions`）。
:::

## 打包选项（清单声明）

运行期弹框只对**已经声明在清单里**的权限有效。声明由打包参数决定，工具重写壳工程
`AndroidManifest.xml` 中 `hygui:permissions:begin` 与 `hygui:permissions:end` 两行标记之间的块：

```bash
cargo hygui android                            # 不传 = 不动清单（模板默认三组全开）
cargo hygui android --permissions all          # 显式声明 network + camera + microphone
cargo hygui android --permissions camera,mic   # 只声明摄像头 + 麦克风（不声明网络）
cargo hygui android --permissions none         # 一组都不声明（纯净壳，最小权限）
```

| 组 | 写入清单的声明 | 权限类型 |
|----|----------------|----------|
| `network`（别名 `internet`） | `<uses-permission android:name="android.permission.INTERNET" />` | 普通权限：安装即授予 |
| `camera`（别名 `cam`） | `CAMERA` + `<uses-feature android.hardware.camera required="false">` | dangerous：运行期弹框 |
| `microphone`（别名 `mic`） | `RECORD_AUDIO` + `<uses-feature android.hardware.microphone required="false">` | dangerous：运行期弹框 |

- 标记之外的清单内容**原样保留**（application / activity / 定制权限都不动），换行风格随壳工程；
- 内容未变时不重写文件（保留 mtime），同一参数可重复出包；
- 老壳工程（标记加入前生成、或人为定制过）没有标记行时，工具**告警且不改文件**——按上面两行标记
  自补即可（与 `--orientation` 的占位符策略一致）；
- 同理，老壳工程的壳 Activity 若还没有通用静态桥 `requestRuntimePermissions`（早期模板只有
  `requestCameraPermission`），授权框会申请失败：补上用同一实现转发的方法，或删掉 `android/`
  让工具重新生成（删前先备份 `local.properties` / `keystore.properties`）；
- `uses-feature required="false"` 不能省：否则没有摄像头/麦克风的设备在商店里会显示为不兼容。

## API（global_api 门面函数）

| 函数 | 说明 |
|------|------|
| `permission_available() -> bool` | 当前平台是否具备运行期权限桥（仅 Android 为 `true`） |
| `permission_is_granted(permission) -> bool` | 查询某项权限是否已授予（权限名用平台原生写法，如 `android.permission.CAMERA`）；无权限桥的平台恒 `false` |
| `permission_request(permission) -> Result<(), String>` | 发起系统授权弹框。**不阻塞**：立即返回，结果靠轮询 `permission_is_granted` 确认；无权限桥时返回 `Err` |

::: tip 需要「申请并等结果」时用内部入口
`platform::ensure_permission(permission, stop)` 会在**调用线程**里弹框并轮询最多 30 秒
（`stop` 置位立即放弃），core 的摄像头/麦克风采集线程开流前各调一次。它**只可**在采集专用线程调用，
放到 UI 消息循环线程会直接冻结界面——UI 侧请用 `permission_request` + 帧回调轮询。
:::

## 代码演示

DSL 侧只需普通文本与按钮（示例页为「三张权限卡 + 说明」）：

```qml
VLayout {
    Label { text: {{camera_state}} font-size: 13px color: #606266 width: match_parent height: wrap_content multiline: true }
    Button { text: "申请授权" @click: "request_camera" }
    # 授权框停留期间逐帧取回结果（空闲时零系统调用）
    FrameAnimation { running: true @triggered: "on_frame_tick" }
}
```

Rust 回调侧（经 `global_api` 门面）：

```rust
use huiyu_gui::core::common::global_api;

const PERM_CAMERA: &str = "android.permission.CAMERA";

#[callback]
async fn request_camera(&mut self) {
    if !global_api::permission_available() {
        // 桌面/iOS/Web：没有运行期权限这道关卡，别把「不可用」说成「被拒绝」
        self.status_label = "当前平台没有运行期权限桥（仅 Android 需要）".to_string();
        return;
    }
    if global_api::permission_is_granted(PERM_CAMERA) {
        self.status_label = "摄像头权限已授予".to_string();
        return;
    }
    // 不阻塞：Android 内部经壳 Activity 的 runOnUiThread 投递
    match global_api::permission_request(PERM_CAMERA) {
        Ok(()) => self.status_label = "已发起授权框，请在系统对话框中点「允许」".to_string(),
        Err(e) => self.status_label = format!("申请失败：{e}"),
    }
}

#[callback]
async fn on_frame_tick(&mut self) {
    // 无事可做时立即返回；有待确认的申请时才查系统状态（示例页节流到 200ms）
    if global_api::permission_is_granted(PERM_CAMERA) {
        self.camera_state = "已授予".to_string();
    }
}
```

完整示例见 `huiyu-gui-example/assets/ui/ac/permissions.ui` + `view/permissions.rs`（启动中心「运行期权限」页：三项权限状态、
逐个申请、帧回调轮询、打包选项提示）。

## 权限状态语义

| 场景 | `permission_available()` | `permission_is_granted()` | 页面该怎么写 |
|------|--------------------------|---------------------------|--------------|
| Android，已声明且已授予 | `true` | `true` | 「已授予」 |
| Android，已声明但未授予 | `true` | `false` | 「未授予」，给申请按钮 |
| Android，清单未声明 | `true` | `false` | 「未声明」，提示用 `--permissions` 重新出包（普通权限无法运行期补声明） |
| 桌面 / iOS / Web | `false` | `false` | 「无需运行期授权」，展示后端是否可用（`camera_supported()` 等） |

## 注意

- **清单没声明 = 永远拿不到**：`permission_request` 对未声明的权限不会生效（部分系统会静默返回），
  必须先用 `--permissions` 把声明写进清单再重新安装。
- **拒绝后可能不再弹框**：Android 11+ 用户选「拒绝且不再询问」后，再次 `request` 不会显示对话框，
  需要引导用户去系统设置里手动开启（`permission_is_granted` 会一直是 `false`）。
- **授权结果由系统记忆**：用户可随时在系统设置里撤销，撤销后查询立即变回 `false`；不要长期缓存结论。
- **回调线程**：`permission_is_granted` 线程安全，可从任意线程调；`permission_request` 不得在
  Android 主线程之外直接调 `Activity.requestPermissions`——core 的实现已代为投递到主线程，调用方不必关心。
- **不要在 UI 回调里同步等待**：需要「等到用户点完」的逻辑放进采集线程用 `ensure_permission`，
  UI 侧只做「发起 + 轮询」两件事。
- **摄像头/麦克风组件会自己再确认一次**：即使本页已授权，`Camera::open` / `Microphone::open` 在 Android
  采集线程里仍会 `ensure_permission`（用户可能中途撤销），失败会以组件错误文本报出。

## 相关组件

- [Camera 摄像头采集](camera.md)
- [Microphone 麦克风采集](microphone.md)
- [Network 网卡与网络状态](network.md)
- [Usb USB 设备接入](usb.md)
- [Application 应用与窗口管理](application.md)
