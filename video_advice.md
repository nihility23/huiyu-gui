# 音视频上屏方案（4K 渲染评估 · 摄像头预览载体 · 解码边界）

> 本文是**评估与取证存档**，不代表已落地的改动。首版 2026-11；**2026-12-05 按修正后的前提重写**。
> 覆盖：`Video` / `Camera` / `Surface` / `Canvas` / `Image` 组件、视频引擎 `video_player.rs`、
> 渲染后端 `render-tiny-skia`（CPU 光栅）与 `render-wgpu`（GPU 光栅）。
> 行号按当日代码核实，漂移后以符号名为准；§4.4 给出 GPU 实测的复跑命令。

---

## 0. 结论速览（修正版）

| 问题 | 结论 |
|---|---|
| 框架渲染层能不能承接 4K 帧高频刷新 | **方向对、实现不到位**：缩放/裁剪/合成确实在 GPU（4K 满幅落帧的固定开销实测 11.4-17.4ms），但**色转不在 GPU**、且**每帧重建纹理**的上传要把 **CPU 15.2-24.2ms 压在 UI 线程**上 ⇒ 单帧合计 31-46ms，**4K/30 现在跑不住**。<br>🟡 **改点① 已落地（2026-12-06，§10 步 1）**：纹理复用池 + 零拷贝上传 ⇒ 4K `stream` 42.3 → **21.54ms**（仍未进 33ms 预算的 2/3 线，余下大头是改点② 的色转/带宽与 **M101·G4** 的全幅 MSAA→resolve）。改点②③ 见 §10 步 4 与 §4.5.1 |
| 这是架构性阻断吗 | **不是**。三个明确改点即可：① 持久纹理原地更新（不再每帧 `create_texture` + 33MB 零分配 + 行 memcpy）；② 上色转 shader（应用侧交 NV12，数据量降到 1/2.67）；③ 纹理缓存键从「`Arc` 地址」换成「帧序号」 |
| 谁来解码 | **应用侧**。ffmpeg / MediaCodec / AVFoundation / WebCodecs 由业务自选并自行引入，框架只接「解码后的帧」（RGBA / NV12 / 其他） |
| 必须先修的缺陷 | **陈旧命中**：纹理按 `Arc` 指针建键 + 无淘汰，实测 18 组采样里 7 组画的是**历史帧**（≈39%）。这比性能更优先——它是偶发画面错误，不是掉帧 |
| `video_player` 的 `sleep(15ms)` 适配 GPU 吗 | 节拍本身与后端无关（15ms 只是解码线程的轮询粒度）；真正的上限是 UI 侧 **33ms LoadingTick**——解码线程交出帧后**不主动通知**，画面最快也要等下一拍才更新 ⇒ 有效上屏 ≤30fps。要 GPU 高帧率必须让应用侧在交帧时调 `Application::request_redraw_dirty()` |
| 现成的 4K 杠杆 | `Application::set_render_scale(0.5)`（运行期把光栅/合成像素数降到 1/4）+ 小显示区（实测 4K 源贴 1/4 矩形比满幅省 ~10ms） |
| 流媒体（拉流 / 推流） | **不是 `Video` 组件的职责**，`Video` 定位不变（本地 MP4 / 裸 H.264）。整体记入 Roadmap **M104**，本轮不实现（§7） |
| 摄像头实时预览用什么载体 | **`Surface` + `Shape::Image`（现方案）保持不变**；`Image` 组件**不可用**；`Canvas::draw_image` 可行但要多付一次 CPU 预乘。前提是先修陈旧命中（§6） |
| 视频帧能不能不被 UI 重绘牵连 | ✅ **已落地 P0（2026-12-06）**：`PresentSurface::stream_hub` **流层**——层自持 ring 纹理，生产者不碰 GPU，present 时与 UI 画面合成。只有 wgpu 实作，其余后端走默认 `None` ⇒ 自动回落 `Surface` 通路。⚠ **不是硬件视频层**（backbuffer 内容未定义 ⇒ 只要提交仍须整幅重建）；真机实测 UI **零脏**（`flush=0us`）时层仍以 ≈30fps 上屏，读数与契约见 §12 指向的**归档章 M105** |

---

## 1. 前提修正：哪些旧结论作废

旧版（§0/§3/§4 的若干条）建立在两个不成立的前提上，逐条列出以免继续被引用：

| 旧结论 | 判定 | 修正 |
|---|---|---|
| 「当前框架**不能**放 4K，光是 CPU 色转就吃掉 92% 帧预算」 | **论证方向错** | 色转属于**应用侧解码环节**，不在框架职责内。框架的问题要重新定义为「接帧之后的刷新与合成能不能跟上」，见 §4 实测 |
| 「非纯 CPU 路径不可吗 —— **是**」（多开核不加速 ⇒ 纯 CPU 不成立） | **仍成立但答错题** | 内存带宽墙是对 `yuv420_to_rgba` 这种**逐像素 CPU 色转**的判断，不能外推成「4K 在框架里不成立」。GPU 路径本来就绕开了这一步 |
| 「纯 Rust 解码器撑不住 4K」 | **移出本文论证范围** | 框架不再假设自己负责解码。`Video` 组件内置的 `rusty_h264/vp9/jpeg` 引擎只是**默认自带的一条可选路径**（feature `video`，默认关），4K 场景由应用侧硬解接管 |
| 「ffmpeg 只是提速吗 —— 不是，首先是能不能放」 | **归属变了** | HEVC/AV1/10-bit 的覆盖度是**应用侧解码库**的选择问题，与框架能否渲染无关。框架侧只需回答「接得住什么像素格式」（当前：仅 RGBA8，见 §2） |
| 「`Surface` 双缓冲 ⇒ 视频可走**独立呈现面**，不被 UI 重绘牵连」 | **桌面端不成立（过强）** | 桌面 `Surface` 是 `Vec<Shape>` **命令**双缓冲（`surface.rs:169/186`），最终仍由同一个 `Render` 画进主画布，不是独立 scanout 面。只有 `platform-android/src/surface.rs` 才是 ANativeWindow 直写 |
| 「wgpu 30 已提供 `TextureFormat::NV12`/`P010` ⇒ 把 NV12 直喂 GPU 当前依赖就支持」 | **措辞误导** | 那是**依赖具备**能力，代码里**没有任何一处用到**：全仓 `render-wgpu` 内与 YUV/NV12 相关的符号只有本次新增的探针（§4.4）。图像路径硬编码 `Rgba8Unorm`（`wgpu_render.rs:1033`、`render3d/texture.rs:32`），device 也没申请 `TEXTURE_FORMAT_NV12`——实测本机 adapter **支持**、device **未申请** |

---

## 2. 职责边界：框架只接「解码后的帧」

```
应用侧（业务自带）                         框架（本仓）
ffmpeg / MediaCodec / AVFoundation         接帧 → 纹理 → 缩放 → 裁剪 → 合成 → present
    / WebCodecs                                  ↑ 本文所有评估都在这一侧
        │
        └─ 解码输出 RGBA8 / NV12 / … ──┘
```

- 框架**不提供**解码能力，也不打算把 ffmpeg 变成依赖底座；`Video` 组件内置的纯 Rust 引擎（feature `video`）
  只是「开箱即放本地 MP4」的默认路径，其 `yuv420_to_rgba`（`video_player.rs:1226-1258`，逐像素 BT.601 定点）
  是**该内置路径自己的成本**，4K 场景本就不该用它。
- 框架侧的**像素格式契约目前只有一个**：RGBA8（预乘或非预乘）。`ImageData` 的 `premultiplied` 位决定
  `upload_texture` 走行 memcpy 还是逐像素预乘（`wgpu_render.rs:1169-1215`，该函数本批已拆为三段）；`Render::draw_image(&[u8])` 同口径。
- ⇒ 「4K 色转走 GPU shader」这句话，**现状是"能做、还没做"**：需要新增一条 YUV 多平面纹理 + WGSL 色转分支。
  好消息是它不破坏任何抽象——`queue_image` / 图像采样管线 / damage-rect present 都在等这个输入（§4.3 改点②）。

---

## 3. 维度一：刷新触发机制（代码级）

### 3.1 谁驱动重绘

桌面端由 `platform-desktop/src/lib.rs:139-147` 的 `tokio::time::interval(33ms)` 投递
`UiMessage::LoadingTick`（另有 100ms 的 `NotificationTick`）。`LoadingTick` 处理臂（`app.rs:740-817`）依次做：

1. 窗循环之外先跑 `Camera::tick_paint_all()` → 返回 `camera_painted`；`timer_active = camera_painted || Camera::has_active()`；
2. 每窗：`has_focused_input` → 光标闪烁；`has_animation_widgets` → `tick_loading_widgets`；`has_tickable_widgets` → `tick_tickable_widgets`；
3. `if has_loading || cursor_changed || tickable_changed || camera_painted { render_dirty_window }`。

`Video` / `Audio` 在注册时被登记进 `anim_widget_ids`（`widget_trait.rs:2304-2330`，Video 在 L2317），
所以只要画面上有 `Video`，33ms 节拍就一直保持。

### 3.2 帧到达 → 标脏（两处，都是**轮询**）

| 位置 | 行为 |
|---|---|
| `widget_trait.rs:4152-4173`（顶层 `registry.tick_loading_widgets` 的 Video 臂） | 调 `video.tick()`；`frame_changed` 为真 ⇒ `dirty_widgets.insert(id)`，并派发 `@time` / `@ended` |
| `scrollview.rs:5826-5836`（ScrollView 下钻臂） | 同一判定，命中的子控件走 `mark_child_dirty(wp)` |

`Video::tick`（`video.rs:205-219`）的判据是 `frame_seq != last_frame_seq`，而 `frame_seq` 由解码线程在
`present_frame` 里自增（`video_player.rs:1220-1222`）。

**关键事实：解码线程交出帧后不做任何主动通知**——全仓 `video.rs` / `camera.rs` 里
**没有一处**投递 `RenderDirtyRequest`。帧能不能被看见，取决于下一个 `LoadingTick` 什么时候来。

### 3.3 `sleep(15ms)` 适配 GPU 路径吗

`video_player.rs:282-312` 的 `worker_loop` 每轮 `advance()` 后固定 `sleep(15ms)`。它的真实含义是
**解码/时钟轮询粒度**，不是上屏节拍：

- `advance()`（L909-959）把重排缓冲喂到 `look_ahead=6`，再按 `clock_secs()`（音频主时钟优先、否则墙钟）
  逐出**所有**到期帧，但**只对最后一帧做色转与呈现**（L920-937 的注释是刻意的跳帧设计）；
- 所以 15ms 相对 33ms 的 UI 节拍**并不产生更高帧率**：两次 tick 之间解出的中间帧只是被丢弃，
  白付解码与色转成本。反过来，若某轮 UI 节拍被别的活儿挤掉，15ms 也能保证下一拍立刻有最新帧可取——
  这是「不落后」的设计，不是「更高帧率」的设计。
- ⇒ 换到 GPU 路径，这个 15ms 依旧**与后端无关**，不需要改；**要改的是"谁来触发上屏"**：
  应用侧解码线程交帧后调一次 `Application::request_redraw_dirty()`（`app.rs:2136`，投递
  `RenderDirtyRequest` ⇒ 走 `render_dirty_window` 的增量分支），就能把上屏延迟从「≤33ms 的随机相位」
  压到「事件队列的下一个合并批次」。多窗口时注意它打的是**当前活跃窗口**（`get_current_window_id` 优先焦点窗口）；
  精确命中某视图的 `request_redraw_dirty_for_view`（`app.rs:2109`）目前是 `pub(crate)`，要开放给应用侧得先提可见性。

### 3.4 可配节拍的现状

| 想要的粒度 | 现在有没有 |
|---|---|
| 帧到达即刷（异步） | **没有**。只有 33ms tick 轮询，或应用侧主动 `request_redraw_dirty()` 近似实现。流层 P0（**Roadmap M105**）**没有改变这一格**：`push_frame` 只受理、不自带唤醒，交帧后仍须显式调一次（两步契约见归档章 M105） |
| 改 tick 周期 | **没有对外旋钮**。33ms 是 `platform-desktop` 里的常量；`LoadingTick` 与 `NotificationTick` 都不经 feature/env 配置 |
| 降渲染分辨率 | 有：`Application::set_render_scale(f32)`（`app.rs:2209-2213`，合法区间 `(0,4]`）与 DSL 属性 `render-scale` |
| 视频帧率对齐 | 只有 `Mode::Raw { fps }` 这类**解封装侧**参数（`video_player.rs` 裸流臂），不构成上屏节拍 |

---

## 4. 维度二：多线程帧交接与 GPU 上屏实测

### 4.1 交接形态（低锁，但不是无锁）

两条链路同构（`camera.rs:12` 的模块头即自述「与 `video_player` 的共享帧模式同构」）：

```
解码/采集线程                         UI 泵线程（huiyu-ui-loop）
Arc<Mutex<VideoShared>>  <----------  tick() 读 frame_seq → 标脏 → render
  写：present_frame 一次 lock          （video.rs / camera.rs）
  值：Arc<Vec<u8>>（新分配）             渲染：Shape::Image(Arc) → 纹理上传
```

- **锁粒度可接受**：`present_frame` 在**锁外**完成色转，锁内只做 `frame_seq += 1` 与 `Option<VideoFrame>` 赋值
  （`video_player.rs:1220-1222`）；每帧 1 次加锁。Camera 侧同形（`camera.rs:847-852`）。
- **交接零拷贝，但每帧一次大分配**：`Arc<Vec<u8>>` 意味着 4K 每帧 **33.2MB 的堆分配 + 页缺失**，
  跨线程持有的是指针。旧版实测「每帧新建 vs 复用」在 4K 约 **4-5ms**（§2 旧表），这个数字依然成立——
  只是它现在属于「应用侧交帧时怎么省」的问题：**复用环形缓冲池**即可省掉。
- **真正的带宽墙在 UI 线程**：`upload_texture`（改造前 `wgpu_render.rs:991-1068`，本批已拆为
  `acquire_texture`/`create_image_texture`/`write_image_pixels` 三段，见附表）每次调用都
  `vec![0u8; bpr*h]`（4K = 33.2MB **零初始化**）+ 逐行 memcpy + `create_texture` + `write_texture` +
  `create_view` + `create_bind_group`。这段 CPU 工作跑在 **UI 泵线程**上（widget render 内联），
  与显卡无关——换独显不会让它变快。这就是 §5「外围事件被拖慢」的直接来源。

### 4.2 实测数据（wgpu 帧上屏路径）

工装：`wgpu_render.rs` 测试模块 `readback_tests::perf_probe_gpu_frame_path`（`#[ignore]`，本次新增）。
本机 `Intel(R) UHD Graphics`（集显、共享内存），`format=Bgra8Unorm`，`scale_factor=1.0`，
每段取 12 帧**中位数**，默认开关下跑 4 轮。单位 ms/帧：

| 段 | 含义 | 720p (3MB/帧) | 1080p (7MB/帧) | **4K (31MB/帧)** |
|---|---|---|---|---|
| `upload_cpu` | 仅上传的 CPU 段（33MB 零分配 + 行 memcpy + 建纹理/视图/绑定） | 1.49-1.96 | 4.15-4.85 | **15.2-24.2** |
| `upload_submit` | 上一步之后 submit + poll 等搬运落地追加的时间 | 0.97-1.15 | 1.30-1.61 | **4.8-6.4** |
| `steady` | 同一 `Arc` 反复贴**满幅**（纹理命中缓存，无上传）= 落帧固定开销 | 1.47-1.79 | 2.88-3.19 | **12.1-17.4** |
| `steady_small` | 同上但只贴 **1/4 边长**矩形 | 1.02-1.22 | 1.83-2.15 | **4.1-5.6** |
| `stream` | 每帧一个新 `Arc`、上一帧即弃（**视频/摄像头的真实语义**，满幅） | 3.94-4.87 | 7.30-10.1 | **31.8-39.0** |
| `stream_small` | 同流式但贴 1/4 矩形 | 1.87-4.05 | 4.41-8.23 | **10.3-30.2** |

⚠ **本表是「带 §4.5 陈旧命中缺陷」时采的**：`stream` / `stream_small` 两行的**下界不可信**——那次采样里有帧
命中了历史纹理、整段跳过了上传，所以「比同段其他轮更快」是错帧而非优化。修复后 4K 两行为 **42.3 / 27.1ms**
（§4.5.1），`upload_cpu`、`steady`、`steady_small` 三行不受影响（它们本来就不走误命中路径）。

补充读数：

- **NV12 能力**：`adapter` 侧 `TEXTURE_FORMAT_NV12 = true`，`device` 侧 `= false`（没申请）⇒ §2 的结论
  「框架只接 RGBA」是**实现缺口**，不是硬件限制。
- **`image_cache` 无界**：单个 `WgpuRender` 实例走完 30 帧后仍有 **13-25** 条纹理驻留（4K 每条 ~33MB 显存）。
  全文件对该 map 只有声明/初始化/`get`/`insert` 四处引用，**既无淘汰也无 clear**。
  ✅ **2026-12-06 已修**：判活 + 每 flush 回收 + 192MB 字节上限，同口径复跑恒为 **2** 条（见 §4.5.1）。
- **关 damage 收窄几乎无差**：`HYGUI_GPU_COMPOSITE_SCISSOR=0` 复跑 2 轮，4K `steady_small` = 5.03 / 5.81ms，
  与默认的 4.1-5.6ms 差异 <1ms；`steady` 与默认同量级（全屏时本就不收窄，见 `wgpu_render.rs:1588` 的 1/2 面积门槛）。
  ⇒ 真正的固定开销来自 **msaa 全幅清底 + 全幅 resolve**（`render_pass` L1343-1356，每趟 `LoadOp::Clear` 整块 msaa），
  composite 趟的 scissor 收窄只是零头。**wgpu 路径不是"脏区光栅"，而是"全幅光栅 + 脏区合成/提交"。**

### 4.3 数据解读：4K/30 为什么现在跑不住（以及怎么跑住）

30fps 的预算是 33.3ms。按现实现，4K 一帧的实际构成（中位）：

```
上传 CPU 段 ~18 + 搬运 ~5 + 满幅落帧 ~15  ≈ 36-38ms   → 约 26fps，且这 18ms 压在 UI 线程
                     ↑ 三项里有两项是可省的
```

三个改点，按性价比排序：

1. **持久纹理原地更新**（改 `upload_texture`）：尺寸/格式不变时**复用同一块纹理**，直接
   `queue.write_texture` 进已有纹理，省掉每帧 33MB 零分配 + `create_texture`/`create_view`/`create_bind_group`。
   预期削掉 `upload_cpu` 的大部分（集显上即 ~10-18ms），且**顺带解决 §4.5 的陈旧命中**（不再需要按内容建键）。
2. **应用侧交 NV12、GPU 做色转**：4K NV12 = `w·h·1.5` = **12.4MB**，是 RGBA 的 1/2.67 ⇒ 上传量、
   页缺失、显存三头一起降；BT.601/709/2020 与 limited/full range 变成 shader uniform，不再硬编码定点。
   落地前必须运行时探测 `adapter.features().contains(TEXTURE_FORMAT_NV12)` 并保留 RGBA8 回退。
3. **显示区即尺寸**：4K 源贴 1/4 矩形时 `steady` 15ms → `steady_small` 5ms。配合
   `set_render_scale(0.5)`（光栅像素数 1/4）可以在**不改代码**的情况下先把 4K 拉进预算——
   适合"预览窗只占半屏"的监控/会议类界面，不适合全屏 4K。

### 4.4 复跑命令

```
cargo test -p huiyu-gui-render-wgpu --release -- --ignored --nocapture perf_probe_gpu_frame_path
WGPU_BACKEND=vulkan|dx12|gl  cargo test …（后端矩阵，见 crate::instance_from_env）
HYGUI_GPU_COMPOSITE_SCISSOR=0 cargo test …（关闭合成收窄的对照）
```

探针口径（`perf_probe_gpu_frame_path` 的文档注释里同步维护）：五段 = `upload`(cpu/submit 分列) /
`steady` / `steady_small` / `stream` / `stream_small`，末尾用回读像素做陈旧命中核对。

⚠ 造帧必须**不透明**（A 通道固定 255，见同模块的 `opaque_frame`）：第一版探针用「整幅同一填充值」
把帧值也写进了 alpha，结果合成后回读全是 (254,254)——半透明预乘像素经图像路径合成后不是原值，
会让像素核对整体失效。**这是一次真实的假阳性，不是笔误。**

### 4.5 专项缺陷：按 `Arc` 地址建键 ⇒ 画的是历史帧

> ✅ **状态（2026-12-06）：已修复并销项**（Roadmap M104·S1 已归档）。下面「缺陷形态」与「实测复现率」
> 是**改造前**的取证记录，按原样保留以维持溯源；现行实现与判据见本节末「实际改法」与 §10 步 0。

- `Shape::Image` 在 wgpu 侧恒以 `Some(ImageKey(Arc::as_ptr(&img.data) as usize, w, h, premul, alpha))`
  进跨帧缓存（改造前 `wgpu_render.rs:1819-1835`）；只有 `Render::draw_image(&[u8])` 传 `None`（瞬态，L1840-1857，
  注释原文即「避免同指针内容变化时的陈旧命中」）。
- **地址复用是常态**：12 帧流式实测「不同指针数」只有 6-12（4K 四轮 9/6/11/11）——帧被释放后新帧常落在
  同一地址，键随之碰撞，缓存返回**上一批那帧的纹理**。
- **实测复现率 7/18 ≈ 39%**（默认 4 轮 ×3 尺寸 + `scissor=0` 2 轮 ×3 尺寸）：末帧回读值 ≠ 期望值，
  读到的正是本轮更早某帧的填充值（113/123/154/168/212…）。三种形态都出现过：
  满幅流式末帧错、小窗末帧错、以及**新建的 `Arc` 被旧地址顶掉**（keeper 期望 60、实测 113/62/212/115）。
- **后果是画面错误而非变慢**：表现为偶发**残影/卡帧**，且与"这一轮分配器怎么用"耦合，压测时未必复现。
  注意 §4.2 里 `stream` 的**低值离群**（4K 出现 10.3ms 的 `stream_small`）——**"更快"恰恰是命中了陈旧缓存、
  跳过了上传**，即性能数字与画面错误在这里是同一个 bug 的两面。
- **CPU 后端有防、GPU 后端没有**：tiny-skia 侧的 `premultiply_cached`（`tiny_skia_render.rs:856-918`）用
  `Weak` + `once` 晋升、`e.src = Some(Arc::clone(data))` 保源存活、地址复用检测与 LRU 上限，
  并有既有测试 `premultiply_cache_never_stores_streaming_frames`（L6431）钉住「流式帧不得晋升缓存」。
  GPU 侧只有一句按地址取用的 `get/insert`，**没有等价防护**。
- **建议改法**（原文登记的两条，实际落在其中第二条的变体）：
  1. 键里加**内容版本**：`ImageData` 带一个 `frame_seq`/`gen`（由 `Camera` / `Video` / 应用侧交帧时递增），
     或改用 `Arc::as_ptr` + `Arc::strong_count` 组合做"同地址但已换新代"的判定；
  2. 给 `image_cache` 加淘汰（LRU + 容量/字节上限）并复用纹理（§4.3 改点①），从根本上不依赖地址唯一性。

#### 4.5.1 实际改法（2026-12-06 落地，`wgpu_render.rs`）

**没走**方案 1：给 `ImageData` 加 `gen` 字段要跨 `graphics` / `core` / 各后端改造，且把「交帧方必须记得递增」
变成对外契约——忘增就静默回到本缺陷。**走的是「缓存值持 `Weak`」**，与 CPU 侧 `premultiply_cached` 同族但更严：

- `image_cache: HashMap<ImageKey, CachedImage>`，`CachedImage { entry, src: Weak<Vec<u8>>, bytes }`；
- 命中判据从「键相同」改为「键相同 **且** `src.strong_count() > 0`」（`image_entry` L1056-1077）；
- `flush_shapes` 末尾与 `transient_images.clear()` 同处调 `prune_dead_images()` 批量回收死条目；
- 新增显存上限 `IMAGE_CACHE_BYTES_CAP = 192MB`：满员先回收，仍放不下则**本张纹理不入表**（宁掉命中率，
  也不无界占显存、不挤掉仍在用的静态图纹理）；字节按 `texture_bytes()`（行 256 对齐）记账。

**两层防线的真实主次（三层负对照实测，顺序不能读反）**：

| 关掉什么 | 结果 |
|---|---|
| 只关 `strong_count` 判活闸（仍存真 `Weak`） | 两条回归测试**仍通过** ⇒ 单靠这条测试钉不住判活闸 |
| 再关 `prune_dead_images` | 测试 A 仅在**条目数**断言上失败（累积 24 条），像素内容仍正确 |
| 把 `src` 换成空 `Weak`（＝改造前不钉住 `ArcInner`） | **内容断言立即复现**：A 第 15 帧读到历史填充值；B 同址新帧读到 `0x11` |

⇒ 根因是 **`Arc::as_ptr` 指向 `ArcInner` 的数据槽**，而 std 规则是 strong 归零后**只要还有 `Weak` 存活，
`ArcInner` 就不释放**：缓存持 `Weak` 这件事本身就让「同地址出现新对象」在结构上不可能，**这一条才是正确性来源**；
判活闸与 flush 回收是第二道防线（防将来换成不持弱引用的键方案）兼作显存卫生。负对照结论已写进
`CachedImage` 的文档注释，避免后来者把判活闸当摆设删掉。

**修复后读数**（同工装、同机集显，`--ignored perf_probe_gpu_frame_path`，单轮中位 ms）：

| 段 | 修复前 | 修复后 | 说明 |
|---|---|---|---|
| 4K `stream` | 31.8-39.0 | **42.3** | **变慢是诚实的**：原先部分帧命中陈旧缓存跳过了上传（§4.2 的"低值离群"） |
| 4K `stream_small` | 10.3-30.2 | **27.1** | 同上，离群下界消失 |
| 三档 `image_cache` 条数 | 13-25 且只涨不落 | **恒为 2** | 每 flush 回收生效 |
| 末帧/keeper 回读 | 7/18 ≈39% 错帧 | **21 轮 ×3 档全 OK** | §10 步 0 验收口径（要求 20 轮） |

4K 那轮「12 帧只有 5 个不同指针」而回读全对 —— 地址复用照旧发生，只是不再被当成同一个键，这正是修复要挡的形态。

**回归钉子**（同模块新增三条）：`streaming_frames_never_hit_stale_texture`（跨 flush 流式，逐帧内容 + 条目数）、
`image_cache_rejects_released_source_at_same_address`（同址、**不跨 flush**，专钉判活闸）、
`static_source_keeps_hitting_image_cache`（同一存活 `Arc` 恒命中一条、drop 后一次 flush 归零）。

### 4.6 双缓冲 / 三缓冲：解码与渲染能并行吗

- **应用侧 → 框架**这一跳已经是「共享帧」语义：交 `Arc<Vec<u8>>`，UI 只读最新帧，天然丢帧不阻塞解码。
  要做的是把它变成**环形缓冲池**（3-4 块复用，每块由应用侧持有、写入前 `Arc::try_unwrap`/独占判定），
  以消掉 4K 每帧 33MB 的分配。
- **框架 → GPU** 这一跳现在是**伪单缓冲**：每帧新建纹理、`write_texture` 走 staging、下一次 flush 的
  msaa 清底全幅。真正的双/三缓冲要求「N 块持久纹理轮转 + 提交后立即换下一块」，
  这在 `upload_texture` 复用纹理之后是顺带就能做的（按 `gen` 轮转，`write_texture` 到非在用的那块）。
- **注意 wgpu 侧的隐性同步点**：探针里每帧都 `device.poll(wait_indefinitely)`（为了计时代价），
  生产路径没有这句——但也因此**CPU 与 GPU 的背压只在显存/命令队列耗尽时才浮现**。§4.5 的无界缓存
  叠上 4K 帧就会把这个背压变成整帧停顿，所以「先加淘汰、再谈高帧率」。

---

## 5. 维度三：外围事件影响（代码级 + 上界推算）

### 5.1 单泵 ⇒ 一帧渲染多久，事件就最多延迟多久

UI 消息泵（`huiyu-ui-loop` 单线程，`app.rs::handle_ui_message` 是四端唯一的 panic 边界）串行处理输入与
`LoadingTick`；`LoadingTick` 的渲染是**内联**的。因此持续 4K 帧刷新时：

- 每个 tick 要在 UI 线程上做「33MB 零分配 + memcpy（§4.1 实测 15-24ms）」再落帧；
- 同窗口 Button / Label 的 click / hover **不会被丢弃**，但会被推迟到本次渲染之后——**上界就是单帧成本**：
  4K 满幅流式实测 31.8-39.0ms ⇒ 输入延迟会稳定落在 **~33-40ms** 档（人眼可感的黏手），
  1080p 同路径 7.3-10.1ms 则基本无感。
  （该 4K 区间含 §4.5 的陈旧命中「加速」；修复后同段 42.3ms ⇒ 延迟上界应读作 **~40-45ms**。）
- **不是活锁**：`coalesce_mouse_events`（`app.rs:394-518`）把 MouseMove / Wheel 跨类型合并成"位置与增量"，
  并把 `LoadingTick` / `NotificationTick` / `RenderDirtyRequest` **各折叠为至多一条**（`RenderDirtyRequest`
  排在 ticks 之后，保证一次重绘覆盖本批输入终态）。该函数的注释记录的教训正是：不合并时
  `raw:processed` 仅 1.5:1、积压 300+ 条、滚动明显跟不上手。⇒ 积压不会发散，代价是延迟。

### 5.2 damage-rect 增量到底省了什么

两级"脏"互不等同（`app.rs:2124-2135` 的口径澄清）：

1. **组件级** `dirty_widgets`：决定增量路径**重画哪些 widget**，未标脏的直接沿用上一帧像素
   （`render_dirty_window` L1422-1782——本批在它的早退门里加了 `stream_pending`；早退门 → 全量分支 / 增量分支 `render_dirty_widgets_only`）；
2. **画布级** `Canvas::damage_rects`：在被标脏的画布**内部**再把绘制裁到脏子区，配合逐图元包围盒剔除。

到 GPU 侧的对应：`queue_image` 依 dst∩clip 计算 scissor 并 `add_damage`（`wgpu_render.rs:1283-1317`），
`composite_scissor`（默认开，面积门槛 1/2）只收窄 **composite 写回**，present 依 `take_present_damage` 局部搬。
**但 msaa 清底与 resolve 两趟始终是整幅**（§4.2 末的对照实验）。⇒ 结论要写成：

> 「只重画视频矩形」在**组件级与画布级成立**（Video 标脏、其他控件不重画），
> 在**光栅级不成立**（每次 flush 仍付整幅 msaa + resolve）。实测省下的部分是
> `steady` 15ms → `steady_small` 5ms（4K），而不是趋近 0。

另有两个会把画面推回**全量**分支的既有条件，写视频时必须记住：
opacity 补间会强制 `needs_full_render`（`widget_trait.rs:4304-4307`）；增量路径不 `clear` 整帧，
**无背景的透明组件（如 Label）在增量重绘下会与上一帧叠印成乱码**（`app.rs:2131-2132` 的使用契约）——
视频矩形上叠字幕/水印时要按这条评估，必要时对该窗改走全量。

### 5.3 hover 命中与视频共存

`mouse_handled_ids` 把不参与鼠标命中的控件（`Image` / `Divider` 等）排除在派发集合外，
Button / Label / List 仍在列——所以持续 4K 帧刷新**不会**让控件失去 hover/click，
只是 §5.1 的延迟上界在起作用。**没有端到端输入延迟实测**：本轮只做了渲染层分段计时。
补测路径现成——`huiyu-gui-example/src/view/callback_stress.rs` 已在量「后台回调回投对泵的压力」，
把它的计时器换成「从 `CursorMoved` 进队列到 `render_dirty_window` 返回」即可，配合 `[PERF] full:` 日志（`app.rs`）读数。

---

## 6. 摄像头实时预览的渲染载体选型

前提：既然不靠 `Video` 组件，实时帧要落在**能承接高频 `Shape::Image`** 的载体上。三个候选的实测/代码结论：

| 载体 | 接高频帧的能力 | 判定 |
|---|---|---|
| **`Image` 组件** | 入口只有 `set_src(path)`（`image.rs:388`，清 `decoded` + `scaled_cache`，走按 path 建键的全局 `DECODE_CACHE`）与 `load_from_bytes(Vec<u8>)`（L497，`image::load_from_memory` 在 **UI 线程同步解码** PNG/JPEG）；缩放缓存 `scaled_cache` 只按 `(dst_w, dst_h)` 建键（L577-588） | **不可用**。没有"注入原始 RGBA 像素"的口，`load_from_bytes` 每帧一次图像编码解码 + 一次 UI 线程同步开销；`scaled_cache` 按显示尺寸建键 ⇒ 内容换了键不变，**必然残影** |
| **`Surface` 组件**（`camera.rs` 现方案） | 命令双缓冲：`lock_canvas()` 清后备、`unlock_canvas_and_post()` swap + `dirty=true`（L169/186）；`render` 先 `push_clip(surface 矩形)` 再逐 shape `draw_shape(shape.clone().translate())`（L327-365，clone 只复制 `Arc` 句柄）；配合 `Camera::tick_paint_all`（`camera.rs:576-645`）的三阶段——锁内快照 → `WidgetFactory::paint_surfaces_matching` **只标脏命中的曲面** → 回写 `painted_seq` / `preview_target` 预降采样 | **推荐**。脏区天然被 clip 收成曲面矩形（⇒ §5.2 的 `steady_small` 档成本），增量标脏只打到该曲面，`preview_target` 的降采样（`downsample_rgba`，L876-889）把上屏像素数与应用侧录像/推流所需的原始分辨率**解耦**（录像喂的是降采样之前的帧） |
| **`Canvas` 自绘 `draw_image`** | `Canvas::draw_image(StdArc<Vec<u8>>, …)`（`canvas.rs:634-641`）把 `Shape::Image(ImageData::new(…))` 压进图元流并置 `dirty`；另有 `set_damage_rect` / `add_damage_rect` / `clear_damage_rects`（L188/194/201）与静态层位图缓存 | **可行，但不是"绕过缓存"**。它绕过的是 `Image` 组件的解码/缩放缓存，**没有**绕过渲染器的纹理缓存：仍然进 wgpu 的 `Some(ImageKey(Arc 地址))` 路径，改造前照样吃 §4.5 的陈旧命中（✅ 该缺陷已于 2026-12-06 修复，见 §4.5.1）；且 `ImageData::new` 是**非预乘** ⇒ `write_image_pixels` 走逐像素预乘臂（`wgpu_render.rs:1199-1214`），4K 每帧再加一遍逐像素整数运算。仅在"帧要和其他自绘图元混排/变换"时才选它 |

**推荐与理由**

1. **摄像头预览继续用 `Surface` + `Shape::Image(ImageData::new_premultiplied(…))`**（现实现，
   `camera.rs:715-739`），不要改投 `Image`，也不必默认改投 `Canvas`。三条理由：
   脏区可被 clip 收成小矩形（省 ~10ms/4K 帧）、增量标脏精确到曲面、`preview_target` 让"预览分辨率"
   与"编码/录像分辨率"各走各的。
2. **但必须先修 §4.5 的陈旧命中**——`paint_frame_to_surface` 正是 `Some(key)` 路径，
   每帧 `Arc::new(rgba)`（L847-852）在分配器复用地址时会让预览**卡在历史帧上**。
   这是当前摄像头链路在 GPU 后端下的真实缺陷，与性能无关。
   ✅ **前置已解除（2026-12-06）**：纹理缓存改为「键相同且源 `Arc` 仍存活」并加每 flush 回收 + 192MB 上限
   （§4.5.1），21 轮 ×3 档末帧/keeper 回读零错帧，`Surface` 载体可放心接高频帧；`camera.rs` 侧**无需改动**
   ——`paint_frame_to_surface` 继续走 `Shape::Image(ImageData::new_premultiplied(…))`。
3. 4K 预览的现实档位：`preview_target` 把预览降到 720p/1080p（上屏 1.5-3ms / 4.1-5.6ms 档），
   原始 4K 帧直接交给应用侧编码器；**不要**把 4K 原帧按满幅贴进 UI ——那是 §4.3 的 36ms。
4. 后续若要"视频/流独立呈现面"，真正的落点是 `PresentSurface`（`graphics/src/render.rs:496`）+ 桌面端
   新增一条独立纹理/面，而**不是** `Surface` 组件——后者在桌面只是命令双缓冲（§1 第 5 行）。
   ✅ **已按此落地（2026-12-06，P0）**：`PresentSurface::stream_hub` 能力扩展 + wgpu `GpuPresent`
   的 `StreamHub`/`StreamLayer`（层自持 ring 纹理，present 时直接与 UI 画面合成）。契约、读数、
   用例与**尚未做的部分**统一记在归档章（见 §12 的指针）；里程碑在册项为 **Roadmap M105**，与本章的关系是
   「独立呈现面承接高频帧」但**不改变**推荐 1-3 的结论——`Surface` 组件仍是 CPU 光栅后端与
   混排场景的默认载体，流层是 wgpu 档的**可选加速通道**（`stream_surface()` 返 `None` 即自动回落）。

---

## 7. 流媒体（拉流 / 推流）：定位与待办

场景（用户口径）：服务端已有推拉流服务器（RTMP / WebRTC / SRT），应用端需要
「拉流 → 解码 → 上屏」与「实时采集摄像头 → 编码 → 推流」。

- **与 `Video` 组件解耦**：`Video` 定位不变，只负责本地文件（MP4 / 裸 H.264 流）播放。
  拉流不该塞进 `Video::src`（`sys-hls` 那条 HLS 是"远程点播"，语义也不同），推流更与 `Video` 无关。
- 复用关系应当是：流媒体模块解码/采集出帧 → 走 §6 的 `Surface` 载体上屏；协议、会话、缓冲、
  编解码全在应用侧或新 crate 内，框架侧只提供"接帧 + 上屏 + 采集输入"。
- **本轮不实现**。已作为独立里程碑记入
  [Roadmap.md · M104 · 流媒体接入（拉流渲染 / 摄像头推流）](huiyu-gui/roadmap/Roadmap.md#m104--流媒体接入拉流渲染--摄像头推流p22026-12-05-立项)
  （立项时 S1-S7 七条，**S1 已于 2026-12-06 交付并归档** ⇒ 在册余六条），并在 `ReadMe.md` §12 里程碑一览同步一行。
  M104 立项时把本文 §4.5（陈旧命中）登记为 **S1** 的前置——**该前置已随 S1 交付闭合**（见 §4.5.1）；
  余下 **S2** 的落点是本文 §4.3 改点①②（持久纹理更新 / NV12 色转），因为流媒体上屏对这两条最敏感。
- **不重复立项**：本文 §4.3 的三个改点在 M101 里**已经在册**，M104 只做交叉引用而不另开一条——
  §4.3 改点①（每帧重建纹理）＝ **M101 §5·G5「图像上传池化 + 预乘下沉」**，其瓶颈登记是
  **M101 §4·G6「瞬态图像逐帧建纹理」**；§5.2 末「固定开销来自 msaa 全幅清底 + resolve」＝
  **M101 §4·G4「每 flush 一组全屏 MSAA×4 → resolve → 全屏合成」**。⇒ 想推进本文的落地清单，
  实际排期应挂在 M101·G5 上，而不是等 M104（G5 的验收「连续 300 帧视频页 `create_texture` 次数为 0」
  已覆盖本文步 0-1 的判据）。

---

## 8. 仍成立的旧结论（保留，未随前提修正而变）

- **音频现状**：`AudioDecoder::decode`（`audio_host.rs:28`）**仅 AAC**（MP4 mp4a / FLV AAC / 裸 ADTS），
  `decode_aac_to_pcm` 把整段码流解成 `Vec<f32>` 一次性进内存 ⇒ 无流式、长音频内存随时长线性增长；
  MP3/FLAC/Vorbis/Opus/WAV 全部不解。需要时按格式显式回开 symphonia 后端即可（纯 Rust，成本远低于 ffmpeg）。
  `audio.rs:3` 模块头的「mp3/wav/flac/ogg…」声明已过期，待修（1 行）。
- **Feature 纪律**：`video` / `audio` / `sys-hls` / `camera` 默认全关；桌面默认 tiny-skia，
  GPU 后端要 `--features wgpu`（例：`cargo run -p huiyu-gui-example --features wgpu`）——
  本文所有 GPU 读数都在开 `wgpu` 的前提下成立，默认构建下视频走的是 CPU 光栅。
- **`PresentSurface` 解耦**（`graphics/src/render.rs:496`，Softbuffer / GpuPresent / Metal 三实现）与
  文字/字形跨帧缓存等既有基建，都是接视频独立呈现面可直接用的地基——✅ 前者已于 **2026-12-06 被真正用起来**
  （新增能力扩展 `stream_hub` `:532` / `stream_has_pending` `:544`，落地记录见 **§12 指向的归档章**）。

---

## 9. ffmpeg 接入形态与许可边界（**归属：应用侧选型参考**）

框架不引 ffmpeg；但应用侧大概率要选，故把旧结论压缩保留在此，避免重新调研：

| 形态 | 优点 | 代价 | 适用 |
|---|---|---|---|
| A. `ffmpeg-next` 安全绑定 | 代码量最小、含 swscale/avutil | C 工具链 + DLL/so 分发 | 桌面 |
| B. 自写 FFI（`bindgen`，只声明用到的符号） | 符号面可控 | 维护成本高、UB 自负 | 想压依赖面时 |
| C. 子进程跑 `ffmpeg` CLI，管道拉 `rawvideo` | **零链接零 FFI**、许可最干净、可插拔 | 每实例一进程、无零拷贝 | 快速验证 / 内部工具 |
| D. 平台原生硬解（MediaCodec / VideoToolbox / D3D11VA / WebCodecs） | 零第三方依赖、功耗最低 | 四端各一套、覆盖度由 OS 定 | **移动端必选** |

- 只做**解码**时 LGPL 默认构建就够，**不要 `--enable-gpl`**（x264/x265 是编码器，播放用不到）；
  LGPL 对静态链接有额外义务 ⇒ 优先动态分发并保证可替换，或用形态 C 彻底回避。
- 与框架的唯一契约是**像素格式**（§2）：应用侧解码出 NV12 后，框架侧要按 §4.3 改点②补上
  多平面纹理 + 色转 shader，否则应用侧只能自己转 RGBA、把 §4.1 的上传成本原样承担。
- 若日后要把这些能力沉淀进仓（而不是应用侧），沿用旧纪律：新 crate / `sys-ffmpeg` feature **默认关**，
  在 `MediaEngine` trait 之下挂实现，组件层不知道 ffmpeg 存在，CI 分层跑。

---

## 10. 落地清单（按修正后的优先级）

| 步 | 内容 | 为什么排在这里 | 验收 |
|---|---|---|---|
| 0 | ✅ **已完成（2026-12-06）** 修 §4.5 陈旧命中：`image_cache` 值持源 `Weak` + 判活 + 每 flush 回收 + 192MB 上限 | 这是**画面正确性**缺陷，且挡住一切高帧率方案 | 探针 `perf_probe_gpu_frame_path` 末帧核对连续 20 轮全 OK ⇒ **实跑 21 轮 ×3 档全 OK**，细节见 §4.5.1 |
| 1 | ✅ **已完成（2026-12-06）** `upload_texture` 拆成「取纹理 + 写像素」，加**空闲纹理复用池**（`wgpu_render.rs:1219-1251`，入池门槛 `Arc::strong_count()==1`）+ **零拷贝上传路**（预乘 & `alpha==255` & 行宽天然 256 对齐 ⇒ 源缓冲直喂 `write_texture`）+ 跨帧复用 `upload_scratch` | 削掉 4K 每帧 15-24ms 的 UI 线程 CPU 段 | ⚠ **数值未达标、机制已达标**：4K `stream` 42.3 → **21.54ms**（release 复跑，同表 720p 2.75 / 1080p 5.52），仍 **>12ms**——剩余开销属 **M101·G4**（每 flush 全屏 MSAA→resolve→合成）与 33MB `write_texture` 本身，不在本步；「每帧新建纹理」已消除（**12 帧仅新建 1 次**、稳态 0 增长，`image_cache` 三档恒 2 条即有界）⇒ **M101·G5 改标 `[~]`**（预乘下沉 shader 那半仍未做）。钉子：`wgpu_render.rs:3529-3700`（五条） |
| ★ | ✅ **已完成（2026-12-06）·插队项**：**独立呈现面（流层）P0**——原不在本表，是 §11.4 当场拍板后按用户指令优先执行的 | 「不被 UI 重绘牵连」的真正落点在呈现面，不在本表任何一步 | 见归档章 **RoadmapFinished · M105**（接口 / 契约 / 无头用例 / 三处负对照 / 四轮真机读数 / P1 未做，本文只留 §12 指针）；里程碑在册 **Roadmap M105** |
| 2 | 交帧侧文档化 `request_redraw_dirty()`（并评估把 `request_redraw_dirty_for_view` 提为 `pub`） | 把上屏延迟从 ≤33ms 的随机相位解耦，不动节拍常量 | 🟡 **文档化一半已随流层 P0 交付**（两步契约 + 两级门 + 夹具示范页 `ui/ac/m105_stream_probe`，在归档章 M105 内）；剩「`_for_view` 是否提 `pub`」仍待 §11.3 定夺。验收照旧：摄像头预览在窗口空闲/满载两种状态下都能测到帧到即刷 |
| 3 | `preview_target` / `set_render_scale` 写进 `camera.md` / `video.md` 的性能档说明 | 零改代码的 4K 可用性 | 4K 摄像头 30fps 肉眼可播、UI 交互不黏 |
| 4 | 色转上 GPU：NV12 多平面纹理 + WGSL YUV→RGB（含 BT.601/709 与 range 的 uniform）+ 运行时能力探测与 RGBA8 回退 | 一次同时拿下带宽、10-bit 与色彩正确性 | 1080p/4K 真机无色偏；探测失败时自动回退且日志可读 |
| 5 | 端到端输入延迟实测（§5.3 的方案） | 现在只有渲染层分段计时，缺用户可感指标 | 给出 4K/1080p 两档的 p50/p95 延迟 |
| 6 | Roadmap **M104** 流媒体（拉流 / 推流） | 本文 §7，前置为步 0-2（**步 0 与步 1 已于 2026-12-06 闭合**，步 1 的落点正是 **M101·G5**，已改标 `[~]`；S1 走的是第三条修法，**没有**替 G5 销项，是步 1 才补上的） | 见 Roadmap M104 章 S2-S7 验收条目（S1 已归档）；**步 3 起未闭合**，故 S2 的 4K 数值判据现在仍取不到达标读数 |

每步都要过：`cargo check --workspace --all-targets`（零告警）+ `cargo test -p huiyu-gui-core --lib` + 真机看一次画面。

---

## 11. 待你定夺

1. **陈旧命中怎么修**（步 0）：`ImageData` 加 `gen/frame_seq` 字段（改动面大、语义最干净），
   还是先给 `image_cache` 加 LRU + 容量上限（改动面小，但同地址新内容仍可能一帧错位）？
   ✅ **已定案并落地（2026-12-06）**：走第三条——缓存值持源 `Weak`（地址复用被 `ArcInner` 钉死，
   不需要交帧方维护代际），叠加判活闸、每 flush 回收与 192MB 字节上限；两条原方案都**未采用**，理由与
   负对照证据见 §4.5.1。步 1（持久纹理原地更新）仍是未做的独立项，与本条无耦合。
2. **4K 的目标形态**：接受「预览档 1080p + 原始帧只进编码器」（§6 推荐，现架构即可），
   还是要真正做全屏 4K 上屏（必须走完步 1+4）？
3. **`request_redraw_dirty_for_view` 是否提为 `pub`**：应用侧解码线程精确刷某视图需要它，
   但会把「后台线程请求重绘」正式变成对外契约。
4. **视频独立呈现面（`PresentSurface` 路线）** 是否立项：它才是旧版所说"不被 UI 重绘牵连"的正确落点，
   但桌面端目前不存在独立面，成本远超本文其余条目。
   ✅ **已拍板立项并落地 P0（2026-12-06，用户指令「PresentSurface 方案，实现支持，并按 §10 顺序执行」）**：
   能力挂在 `PresentSurface::stream_hub`（**不是** `Render`，理由见 §6.4 与实现处模块头），只有 wgpu 的
   `GpuPresent` 实作，其余五后端走 trait 默认 `None` ⇒ 零改动、且 `None` 本身就是能力探测判据。
   落地明细 / 无头用例 / **三处负对照** / 真机读数 / **P1 未做项**见归档章 **RoadmapFinished · M105**
   （本文 §12 只留指针）；里程碑登记为 **Roadmap M105**。⚠ 一句必须说在前面的边界：**这不是硬件视频层**
   ——swapchain 每次 acquire 内容未定义（`stream.rs` 模块头与 Roadmap **M101·G7** 同注），
   本帧只要提交就得整幅重建可见画面；"独立"落在**纹理所有权 +
   更新相位 + 绕过 UI 光栅通道**三点上，不落在"只刷自己那块区域"上。
5. 本文落点：仍在仓根 `video_advice.md`；若要与组件文档同处一本 mdBook，可移入
   `huiyu-gui/documents/zh|en/`（需同步 `SUMMARY.md`）。

---

## 12. 独立呈现面（流层）P0 —— 已交付，落地记录已外移

> 本节原为「P0 落地实录」（接口落点 / 交帧契约与两级门 / 合成次序 / 无头用例 / 三处负对照 / 四轮真机
> 读数 / 复跑取证）。**2026-12-06 整理时整段移入** →
> [RoadmapFinished · M105 独立呈现面（流层）P0 已交付部分](huiyu-gui/roadmap/RoadmapFinished.md#m105--独立呈现面流层p0-已交付部分2026-12-06-交付)，
> 理由是它属于**已交付的历史快照**（归档范畴），而本文的定位是「评估与结论」。
> **那部分事实现在只有那一个出处**，本文不再抄录数字与契约，以免两处漂移。

本文留在原处的判断，不在此重述：**§6 推荐 4**（独立面的落点是 `PresentSurface` 而非 `Surface` 组件）、
**§11.4**（已拍板：能力挂 `stream_hub`，其余后端走默认 `None`；以及「不是硬件视频层」的那条边界）。

余项（生产者直写纹理、`below` 层自动打洞、`Surface` 组件 DSL 绑线与 `Camera`/`Video` 接线、多窗与
其余后端复测、§10 步 4 的 NV12）登记在 **Roadmap M105（A1-A4）** 与 **M104·S2**，不在本文。

---

## 附：证据索引（行号按 **2026-12-06** 全量复核，只登记**现行号**）

> 本表只覆盖 §0–§11 的**评估证据**。已交付的流层 P0（`stream_hub` / `StreamHub` / `GpuPresent` 接线 /
> 渲染门 / 只读门面 / 夹具）与 §10 步 1 的复用池行号，随落地记录一并外移 →
> [RoadmapFinished · M105 独立呈现面（流层）P0 已交付部分](huiyu-gui/roadmap/RoadmapFinished.md#m105--独立呈现面流层p0-已交付部分2026-12-06-交付)。
> `wgpu_render.rs` / `app.rs` 因 M104·S1（+469）与本批（+872 / +35 累计）整体下移过，旧值一律不再保留括注，
> 需要溯源用 `git log -p`。

| 事实 | 位置 |
|---|---|
| 33ms `LoadingTick` | `huiyu-gui-platform-desktop/src/lib.rs:139-147` |
| `LoadingTick` 处理臂（含 `tick_paint_all` 早于窗循环） | `huiyu-gui-core/src/app/app.rs:740-817` |
| Video 臂：`frame_changed` ⇒ `dirty_widgets.insert` | `huiyu-gui-core/src/component/widget/widget_trait.rs:4152-4173` |
| Video 登记进 `anim_widget_ids` | `widget_trait.rs:2304-2330`（L2317） |
| ScrollView 下钻 Video 臂 | `scrollview.rs:5826-5836` |
| `Video::tick` 以 `frame_seq` 判定 | `video.rs:205-219` |
| `worker_loop` 固定 `sleep(15ms)` | `video_player.rs:282-312`（L311） |
| `advance` 跳帧（只转最后到期帧） | `video_player.rs:909-959` |
| `present_frame` 一次 lock + `frame_seq += 1` | `video_player.rs:1195-1223` |
| 内置 CPU 色转 | `video_player.rs:1226-1258` |
| Camera 帧上屏（`Shape::Image` + 预乘） | `camera.rs:715-739`；worker 写帧 L847-852；`tick_paint_all` L576-645 |
| `image_entry`（`Some` 缓存 / `None` 瞬态） | `wgpu_render.rs:1056-1077` |
| `CachedImage`（持源 `Weak` 的缓存值）/ `IMAGE_CACHE_BYTES_CAP` / `prune_dead_images` | `wgpu_render.rs:138` / `:151` / `:1256-1270`；回收调用点在 `render_pass` 尾 L1537-1544 |
| ~~`upload_texture`~~ 本批已拆成「取纹理 + 写像素」三段 | `acquire_texture` `L1092-1105`、`create_image_texture` `L1106-1134`（`Rgba8Unorm` L1113）、`write_image_pixels` `L1149-1217` |
| `queue_image`（scissor + `add_damage`） | `wgpu_render.rs:1283-1317` |
| `render_pass`（msaa 全幅 Clear → resolve → composite） | `wgpu_render.rs:1322-1547` |
| `composite_scissor`（默认开、1/2 面积门槛） | `wgpu_render.rs:1559-1597` |
| `Shape::Image` 臂按 `Arc` 地址建键 | `wgpu_render.rs:2032-2057` |
| `Render::draw_image` 走瞬态 `None` | `wgpu_render.rs:2061-2078` |
| §4.5 修复的三条回归钉子 | `wgpu_render.rs` 末 `readback_tests::streaming_frames_never_hit_stale_texture` / `image_cache_rejects_released_source_at_same_address` / `static_source_keeps_hitting_image_cache` |
| 本次 GPU 实测工装 | `wgpu_render.rs` 末 `readback_tests::perf_probe_gpu_frame_path` / `opaque_frame` / `median_ms` |
| CPU 侧防陈旧缓存（对照） | `tiny_skia_render.rs:856-918`；测试 `premultiply_cache_never_stores_streaming_frames` L6431 |
| `Image` 只有 path/bytes 入口 + `scaled_cache` | `image.rs:388`（`set_src`）、`L497`（`load_from_bytes`）、`L571-588` |
| `Canvas::draw_image` → 非预乘 `Shape::Image` | `canvas.rs:634-641`；damage rect API `L188/194/201` |
| `Surface` 双缓冲与 render | `surface.rs:169/186`、`L327-365` |
| 事件合并与折叠 | `app.rs:394-518` |
| `render_dirty_window` 早退/全量/增量 | `app.rs:1422-1782`（内含本批新增的流层门判定）；两级"脏"口径澄清 `L2124-2135` |
| `request_redraw_dirty` / `_for_view` | `app.rs:2136`（pub）/ `L2109`（pub(crate)） |
| `set_render_scale` | `app.rs:2209-2213`（另有 `set_window_render_scale` `L2217-2221`） |
| Android ANativeWindow 直写（唯一真独立面） | `huiyu-gui-platform-android/src/surface.rs` |
