# Camera 摄像头采集

## 概述

摄像头采集（Camera）是基于 nokhwa 库的**原生平台摄像头门面**：独立采集线程按帧抓取、RGBA8888 格式写入共享状态，UI 侧将帧blit到 DSL [Surface](surface.md) 上屏即得**实时预览**。

::: warning Camera 不是 DSL 组件
`Camera` 标签不会被 `create_widget` 解析——它是一个**纯静态 API 门面**（按 `id` 管理多路摄像头），在 Rust 回调中命令式调用；DSL 侧只需要声明承接画面的 `Surface`。
:::

仅支持**原生桌面平台**（Windows=MSMF / macOS=AVFoundation / Linux=V4L2）；Web / Android / iOS 上 `open` 返回 false 且 `error` 提示"当前平台不支持摄像头采集（仅 Windows/macOS/Linux）"。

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
    // 同步等待打开结果（内部超时 ≤3s）；重复 open 同一 id 会先关闭旧会话
    let ok = global_api::camera_open("cam0", 0, 1280, 720, 30);
    if ok {
        // 绑定到 DSL Surface：采集线程按曲面尺寸做 contain 适配预降采样
        global_api::camera_bind_surface("cam0", "cam_surface");
    } else if let Some(err) = global_api::camera_error("cam0") {
        self.status = err;
    }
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
    global_api::camera_close("cam0"); // 立即返回，线程回收交由后台，不阻塞 UI
}
```

完整示例见 `assets/ac/camera.ui` + `view/camera.rs`（启动中心「摄像头 Camera」分类页：打开 / 截帧 / 关闭三按钮 + Surface 实时预览）。

## Camera API（global_api 门面函数，按 `id` 多路管理）

| 函数 | 说明 |
|------|------|
| `camera_open(id, index, width, height, fps) -> bool` | 打开第 `index` 号摄像头（同步等待结果，内部超时 ≤3s）；同 id 重复调用先关旧再开新 |
| `camera_close(id) -> bool` | 关闭并请求回收采集线程（立即返回，不等 join，避免冻结 UI 事件循环） |
| `camera_is_open(id) -> bool` | 该路是否处于采集状态 |
| `camera_error(id) -> Option<String>` | 最近一次打开 / 采集错误描述 |
| `camera_bind_surface(id, surface_id) -> bool` | 绑定上屏曲面：采集帧按曲面尺寸 contain 适配后写入 |
| `camera_capture(id) -> Option<CameraFrame>` | 取最近一帧快照（RGBA8888 非预乘，克隆拷贝） |
| `camera_read(id, f) -> Option<R>` | 免拷贝读帧：闭包内直接访问共享帧数据 |
| `camera_frame_seq(id) -> Option<u64>` | 帧序号（自增），UI 侧用于判断是否有新帧 |

## 渲染管线

采集线程 → `CameraShared`（帧缓冲 + `AtomicU64` 帧序号，无锁读写）→ 33ms 节拍发现新帧标脏 → 曲面 render 时 RGBA 转 pixmap 上屏。降采样在采集线程完成，UI 线程零解码开销。

::: warning 注意
- 预览刷新节拍为 33ms（≈30fps 上限），与 `fps` 参数（采集帧率）相互独立。
- `close` 后曲面残留最后一帧，需自行清屏（重写 Surface 内容或置背景）。
- `index` 为系统枚举序号，无效序号时 `open` 返回 false，具体原因经 `error(id)` 查询。
- 非桌面平台调用 `open` 直接失败，不会 panic；跨端工程应先行降级提示。
:::

## 相关组件

- [Surface 曲面](surface.md)
- [Image 图片](image.md)
- [Video 视频](video.md)
- [Canvas 画布](canvas.md)
