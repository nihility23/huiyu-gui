# Video 视频

## 概述

视频（Video）组件用于播放视频画面。**纯 Rust 实现，不依赖任何 C 库**：
H.264 解码用 [`rust_h264`](https://crates.io/crates/rust_h264)，MP4 解封装为本框架内
手写的纯 Rust 解析器，音频输出用 [`rodio`](https://crates.io/crates/rodio)（内部 symphonia/cpal，均为纯 Rust）。
启用 `oximedia` feature 时，royalty-free 视频路径由 [`OxiMedia`](https://crates.io/crates/oximedia-codec)
（clean-room 纯 Rust，`#![forbid(unsafe_code)]`）解封装+解码。

组件**不含任何控制条**（无播放/暂停/进度条 UI），仅渲染画面区域。播放控制全部通过
`set_attr`（或 DSL 属性）触发，进度与结束通过 `@time`/`@ended` 回调暴露给上层编排。

::: warning 能力开关（默认关）
解码与解封装（`rusty_h264` / `rusty_vp9` / `rusty_jpeg` + 三个解封装器）由 core 的 `video` feature
门控，**默认关闭**——纯界面应用不必为它拖入解码器。未开启时组件与布局照常工作，但不下码：
`src` 加载后画面区域显示「视频解码未启用（构建未开 feature `video`）」，进度/结束回调静默不发。

```toml
huiyu-gui = { version = "0.1", features = ["video"] }
# 要声音再叠 "audio"
huiyu-gui = { version = "0.1", features = ["video", "audio"] }
```

Web(wasm32) 端播放的是浏览器原生 `<video>`，**不受该开关影响**（那里本就没有 Rust 解码线程）。
:::

支持两种输入：

- **MP4（H.264/AVC，含 AAC 音轨）**：读取真实 PTS 与关键帧表，音视频同步播放，支持 seek；
- **裸 H.264 流**（`.h264`/`.264`/`.avc`，Annex-B）：无容器无音轨，按固定帧率（`fps`）播放。

启用 `oximedia` feature 后额外支持 royalty-free 输入（仅桌面端的 Rust 解码路径；Web 端 webm 由浏览器直接解码，不依赖该 feature）：

- **Matroska/WebM（`.mkv`/`.webm`，VP9 视频）**：免专利解码，一期仅画面无音轨，支持从头重解式 seek。

### Web(wasm32) 平台

浏览器不能跑 Rust 解码线程，Web 端的 Video 由平台后端在页面里叠加一个原生 `<video>`，解码/渲染/音频
全交浏览器；源按类型分三种挂载方式：

| src 形式 | 挂载方式 | 说明 |
|----------|----------|------|
| 本地/内嵌资源路径 | `Blob → objectURL` | 与桌面同一份资源链（`picked://` 动态表 → 宿主页预取表 → 内嵌表） |
| 远程 `http(s)://` 容器 | URL 直通 | 浏览器自行拉流，需目标允许 CORS；https 页面不能拉 http（混合内容） |
| 远程 `.m3u8` | hls.js（宿主页 vendored） | 不支持 MSE 的浏览器回退原生 HLS（Safari/iOS） |
| 远程 `.flv` | mpegts.js（宿主页 vendored） | 浏览器不能直接解 FLV；URL 带 `#live` 片段（如 `live.flv#live`）走直播模式（关缓冲） |

HLS/FLV 的支持文件由 `huiyu-gui-build` 写进 Web 产物 `assets/js/vendor/`（`hls.light.min.js`、
`mpegts.js` 与适配层 `hyvideo.js`；不参与 Cargo 依赖、原生端构建不引用）。宿主页未加载这些
文件时，HLS 降级为原生播放、FLV 报错且不创建叠加层；换源失败则清空当前叠加层，等下一次赋值。

## 代码演示

### 基础用法（自动播放、循环）

```qml
Video {
    width: 640px
    height: 360px
    src: "assets/video/oceans.mp4"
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
    src: "assets/video/oceans.mp4"
    autoplay: true
    @time: "on_video_time"      # 播放中周期性触发，事件值 = 当前秒数(f64)
    @ended: "on_video_ended"    # 播放到末尾触发
}
```

### 视图层便捷命令（WidgetFactory）

无需持有 `Video` 引用，可直接对当前视图内**全部** Video（穿透主注册表与插槽 ScrollView 内部缓存）下发：

```rust
// 加载并播放指定路径（内部依次 set_attr("src") + set_attr("play")）
global_api::video_load_and_play("assets/video/oceans.mp4");
// 播放控制："play" / "pause" / "stop"
global_api::video_command("pause");
```

## Video Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| src | 视频文件路径（Web 端另支持远程 URL：mp4/webm 直通，`.m3u8`/`.flv` 经播放器库） | string | — | — |
| autoplay | 加载后自动播放 | bool | true/false | false |
| loop | 播放结束是否循环 | bool | true/false | false |
| volume | 音量 | number | 0.0~1.0 | 1.0 |
| fps | 裸流帧率（仅无容器时用于计时） | number | — | 25 |
| fit | 画面适配模式 | string | contain/cover/fill/none | contain |
| stream | 是否请求 GPU 流层直传（高频帧旁路）：仅 wgpu 后端生效，挂接失败带 warn 回落 CPU 双缓冲 | bool | true/false | false |
| background-color | 无画面/留白时底色 | string | 颜色值 | #000000 |

::: tip Video 的职责边界（M104/M105）
框架只负责**把解码后的 RGBA 帧合成上屏**，不内置解码器、不发起 RTMP/WebRTC/SRT 会话——编解码与拉流协议归应用侧。高频帧可写 `stream: "true"` 走 GPU 流层（绕开 UI 光栅通道，帧率不受 33ms tick 压顶）；未写或后端不支持时走 CPU 双缓冲。预乘口径：`Video` 解码帧保持非预乘透传，交流层前由渲染侧按 surface.md 规则处理。
:::

**应用侧拉流示例**（假帧/文件帧经 Surface 流层上屏，SDK 线程、帧交接与重绘边界）：

```rust
// 1) 应用侧 SDK 线程解码 → 得到 RGBA 帧（框架不碰解码）
// 2) 交 Video 的流层句柄；生产者线程可长期持有句柄，脱离 widget 锁直接推帧
let handle = global_api::surface_stream_handle("video_surface");
if let Some(h) = handle {
    // 解码回调里（非 UI 线程）：h.push_frame(&rgba, w, h);
    // 框架内部按 stream_has_pending 独立放行 present，无需每帧手动请求重绘。
}
// 3) 边界：帧交接即弃（最新帧优先，允许跳帧）；窗口 resize 由框架按 rect 换算，
//    SDK 只管按解码节拍推帧，不持有 device / 不碰 GPU。
```

详见 [Surface 曲面 · GPU 流层通道](surface.md#gpu-流层通道高频帧旁路)。

<!-- UNIVERSAL_ATTRS_BEGIN -->

### 通用属性（所有组件适用） / Universal attributes (all components)

> 速查表：中文说明 + English。完整口径见 [通用属性权威清单](universal_attributes.md) / [English reference](../en/universal_attributes.md)。组件专有属性同名时以组件口径为准；事件见 `Events` 章节与 [ReadMe §6.1](../../../ReadMe.md) / [ReadMe-en §6.1](../../../ReadMe-en.md)。
> Quick reference (Chinese + English). Full semantics: Chinese / English authoritative pages linked above. Component-specific attributes win on name collisions; events: see the `Events` section and ReadMe links above.

| 属性 / Attribute | 说明 | English | 类型 / Type | 默认值 / Default |
|------------------|------|---------|-------------|------------------|
| `id` | DSL 标识，供命令式定位 | DSL identifier for imperative lookup | string | — |
| `name` | 组件命名（层级/自动化定位） | Component name (hierarchy / automation lookup) | string | — |
| `x / y` | 绝对坐标（浮层可由 position 覆盖） | Absolute coordinates (overlays may override via position) | number (px) | 0 |
| `width / height` | 尺寸：px / % / match_parent / wrap_content | Size: px / % / match_parent / wrap_content | number / string | — |
| `weight` | 剩余空间相对权重；与 justify-content 互斥 | Relative share of leftover space; mutually exclusive with justify-content | number | — |
| `min-width / min-height` | 最小尺寸 | Minimum size | number (px) | 0 |
| `max-width / max-height` | 最大尺寸 | Maximum size | number (px) | — |
| `margin` | 外边距（1~4 值简写） | Outer margin (1-4 value shorthand) | number (px) | 0 |
| `padding` | 内边距（1~4 值简写；写了 padding-* 则整体不生效） | Inner padding (1-4 value shorthand; any padding-* disables it) | number (px) | 0 |
| `space / gap` | 相邻子组件间距（同义） | Gap between adjacent children (synonyms) | number (px) | 0 |
| `visible` | 可见性（保留实例） | Visibility (instance retained) | boolean | true |
| `hidden` | 不渲染/不占位/不交互，级联整棵子树 | No render / no layout space / no interaction; cascades to subtree | boolean | false |
| `enabled / disabled` | 启用/禁用交互（互为反向） | Enable / disable interaction (opposites) | boolean | true / false |
| `opacity` | 渲染层透明度，级联子树；0 仍占位仍可点 | Render opacity, cascades; 0 still occupies space and stays clickable | number / string | 1 |
| `if / else-if / else` | 连续兄弟互斥显隐，构建期折叠为 hidden | Mutually exclusive sibling visibility, folded into hidden at build time | expression | — |
| `background / background-color` | 背景色 / 渐变（渐变须加引号） | Background colour / gradient (quote gradient values) | string | theme |
| `color` | 前景 / 文字颜色 | Foreground / text colour | string | theme |
| `font-size` | 字号 | Font size | number (px) | theme |
| `font-family` | 字体族 | Font family | string | theme |
| `font-weight` | 字重 | Font weight | string | normal |
| `line-height` | 行高 | Line height | number | — |
| `border` | 边框简写：宽度 + 线型 + 颜色 | Border shorthand: width + style + colour | string | — |
| `border-width` | 边框宽度 | Border width | number (px) | — |
| `border-color` | 边框颜色（渐变须加引号） | Border colour (quote gradient values) | string | — |
| `border-radius` | 圆角半径 | Corner radius | number (px) | 0 |
| `box-shadow` | 阴影："X Y [模糊] [扩散] [颜色]" | Shadow: "X Y [blur] [spread] [colour]" | string | none |
| `align / gravity` | h-align + v-align 双轴复合简写（同义） | Two-axis shorthand for h-align + v-align (synonyms) | string | undeclared |
| `h-align / v-align` | 交叉轴对齐：left/center/right、top/center/bottom | Cross-axis alignment: left/center/right, top/center/bottom | string | left / top |
| `justify-content` | 主轴分布；与 weight 互斥 | Main-axis distribution; mutually exclusive with weight | string | start |
| `flex-wrap` | 主轴放不下时折行（触发退化条件见权威页） | Wrap when main axis overflows (fallback conditions in full reference) | boolean | false |
| `line-spacing` | 行间距，未写回落 space / gap | Line gap; falls back to space / gap | number (px) | fallback space |
| `draggable` | 是否可拖拽 | Whether draggable | boolean | false |
| `drop-target` | 是否作为放置目标 | Whether acts as a drop target | boolean | false |
| `elide` | 省略号方向：start / middle / end / none | Ellipsis direction: start / middle / end / none | string | none |
| `max-lines` | 最大行数，0 = 不限 | Maximum lines, 0 = unlimited | number | 0 |
| `focusable` | 是否进入 Tab 焦点链 | Whether in Tab focus chain | boolean | per component |
| `tab-index` | 覆盖树序的焦点次序 | Focus order overriding tree order | number | — |
| `accessible-name` | 无障碍名称 | Accessibility name | string | — |
| `accessible-role` | 无障碍角色 | Accessibility role | string | — |
| `accessible-hidden` | 从无障碍树隐藏 | Hide from accessibility tree | boolean | false |
| `action` | 声明式动作引用键（action id） | Declarative action reference key (action id) | string | — |
| `stop-propagation` | 冒泡阻断：true / all / 事件名列表 | Bubble blocking: true / all / event-name list | boolean / string | — |
| `layer-dock` | 常驻层把手（目标层 ui_name） | Persistent-layer handle (target layer ui_name) | string | — |
| `layer-strip` | 常驻层条带把手 | Persistent-layer strip handle | string | — |
| `padding-left / padding-top / padding-right / padding-bottom` | 单边内边距，优先于 padding 简写 | Per-side padding, overrides padding shorthand | number (px) | 0 |

<!-- UNIVERSAL_ATTRS_END -->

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
  需 H.264/AAC 请使用上方现有路径，二者互不影响。关闭时加载 `.mkv`/`.webm` 会提示需启用该 feature
  （原生端；Web 端 webm 走浏览器解码，不受此限）。
- Web 端额外限制：有声 `autoplay` 可能被浏览器策略拦截（需用户手势，表现是首帧黑）；
  `@time`/`@ended` 暂不回传（与 Html `@evalresult` 同源缺口）；切页/关闭叠加层时会先销毁
  hls.js/mpegts.js 实例并释放 objectURL，不会后台继续拉流或出声，同一句柄换 `src` 也是先
  释放旧源再挂新源。仅**远程** `.m3u8`/`.flv` 会分派到播放器库；本地 `.flv`/`.m3u8` 仍按
  Blob 直给 `<video>`，浏览器无法解码（这两个远程格式靠浏览器端播放器库；原生端仅 `.flv` 由
  Rust 解码器直接支持，`.m3u8` 原生端不支持）。Web 端只认浏览器可解的容器（mp4/webm/ogg/mov），裸 H.264
  （`.h264`/`.264`/`.avc`）本地文件不支持。

## 相关组件

- [Audio 音频](audio.md)
- [Image 图片](image.md)
