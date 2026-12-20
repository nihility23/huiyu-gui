# Camera 摄像头采集

## 概述

摄像头采集（Camera）是**按平台分叉后端的摄像头门面**：采集侧按帧抓取、RGBA8888 格式写入共享状态，UI 侧将帧 blit 到 DSL [Surface](surface.md) 上屏即得**实时预览**。帧的**消费侧完全平台无关**，四端只是「谁把帧写进来」不同：

| 平台 | 后端 | 采集方式 |
|------|------|----------|
| 桌面（Windows=MSMF / macOS=AVFoundation / Linux=V4L2） | core 内建 `nokhwa` | 独立采集线程 |
| Web | `huiyu-gui-platform-web` 注入 `CameraOps` | `getUserMedia` 拿流 + 离屏 `<canvas>` 逐帧取像素 |
| Android | `huiyu-gui-platform-android` 注入 `CameraOps` | NDK `ACameraManager` + `AImageReader`（`libcamera2ndk`） |
| iOS | `huiyu-gui-platform-ios` 注入 `CameraOps` | `AVCaptureSession` + `AVCaptureVideoDataOutput` 回调帧 |

::: warning Camera 不是 DSL 组件
`Camera` 标签不会被 `create_widget` 解析——它是一个**纯静态 API 门面**（按 `id` 管理多路摄像头），在 Rust 回调中命令式调用；DSL 侧只需要声明承接画面的 `Surface`。
:::

非桌面端的能力由平台 crate 在启动时经 `platform::set_camera_ops` 注入；未注入（如自建宿主）时 `open` 返回 `false` 且 `error` 给出「当前平台不支持摄像头采集」。

::: warning 能力开关（默认关）
桌面内建采集后端（`nokhwa`）由 core 的 `camera` feature 门控，**默认关闭**（门面 `huiyu-gui` 同样默认关）。
未开启时 `nokhwa` 不进依赖图，`Camera::supported()` 只取决于平台能力槽是否注入（桌面未注入即 `false`），
`open` 返回 `false` 并在 `error` 给出原因。需要摄像头预览/录像时显式开启：

```toml
huiyu-gui = { version = "0.1", features = ["camera"] }
# Android 还需叠加 NDK Camera2 后端（默认关，部分 ROM 缺 libcamera2ndk.so 会闪退）：
huiyu-gui = { version = "0.1", features = ["android", "camera", "android-camera"] }
```

录像（H.264 编码 + MP4 落盘）随 `camera` 一并开启（底层是 `sys-camera-record`）；只预览不录像无需额外开关。
:::

## 运行期停用（应用自管采集）

`camera` feature 是**编译期**开关，粒度太粗：关掉它连预览上屏、抓帧、录像一起失去。若应用只是想在运行期**自己独占摄像头**（例如直接用 nokhwa / AVFoundation 采集，框架再开一次会报「设备被占用」甚至抢走设备），用运行期档位 `camera_set_enabled(false)` 即可：

```rust
// 启动处：停用框架内建采集，返回切换前的档位（成对恢复用）
let prev = global_api::camera_set_enabled(false);
// ... 应用自建采集 ...
// 交还框架时恢复：
global_api::camera_set_enabled(prev);
```

停用期间的口径（**只掐「开设备」这一下**，采集与渲染解耦）：

| 能力 | 停用后 |
|------|--------|
| `camera_open` | 立即返回 `false`，**不登记实例**（不会有后续回报）；原因可从 `camera_error(id)` 读到（含逻辑 id 与设备序号） |
| `camera_supported` | 同步转 `false`——页面据此显示「本端采集由应用托管」，不会误报「设备故障」 |
| `camera_list_devices` | 不变（只查设备清单，不开流） |
| `camera_close` | 不变（仍应调用，回收停用前已开的实例） |
| 帧上屏 / `camera_capture` | 不变：停用前已打开并绑定曲面的实例继续出帧（要停采集就 `camera_close`） |

::: warning 停用不回收已开实例
运行期开关只拦新的 `camera_open`，**不动已开着的实例**（避免回调里偷偷把正在预览的画面掐掉）。要真正释放设备，请显式 `camera_close(id)`。
:::

## 代码演示

DSL 侧声明承接画面的曲面：

```qml
VLayout {
    Surface { id: "cam_surface" width: 640px height: 480px background-color: #1a1a1a }
    HLayout {
        Button { text: "打开摄像头" @click: "open_camera" }
        Button { text: "截  帧" @click: "capture_frame" }
        Button { text: "关  闭" @click: "close_camera" }
    }
}
```

Rust 回调侧命令式控制（经 `global_api` 门面，底层转发 core 静态门面 `Camera`）：

```rust
use huiyu_gui::core::common::global_api;

#[callback]
async fn open_camera(&mut self) {
    // ⚠ **异步受理**：返回 true 只代表「请求已发出」，此刻设备多半还在授权 / 开流中。
    // UI 消息循环是单线程顺序消费，回调里任何长等待都会冻结整条循环，故不再同步等结果。
    if !global_api::camera_open("cam0", 0, 1280, 720, 30) {
        // 返回 false 只表示「本平台根本发不出请求」（未注入后端 / Web 非安全上下文），后续不会再有回报
        self.status = global_api::camera_error("cam0").unwrap_or_else(|| "打开失败".to_string());
        return;
    }
    // 紧接着绑定即可：bind 不要求已就绪，就绪后由 LoadingTick 自动把帧上屏
    global_api::camera_bind_surface("cam0", "cam_surface");
    self.status = "已请求打开（首次会弹系统授权），就绪后画面自动上屏".to_string();
}

#[callback]
async fn capture_frame(&mut self) {
    // 免拷贝读最近一帧：CameraFrame { rgba: Arc<Vec<u8>> (RGBA8888 非预乘), width, height }
    let info = global_api::camera_read("cam0", |frame| {
        format!("{}x{}", frame.width, frame.height)
    });
    self.status = format!("已截取 {:?} 帧", info);
}

#[callback]
async fn close_camera(&mut self) {
    global_api::camera_close("cam0"); // 立即返回：只置停止标志，线程/设备回收交由采集侧，不阻塞 UI
}
```

完整示例见 `huiyu-gui-example/assets/ui/ac/camera.ui` + `view/camera.rs`（启动中心「摄像头 Camera」分类页：打开 / 截帧 / 关闭三按钮 + Surface 实时预览）。

## Camera API（global_api 门面函数，按 `id` 多路管理）

| 函数 | 说明 |
|------|------|
| `camera_open(id, index, width, height, fps) -> bool` | **异步受理**打开第 `index` 号摄像头：`true` 仅表示请求已发出，终态稍后回报；同 id 重复调用先关旧再开新 |
| `camera_close(id) -> bool` | 关闭并请求回收采集侧（立即返回，不等 join，避免冻结 UI 事件循环） |
| `camera_is_open(id) -> bool` | 该路是否已**真正就绪**（采集侧回报后置位，非「已受理」） |
| `camera_error(id) -> Option<String>` | 最近一次打开 / 采集错误描述（授权被拒、设备被占、停帧等） |
| `camera_bind_surface(id, surface_id) -> bool` | 绑定上屏曲面：**不要求已就绪**，采集侧按曲面尺寸 contain 适配后预降采样 |
| `camera_supported() -> bool` | 当前平台是否具备可用采集后端（供页面提前给出「本平台不支持」文案）；运行期停用时恒为 `false` |
| `camera_set_enabled(enabled) -> bool` | 运行期启用/停用**内建采集**（`advice §1.1`），返回切换前档位；停用只拒新 `open`，不影响枚举/关闭/上屏 |
| `camera_is_enabled() -> bool` | 内建采集当前是否允许开设备 |
| `camera_list_devices() -> Vec<CameraDevice>` | 枚举可用摄像头，返回项的 `index` 即 `camera_open` 要用的序号（详见下方「设备枚举」） |
| `camera_capture(id) -> Option<CameraFrame>` | 取最近一帧快照（RGBA8888 非预乘，克隆拷贝）；**可能已被预降采样到预览曲面尺寸** |
| `camera_capture_full(id) -> Option<CameraFrame>` | 取**原始采集分辨率**帧（S5）：与 `capture` 同帧号同时间戳，只保留最新一帧，供应用侧编码/推流 |
| `camera_read(id, f) -> Option<R>` | 免拷贝读帧：闭包内直接访问共享帧数据 |
| `camera_frame_seq(id) -> Option<u64>` | 帧序号（自增），UI 侧用于判断是否有新帧 |

`CameraFrame { rgba: Arc<Vec<u8>>, width, height, timestamp_us, frame_seq }` —— `timestamp_us` 以实例 `open` 时刻为 0；`frame_seq` 让预览路与编码路对齐。原始帧与预览帧的差异只在尺寸：绑定了预览曲面且目标小于采集分辨率时，`capture()` 返回降采样后的帧，`capture_full()` 仍是设备原始分辨率（二者帧号相同）。

## 设备枚举

多摄机器（笔记本内置 + USB、手机前/后置）需要让用户挑其中一颗，用 `camera_list_devices()` 拿到清单：

```rust
let devices = global_api::camera_list_devices();
for d in &devices {
    // CameraDevice { index, name, unique_id }：index 可直接传给 camera_open
    println!("[{}] {} ({})", d.index, d.name, d.unique_id);
}
if let Some(front) = devices.iter().find(|d| d.name.contains("前置")) {
    global_api::camera_open("cam0", front.index, 1280, 720, 30);
}
```

枚举只读设备清单，**不碰设备、不开流、不弹系统授权框**，与 `camera_open` 的异步受理是两回事。但四端能给出的信息完整度不同（由平台枚举接口本身的形态决定）：

| 平台 | 时机 | 名称 / 标识 |
|------|------|-------------|
| 桌面 | 当场向系统查询，数十毫秒内返回 | 设备友好名 + 平台标识（Windows 符号链接等） |
| Android | 当场返回，**无需 CAMERA 运行时权限** | NDK 不给友好名，`name` 形如「摄像头 1（系统 id 1）」 |
| iOS | 当场返回，**无需摄像头授权** | `localizedName` + 括注「前置/后置」，`unique_id` 为 `uniqueID` |
| Web | `enumerateDevices` 是 Promise，不能同步等 | **立即返回缓存并在后台刷新**：首次调用多半是空表 |

::: warning Web 端要调两次
浏览器的设备名称（`label`）在用户授权前一律为空、`deviceId` 也可能只是临时值，而枚举又是异步的。故 Web 上正确的用法是：**先 `camera_open` 走完一次授权**，之后再调 `camera_list_devices()` 才会拿到带真名称的完整列表（后续调用会一次比一次新）。
:::

## 渲染管线

采集侧（桌面/Android/iOS 为独立采集线程，Web 为 `requestAnimationFrame`/定时回调）→ `CameraShared`（帧缓冲 + 帧序号，无锁读写）→ 曲面 render 时 RGBA 转 pixmap 上屏。预降采样在**采集侧**完成（目标尺寸由 `Camera::preview_target` 读出），UI 线程零解码开销。

**两条上屏通路（M105 流层）**：默认走 CPU 双缓冲——33ms 节拍发现新帧标脏、render 时转 pixmap。若预览曲面写了 `stream: "true"` 且挂接成功（仅 wgpu 后端），采集线程在 `deliver_frame` 里把帧直推进 GPU 流层纹理，由 present 独立放行，帧率不再受 33ms tick 压顶；`Camera` 已接线，无需应用侧写帧。挂接失败（后端不支持/名额已满）带 warn 自动回落 CPU。

**预乘口径**：摄像头帧 alpha 恒为 255（非预乘 == 预乘），故可直接当预乘像素交流层，省掉整幅转换；CPU 通路的 ImageData 仍按 surface.md 的预乘规则处理。

后端与 core 的契约固定四步：`open` 受理 → `report_opened` / `report_error` 报终态 → 持续 `publish(id, rgba, w, h)` → `close` 只置停止标志。设备/会话资源由采集侧自行回收，**core 永不 join**。

**应用侧取原始帧（SDK 拉流 / 编码）**：预览与编码共用一次采集，原始帧在降采样前分流——

```rust
// 采集线程每帧：录像/编码先喂原始帧，预览再单独降采样（框架已内置这条分流）。
// 应用侧在回调里取原始分辨率帧交给 SDK 编码，不阻塞 UI 事件循环：
if let Some(frame) = global_api::camera_capture_full("cam0") {
    encoder.feed(frame.rgba.as_ref(), frame.width, frame.height, frame.frame_seq);
}
// 比对预览帧的帧号：两者同号即同一帧，不会出现预览/编码错位。
let preview_seq = global_api::camera_frame_seq("cam0");
```

`Surface` 的 `stream` 属性与文件帧示例见 [Surface 曲面](surface.md#gpu-流层通道高频帧旁路)。

## 平台权限要求

| 平台 | 需事先声明 | 运行时行为 |
|------|------------|------------|
| 桌面 | 无（系统隐私设置可全局拒绝） | 打开失败直接经 `error` 回报 |
| Web | 页面必须在**安全上下文**（HTTPS 或 `localhost`），否则拿不到 `navigator.mediaDevices` | 浏览器弹授权框；拒绝后回报错误 |
| Android | `AndroidManifest.xml`：`<uses-permission android:name="android.permission.CAMERA"/>`（建议同时声明 `<uses-feature ... android:required="false"/>`） | CAMERA 是危险权限，采集线程等授权结果后再开流；被拒提示去系统设置开启 |
| iOS | `Info.plist`：`NSCameraUsageDescription`（缺失时系统直接判 Denied，并可能判为违规使用） | `requestAccessForMediaType` 弹授权框；被拒提示去系统设置开启 |

::: warning 注意
- 预览刷新节拍为 33ms（≈30fps 上限），与 `fps` 参数（采集帧率）相互独立。
- `close` 后曲面残留最后一帧，需自行清屏（重写 Surface 内容或置背景）。
- `index` 为系统枚举序号（iOS 用作前置/后置切换，Web 按 `enumerate_devices` 的 videoinput 顺序，0 走浏览器默认设备）；无效序号不会让 `open` 返回 false，而是稍后经 `error(id)` 回报。想精确挑镜头请先用 `camera_list_devices()` 枚举。
- 就绪后若设备**停止出帧**（被其他应用收回、系统回收），采集侧看门狗会在约 10s 内报一条终态错误，不会默默黑屏。
- 平台没有摄像头能力时（未注入后端）`open` 返回 `false` 且不会 panic；跨端工程可用 `camera_supported()` 先行降级提示。
:::

## 相关组件

- [Surface 曲面](surface.md)
- [Image 图片](image.md)
- [Video 视频](video.md)
- [Canvas 画布](canvas.md)
- [Usb USB 设备接入](usb.md)
- [Permissions 运行期权限](permissions.md)
