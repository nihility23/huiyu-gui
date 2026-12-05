# 音视频接入方案（ffmpeg / 4K 播放 / 音频补齐）

> 本文是**评估与建议存档**，不代表已落地的代码改动。整理日期 2026-12-05。
> 覆盖范围：`Video` / `Audio` / `Microphone` 组件、视频引擎（`video_player.rs`）、音频宿主（`audio_host.rs`）、
> 呈现层（`PresentSurface` / `render-wgpu` / `platform-android/surface.rs`）。
> 行号按当日代码核实；后续漂移以符号名为准。

---

## 0. 结论速览

| 问题 | 结论 |
|---|---|
| 当前框架能放 4K 吗 | **不能**：光是 CPU 色转 `yuv420_to_rgba` 就吃掉 4K 一整帧预算（~30.5ms / 92%） |
| 是架构性阻断吗 | **不是**：瓶颈定位到单个函数，且 `render-wgpu` 已有独立图像纹理管线可直接接 |
| 非纯 CPU 路径不可吗 | **是**：4→16 线程几乎不加速（内存带宽墙），纯 CPU 在 4K 上不成立 |
| ffmpeg 只是提速吗 | **不是，首先是"能不能放"**：现引擎无 HEVC/AV1、无 10-bit，而 4K 内容压倒性是 HEVC/AV1 + 10-bit |
| 音频现状 | **只支持 AAC**（MP4 mp4a / FLV AAC / 裸 ADTS），且整段解进内存；MP3/FLAC/Vorbis/Opus/WAV 全部不解 |
| 推荐主路线 | **ffmpeg 只做（硬）解码、输出 NV12，色转整个删掉交给 GPU**，一次改动同时解决性能 + 10-bit + HDR |
| 代价 | 引入 C/FFI 依赖，与本项目「纯 Rust / 零外部依赖」取向冲突 ⇒ 必须 feature 门控 + 可选 crate，默认关 |

---

## 1. 现状盘点（代码事实）

### 1.1 视频链路

```
Video 组件(video.rs) --src/play/seek/volume--> VideoCmd 队列
      → 引擎工作线程(video_player.rs)：解封装(mp4 / mkv_demux / flv / ts / sys-hls)
        → rusty_h264 / rusty_vp9 / rusty_jpeg 软解 → YuvFrame
        → yuv420_to_rgba(video_player.rs:1226) → Arc<Vec<u8>>
        → present_frame → Shape::Image 推入 UI 图层(video.rs:297-306)
      → 渲染后端：tiny-skia(CPU blit) 或 render-wgpu(图像纹理管线)
```

- 帧率节拍：解码线程固定 `sleep(15ms)`（`video_player.rs:311`），**非 PTS 驱动**。
- 音频伴随：`Video` 复用 `AudioHost::new_player()`（`video.rs:129`）拿一个 rodio Player 句柄，音量/seek 双路下发。

### 1.2 音频链路

- `AudioDecoder::decode`（`audio_host.rs:28`）**仅 AAC**：MP4 内 mp4a 轨、FLV 内 AAC 轨、或裸 ADTS；其余直接报错
  （`audio_host.rs:123`：「当前音频解码仅支持 AAC…」）。
- 解码方式：`decode_aac_to_pcm`（L65）把**整段码流解成 `Vec<f32>` 一次性进内存**，再包成 `rodio::SamplesBuffer`。
  ⇒ 无流式、无分段拉取、长音频内存峰值 = 时长 × 采样率 × 声道 × 4B（3 分钟立体声 48kHz ≈ 69MB）。
- 输出侧：进程级单例 `MixerDeviceSink` 由**专用音频宿主线程**独占，对外只交可跨线程的 `rodio::Player` 句柄；
  `sys-audio` 关闭时整套退化为惰性占位后端（视频可静音继续放画面）。
- 采集侧：`Microphone` 走 cpal 输入流 + 电平/PCM 读取 + WAV 落盘；Web 端由 platform-web 以
  getUserMedia + AudioContext 注入能力槽（不引入 cpal）。

### 1.3 Feature 与默认开关

| feature | 内容 | 默认 |
|---|---|---|
| `video` | `rusty_h264` + `rusty_vp9` + `rusty_jpeg`；关闭时 `Video` 只渲染「解码未启用」占位 | **关** |
| `audio` | `sys-audio`（rodio 输出 + rusty_aac 解码）+ `sys-microphone`（cpal 采集） | **关** |
| `sys-hls` | 手写 HTTP/1.1 + m3u8 + MPEG-TS 解封装，隐式开 `video` | **关** |
| `camera` | nokhwa | **关** |

依赖收敛细节：`rodio = { default-features = false, features = ["playback"] }`，**显式剔除了 symphonia 的全部解码后端**
（mp3/flac/vorbis/wav/aac），AAC 改由 `rusty_aac`（纯 Rust、关 default-features 取标量构建）承担。
项目许可证为 **Apache-2.0**（根 `Cargo.toml`），这决定了下面 §6 的 ffmpeg 许可边界。

### 1.4 文档与代码不一致（待修，1 行）

`audio.rs:3` 模块头仍写「用 rodio(内部 symphonia，纯 Rust) 解码并播放音频文件(mp3/wav/flac/ogg/mp4-aac 等)」——
symphonia 已在依赖层剔除，实际只支持 AAC。属 §1.2 改造后遗留的过期声明。

---

## 2. 实测瓶颈数据（4K）

16 逻辑核，`rustc -O -C target-cpu=native`，三轮取均值，测 `video_player.rs:1226` 的 `yuv420_to_rgba`（逐字复刻）：

| 分辨率 | 单线程色转 | 占 33.3ms 帧预算 | 4 线程 | 16 线程 |
|---|---|---|---|---|
| 720p | ~4.0 ms | 12% | 2.0 ms | 1.6 ms |
| 1080p | ~7.6 ms | 23% | 3.2 ms | 2.9 ms |
| **4K** | **~30.5 ms** | **92%** | 12.4 ms | 9.3 ms |

另测「每帧新建 31.6MB RGBA 缓冲 vs 复用缓冲」：4K 约 **4-5 ms/帧** 是纯分配 + 页缺失开销
（1080p 那组两轮符号相反、噪声主导，不采信）。

两个关键读数：

1. **仅 YUV→RGBA 一步就吃光 4K 的一整帧预算**，尚未计解码、光栅、上传。
2. **4→16 线程几乎不加速**（12.4 → 9.3 ms），这是内存带宽墙特征，不是算力不足。
   ⇒ "多开核"救不了 4K；剩余预算还要留给软解（4K H.264 软解通常比色转更贵）与 UI 渲染。**纯 CPU 路径在 4K 上不成立。**

*口径说明：串行版逐字复刻生产代码（含 `u.get().copied().unwrap_or(128)` 边界检查），并行版用直接索引，
故并行/串行比值略偏乐观；绝对值 ±10% 浮动，量级结论稳定。*

---

## 3. 天然已经支持的部分（这些不用动）

调研中最重要的发现——**`render-wgpu` 已有一条独立的图像纹理采样管线**，不是 CPU 逐像素 blit：

- `huiyu-wgpu-image-shader` / `image_pipeline`（`wgpu_render.rs:442-461`）
- `queue_image(key, data, iw, ih, dst, premul, clip, alpha)`（L1073）、`draw_image`（L1840）
- `transient_images`：注释原文即「本帧瞬态图像（动态内容：不缓存、逐帧上传，flush 后释放）」，正是视频帧语义
- `image_cache: HashMap<ImageKey, Arc<ImageEntry>>` 跨帧纹理缓存
- `queue.write_texture` 到 `Rgba8Unorm`（L1033/1037）+ damage-rect present

即 **4K 的「缩放到窗口 + 裁剪 + 合成 + 采样」这一环已经交给 GPU**，无需改。

其他现成能力：

- `PresentSurface` trait 已把呈现层与光栅层解耦（`huiyu-gui-graphics/src/render.rs:494`；Softbuffer / GpuPresent / Metal 三实现）。
- `Surface` 组件提供仿 Android SurfaceView 的双缓冲 lock/post；`platform-android/src/surface.rs` 有 ANativeWindow 直写
  ⇒ 视频可走**独立呈现面**，不被 UI 重绘牵连。
- **wgpu 30 已提供 `TextureFormat::NV12`（`Features::TEXTURE_FORMAT_NV12`）与 `TextureFormat::P010`（10-bit）**，
  且 `TextureAspect::{Plane0, Plane1, Plane2}` 支持多平面视图 ⇒ 把 NV12 直接喂 GPU 做色转，**当前依赖版本就支持，不用升 wgpu**。
- 行带并行基建已就位：`PAR_RASTER_MAX_BANDS=8`（L546）/ `PAR_RASTER_MIN_BAND_H=96`（L550）/ `PAR_RASTER_IMAGE_WEIGHT=8`（L569）。

---

## 4. 真正的瓶颈链与功能缺口

### 4.1 瓶颈链（按严重度）

| # | 环节 | 位置 | 问题 |
|---|---|---|---|
| 1 | YUV→RGBA 色转 | `video_player.rs:1226` | 单线程标量逐像素，4K = 8.29M 次/帧 ≈ 30ms；含 `u.get()` 边界检查；BT.601 limited 定点硬编码 |
| 2 | 每帧新分配 | `present_frame` → `vec![0u8; w*h*4]`（L1234，VP9 路 L1302） | 4K = 31.6MB/帧，4-5ms + 页缺失 + `Arc<Vec<u8>>` 跨线程持有 |
| 3 | 软解码 | rusty_h264 / rusty_vp9 | 纯 Rust 软解，4K H.264 成本高于色转 |
| 4 | 帧率节拍 | `video_player.rs:311` `sleep(15ms)` | 固定节拍器，非 PTS 驱动 ⇒ 4K/60 或 VFR 内容必然漂 |
| 5 | CPU→GPU 上传 | `queue.write_texture` RGBA8 | 33.2MB/帧 × 30fps ≈ 1GB/s，与 UI 光栅抢同一带宽 |

### 4.2 功能缺口（比性能更硬）

**视频**

- **无 HEVC/H.265、无 AV1**：`flv_demux` 明确拒绝 H.265/AV1；`vp9_frame_to_rgba`（L1291）硬限 `bit_depth != 8 → return None`
  ⇒ **10-bit / HDR 完全不支持**。而现实 4K 内容压倒性是 HEVC 或 AV1、10-bit。
- ⇒ **接 ffmpeg 的必要性在"能不能放"，不在"放得快不快"**。现有 `rusty_h264`/`rusty_vp9` + 自研解封装覆盖不到 4K 生态。
- 纯 Rust 替代路线基本不存在：HEVC 解码无成熟纯 Rust 实现，AV1 的主流解码器 dav1d 是 C。
  这是"必须引入 C/平台 API"的硬约束来源，不是选型偏好。

**音频**

- 格式面窄：**只有 AAC**（无 MP3/FLAC/Vorbis/Opus/AC3/DTS/WAV）。
- 无流式解码：整段进内存（§1.2），长音频/网络流不可用。
- 无声画同步权威时钟：视频靠 15ms 固定节拍（瓶颈 4），音频靠 rodio Player 自走 ⇒ 长时间播放必然漂移。
- 无多音轨/声道切换/响度归一概念。

---

## 5. 方案（三档，按代价从低到高）

### 阶段一 —— 不动架构，几天

只把 CPU 路径的预算救回来：

- `yuv420_to_rgba` 接 §3 的行带并行基建（8 带上限、96px 最小带高、图像权重 8）：30ms → ~12ms。
- 去掉色度平面的 `get()` 边界检查，改为每行预裁剪索引。
- **双缓冲复用**：`VideoFrame.rgba` 从每帧新建改为环形缓冲池交替，省 4-5ms/帧。

收益：色转 30ms → ~7-9ms，能进 30fps 预算。
**但这只是续命**——软解 4K H.264 仍过不去，HEVC/AV1 仍解不了。**不要停在这一步。**

### 阶段二 —— 推荐主路线，2-4 周

**ffmpeg 只做解码（优先硬解），输出 NV12；色转整个删掉、交给 GPU。**

- libavcodec 优先硬件解码：Windows D3D11VA / NVDEC / QuickSync，Android MediaCodec，iOS VideoToolbox。
- 关键契约：**解码输出要 NV12，不要 RGBA**。三条理由都来自 §2 实测：
  - 4K NV12 = w·h·1.5 = **12.4MB**，是 RGBA 的 1/2.67 ⇒ 直接拆掉瓶颈 5；
  - `yuv420_to_rgba` 整个删掉，色彩转换变成 WGSL 片元里两次 `textureLoad` + 一次 3×3 矩阵乘 ⇒ 拆掉瓶颈 1、2；
  - BT.601 / 709 / 2020、limited / full range 变成 shader uniform，不再是硬编码定点近似（顺带修色彩正确性）。
- 改点集中在三处，都不破坏现有抽象：
  1. `video_player.rs`：`Decoded` 枚举加 `Nv12 { y, uv, y_stride, uv_stride }` 臂，`present_frame` 不再转色；
  2. `video.rs`：`Shape::Image` 的 image source 加 NV12 变体；
  3. `render-wgpu`：`IMAGE_SHADER` 加多平面分支（`Plane0`/`Plane1` view），`ImageEntry` 持 NV12 texture。
- 保留 CPU 回退：tiny-skia 后端 / 无 GPU 环境仍走阶段一的并行色转。
- **落地前先加运行时能力检查**：`adapter.features().contains(Features::TEXTURE_FORMAT_NV12)`，不支持则回退
  （老 Intel 集显上该 feature 有缺的）。10-bit 同理探测 `P010`。

### 阶段三 —— 体验完整性，可选

- 视频改走 `Surface` / `PresentSurface` 的**独立呈现面**。现在 `Video::render` 是推 `Shape::Image` 进 UI 图层
  （`video.rs:297-306`），跟控件一起重绘，UI 一动就重传纹理（`last_frame_seq` 只挡了帧内容未变的场合）。
- 换 **PTS 驱动主时钟（以音频为准）**，替掉 `sleep(15ms)` 固定节拍。
- Android 走 MediaCodec + ANativeWindow 直写（复用既有 `surface.rs` 与 SAF 的 JNI 回投模式）。
- `fit` 目前只有 Fill/Cover/Contain 三档（`video.rs:257-272`），需要的话加 aspect-ratio 与 letterbox 精确控制。

### 一句话建议

**别「接 ffmpeg 但保留 RGBA 路径」**——那等于把 ffmpeg 只当更快的解码器用，4K 依然卡在 30ms 的 CPU 色转上，白移植一遍。
**接 ffmpeg 的同时就把帧格式从 RGBA 换成 NV12**，一次改动同时解决性能、10-bit（后续 P010）和 HDR。
改动落点比看上去小得多：wgpu 30 已支持 NV12 多平面，而 `queue_image` / 图像采样管线 / damage-rect present 都在等你接。

---

## 6. ffmpeg 的四种接入形态与选型

| 形态 | 优点 | 代价 | 适用 |
|---|---|---|---|
| **A. `ffmpeg-next` 安全绑定**（动态链接系统/自带 ffmpeg） | 代码量最小、API 全、含 swscale/avutil | 引入 C 工具链与 DLL/so 分发；版本升级面大 | 桌面主路线（推荐） |
| **B. 自写 FFI（`bindgen` + 只声明用到的符号）** | 依赖面可控、只链 lavu/lavcodec/lavformat/swresample | 维护成本高，UB 风险自负 | 想把符号面压到最小时 |
| **C. 子进程跑 `ffmpeg` CLI，管道拉 rawvideo/apcm** | **零链接、零 FFI**、可插拔（没有就不放）、许可最干净 | 每实例一个进程（几十 MB RSS 起）、无零拷贝、依赖外部可执行文件 | 快速验证 / 不做分发的内部工具 |
| **D. 各平台原生硬解**（MediaCodec / VideoToolbox / D3D11VA / WebCodecs） | 零第三方依赖、功耗最低、移动端唯一现实解 | 四端各写一套，格式覆盖由 OS 决定 | **移动端必选**；桌面可作 ffmpeg 的加速后端 |

**推荐组合**：桌面 **A（ffmpeg-next，LGPL 构建）+ 内部保留 D 的硬解后端位**；Android 走 **D（MediaCodec）**为主、
ffmpeg 为补充；iOS 走 **D（VideoToolbox / AVAudioEngine）**；**Web 不接 ffmpeg**，改用 `<video>`/MediaSource 或 WebCodecs
经能力槽注入（与现有 `web_microphone.rs` 同一模式）。

**许可边界**（项目 Apache-2.0，重要）：

- 只做**解码**时，FFmpeg 的 **LGPL 默认构建就够**（HEVC/AV1 解码器本身在 libavcodec 内是 LGPL；`libdav1d` 是 BSD）。
  **不要 `--enable-gpl`** —— x264/x265 等编码器才需要 GPL，播放场景用不到。
- LGPL 对静态链接有额外义务 ⇒ **优先动态分发**（Windows 带 DLL、Android 带 `.so`、iOS 用 xcframework），
  并保证用户可替换该库；或直接用形态 C 彻底回避链接问题。

**与本项目取向的冲突，必须显式决策**：本仓音视频栈一路刻意选纯 Rust（rusty_h264 / rusty_vp9 / rusty_aac / 手写解封装），
构建工具亦坚持零外部依赖。引入 ffmpeg 会打破这条原则 ⇒ 建议按以下方式把影响关进笼子：

1. 新 crate `huiyu-gui-media-ffmpeg`（或 `sys-ffmpeg` feature），**默认关**；关帧时 `Video` 仍走现有纯 Rust 路径，零回归。
2. 现有 `platform::video_*` / `AudioPlayer` 抽象之上加一层 `MediaEngine` trait，ffmpeg 只是其中一个实现；
   组件层（`video.rs` / `audio.rs`）**不知道 ffmpeg 存在**。
3. CI 分层：默认流水线不装 ffmpeg，媒体流水线单独跑（否则四端构建全部被拖慢）。

---

## 7. 音频侧补齐方案

| 阶段 | 做法 | 说明 |
|---|---|---|
| 短期（几小时） | 修正 `audio.rs:3` 过期声明；在 `Audio` / 文档里把「仅 AAC」写成硬事实 | 避免应用侧按 mp3/flac 接入后静默失败 |
| 短期（1-2 天） | 需要 MP3/FLAC/Vorbis/WAV 时，**按格式显式回开 symphonia 解码后端**（`rodio` 的对应 feature 或直接用 `symphonia` 出 PCM 交 rodio 播放） | 纯 Rust、零 C 依赖，能补上"网络音频最常见三类"，成本远低于 ffmpeg |
| 中期（3-5 天） | `decode_aac_to_pcm` 改**流式**：逐 access unit 解出 PCM 片段推入环形缓冲，`Player` 按需续喂 | 拆掉"整段进内存"，长音频/边下边播的前置条件 |
| 中期 | 以音频 PTS 为**主时钟**，视频按主时钟抽帧对齐（配合阶段三的独立呈现面） | 根治音画漂移 |
| 长期 | 接 ffmpeg 后统一交给 `libavcodec` + `swresample`：AAC/MP3/FLAC/Vorbis/Opus/AC3/E-AC3/DTS + 重采样声道下混 | 与视频共用同一移植面，边际成本低 |

---

## 8. 分期落地清单（可直接执行）

| 步 | 内容 | 验收方式 |
|---|---|---|
| 0 | 运行时能力探测：`TEXTURE_FORMAT_NV12` / `P010` / 可用硬解后端，结果打进启动日志并决定路径 | 无头测试断言三档回退；日志可读 |
| 1 | 阶段一三项（并行色转 + 去边界检查 + 缓冲复用） | 同素材 A/B 计时；`HYGUI_PERF` 采 `render.*` 与色转耗时 |
| 2 | `MediaEngine` trait + 现纯 Rust 引擎作为首实现（不改行为） | 既有 `cargo test -p huiyu-gui-core --lib` 全绿 |
| 3 | ffmpeg 后端（feature 关）：解封装 + 解码 + 输出 NV12 | 与现路径逐帧比对（同素材同帧 PSNR/结构一致） |
| 4 | `Shape::Image` NV12 变体 + `IMAGE_SHADER` 多平面分支 | 1080p/4K 真机观感 + 色彩（BT.709 素材，避免偏色） |
| 5 | PTS 主时钟与帧调度 | 30 分钟连续播放音画偏移 < ±40ms |
| 6 | 视频独立呈现面（可选） | UI 动画与视频互不触发对方重传纹理 |

每步都要过：`cargo check --workspace --all-targets`（零告警）+ `cargo test -p huiyu-gui-core --lib` + 真机看一次画面。

---

## 9. 风险与回归面

| 风险 | 说明 / 缓解 |
|---|---|
| NV12 feature 缺失机型 | 老 Intel 集显/部分安卓设备缺 `TEXTURE_FORMAT_NV12` ⇒ §8 步 0 的探测 + 阶段一回退是硬前提 |
| 引入 C 依赖的连锁成本 | 四端 CI、交叉编译（NDK r27c / iOS 非 Mac 只能 check）、产物体积（+10~25MB）、崩溃面从 Rust 扩到 FFI |
| 许可合规 | LGPL 动态链接、可替换、禁 `--enable-gpl`；不确定时用形态 C（子进程）回避 |
| 音频线程与锁序 | `MixerDeviceSink` 是进程级单例 + 专用线程；改流式喂数据不得引入 `VIEW_REGISTRY → view → widget_registry` 之外的新锁序，避免既有 ABBA 史 |
| 独立呈现面与既有黑屏史 | softbuffer 年龄值 / damage-rect / `can_reuse_frame` 曾多次引发滚动与显隐黑屏；视频换面要连带回归这几条路径 |
| HDR / 色彩管理 | 10-bit 不只是 P010 采样，还需色域与传递函数（PQ/HLG）处理，框架当前无色彩管理 ⇒ 首期可只支持 SDR 10-bit→8-bit 收敛 |
| 零回归承诺 | 全部新能力走 feature + 能力位，默认关；组件层不加任何"为 ffmpeg 开的特判" |

---

## 10. 建议的验收指标

| 指标 | 目标 |
|---|---|
| 4K/30 H.265 播放（桌面硬解） | 帧预算内稳定，UI 交互不掉帧；端到端 ≤ 16ms/帧（色转 0ms） |
| 4K/60 | 需硬解 + NV12 + 独立呈现面（阶段二/三全上），否则明确写"不支持" |
| 1080p/30（纯 CPU 回退路径） | 色转 ≤ 3ms，总 CPU ≤ 25% |
| 内存峰值 | 4K 播放 ≤ 150MB（NV12 双缓冲 25MB + 解码器）；音频流式后不再随时长线性增长 |
| 音画同步 | 30 分钟连续播放偏移 < ±40ms |
| 格式矩阵 | 明确列出「硬解 / 软解 / 不支持」三档，文档与运行期探测一致 |

---

## 11. 待你定夺的事项

1. **是否接受引入 C/FFI 依赖**（与纯 Rust 取向的正面冲突）：接受 ⇒ 走 §6 形态 A + D；不接受 ⇒ 只能停在阶段一 +
   平台原生硬解（D），HEVC 覆盖度受 OS 摆布。
2. **目标平台优先级**：桌面优先（ffmpeg 收益最大）还是移动端优先（MediaCodec/VideoToolbox 才是主路）？
3. **音频格式补齐要不要先做**：§7 的"回开 symphonia 解码后端"是独立小改动，不依赖 ffmpeg，可插队先交付。
4. `audio.rs:3` 过期声明是否本轮一并修（1 行）。
5. 本文落点：现放在仓根 `video_advice.md`，若要与组件文档同处一本 mdBook，可移入 `huiyu-gui/documents/zh|en/`（需同步 `SUMMARY.md`）。

> 另与本主题无关的旧账（2026-12-05 更新）：M101 性能线已收口——A/B 复测与「并行 vs 顺序」精度对照数据
> 已补入 `huiyu-gui/roadmap/CpuPerfReport.md` §2.4，取证用的 `ab_m101_bench` / `diag_par_diff` 两个临时
> 工装随即删除（复现路径记在该节 §2.4.4）；本主题之外仍待处置的只剩
> `locate.rs` 四条父容器路径（Frame/Grid/Stack/Box）双扣是否一并修。
