# Video 视频

## 概述

视频（Video）组件用于播放视频画面。**纯 Rust 实现，不依赖任何 C 库**：
H.264 解码用 [`rust_h264`](https://crates.io/crates/rust_h264)，MP4 解封装为本框架内
手写的纯 Rust 解析器，音频输出用 [`rodio`](https://crates.io/crates/rodio)（内部 symphonia/cpal，均为纯 Rust）。
启用 `oximedia` feature 时，royalty-free 视频路径由 [`OxiMedia`](https://crates.io/crates/oximedia-codec)
（clean-room 纯 Rust，`#![forbid(unsafe_code)]`）解封装+解码。

组件**不含任何控制条**（无播放/暂停/进度条 UI），仅渲染画面区域。播放控制全部通过
`set_attr`（或 DSL 属性）触发，进度与结束通过 `@time`/`@ended` 回调暴露给上层编排。

支持两种输入：

- **MP4（H.264/AVC，含 AAC 音轨）**：读取真实 PTS 与关键帧表，音视频同步播放，支持 seek；
- **裸 H.264 流**（`.h264`/`.264`/`.avc`，Annex-B）：无容器无音轨，按固定帧率（`fps`）播放。

启用 `oximedia` feature 后额外支持 royalty-free 输入（仅桌面端，Web 走原生 `<video>` 本就支持 webm）：

- **Matroska/WebM（`.mkv`/`.webm`，VP9 视频）**：免专利解码，一期仅画面无音轨，支持从头重解式 seek。

## 代码演示

### 基础用法（自动播放、循环）

```qml
Video {
    width: 640px
    height: 360px
    src: "assets/movie.mp4"
    autoplay: true
    loop: true
    fit: contain
    background-color: #000000
}
```

### 命令式控制（Rust / 回调）

通过设置属性驱动播放状态机（`src` 变更后生效）：

```rust
video.set_attr("play", "");     // 播放/继续
video.set_attr("pause", "");    // 暂停
video.set_attr("stop", "");     // 停止并复位到 0
video.set_attr("seek", "30");   // 跳转到 30 秒
video.set_attr("volume", "0.5"); // 音量 0.0~1.0
video.set_attr("loop", "true"); // 循环
```

### 监听进度与结束

```qml
Video {
    src: "assets/movie.mp4"
    autoplay: true
    @time: "on_video_time"      # 播放中周期性触发，事件值 = 当前秒数(f64)
    @ended: "on_video_ended"    # 播放到末尾触发
}
```

### 视图层便捷命令（WidgetFactory）

无需持有 `Video` 引用，可直接对当前视图内**全部** Video（穿透主注册表与插槽 ScrollView 内部缓存）下发：

```rust
// 加载并播放指定路径（内部依次 set_attr("src") + set_attr("play")）
WidgetFactory::video_load_and_play("assets/movie.mp4");
// 播放控制："play" / "pause" / "stop"
WidgetFactory::video_command("pause");
```

## Video Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| src | 视频文件路径 | string | — | — |
| autoplay | 加载后自动播放 | bool | true/false | false |
| loop | 播放结束是否循环 | bool | true/false | false |
| volume | 音量 | number | 0.0~1.0 | 1.0 |
| fps | 裸流帧率（仅无容器时用于计时） | number | — | 25 |
| fit | 画面适配模式 | string | contain/cover/fill | contain |
| background-color | 无画面/留白时底色 | string | 颜色值 | #000000 |

## Video Events

| 事件 | 触发时机 | 事件值 |
|------|----------|--------|
| @time | 播放中周期性（动画 tick） | 当前播放位置（秒，f64） |
| @ended | 播放到末尾 | 结束时位置（秒，f64） |

## 说明

- 无音频设备或音频解码失败时，视频仍可**静音播放画面**（按墙钟节奏同步）。
- 解码在独立工作线程进行，UI 线程仅取最新一帧绘制，不阻塞界面。
- 当前 MP4 解封装仅覆盖常见的非分片（faststart 与否均可）普通文件，不含分片 MP4(fmp4)、加密轨。
- `oximedia` feature（默认关闭）为可选的 royalty-free 视频路径，一期仅支持 VP9（AV1/MJPEG 待上游成熟）；
  需 H.264/AAC 请使用上方现有路径，二者互不影响。关闭时加载 `.mkv`/`.webm` 会提示需启用该 feature。

## 相关组件

- [Audio 音频](audio.md)
- [Image 图片](image.md)
