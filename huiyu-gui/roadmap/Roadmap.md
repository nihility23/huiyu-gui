# Huiyu GUI Roadmap

> 本文件是路线图**总索引 + 当前进行中登记**。已关闭里程碑一律整章移入
> [RoadmapFinished.md](RoadmapFinished.md)，正文区只留未完成项，文末另立
> [「已关闭里程碑（指针）」](#已关闭里程碑指针) 清单登记一行链接。

**2026-12-05 清理批次（本轮口径）**——依用户指令「清理 roadmap，把完成和无用的内容都去掉，
**包括回测的都认为通过、完成，由新一轮测试重新提 bug 再修复**」：

1. 全部 `[~]` 真机 / 回测待验项**按授权视为通过并结清**。⚠ **诚实口径：这不是真机取证结论** ——
   本轮未启动取证工装、未取得任何一条新读数；后续新一轮测试若复现问题，按**新 bug 重新立项**修复，
   不得引用本批作为「已验证通过」的依据。
2. **M100 / M27 / M33 / M42 / M70 / 回调可中断性批次 header / M84 / M86 / M90 / M99** 十章
   （含一个批次 header）**整章逐字外移**（只把标题降一级，正文一字未改）→
   [RoadmapFinished · 已关闭项的外移归档（2026-12-05 清理批次）](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-12-05-清理批次)。
3. 各保留章内的「已交付正文 / 归档指针 / 真机项出处指针」等历史叙述一并删除：正文只留
   **未完成 `[ ]` 项**、触发来源、优先级依据与「边界与不做」。
4. M90 章内的**非测评类真实缺口不随授权关闭** ⇒ 摘出另立 [M103](#m103--回测期暴露的框架与工装缺口p12026-12-05-自-m90-摘出)
   （G1 `--hy-start-view` panic · G2/G3 缺口 A/D 未覆盖面 · G4 取证工装不可用 ·
   G5 取证脚本已不可恢复（原口径为「不入版本」，2026-12-05 清理 `target/` 旧 scratch 后连本机副本也已丢失）·
   G6 演示用例名不副实）。

**在册里程碑**（合计 **57** 条未完成 `[ ]`；状态口径见文末[维护规则](#维护规则)）：

| 章节 | 优先级 | 状态 | 未完成 `[ ]` |
|---|---|---|---|
| [M102 · 提交面优化](#m102--提交面优化cpu-提交链路softbuffergdi--macos-iosurface2026-12-05-立项) | P1 | 进行中（**T3 实现已落码**，mac + iOS 两侧；4 条判据需真机取证，Windows 开发机不可验） | 4 |
| [M101 · CPU / GPU 双链路性能瓶颈评估与优化路线](#m101--cpu--gpu-双链路性能瓶颈评估与优化路线p12026-12-04-立项待排期) | P1 | 进行中（**§3 CPU 五条 2026-12-08 已逐条结清并归档**，四条判据按实测改写、理由随附；C2′ / C3 / C6 已交付归档；GPU 侧 **G0 已于 2026-12-09 取证销项**（§5 末含据读数的 G1~G6 排期结论），取证暴露的 **C8 全量退化同日拍板结清 `[x]`**，G5 已部分交付随 M105 P0） | 6 |
| [M103 · 回测期暴露的框架与工装缺口](#m103--回测期暴露的框架与工装缺口p12026-12-05-自-m90-摘出) | P1 | 新立（自 M90 摘出的真实缺口） | 6 |
| [M104 · 流媒体接入（拉流渲染 / 摄像头推流）](#m104--流媒体接入拉流渲染--摄像头推流p22026-12-05-立项) | P2 | 进行中（**S1 已交付并归档**，余 S2–S7） | 6 |
| [M105 · 独立呈现面（视频 / 摄像头帧的流层旁路）](#m105--独立呈现面视频--摄像头帧的流层旁路p12026-12-06-立项并同日交付-p0) | P1 | 进行中（**P0 与同批的接帧降本已交付并归档**，余 A1–A4） | 4 |
| [对照 QML 盘点立项批次](#对照-qml-盘点立项批次m26m37--2026-11-10-登记m29-已部分开工) | P1–P3 | 批次登记，开工顺序待点名 | 0 |
| [M31 · 数据密集视图基座](#m31--数据密集视图基座p1进行中d1-d5-与对照页已交付判据-346-未闭合) | P1 | 进行中（判据 3·4·6 未闭合） | 2 |
| [M32 · 通用手势识别层](#m32--通用手势识别层p1待开工) | P1 | 待开工 | 7 |
| [M34 · 样式与视觉能力补齐](#m34--样式与视觉能力补齐p2待开工) | P2 | 待开工（T4 先过成本闸门） | 6 |
| [M35 · 文本能力补齐](#m35--文本能力补齐p2进行中p1p2p4-已交付p3-rtl-拆期) | P2 | 余 P3 RTL/bidi（阻塞拆期） | 2 |
| [M36 · 应用级能力补齐](#m36--应用级能力补齐p3进行中n1n2n4-已交付n3-阻塞待排期) | P3 | 余 N3 托盘与通知（零 C/FFI 前置） | 1 |
| [M40 · 常驻层按窗口实例化](#m40--常驻层按窗口实例化rail-per-windowp2待拍板) | P2 | 待拍板（W5 三条语义） | 6 |
| [M41 · 运行期态自述钩子](#m41--运行期态自述钩子整树重建不丢态p1已完成r1-已交付-2026-11-15余-r2r3-待迁评估) | P1 | 余 R2/R3 待迁评估 | 2 |
| [M43 · Dropdown 下拉菜单](#m43--dropdown-下拉菜单p2进行中) | P2 | 进行中 | 4 |
| [advice 驱动批次](#advice-驱动批次外部-ecg-mis-台账--m44m69进行中第二批已交付--真机走查已取证--31-衍生两缺口已修余编号补齐与业务侧回退收尾) | P2 | 余编号对账与业务侧回退收尾 | 1 |

**已完成基线**（桌面/Web/Android/iOS 管线、50+ 组件库、主题/绑定/快捷键/增量渲染、`app_main!` 统一入口、
触摸接通、文档站点、Chart 19 种、Html #1–#12/#14、wgpu 3D 两档）→
[RoadmapFinished · 已完成基线](RoadmapFinished.md#已完成基线2026-10)

**原则**：条目必须可验收（勾完即事实），不写无排期依据的空想项；新增条目须注明触发来源。

---

## M102 · 提交面优化（CPU 提交链路：softbuffer/GDI + macOS IOSurface，2026-12-05 立项）

> **方案与数据**：[CpuPerfReport.md](CpuPerfReport.md)（CPU 链路唯一性能文档，原七份分散报告已合入）。本里程碑路线：
> T1 Windows CPU softbuffer/GDI 提交、T3 macOS IOSurface 双缓冲。
> **GPU 直出链路（WgpuRender + GpuPresent）是独立链路，不在本里程碑范围，另行立项。**
> **前置门**：T0 口径分清必须先做——真机日志证实 example 默认 `3d` 拉起 `render-wgpu`，
> 此前的真机 A/B 跑的是 GPU 直出而非 CPU softbuffer，`render.incr` 的 `present=` 是 GPU 链路读数；
> 第 0 步是把 example 默认 `3d` 移出、在 CPU softbuffer 产物上重建基线并做提交段拆相。
>
> **CPU 链路基线与优化轮 1 已完成（2026-12-05，全部读数见 [CpuPerfReport.md](CpuPerfReport.md)）**：
> 判定门主导段是 `raster_copy`（光栅+swizzle，hover 全帧 14.5ms、sweep 增量 7.5ms）、GDI BitBlt 仅占 25~35%
> ⇒ **T1.2 DXGI 暂缓**；并行光栅真机全帧净损失（raster 9.6 vs 6.9ms、总 CPU 3.6×）⇒ **`HYGUI_PAR_RASTER`
> 待改自适应默认档**（尚未立项，随本里程碑或 M101·C1 一并处置，勿当作已定案）。

> **触发来源**：M101 · C6 落地后的遗留项——mac `MetalSurface` v1 仍是「常驻 `cpu_buf` + 整幅 `replaceRegion`」，submit ~25ms 地板（M19 `present.surface` 读数）只能靠它解决。C6 的 alpha 补齐已局部化（读数随 M101·C6 一并归档），但那只是提交前的整幅前处理；drawable 内容未定义，**真脏矩形上传必须自建驻留缓冲**，故单独立里程碑，不混入 CPU 链路批次。

**目标**：mac 提交段 `submit` 不再随窗口面积线性增长，2160×1440 copy/submit 段 3~12.6ms / ~25ms → **<1~3ms**。

**方案要点**（承接原 CpuPerfImplementation §7，内容已合入 [CpuPerfReport.md](CpuPerfReport.md)）：

> ✅ **2026-12-08 实现已落码**（要点 1/2/4 已按实现改写，与原设想的偏差就地注明）。通路两侧同构：
> mac `huiyu-gui-core/src/window/mac_surface.rs` + iOS `huiyu-gui-platform-ios/src/metal_surface.rs`。
> iOS 侧经 `cargo check --target aarch64-apple-ios` **类型校验通过**（objc2 全类型化调用），mac 侧逐行镜像
> （按用户决定**不装 darwin target**，故 mac 只落码不验证，正确性由 iOS target 背书 + `Compare-Object`
> 抽段逐行比对保证）。**下方四条判据一律保持 `[ ]`**：Windows 开发机只做实现、不验收。

1. 自建持久 `MTLTexture` 承载上一帧内容，**三缓冲**轮换（`RESIDENT_BACKINGS = 3`，与 `CAMetalLayer.drawableCount`
   默认深度同量级——Metal 的 hazard tracking **不覆盖 CPU 写**，份数少于在飞帧数就会在 GPU 仍读时被改写）；
   ⚠ **与原设想的两处偏差**：存储模式定 `MTLStorageModeShared`（`Private` 无 CPU 后备 ⇒ `replaceRegion` 直接非法；
   `Managed` 需 `didModifyRange`/`synchronizeResource` 而本路只写不读回），**未采纳 IOSurface 包装**
   （需新增 `objc2-io-surface` 依赖，在拿到真机读数前属未经检验的前提，留待真机验收后再评估）。
   Intel 机型上 `Shared` 落在未缓存系统内存，代价已就地记在 `mac_surface.rs` 注释。
2. Render 侧脏矩形列表 → `MTLRegion` 局部 `replaceRegion`，`nextDrawable` 后 blit 到 drawable
   （drawable 本身仍不做局部更新，且 **blit 必须整幅**——池化 drawable 内容未定义，局部搬会露出上一轮残帧）；
   脏区→上传矩形的折算规则由 graphics 侧 cfg-free 纯函数 [`upload_regions`](../../huiyu-gui-graphics/src/render.rs)
   决定（脏区**面积合计** > `UPLOAD_FULL_DAMAGE_PERMILLE`（600‰）或碎矩形超上限 ⇒ 退回整幅；最多 16 个矩形），
   常驻单测 11 条覆盖。
3. `presentsWithTransaction=false` 下局部上传的**撕裂 / 闪烁 / vsync 对齐**是真机验收核心，本 Windows 开发机**无法取证** ⇒ 全部验收项必须真机执行；
4. alpha 补齐沿用已落地的 `force_opaque_in_damage`（只补 damage 矩形），双缓冲后「上一帧内容驻留」使局部上传语义成立；
   该函数 2026-12-08 由 core **上移到 graphics**（mac 在 core、iOS 在 platform-ios，跨 crate 拿不到 `pub(crate)`），
   与 `upload_regions` 同域同处，常驻单测 2 条（含「与整幅扫描逐位等价」钉测）+ 1 条 `#[ignore]` 微基准。

> **回退旋钮**：`HYGUI_METAL_RESIDENT`（core 出口 `window::metal_resident_enabled()`，`TriKnob`，缺省**关**）——
> 缺省关的理由是 knob.rs 约定「改变像素或帧时语义的新路默认关」且本机无法取证。驻留通路任一环节失败
> （命令队列建不出 / 驻留纹理分配失败 / blit 编码失败）就地退回旧的「直写 drawable 整幅上传」并置 `synced = false`，
> 不丢帧、下次切回时自动整幅重传。每帧读一次档位（relaxed 原子 load）以支持**同进程 A/B** 来回切档。

**验收判据**（⚠ 2026-12-08：实现已落码，以下四条**全部依赖真机**，一律保持 `[ ]`；读数出口已就位）：
- [ ] `perf|present.surface` 的 `submit` 不随窗口面积线性增长（2160×1440 拖拽缩放 + 常态小脏帧各留读数）；
  插桩已按本次实现拆为六段 `buffer_mut / raster_copy / alpha_fixup / wait_drawable / upload / submit`，
  并附 `regions=` 与 `path=[resident|direct]` 标记，标签 `[mac-metal]` / `[ios-metal]`（`HYGUI_PERF=1`）；
- [ ] 真机目视：拖拽窗口 / 快速 hover / 浮层开合三场景无撕裂、无闪烁、无残影；
- [ ] 像素一致：与旧路径（`HYGUI_METAL_XACT=1` 旧同步模式）同交互序列截图对照；
- [ ] 回退：任何一档出问题一键回退常驻 `cpu_buf` 整幅上传（`HYGUI_METAL_RESIDENT=0`，已实现且为缺省档）。

**风险**：驻留纹理随窗口 resize 的重建抖动（现按 `tex_size` 变化即整池重建 + 置 `synced = false` 处理，未做平滑）；多窗口 / display 链接（ProMotion）帧调度；Metal API 误用导致的层内容校验崩溃。均需真机。改动实际落在 `mac_surface.rs` + `metal_surface.rs` 两份呈现面 + graphics 两个纯函数 + core 一个旋钮出口，**不动 core 渲染管线**（脏矩形透传复用 M101·C6 已有的 `take_present_damage`）。

---

## M101 · CPU / GPU 双链路性能瓶颈评估与优化路线（P1，2026-12-04 立项，待排期）

> **触发来源**：用户诉求（2026-12-04「通读代码，综合评定 CPU 目前的性能瓶颈、GPU 情况下的性能瓶颈、是否有优化空间、能大概提升多少，两个链路，最后分别给一个优化方案，放到 roadmap.md」）。
> **取证口径**：结论以**静态代码通读 + 仓内既有真机读数**为准；「预计提升」是按热点结构与既有 A/B 基线做的**区间估算**，不是本轮新实测。所有引用数字都带出处；开工第一件事是补齐插桩并跑 A/B（见 §6），**没有新读数不得把估算写成结论**。
> **当前状态（2026-12-09）**：CPU 侧 C0~C6 已于 2026-12-08 结清归档（见 §3）；GPU 侧 §5·**G0 已取证销项**
> （三合一压力页 `ui/ac/m101_gpu_probe` + 两轮真机读数，唯一出处 [CpuPerfReport.md](CpuPerfReport.md) §5.4），
> §5 末因此给出了**据读数的 G1~G6 排期建议**（待拍板）；另取证时暴露一条新的 core 侧缺口 **C8**（✅ 已于 2026-12-09
> 同日拍板 · 落码 · 真机 A/B 结清，见 §5 末该条）。
> **范围**：2D 桌面 / Web 主路径；3D（feature `3d`）只登记、不列入本轮优化目标。

### 0. 两条链路（本次评估对象）

| 链路 | 代码路径 | 终点 |
|---|---|---|
| **A · CPU 软栅格**（桌面默认；Web 可 `--features tiny-skia`） | DSL 解析 / `locate` 布局 → `WidgetFactory::render_tree_for_view_sync` 或 `WidgetRegistry::render_dirty_widgets` → `Shape` 缓冲进 `Layer` → `TinySkiaRender::rasterize_layers`（顺序 / `hy-par-raster` 行带并行）→ 持久 `pixmap` → `render_to_buffer` 写 RGBA→0RGB → softbuffer / macOS `MetalSurface` `cpu_buf` 上屏 | `huiyu-gui-core/src/app/app.rs:1422`（`render_dirty_window`） → `huiyu-gui-render-tiny-skia/src/render/tiny_skia_render.rs:1040/1266/3955` → `huiyu-gui-core/src/window/window.rs:162` |
| **B · GPU 直出**（Web 默认；桌面 `--features wgpu` opt-in） | 同一套树/脏件渲染 → `WgpuRender::draw_shape` 立即 lyon 剖分并入延迟流 → `render_pass` 上传 vbo/ibo/ubo、逐命令 draw → MSAA→resolve→合成进持久 framebuffer → `GpuPresent` 整幅 copy 到 swapchain | `huiyu-gui-render-wgpu/src/wgpu_render.rs:1990`（`draw_shape`）/ `:1334`（`render_pass`）→ `huiyu-gui-render-wgpu/src/gpu_present.rs:407`（`present`）+ 整幅 copy `:467` |

**上游共用**：`render_dirty_window` 是全量/增量、overlay、常驻层（rail）、通知五路的分流点；两条链路共用同一份「要不要重画、重画哪些件」的决策。**该决策比后端像素成本更全局**，故 §1 与 §3 单列，不归到任何一条后端。

### 1. 已有基础（避免重复造轮子 / 重复立项）

- 插桩：`huiyu-gui-core/src/common/perf.rs` 的 `HYGUI_PERF` 门控；`perf|render.full` / `render.incr`（`app.rs:1570` / `:1746`，
  **2026-12-09 随 C8 同批在两条的 extra 里追加 `ovl=<浮层条目数>`**）、**四条 overlay 腿另补 `perf|render.ovl_removed`
  （带 `path=restore|refull`）/ `render.ovl_add` / `render.ovl_only`（`base_redraw=false`）/ `render.ovl_base`
  （`base_redraw=true`）**（关掉 §5.4 登记的可观测性缺口①；配套新出口 `WidgetRegistry::overlay_count()`）、`perf|present.surface` (`window.rs:197` 的 `present` / 节点名 `:261`，含 `buffer_mut/raster_copy/submit/raster/swizzle` 四段)、RasterProfile 的 `raster cost …` / `slow shapes:` (`tiny_skia_render.rs:4121`)。**wgpu 与 vello-cpu 两个 crate 内零 `perf::` 调用**（本轮 grep 确认，但**该口径偏严**，见 §4 G1 的 2026-12-06 更正）——`GpuPresent::present` 早在 M105 之前就有 `flush/acquire/copy/submit/present_api` 分相（`gpu_present.rs:502/551/681`），只是走 crate 内局部的 `perf_enabled()`（`:58`，本批起再导出自 `gpu_perf`）而非 core 的 `perf::` 出口，所以 grep 匹配不到；**`wgpu_render.rs`（绘制 / 上传 / pass 编排）此前确实零分相**，GPU 链路主体只有总时长 ⇒ **该缺口已于 2026-12-08 随 §5·G0 落码补齐**（新增节点 `gpu.raster` / `gpu.copy`，见 `huiyu-gui-render-wgpu/src/gpu_perf.rs`；**真机分相读数已于 2026-12-09 取到**，见该报告 §5.4）。**vello-cpu 仍零分相**（不在 G0 原句的四个打点位内，登记在 §5·G0 落码说明）。
- 已交付且不应回退：整窗渐变 1024 级 LUT 直填（`tiny_skia_render.rs:3230`）、clip mask 三槽 LRU + 跨带共享注册表（`:240/285`）、文本位图/宽度双缓存 + 行带两趟法（`:95/103/2692`）、滚动 `blit_scroll` 原地 memmove（`:3859`）、脏区并集 60% 判整幅（`:3977`）、行带并行与页面适配（`huiyu-gui-graphics/src/render.rs:650` 起的 `PAR_RASTER_*` 常量与 `:768` 的 `target_bands`）、macOS `MetalSurface` 常驻 `cpu_buf`（`huiyu-gui-core/src/window/mac_surface.rs:161`）、wgpu 持久 vbo/ibo/ubo 与字形 atlas（`wgpu_render.rs:293` 的 `PersistentBuffer` / `:194` 的 `Atlas`）。
- 虚拟化已解决「数据量进循环上界」：万行 List 深滚 `walked=6~7/10000`、5 050 叶 Tree `walked=8`、2 000 项 GridView `walked=4`，`perf|render.incr` 与 100 行参照档同量级（p50 1.54~1.73ms，p95 最高 5.47ms 为首屏建件长尾）——出处 [RoadmapFinished · M90 桌面腿第八批](RoadmapFinished.md#m90--真机测评桌面腿第八批销项m93-对照页与-m92h51-现场2026-11-21)。**本轮不以「行数多」为瓶颈，也不得把 `render.incr` 当帧率。**

### 2. CPU 链路：瓶颈评定

| # | 瓶颈 | 代码证据 | 影响与量级（引用 / 静态推定） |
|---|---|---|---|
| C1 | **行带并行把整页图元在每条带重画一遍**：各带对 `lr` 全量 `draw_one`，只靠目标 pixmap 高度裁掉像素，路径构建 / 渐变 shader / 文本 blit 的 CPU 工作仍 ×带数 | `huiyu-gui-render-tiny-skia/src/render/tiny_skia_render.rs:1336-1346`；对照 `huiyu-gui-render-vello-cpu/src/render/vello_cpu_render.rs:182/556` 已按行区间过滤 | 历史 4 带并行对首帧 `raster` 仅 −16%（30.5→25.7ms，[M19](RoadmapFinished.md#m19--macos-高分屏渲染性能p1已交付部分) T3⑥）；几何密集页收益被重复工作吃掉 |
| C2 | **全量帧触发面宽**：`needs_full_render` / `!frame_reusable` / overlay 增、删、hover / rail 脏 / 通知，任一命中即整树重渲或整幅背景快照 | `app.rs:1502/1510/1584/1632/1663/1681`（早退门 + 五个 `else if` 分流点）；`widget_factory.rs:5080/9137` | 整树递归 + 全窗渐变 + 全量 swizzle 一起付；Retina 2160×1440 稳态 `present` 17~25ms（M19 T3④ 后），首帧中位 33.3ms |
| C3 | **脏粒度是「整个控件」**：`render_dirty_widgets` 只按 widget id 调 `widget.render`，Table/Code/Tree 一动即整件重画 | `widget_trait.rs:4688-4708` | 小脏帧 p50 1.5~1.8ms 已不错，但 `list_big_top` p95 5.47ms 首屏长尾（M90 第八批），大控件局部更新无路可走 |
| C4 | **文本缓存按整段内容做 key**：动态文本（时间、计数、输入中文字）每帧 miss，重付 shaping + swash + 超采样盒式降采样；缓存无容量闸，仅 `resize` 清 | `tiny_skia_render.rs:2496-2548/2555-2679` | 首帧 62 个文本图元 shaping 桶 14.9~22.2ms（M19 T0/T3⑤）；静态文本预热后 2.5~3.6ms ⇒ 动态文本每帧都在付首帧价 |
| C5 | **边缘裁剪仍走 tiny-skia mask blitter**：完整落在 clip 内已免遮罩，被视口切到的图元仍要逐像素「读 u8 遮罩 + 混合」≈10ns/px | `tiny_skia_render.rs:2010-2175/3001-3230`；量级见 [M19](RoadmapFinished.md#m19--macos-高分屏渲染性能p1已交付部分) T3④ 根因 | 卡片/表格被视口切边密集时，慢图元重新上榜 |
| C6 | **提交面受内存带宽限制**：pixmap→0RGB 整幅 swizzle 12.4MB/帧，微基准 2.96ms 已到 8.4GB/s；in-app 9ms 主体是 softbuffer 每帧新分配冷页；mac `MetalSurface` 已省 CGImage，但仍整幅 `replaceRegion` | `tiny_skia_render.rs:4017-4032`；`window.rs:180-211`；`mac_surface.rs:14/26/232` | 全量提交时 copy 3~12.6ms（M19 T0），`render_scale<1` 还要逐行上采样 swizzle |
| C7 | **上游锁与整树重建**：`render_dirty_window` 多次按 window→registry 锁序取锁，rail 单独探测每个 registry，整树帧重置 Canvas damage / badge 表 | `app.rs:1445-1497/1522-1550`；`widget_factory.rs:5087-5099` | 常驻帧里锁等待被单列计量（`perf|render.incr` 的 `lock_wait=`），控件多时全帧标记放大；非像素瓶颈但会顶住交互 |

**综合结论（CPU）**：瓶颈已经从「早期少数巨兽图元」（渐变、遮罩，已各降 10×/2×）转移到 **「全量帧触发 + 行带重复工作 + 动态文本 miss + 提交带宽」** 四个结构性成本；虚拟化让「数据量」不再是瓶颈，`render.incr` p50 已压到毫秒级。

### 3. CPU 链路：优化方案（目标：全量帧变脏区帧、每带只画带内图元）

> 预期均指**同页 A/B 的 p50 / p95 变化**，区间为估算（不确定度约 ±50%），以 §6 的新读数为准；先做 C0 插桩，再按 C1→C2→C4/C5→C3→C6 顺序推进。
>
> **性能读数的唯一出处是 [CpuPerfReport.md](CpuPerfReport.md)**（原六份性能文档已合入并删除）：优化项目清单
> 与全量旋钮表 §1、真机对比与提交段拆相 §2.1–§2.3、**交付轮 + 2026-12-05 复测轮的同页 A/B 全表** §2.4.1、
> 逐字节比对 §2.4.2、行带并行精度全貌 §2.4.3、工装保留清单与重建路径 §2.4.4、标定收口与剩余杠杆 §3 起。
> ⚠ **本文件不重复登记实测读数**（各条的「预期」是立项预测，不在此列）：此处原有一段「速览」把两轮读数
> 合并成 −86.9% / −16.1% / −17.6% 这类
> **无轮次标注**的单点值，与报告两档读数均不符 ⇒ 2026-12-06 整理时删除；百分比区间**只在各条条目内登记一次**，
> 且**读数存在不等于该条已销项**——本文件按 `[ ]` 登记的是
> 「**判据全项闭合**」而非「做过一次实验」。取证工装 `ab_m101_bench` / `diag_par_diff`（`#[ignore]`）
> 已随 2026-12-05 批次删除，常跑门禁不受影响（重建路径见该报告 §2.4.4）。
> **C2′ / C3 / C6 三条已交付并整条归档**
> → [RoadmapFinished · 已关闭项的外移归档（2026-12-05 清理批次）· 附 M101 §3 三条](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-12-05-清理批次)。

> **2026-12-08 结清批次**：本节原五条 **C0 / C1 / C2 / C4 / C5 已逐条结清为 `[x]`**，依维护规则第 1 条
> 正文自原章就地删除、备档于 →
> [RoadmapFinished · Roadmap.md 已结清项的外移归档（2026-12-08 M101 CPU 侧结清批次）](RoadmapFinished.md#roadmapmd-已结清项的外移归档2026-12-08-m101-cpu-侧结清批次)。
> ⚠ **结清 ≠ 「判据原样达标」**：本轮**未取得任何新读数**（引用数字全部出自
> [CpuPerfReport.md](CpuPerfReport.md) §2.4.1–§2.4.2），结清时对**四条判据做了如实改写**，逐条理由登记在归档章：
> ① C1 的 `band_drawn/total < 0.5` 实测 **0.518 ⇒ 未达**，且真实页定档 = **保持关**（D3：开它连带带并行 → 整带脏区 → 净负）；
> ② C2 的「静态底 / 背景缓存层」那半**已排除不做**（该报告 §4「有意未立项」），在册只剩 damage-split 半条（默认关）；
> ③ C4 的「连续 60 帧 `text miss` = 0」只在 700 段夹具的 4 轮 × 40 帧窗内成立，且 off/on 两档 `text hit` 同为 1.00
> ⇒ **该读数不能归因给容量闸**（容量闸的价值只有「阻断整表清空」）；
> ④ C5 的「clip mask 访问计数下降」按现行插桩**读不出来**——`clip_mask_stats()` 是自进程累计、每 600 次访问才一条
> `DEBUG`，不逐帧归零；实际用的是 `blit_hoist`（0→148），而该字段**不进任何日志行**、只在已删除的微基准工装里读。
> ⇒ ④ 派生一条**在册缺口**（登记在归档章末，性质同 [M103](#m103--回测期暴露的框架与工装缺口p12026-12-05-自-m90-摘出)）：
> burden 的 `shape_hit` / `blit_hoist` / `swizzle_px` / `damage_*` / `text_evict` 未汇入 `HYGUI_PERF` 单行，真机侧不可复采。

**CPU 链路合计预期**：几何/文本密集全量帧 **1.5~2.5×**（更大改动需 C1+C2+C4 全部落地）；常态小脏帧 **1.2~1.8×**；首屏长尾可压到 3ms 档。**不承诺 60fps 结论**：`perf|render.incr` 不是帧间隔（M90 口径限制继续生效）。

⚠ **该合计是立项预测、未兑现**（2026-12-08 结清时确认）：C1 与 C2 定档为**关**、C2 的静态底半条不做
⇒ 光栅侧从未以「全量帧变脏区帧」的形态进过默认档。端到端实际收益由 C2′ / C3（`[x]`，见上指针）+
M102·T1.1.3（进程总 CPU −94%）+ 轮 2 的 D2（sweep −84%）承担，读数见
[CpuPerfReport.md](CpuPerfReport.md) §2.2 / §5.1；**不得引用本句作为已达成的性能结论**。

### 4. GPU 链路：瓶颈评定

| # | 瓶颈 | 代码证据 | 影响与量级 |
|---|---|---|---|
| G1 | **零分相插桩**：wgpu / vello-cpu crate 内没有任何 `perf::` 调用，只有 core 层 `render.incr` 总数<br>⚠ **2026-12-06 更正**：本行的 grep 口径**偏严**。`GpuPresent::present` 的 `flush/acquire/copy/submit/present_api` 分相**在本批（M105 P0）之前就已存在**（`git show HEAD:` 证实），只是走 crate 内局部的 `perf_enabled()` / `perf_now()` / `perf_us()`（`gpu_present.rs:58`），不经过 core 的 `perf::` 出口 ⇒ 用 `grep perf::` 判定「零分相」会**漏检**。M105 P0 只在该行追加了 `,layers=` 与 `damage=skip+stream` 标记，**没有新建插桩**<br>✅ **2026-12-08 已消（随 §5·G0 落码）**：`wgpu_render.rs` 现有 `gpu.raster` / `gpu.copy` 两条分相行（累加器与格式见 `gpu_perf.rs`），**vello-cpu 仍零分相** | `huiyu-gui-render-wgpu/src/*.rs` 与 `huiyu-gui-render-vello-cpu/src/*.rs` grep **`perf::` 字面**无命中（`gpu_present.rs` 的 present 段除外） | 更正后口径：**present 段（`gpu_present.rs`）与 raster/copy 段（`wgpu_render.rs`，G0）均已可分相**，缺的是**同口径的真机读数**（~~G0 只落码未取证 ⇒ G1~G6 仍不得排期~~ ⇒ **已于 2026-12-09 取证，门禁解除**，读数见 [CpuPerfReport.md](CpuPerfReport.md) §5.4 与本节 §5 末「排期结论」）；vello-cpu **仍零分相**，不在 M101 的 GPU 主链路评估内 |
| G2 | **一图元一 draw call、一字形一 draw call**：`DrawCmd`/`TextCmd`/`ImageCmd` 逐条 `set_pipeline`+`set_vertex_buffer`+`set_index_buffer`+`set_scissor_rect`+`set_bind_group`+`draw_indexed`；`DrawUniform` 224B 逐图元占一个动态 offset 槽 | 三类命令结构体 `wgpu_render.rs:64-94`；三路逐条派发 `:1490-1535`；`DrawUniform` `pipeline.rs:19-35` + `uniform_stride` `wgpu_render.rs:1977`（ubo 上传臂 `:1423`） | 典型页 173 图元（M19 行带日志）+ 数百字形 ⇒ 每 flush 数百至上千 draw；overlay 路径一帧多次 flush（`app.rs:1546/1656/1697`）⇒ 翻倍。**瓶颈在 CPU 提交，不在像素着色**。**G0 起该行的分母可直接读**：`gpu.raster` 的 `draws/draws_shape/draws_image/draws_text/us_per_draw` |
| G3 | **每段文字每帧重做 shaping**：`draw_text` 每次 `Buffer::new` + `set_text(Shaping::Advanced)` + `shape_until_scroll`；只有 `text_width_cache` 与 `glyph_cache`，没有 layout 缓存 | `draw_text` `wgpu_render.rs:1746-188x`（`Buffer::new` `:1764` / `shape_until_scroll` `:1781`）；测宽路 `measure_text_width` `:1697-173x`（`:1707` / `:1726`） | CPU 侧重复付 cosmic-text shaping；静态文本滚动时尤其不值；文本预热的收益只落在 atlas，不落在布局。**G0 起 `shape_calls` / `glyph_new` / `atlas_upload_bytes` 可直接读** |
| G4 | **每 flush 一组全屏 MSAA×4 → resolve → 全屏合成 pass**：`SAMPLE_COUNT=4`；msaa 每趟 Clear，合成整幅 quad 写 framebuffer；叠加 overlay 时多组 | `pipeline.rs:13`（`SAMPLE_COUNT`，被 `:148` 的 `multisample.count` 与 `wgpu_render.rs:705` 消费）；msaa 清底 `wgpu_render.rs:1369`、合成全幅 quad `:1544-1561` | 显存与带宽约 4× 单采样；全屏 quad 至少 1 次/flush；纯文本/图片页用不上几何 AA 也照付。**G0 起 `pass_count` / `msaa` / `cs` 可直接读** |
| G5 | **overlay 背景快照与滚动 blit 都是整幅纹理 copy**：`save_background` / `restore_background` 全尺寸 copy 且 restore 置 `full_damage`；滚动还需 `scratch_texture` 两趟 copy | `save_background` `wgpu_render.rs:2547-2595`；`restore_background` `:2596-2650`；`blit_scroll` `:2384` | hover / 下拉 / 模态开关帧付 2~3 次全幅纹理拷贝 + 全量提交；2160×1440 单幅约 12MB。**G0 起这三处各出一条 `perf\|gpu.copy\|<us>\|kind=save_bg\|restore_bg\|scroll_blit`（含 `bytes=`）**，是 G4 改造的直接对照面 |
| G6 | **瞬态图像逐帧建纹理**：视频帧等非缓存图像每帧 CPU 预乘（逐像素整数除法）+ `create_texture` + `create_view` + `create_bind_group` + `write_texture`<br>⚠ **2026-12-06 起本行前半已缓解**：逐帧 `create_texture` 被纹理复用池消掉（**G5 部分交付**），剩「CPU 预乘」仍在 | 上传三段 `wgpu_render.rs:1098-1105`（`acquire_texture`）/ `:1112-1143`（`create_image_texture`，`tex_created` 臂 `:1141`）/ `:1158-1229`（`write_image_pixels`，预乘臂 `:1200-1226`、`tex_upload_bytes` 臂 `:1171`）；`queue_image` `:1295-1329`；复用池 `:1237-1263` | Web 上每帧新建 `GPUBuffer`/纹理对象，是 GC / 驱动抖动源；视频密集页 CPU 与显存分配双高（分配那半已归零）。**G0 起 `tex_created` / `tex_upload_bytes` / `upload_bytes` 可直接读** |
| G7 | **呈现面整幅 copy 是设计约束，不是 bug**：`GpuPresent` 把持久 framebuffer 整幅 `copy_texture_to_texture` 到 swapchain，因为 acquire 的 backbuffer 内容未定义，局部搬会造成 hover 黑屏 | `gpu_present.rs:459-487`（`copy_texture_to_texture` 在 `:467`） | 每帧一次全幅纹理 copy；**不要**按 CPU 脏区口径直接改成局部 copy（会引入黑屏回归）。⚠ 但**流层**（M105 P0）已在有层时把这条整幅 copy 换成单 pass 合成，见 `composite_2d` `:295` |
| G8 | **已验证的巨大基础优势**：同机同页 2160×1440@2.0，软路径首帧 present 107 993µs vs wgpu 5 帧 1 724~9 012µs（中位 ≈4.8ms，12~63×） | [RoadmapFinished · M19 N1](RoadmapFinished.md#m19--macos-高分屏渲染性能p1已交付部分) | GPU 链路**剩余**空间是命令/文本/ pass 编排，不是「换 GPU 光栅」；桌面默认仍 tiny-skia 是用户定案，本轮不改 |

> ℹ **本表行号口径**：§0 / §1 / §2 / §4 里的 `app.rs` / `wgpu_render.rs` / `gpu_present.rs` / `pipeline.rs` 行号
> 已按 **2026-12-06**（M104·S1 + M105·P0 之后）逐项实测复核，**只登记现行号**——需要改前旧值走 `git log -p`。
> ⇒ **2026-12-08 再复核一次**：本批 G0 落码使 `wgpu_render.rs` +126 行（3930→4056）、`gpu_present.rs` −29 行
> （函数体内插桩 helper 移入 `gpu_perf.rs`），§0 / §1 / §4 的登记号已按新行号逐项改齐。
> 图像上传链路的行号锚点见本文件 §5 G5（原附表所在的仓根流媒体建议文档已于 2026-12-08 删除），流层交付件的行号索引见
> [RoadmapFinished · M105](RoadmapFinished.md#m105--独立呈现面流层p0-已交付部分2026-12-06-交付)。
> ⚠ **2026-12-08（M104 批次 0）追加一处不实**：上句说「§0 / §1 / §4 已逐项改齐」，但本次随 M104 复核时实测
> `app.rs` 仍有偏差 —— **`render_dirty_window` 现行为 `:1450-1809`**（§0 链路 A 登记的是 `:1422`）、
> **core 渲染门与两级门判定在 `:1504 / :1530`**（§2 C2 登记的是 `:1502`）。偏差量级 2~28 行，成因同上（该章
> 复核时点在 M102 mac/iOS 批之前）。§2 / §4 表内其余 `app.rs:` 行号**尚未逐条重测** ⇒ 引用前先用
> `Select-String` 复验；本次已确认无误的是 `wgpu_render.rs` 全段与 `gpu_present.rs`。

**综合结论（GPU）**：GPU 直出已经把高 DPI 下 108ms 的首帧压到中位 4.8ms；当前瓶颈转移到 **CPU 侧 shaping + 逐图元/逐字形 draw call + 每 flush 的 MSAA/合成 pass + overlay 全幅纹理 copy**。物理 GPU 光栅本身没有明显结构性浪费。

### 5. GPU 链路：优化方案（目标：把 O(图元+字形) 的提交压成 O(状态切换)）

> 预期同样为静态估算；~~G0 未出读数前 G1~G6 一律不排期~~ —— **该门禁已于 2026-12-09 解除**（G0 已取真机读数，
> 见 [CpuPerfReport.md](CpuPerfReport.md) §5.4）。原顺序 G0 → G1/G2 → G3/G4 → G5 → G6 **已按读数重排**，
> 依据是下面各条的「**G0 读数注**」与 §5 末的「**排期结论**」；未带读数注的百分比仍是静态估算，不得当结论引用（§6 第 3 条）。

- [x] **G0 · 先补 GPU 分相插桩（P0，前置）**：在 `render_pass` / `draw_text` / `queue_image` / `GpuPresent::present` 内按 `perf::enabled()` 门控打点，至少输出 `draws=`、`glyph_new=`、`upload_bytes=`、`pass_count=`、`msaa=`、`encode_us`/`submit_us`；沿用 `perf|<节点>|<耗时us>|<附加指标>` 格式，Web(wasm32) 恒关。验收：同一页能看到一次 hover 帧的完整分相，能算出每个字形/图元摊到多少微秒。
  **2026-12-08 落码，2026-12-09 取证销项**（原保持 `[ ]` 的理由就是「缺读数」，现已补齐 ⇒ 按 §6 第 3 条可销）。
  落地明细 —— 新文件 [`gpu_perf.rs`](../../huiyu-gui-render-wgpu/src/gpu_perf.rs)（399 行，含 **8 条无 GPU 常驻单测**）
  + `wgpu_render.rs`（+134 行打点）+ `gpu_present.rs`（`perf_enabled/perf_now/perf_us` 改由 `gpu_perf` 再导出，`:58`）：
  ① 节点 `perf|gpu.raster|<encode+submit us>|<17 字段>`（`wgpu_render.rs:1572-1579`，一次 `render_pass` 批次一行）：
  `encode_us / submit_us / us_per_draw / draws / draws_shape / draws_image / draws_text / glyph_new / shape_calls /
  upload_bytes / tex_upload_bytes / atlas_upload_bytes / tex_created / pass_count / msaa / cs / win`；
  ② 节点 `perf|gpu.copy|<us>|kind=…`（`:2462` `scroll_blit`、`:2585` `save_bg`、`:2629` `restore_bg`，均带 `bytes=`）；
  ③ 原句四点位覆盖情况：`render_pass` `:1334`（`add_draws` `:1387`、七处 `add_upload` `:1408/1415/1422/1455/1462/1473/1480`）/
  `draw_text` `:1746`（`shape_calls` `:1762`、`glyph_new`+`atlas_upload_bytes` `:1878-1879`）+ 测宽路 `:1697`（`shape_calls` `:1707`）/
  图像上传 `create_image_texture` `:1112`（`tex_created` `:1141`）·`write_image_pixels` `:1158`（`tex_upload_bytes` `:1171`）
  三点本批补齐，
  `GpuPresent::present` 那半**早在 2026-12-05 `7980de3` 已交付**（`:502/551/681` 的 `flush/acquire/copy/submit/present_api`）。
  ⚠ **命名冲突（务必分清）**：[CpuOptReviewList.md](CpuOptReviewList.md) §二′ 把 `7980de3` 那次 present 拆相称作「G0」、
  把 composite scissor 称作「G1」——与本节 **G0/G1 同名不同物**（本节 G1 = 按状态合批 draw call）。
  **三条口径限制（登记在 `gpu_perf.rs` 模块头，取数前先读）**：
  (a) `encode_us`/`submit_us` 都是 **CPU 侧墙钟**，wgpu 提交异步、无栅栏 ⇒ **答不了「GPU 跑了多久」**，
  要那条须另引 `on_submitted_work_done` 或厂商层计时，不在 G0 范围；
  (b) 行是**批次边界不是帧边界**——一次 `render_pass` = 恒 2 pass + 1 submit，overlay 帧多 flush 就出多行（多窗口靠 `win=` 分辨）；
  (c) 累加器 `take()`/`reset()` **无条件归零**（门关也归零），字段恒表「本批」，不会给出跨批累积的误导值。
  两套附加指标命名并存是**有意**的：`present.surface` 把单位写进值（`flush=120us`），新节点键名带 `_us`、值纯整数
  （便于脚本 `split(',')+split('=')` 后直接做除法），采样脚本按节点名分支。
  取数命令：`HYGUI_PERF=1 cargo run -p huiyu-gui-example --features wgpu`（⚠ `cargo test` 进程内 `tracing::info!` 无
  subscriber ⇒ 不得靠单测自出行取证）。**vello-cpu 不在原句四点位内、仍零插桩**，登记为本批已知边界。
  **✅ 2026-12-09 真机读数已取证**（完整表与六条结论见 [CpuPerfReport.md](CpuPerfReport.md) **§5.4**）——
  为本条验收新建的三合一压力页（即 §6 第 1 条欠的那页夹具）：`huiyu-gui-example/assets/ui/ac/m101_gpu_probe.ui`
  + `src/view/m101_gpu_probe.rs`（纯夹具、零渲染码改动，五段各 40 tick，常驻单测 6 条），
  环境 Intel(R) UHD Graphics / Vulkan / 1080×720 / **scale 1.00**（⚠ 与既有基线 scale 2.00 **不同口径**，
  绝对值不得与 §5.3 的 G 轮表比大小）· release + `--features wgpu` · `HYGUI_PERF=1` ·
  `--hy-start-view=ui/ac/m101_gpu_probe`；采得 `gpu.raster` 157 行 / `gpu.copy` 40 行。
  验收逐项对照：同一页能看到一次帧的完整分相 ✅；能算出每字形/图元摊多少微秒 ✅（`us_per_draw` p50≈1，
  动态文本一帧 341 次逐字形 draw）；四点位中 `render_pass`/`draw_text`/图像上传均实读 ✅，
  `GpuPresent::present` 早于 `7980de3` ✅；Web 恒关与归零纪律由 8 条常驻单测守住 ✅。
  ⚠ **取证过程中读到两个新的可观测性缺口（不属本条验收范围，仅登记）**：
  ① overlay 单独开合走的 `app.rs` 分支**没有包 `perf|render.*` 计时**（只有全量支与增量支有），
  `overlay_toggle` 段 40 tick 打出 `render.full=0 / render.incr=0`、`gpu.raster` 仅 10 批 ⇒ 这一段的 core 侧耗时目前测不到；
  ② `stream_layer_capacity()` 在**建件时刻恒为 0**（呈现面在 `on_create` 之后才建：实测 03:22:11.351 vs wgpu instance
  03:22:11.431），**不能**用作「是不是 wgpu」的判据，硬判据只有日志里的 `mode=wgpu-2d`。
  ⚠ **夹具纪律（两轮真机差之来源，写进页头注释并由单测钉住）**：视频腿必须**每 tick 交一个新建 `Arc<Vec<u8>>`**。
  第一轮写成「页面自持 3 块缓冲轮转」，40 帧只换来 `tex_created=3`、`tex_upload=1 658 880` = **3×552 960**：
  `ImageKey`（`:118`）第一位是 **`Arc` 指针**、命中还要求 `src.strong_count() > 0`（M104·S1 防陈旧机制），
  页面强持有那三个 `Arc` ⇒ 渲染侧判「同一张还活着的图」⇒ **整帧跳过上传**。改每 tick 新建后得 `22 118 400` = **40×552 960**。
  折算除数由 `tex_upload_accounts_for_row_padding` 钉住（`bpr=(480×4)` 补齐 256 = 2048，`2048×270 = 552 960`）。
- [ ] **G1 · 按状态合批 draw call（P0，最大单点）**：连续同管线 + 同 uniform 值的 `Shape` 合并为一个 draw（动态 offset 槽复用）；`TextCmd` 按相同 scissor 的连续段合并（顶点已在同一 `text_vertices`，只需把多字形索引拼进同一 `first_index..index_count`）；同 `ImageEntry` 的图像合并。保留流内顺序以守 z-order。预期：draw 数从 O(图元+字形) 降到 O(状态切换数)，文本密集页 CPU 提交 **−40~70%**、帧时 **1.5~2.5×**；简单页 10~25%。验收：G0 的 `draws` 在固定夹具页下降 ≥ 5×，截图与基线逐像素一致。
  **G0 读数注（2026-12-09，`dyn_text` 段）**：分母已量化——每批 `draws` p50=**356**，其中 `draws_text`=13648/40 = **每帧 341 次逐字形 draw（占 96%）**，
  `draws_shape` 仅 600/40 = 15/帧；`us_per_draw` p50≈**1** ⇒ 单价已近地板，收益只可能来自「把 341 次拼成几次」而非「让单次更便宜」。
  本条**有明确分母、可验收（`draws` 直接可读）⇒ 建议排期**，但开工前须先处置下面「G0 取证暴露的新缺口」那条全量退化（否则帧时类指标会被它噪声掉）。
  ✅ **2026-12-09 该前置障碍已清**（C8 结清）：同页同档下 `dyn_text` 段的 `draws_text` 从 **341/帧降到 27/帧**（只剩真脏
  的那一个 Label）⇒ 本条的分母从此**不再含静态文本的重画**，合批收益的归因干净了；但**验收基线需重跑**（原登记的
  356 / 341 是 C8 修复前的形态，不可直接当改前基线引用）。
- [ ] **G2 · 文本布局缓存（P0）**：新增 `(content,family,size,weight,style,sf,max_width)` → glyph jobs 的缓存，命中直接跳到 `ensure_glyph` / 顶点生成；与既有 `glyph_cache`（atlas 落位）+ `text_width_cache` 形成三级缓存。预期：静态文本 shaping CPU **−80~95%**，文本密集页整帧 **20~40%**。验收：连续 60 帧 `Buffer::new` 调用次数为 0 或仅新文本首次出现时有。
  **G0 读数注（2026-12-09）**：本条的验收对象就是 `shape_calls`（两处 `Buffer::new` 都已插桩：`draw_text:1762` 与测宽路 `:1707`）——
  `dyn_text` 段 40 tick 得 `shape_calls`=**548** ≈ **13.7 次/帧**，而页面上只有 3 个静态 + 1 个动态 Label；同时 `glyph_new`=**28**、
  `atlas_upload_bytes`=**75 008B** ⇒ **atlas 重光栅与扩容早非瓶颈**，真正的重复工作全在 shaping。
  ⇒ **判据口径修订**：验收只看 `shape_calls` 下降（目标：静态 Label 那 3 个每帧归 0），不要再用 `atlas_upload_bytes` 当进度指标。
  本条**可验收、且量级被读数证实（一帧 13.7 次不必要 shaping）⇒ 建议与 G1 同批排期**。
- [ ] **G3 · pass 与 MSAA 策略化（P1）**：同一帧基础层/overlay 尽量合并为一次 `render_pass`；`SAMPLE_COUNT` 做成策略——几何密集页 4×、文本/图片主导页 1×（必要时配合线宽/分辨率为观感补偿）；合成 pass 用 scissor 限定到本帧脏区。预期：带宽 **−30~60%**、GPU 时间 **10~25%**。验收：`pass_count` 在 overlay 帧不再翻倍；`WGPU_BACKEND=vulkan|gl|dx12` 三端截图通过（`3d` 矩阵基线不得回退，现行计数见 §6 第 2 条）。
  **G0 读数注（2026-12-09）**：五段全部 `pass_count=2` / `msaa=4` 恒定——但这是**夹具太简单不是优化到位**：压力页只挂
  **一个** overlay，未触发「叠加 overlay 多组 pass」那个形态 ⇒ 本条验收句「overlay 帧 `pass_count` 不再翻倍」**在本夹具上拿不到
  基线**（属判据缺口，不得当作已证实）。能读到的是第三子项：`cs=1`（composite scissor 真收窄）在 157 批里只出 **40 次、
  全部在 `video_frame` 段**，文本腿一开 `cs` 恒 0 ⇒ **收窄子项的收益窗口被下面那条全量退化封死**。本条**其余部分不得销项，排期靠后**。
  ⚠ **2026-12-09（C8 同批复采）校正上句后半**：全量退化已清，但 `dyn_text` 段改走 `render.incr` 后 `cs` **仍为 0**
  （两档实测均然）⇒ 「先解全量退化，收窄才有可挖的帧」只成立了一半，**`cs` 收窄另有一道未查的门**（不在 overlay /
  全量标记上）⇒ 本条收窄子项**依旧未解锁**，不得据 C8 结清而声称已打开。
- [ ] **G4 · overlay 背景快照局部化（P1）**：把 `backup_texture` 从全幅改为按 overlay bounds 的多槽局部快照；`restore_background` 只 copy 对应矩形，`full_damage` 改局部 damage；同时处理多 overlay / rail 覆盖的重叠口径。预期：overlay hover / 下拉开关帧 **−30~60%**。验收：同页 `upload/copy 字节数` 与 `full_damage` 次数下降，且无「收起后旧面板残影」回归（app.rs:1632-1638 那类历史 bug 的单测保留）。
  **G0 读数注（2026-12-09，本轮最贵的 GPU 侧条目）**：开一个 **300×200** 浮层 ⇒ 每帧一次 `save_bg` **31 104 000B**
  （= 1080×720×4 全幅，**与浮层面积无关**）；关浮层再付一次 `restore_bg` 同量 + `full_damage=1`；`all_three` 压力档下
  浮层存在期**每帧重复 save**（20 次 / 40 tick，62 208 000B）。而整段光栅批的 `total_us` p50 只有 463µs ⇒
  **快照字节与帧时的不成比例已被实测证实，本条收益面最明确⇒ 建议首位排期**（验收指标现成：`gpu.copy` 的 `bytes=` 与次数）。
  ⚠ 一个需先搞清的实测现象：`all_three` 段 `restore_bg`=**0** 而 `save_bg`=20——`app.rs` 的全量分支
  （`needs_full_render || !frame_reusable`）排在 overlay 移除分支**之前** ⇒ 文本腿每帧置 full 后，关浮层那一帧根本不走
  `restore_background`（改由全量重绘兼带擦残影）。这不是 bug，但说明 **G4 与下面那条全量退化强耦合**，两者一起动才能正确归因。
  ✅ **2026-12-09（C8 结清后复采）该强耦合已解开**：`=1` 档 `all_three` 段 `gpu.copy` **20 → 39 批**、`render.ovl_removed`
  带 `path=restore` 出现 ×9 ⇒ 关浮层帧重新走回 overlay 腿；**本条 G4 的测量面从此才是真的在量 overlay 腿**（旧读数
  混在全量重绘里）⇒ G4 可开工且归因干净，但注意基线需用 C8 后的新读数重跑。
- [~] **G5 · 图像上传池化 + 预乘下沉（P1）**：按尺寸建 transient 纹理环形池，复用 `Texture`/`View`/`BindGroup`；非预乘像素的逐整数除法挪到 staging 批量写或 shader 完成。预期：视频/图片密集帧 **30~60%**，Web 侧对象分配抖动消失。验收：连续 300 帧视频页 `create_texture` 次数为 0（稳态），CPU `upload_texture` 段不再进慢榜。
  **2026-12-06 部分交付（随 [M105](#m105--独立呈现面视频--摄像头帧的流层旁路p12026-12-06-立项并同日交付-p0) P0 同批，故转 `[~]` 不销项）**：已做**空闲纹理复用池**（`wgpu_render.rs:1237-1263`，
  入池门槛 `Arc::strong_count()==1`、上限 8 条 / 96MB）+ **零拷贝上传路**（预乘 & `alpha==255` & 行宽天然 256 对齐
  ⇒ 源缓冲直喂 `write_texture`）+ 跨帧复用 `upload_scratch`；4K `stream` 42.3 → **21.54ms**（release 复跑，
  读数与口径见 [RoadmapFinished · M105](RoadmapFinished.md#m105--独立呈现面流层p0-已交付部分2026-12-06-交付)「真机读数」表后的第 3 点）。**仍未做**：① **预乘下沉 shader**
  （预乘仍在 CPU，只是不再每帧重分配）；② 数值目标 **≤12ms 未达**，剩余大头是本表 **G4**
  （同表 4K `steady` 无上传就要 11.24ms）；③ 判据原句的「连续 **300 帧**视频页」只在探针 12 帧/档间接闭合
  （第 2 帧起恒复用），未在真机视频页复跑。
  **G0 读数注（2026-12-09）**：主判据**已在真机成立**——`video_frame` 段 40 帧只 `tex_created`=**2**、`all_three` 段
  `tex_created`=**0**（复用池全命中）⇒「稳态不再新建纹理」直接读到；每帧上传量被钉为 **552 960B**
  （`bpr=(480×4)` 补齐 256 = 2048 × 270）。剩下的只有本条未做的 **① 预乘下沉 shader**：它直接反映在
  `submit_us` p95 上——纯视频腿 **2 084µs** vs 无上传的文本腿 563µs（`all_three` 同段 2 115µs）⇒
  **建议随本条只补 ① 一项**，不再拆新条。另：②「≤12ms」与③「连续 300 帧」仍未在真机视频页复跑，本条保持 `[~]`。
- [ ] **G6 · 呈现面单 pass 直出实验（P2，可选）**：评估把「framebuffer→swapchain 全幅 copy」改为现有 3D 路径那种「单 swapchain pass + 2D blit 采样 framebuffer」，省掉一次全幅纹理 copy；须保持透明 punch 洞与预乘混合语义。预期：省一次 12~22MB 全幅 copy，帧时 **5~15%**；改动大，作为独立实验，**不通过就登记不做**，不得回退现网稳定性。
  **G0 读数注（2026-12-09，本条被读数泼冷水）**：同一日志里 `perf|present.surface` 的 `copy=`（就是这次全幅
  `copy_texture_to_texture`）在 1080×720 下 **p50=4µs / min=2 / max=25**（n=147），同批 `present.surface` 总耗时 p50=983µs
  ⇒ 全幅 copy 只占 **0.4%**，原估「帧时 5~15%」在当前口径下**无支撑**。
  ⚠ 但这条读数只能证明「**提交 copy 的 CPU 代价极小**」（`copy=` 同样是 CPU 墙钟、无 GPU 栅栏），
  **不能**证明 GPU 侧带宽代价小 ⇒ 据实结论：**在 1080×720 / scale 1.00 口径下不支持给 G6 排期**（改动大、收益未证实），
  若要推翻需先在 4K / scale 2.0 重跑同口径读数。本条维持「可选」不升级。
- [ ] **不做（本轮）**：不把桌面默认后端从 tiny-skia 切 wgpu（2026-10-28 用户定案）；不把 `GpuPresent` 改成按 CPU 脏区局部 copy（backbuffer 未定义 ⇒ hover 黑屏）；不动 Scene3D 的 3D 合成链；不为优化拆掉 `host_content_children` 的坐标保护。

**GPU 链路合计预期**：文本/控件密集页整帧 **1.5~2.5×**（G1+G2 落地后），overlay 密集帧再加 G4 的 **1.3~1.7×**；简单页 **1.1~1.3×**；显存占用随 G3 降 50~75%（仅 MSAA 纹理部分）。上限受 `GpuPresent` 全幅 copy 与 present 节拍约束，**不承诺线性叠加**。
> ⚠ **2026-12-09 校正**：本句仍是**立项预测**（未做 A/B），但方向上已被 G0 读数推翻一半——G6 的收益面实测只占
> 提交耗时的 0.4%（见上 G6 读数注），不在这句的合计里；真正被实测撑住的只有 G4（字节）与 G1/G2（分母）。

**排期结论（2026-12-09，据 G0 读数定，取代上面的原序 G0 → G1/G2 → G3/G4 → G5 → G6）**：

1. **先清下面的「C8 新缺口」（动态文本 → 全量退化）** —— 它不是 GPU 条目，但 G1 / G3 / G4 三条的帧时类
   验收指标全部被它噪声掉（一帧只改一个 Label 就把 `render.incr` 打成 `render.full`）。
   ✅ **已于 2026-12-09 结清**（见下面 C8 条）：`dyn_text` 段帧时 p50 4 595 → 2 050µs、`draws_text` 341 → 27/帧 ⇒
   G1 / G2 的分母从此只在真脏的那一个 Label 上；G3 的 `cs` 收窄**仍为 0**（未被本修复解开，另计）。
2. **首位 G4**（overlay 快照局部化）—— 唯一有**硬字节**实测支撑的 GPU 条目（300×200 浮层付 3.11MB/帧全幅），
   验收指标（`gpu.copy` 的 `bytes=` / 次数）现成，不依赖帧时口径。
3. **同批 G1 + G2**（逐字形 draw 合并 + shaping 缓存）—— 两者共用同一页夹具、同一组计数器（`draws` / `shape_calls`），
   分开做只会重跑两轮；分母都已量化（13.7 shaping/帧；draw 数 341/帧 是 **C8 修复前**形态，修复后同页 **27/帧** ⇒ 该分母须按新档重跑，见 G1 读数注）。
4. **G5 只补①**（预乘下沉 shader）—— 池化那半已被 `tex_created=0` 直接证实，剩下一项有 `submit_us` p95 对照（563 vs 2084）。
5. **G3 排后、G6 不排**—— G3 的验收句在本夹具上拿不到基线（只挂一个 overlay）；G6 被 `copy=` p50=4µs 泼冷水，
   除非先在 4K / scale 2.0 重跑推翻。
6. **两条口径补齐挂在该里程碑的工装面**（不是新优化项）：overlay 分支补 `perf|render.*` 计时（缺口①）；
   若要跟 §5.3 基线做跨节对照，需先用 **scale 2.00 + 固定几何**重跑压力页（本批是 scale 1.00，不同口径）。
   ✅ **缺口① 已随 C8 同批补齐（2026-12-09）**：新节点 `render.ovl_removed`（带 `path=restore|refull`）/
   `render.ovl_add` / `render.ovl_only`（`base_redraw=false`）/ `render.ovl_base`（`base_redraw=true`），
   `render.full` / `render.incr` 的 extra 另加 `ovl=<浮层条目数>`（配套新出口 `WidgetRegistry::overlay_count()`）；
   真机已读到 `overlay_toggle` 段 `ovl_add ×10 / ovl_removed ×10`。**第二条（scale 2.00 跨节对照）仍未做。**

**G0 取证暴露的新缺口（已随用户 2026-12-09 拍板「先清 C8」开工并结清）**：

- [x] **C8 · 动态文本一变就把增量帧打成全量帧**（登记名沿用 §2 CPU 瓶颈的 C 序列，**不属 G 系列**；2026-12-09 落码 + 真机 A/B 取数，同日提交 `7c4def8`）：
  **根因**（与登记时一致）：`huiyu-gui-core/src/component/widget/widget_trait.rs` 的 `set_widget_attr` 里，Label 的
  `text` 只要实际发生变化就无条件 `self.needs_full_render = true`（现行注释的理由是「防残影」）；而
  `app.rs::render_dirty_window` 把 `needs_full_render || !frame_reusable` 排在**一切**增量 / overlay 分支之前 ⇒ 全量支
  先吃下该帧。**实测代价（2026-12-09，`ui/ac/m101_gpu_probe`）**：`dyn_text` 段（一帧只改**一个** Label、脏区 1/18）
  **40/40 帧全走 `render.full`**（p50 **5 827µs** / p95 16 095 / max 20 604）；同页纯视频腿 40/40 走 `render.incr`
  （p50 **3 298µs**）；三条腿同开时 full 段 p50 升到 **9 047µs**，而 `all_three` 段 `restore_bg` 降为 0（被全量支提前接手）。

  **当初登记的三条待定口径，落码时的答复**：
  ① 「防残影」到底怕什么 —— 读 `Label::render` 实况后**推翻了这个前提**：本件每帧都自铺一条不透明底色矩形
  （`draw_w = multiline|空文本 ? width : width.max(实测文本宽+2)`）并画出 `[bg_right, prev_right)` 擦除条带
  （`prev_bg_w` 记账），`scrollview::child_coat_may_skip` 那条「跳过铺底」的窄条件只在 ScrollView 全量路径成立 ⇒
  **增量帧里 Label 本就自铺自擦**。唯一真正「非整帧不可」的情形只有一条：**本件要擦/要画的像素越出自身布局盒**
  （外加背景不透明度未确立、盒尺寸非法、行数上限越界）。故「脏矩形 = 新旧 bbox 并集」这条替代方案**没有实施**——
  它要解决的残影问题在 Label 上并不存在，反而会把已成立的自擦除语义重写一遍。
  ② 「无背景/无阴影 Label」窄条件**没有采用**：判据不该由调用方猜属性组合，而由本件自己按上一帧的真实足迹回答 ⇒
  收敛成唯一出口 `Label::text_change_needs_full_render(new_text) -> bool`（六条编号守卫，`label.rs`）。
  ③ 未归入 §2·C2 顺带做，按登记要求单独拍板、单独落码。

  **落码（主体四文件 + 对外文档一处，提交 `7c4def8`）**：
  - `label.rs`：新增 `text_change_needs_full_render`（唯一判据出口）+ 三项真实记账 `prev_bg_w` / `prev_bg_alpha` /
    `prev_paint_h`（在 `render` 里落盘，不在判据里重算，免得出现第二份实现）+ 横向界口径
    `pessimistic_line_width_upper`（1.0em/字符的**上界**，刻意不用 `locate::estimate_text_width` 的 0.75em 估算）+
    纵向复用 `locate::estimate_multiline_line_count` 并 **+1 行余量**；旋钮 `HYGUI_LABEL_TEXT_INCR`（缺省开，`=0` 一键回旧语义）。
    ⚠ 守卫①刻意**不**拿 `prev_paint_h == 0` 当「未渲染过」的哨兵（空文本帧就是 0 而 alpha 仍 255），否则
    「空 ↔ 有字」来回切的动态文本永远免不掉全量帧。
  - `widget_trait.rs`：主表命中臂改用该判据；**「必标脏」一条不放宽**（文本真变就一定进 `dirty_widgets`），只是不再
    无条件升格为整帧。⚠ `set_inner_attr_penetrating` 的 Badge 内层腿（`:2819-2842`）**刻意未改**——内层文本走的是
    父件重合成路径、没有同源自擦除记账，放宽它无依据；其常驻单测 `:21564` 仍为绿。
  - `app.rs`：四条 overlay 腿补 `perf|render.*` 计时（= 本条第 6 项口径补齐，见下）。
  - `perf.rs`：节点清单同步。
  - `documents/zh/label.md`：随五处同步 ④ 改掉两条已被本修复推翻的旧描述（原文写「文本变化会触发全量重绘」）；
    `documents/en/label.md` 无对应段落，不需同步。

  **常驻单测 8 条**（`cargo test -p huiyu-gui-core --lib` 内）：界口径自证 1、判据真值表（六守卫 × 旋钮两档）1、
  三项记账真实性 1、**增量帧 == 全量帧逐像素对照** 1（tiny-skia 真字体，短文本替换长文本后不 clear 画布续画，
  与清屏重画的参照帧逐位相同）、`overlay_count()` 1、主腿接入 3（盒内放行增量 / 越界仍全量 / 「memo 说没变但文本
  实际不同」必标脏）。

  **真机 A/B（2026-12-09，同 exe / 同机 / 同页 / 1080×720 / scale 1.00 / Vulkan / Intel UHD，仅旋钮不同）**：
  | 段 | `HYGUI_LABEL_TEXT_INCR=0`（旧语义） | `=1`（新语义） |
  |---|---|---|
  | `dyn_text` | **full ×39 / incr ×0**，p50 4 595 / p95 8 228 / max 14 793µs；`draws_text` **341/帧** | **incr ×39 / full ×0**，p50 **2 050** / p95 6 997 / max 11 525µs；`draws_text` **27/帧** |
  | `all_three` | full ×39（p50 8 656），`gpu.copy` ×20，`restore_bg` 被全量支接手 | incr ×10 + `ovl_add` ×10 + `ovl_base` ×10 + `ovl_removed` ×9（**full ×0**），`gpu.copy` ×39 |
  | `overlay_toggle` | `ovl_add` ×10（p50 4 317）/ `ovl_removed` ×10（p50 2 002，`path=restore`） | 同型（`ovl_add` ×10 p50 2 194 / `ovl_removed` ×9 p50 1 625）——本段不碰文本，两档一致 ⇒ 插桩未改变行为 |
  | `idle`（负对照） | 零 `render.*` | 零 `render.*` |

  ⇒ **帧时 p50 4 595 → 2 050µs（2.2×，同 exe 开关档）**、**字形 draw 341 → 27/帧（12.6×）**；§5.4 结论 6 提到的
  「`all_three` 段 `restore_bg` 恒 0」随全量支退场而消失（`gpu.copy` 20 → 39 批）。⚠ **未兑现的一条**：`dyn_text` 段
  `cs`（composite scissor）两档**都是 0** ⇒ 本修复**没有**打开 G3 的收窄窗口，结论 6 那句「先解全量退化，收窄才有
  可挖的帧」只兑现了前半，收窄判据本身还差一条（另计，不在本条声称）。
  ⚠ **残影判据的边界**：逐位等价来自**常驻单测**（tiny-skia 真字体出墨）；**真机目视截图本批未取**（`render.incr` 的
  `dirty=1/18` 只证明脏区收窄，不证明像素无痕）⇒ 该半项按 §6 判据 2-③ 记为「单测侧已闭合、真机侧未取」。

> ℹ **两条 `[x]` 暂留正文的偏离声明**（依维护规则第 1 / 5 条，`[x]` 应尽快外移至 RoadmapFinished）：本节的 **G0** 与 **C8**
> 结清后仍就地保留，理由是上面 G1 / G2 / G3 / G4 四条的「G0 读数注」与排期结论逐条引用它们登记的计数器与基线数字
> （摘走就会断链）⇒ 归 M101 整章收尾时随章归档，本次不作已归档处理。

### 6. 门禁、验收与不做

1. **基线夹具**：复用 `ui/ac/m93_perf_probe`（万行 List / 5 050 叶 Tree / 2 000 项 GridView + 100 行参照档），另加一页「overlay 开关 + 动态文本 + 视频帧」三合一压力页（✅ **已于 2026-12-09 落地**：`ui/ac/m101_gpu_probe`，五段各 40 tick，读数见
   [CpuPerfReport.md](CpuPerfReport.md) §5.4）；`HYGUI_PERF=1` + 固定 scale（⚠ **本批实际跑在 scale 1.00 / 1080×720**，与既有桌面腿
   scale 2.00 基线不同口径 ⇒ 跨节对照前需先按 2.00 重跑）、固定窗口几何、同页 A/B（开关用已有 `HYGUI_PAR_RASTER` / 新增局部旋钮）。
2. **每条优化的最小判据**：① 帧时 p50/p95 的 before/after 表（含样本数）；② 与后端无关 burden 指标（CPU：`band_drawn/total`、`text hit ratio`、`swizzle us`；GPU：`draws`、`glyph_new`、`pass_count`、`copy 字节数`）；③ 截图/单测逐位对照；④ 三条回归：`overlay 收起无残影`、多窗口 id 路由、`WGPU_BACKEND` 三端矩阵。
   ⚠ **单测计数基线（2026-12-08 实测复核）**：本文件此前登记的 `59/59`〔`3d` 矩阵〕与 `62/0`〔工作区单测〕
   分别是 **M2 后端矩阵轮**与 **M105 交付轮**的快照，已随中间批次的扩容失效（原样引用会误判「回退」）⇒
   现行基线：`cargo test -p huiyu-gui-render-wgpu --features 3d` = **105 passed / 0 failed / 1 ignored**（106 测，本批 +8 条 `gpu_perf` 常驻单测）、
   同 crate 默认档 = **59 passed / 1 ignored**、`cargo test --workspace --exclude huiyu-gui-designer --exclude huiyu-gui-example` =
   **1723 passed / 0 failed / 58 ignored**（其中 49 条为 doc-test）。后续销项须按「不得回退」比对这些值。
   **2026-12-09 复跑（G0 取证批次收尾）**：工作区档实读 **1727 passed / 0 failed / 54 ignored**（总数 1781
   与上表一致 ⇒ 4 条由 `ignored` 转 `passed`，本批**未归因**、只确认无回退）；`cargo test -p huiyu-gui-example --lib`
   = **123 passed / 0 failed**（含本批压力页的 6 条常驻单测）。
   **2026-12-09 再复跑（C8 批次收尾）**：工作区档 **1735 passed / 0 failed / 54 ignored**（1727 + 本批 8 条 C8 常驻
   单测，ignored 持平）、`cargo test -p huiyu-gui-core --lib` **1364 / 0 / 4**（原 1356）、`cargo test -p huiyu-gui-example
   --lib` **123 / 0**（持平）、`cargo test -p huiyu-gui-render-wgpu --features 3d` **105 / 0 / 1**（持平）⇒ **现行基线以上述
   四个值为准**。⚠ `cargo check --workspace --all-targets` 零警告；但 `cargo check --release -p huiyu-gui-core
   --features render-wgpu --lib`（不含 test target）固定有 **2 条既有 dead_code**（`table.rs:127
   is_bare_dollar_token` / `widget_factory.rs:6010 tally_unresolved_layout_bindings`，只在 `cfg(test)` 臂被调用）
   ⇒ 与本批无关、不归因、也不计入本批回退。
   ⚠ **本批首次复跑是红的**：`huiyu-gui-core` 的 `advice7_state_tests::lock_contention_notes_pending_and_unregister_reclaims`
   因 HEAD `6196557`（advice §8.1）给 `get_input_bindings` 加「只收闩位已置（用户真改过）的框」这道闸而**确定性失败**
   （单跑亦红 ⇒ 非并发抖动）⇒ 已按 §8.1 自带回归 `untouched_input_never_writes_back_to_model` 的同一口径
   把测试夹具改为走编辑原语置闩（**仅测试侧一处，生产代码零改动**），复跑转绿。该缺口与「改横切闸位必须
   复跑 `cargo test --workspace`」这条纪律一并登记在 **M103·G7**。
3. **估算不可当结论**：§3 / §5 的区间是基于代码热点与 M19／M90 既有读数的预测；若 A/B 读数落在区间外，按实测改写本文件并留一行原因（维护规则第 3 条）。
4. **工具链注意**：`scripts/verify_*.ps1` 被 `.gitignore:8` 排除，本机脚本换机不复现；新门禁脚本须随本里程碑一并解决入版问题，否则读数只能以 `target/<编号>/leg/` 工件与本文表格为准。
5. **口径限制照旧**：`perf|render.incr` 是单帧渲染耗时，不是帧间隔；M31「改造前同页对照」永远取不到，本轮同样只做「同页开关 A/B」，不得写成「改前/改后对照」。

---

## 对照 QML 盘点立项批次（M26–M37 · 2026-11-10 登记，M29 已部分开工）

> **触发来源**：用户诉求（2026-11-10「参考 QML 还缺哪些功能」盘点后的选型结论 —— P0–P3 四档全部登记，
> 布局能力 L1/L2/L3 一并立项）。
>
> **本批次是登记不是排期**：原 12 条经 2026-11-20 拍板（M28 / M30 / M37 明确不做）与 2026-11-21 / 2026-12-05
> 两批清理（M26 / M29 / M39 整章关闭，M27 / M33 按授权结清）后，**本文件在册只剩 M31 / M32 / M34 / M35 / M36 五章**
> ⇒ 标题里的「M26–M37」是 2026-11-10 的原始登记区间，不改名以免断链。依维护规则第 3 条，
> 每条自带「优先级依据」一行；调整优先级时须在该条就地留原因。
>
> **与 M25 的关系**：M25 覆盖 P0 档的「表达式 + 字段级最小回灌」两半；M26 / M27 / M31 的
> `when:` / `active:` / `{{}}` 条件**必须复用** M25 的 `interp::eval` 出口，**不得早于 M25 收尾开工**，
> 否则会把求值器写第二遍（M25·C2 刚收口的两份重复实现就是前车之鉴）。
>
> **待拍板：无**——本批次**不存在「未拍板不得开工」的条目**（M28 / M30 / M37 已由用户 2026-11-20 拍板
> 「整体明确不做」并整章作废存档，M26 / M29 / M39 已整章关闭 ⇒ 一行链接见文末
> [已关闭里程碑（指针）](#已关闭里程碑指针)，原文见归档）。
>
> **不在本批次（既有定案，勿重复推荐、勿在各条内顺带做）**：OS 原生拖出/拖入（M15 维持不做）、
> glTF 骨架动画（M8 维持不做）、`preventDefault`/捕获阶段/跨视图冒泡（M24 边界）、
> 响应式属性系统与 property change 通知（M25 边界）、自定义 shader（本批次 M34 登记不做）、
> **WebSocket / 上传下载进度与断点续传 / 组件库版本化与命名空间 / `test_driver` UI 自动化门面**
> （M37 全档，2026-11-20 明确不做）、**类 QML anchors 关系定位与约束求解**（M30 全档，同日明确不做）、
> **自定义组件对外的 signal / required / alias 契约**（M28 全档，同日明确不做，与 M22 定案一致）。
>
> **本批次通用的「五处同步」口径**（各条只标适用性，不重复展开）：
> ① 组件结构体字段 + setter；② `create_widget` 工厂臂（`widget_factory.rs`）；
> ③ catalog `ATTRS` 的 `pair(tag, &[属性字母序])`，若属性由 locate/事件泛化消费则改登记
> `UNIVERSAL_ATTRS`（`catalog.rs:152` 一带）；④ `huiyu-gui/documents/<组件>.md`；
> ⑤ `huiyu-gui-example` 演示页（含 `src/view/mod.rs` 注册与 `assets/ui/ac/launcher.ui` 入口）。
> **新增 tag ⇒ ①–⑤ 全适用；只改已有属性语义 ⇒ 通常只动 ③④⑤；
> 只加「由布局/事件引擎泛化消费」的属性 ⇒ 只动 `UNIVERSAL_ATTRS` + ④⑤，不建工厂臂。**
> 另：新增 `EventType` 变体必须同步 `event/event.rs:224` 的 `from_str`（漏登记 ⇒ DSL 写 `on-xxx:` 静默不响）。

---

## M31 · 数据密集视图基座（P1）——进行中（D1-D5 与对照页已交付，判据 3/4/6 未闭合）

> **交付记录归档（维护规则第 4 条）**：
>
> - [M31 已交付部分（D1-D3，2026-11-21）](RoadmapFinished.md#m31--数据密集视图基座p1已交付部分d1-d32026-11-21)：
>   立项依据与现状核实 / D1 抽公共基座（`component/virtual_view.rs`）/ D2 List 接入 / D3 Tree 接入
>   （顺带修掉旧递归造成的**行号滞后**）/ 判据 1·2 无头读数 / 偏差登记 / 四道门禁；
> - [M31 已交付部分（D4 GridView 与 D5 代理接线，2026-11-21）](RoadmapFinished.md#m31--数据密集视图基座p1已交付部分d4-gridview-与-d5-代理接线2026-11-21)：
>   D3 余项收口（内容总高统一走 `content_extent`）/ D4 `GridView` 组件本体 / D5 代理接线（判据 5 组件侧读数）/
>   五处同步 ①–⑤ / 三处静默失效缺陷修复 / 偏差登记 / 门禁读数；
> - [M93 交付批次（2026-11-21）](RoadmapFinished.md#m93--性能对照夹具页与-m92h51-现场2026-11-21-交付已交付部分)
>   与 [M90 桌面腿第八批](RoadmapFinished.md#m90--真机测评桌面腿第八批销项m93-对照页与-m92h51-现场2026-11-21)：
>   判据 1 的真机侧读数（三家 `virtual_stats()` 只读出口 + 对照夹具页 + 桌面腿 47 项判据）。
>
> 本段只留**判据 3·4·6**、**代理扩到 Table/Tree** 与 **`GridView` 四项已登记缺口**。
>
> **硬约束（仍然生效，勿在新代码里破坏）**：全仓「滚动偏移 → 该渲染哪几行」**只允许 `virtual_view::visible_range` 一处算式**；
> 禁止 List / Tree / GridView 各写一份 `continue` 式裁剪。Table 的原始算式已由金标
> `range_replicates_the_table_formula_bit_for_bit` 钉成逐位等价 ⇒ 改基座等于同时改三家，须重跑判据 6 矩阵。
> **消费侧同受此约束（M93 起有正规出口）**：演示页 / 取证脚本 / 业务代码要读「走了几行、首行是谁」
> **只能**调 `List/Tree/GridView::virtual_stats()`（金标 `virtual_stats_mirror_the_single_visible_range_formula`
> 断的是它与基座区间的**同源性**），**禁止**按 `height / item-height` 之类自估可视行数（那等于写出第二份算式）。

> ⚠ **一条判据边界（现行约束，非历史）**：原判据里「**与改造前**同页对照」那半**永远取不到**
> （M31·D1 已合入、无 feature 回退开关、改造前基线从未采过）⇒ 已交付的判据 1 实际执行的是
> 「**同页不同量级**」这一替代判据，**不得**引用为「改前 / 改后对照成立」。

- [ ] **代理扩到 `Table` / `Tree`**（D5 偏差 6）：`RowProxy` 目前**只有 List 一个消费方**，
  `Table` 仍是自己的私有排序实现。同一套映射表接进 Table/Tree 属后续批次，勿按「三组件已统一代理」引用。
- [ ] **`GridView` 四项已登记缺口**（D4 偏差 1-4，非疏漏而是刻意不扩面）：`height: wrap_content` 无估算分支
  （落 `locate.rs` 缺省 50px）、无 `with_grid_by_id` 命令式门面、不进焦点链白名单、不接滚动动画泵。
  逐条口径见归档章「偏差登记」。

**验收判据**（1·2·5 已交付并归档，见上指针）

3. 行件复用不串状态：选中 / 悬停 / 输入态随行号正确转移或被显式清除（口径写死）。
   ⇒ **未取读数**：本仓无行实例复用（见归档章「判据 1 的本仓形态」），开工前须先把「状态」口径定死
   （`hovered_row_index` / `selected_path` 按行号存 ⇒ 换模型时是否跟着平移），否则断言无对象。
4. **与 M25 的接口**：脏集回灌时**只重灌可视区间**（`sync_view_data_for` 与 D1 区间取交集），
   非可视脏行走「按需取数」。**未开工**。
6. **三后端门控**：判据 1–5 在 tiny-skia / vello_cpu / wgpu 三个 feature 下同样成立
   （后端矩阵口径见 M8·G2 先例）。**本轮未跑矩阵** ⇒ 保持 `[ ]`，不得引用为已覆盖。

**边界与不做**：不做数据流式增量加载（`documents/zh/background_task.md` 已覆盖）；不做多级表头分组树；
**不做 `mark_dirty` 之外的响应式模型通知**（M25 边界）；**不改布局层的 `wrap_content` 估算**（D4 缺口 1 据此登记，
改动面涉及全部 `wrap_content` 用户，须另立条目）。

---

## M32 · 通用手势识别层（P1）——待开工

> **触发来源**：QML `TapHandler` / `PinchHandler` / `DragHandler` 等手势家族（盘点 P1 档）。
> **一句话目标**：把双指缩放/旋转、长按、滑动方向识别做成**通用识别器 + 多手势仲裁**，
> 而不是每个组件各写一套私有判定。
> **优先级依据**：P1 —— 移动端体验的直接缺口，且不触核心渲染路径。
>
> **现状核实（2026-11-10）**：无 `pinch` / `rotate` / `long-press` / 通用 swipe 方向语义；**已有**
> 触摸事件链路（基线「触摸接通」）、`SwipeLayout` 内的**私有**滑动判定（M10 交付）、
> `Slider` / `ScrollView` 各自私有拖动、`MouseArea` 的按下/移动/拖拽 + `draggable` / `drop-target`
> （M15）⇒ 净新增是「**识别器 + 互斥仲裁**」，**不是从零接触摸**。

- [ ] **H1 识别器**：新建 `huiyu-gui-core/src/input/gesture.rs`：`Tap{count}` / `DoubleTap` /
  `LongPress{duration}` / `Pan{axis}` / `Swipe{direction}` / `Pinch{scale, rotation}` / `Rotate`，
  纯几何 + 时间状态机，**不持视图锁**（锁序铁律）。
- [ ] **H2 事件接入**：新增 `EventType` 变体 ⇒ **必须同步** `event/event.rs:224` 的 `from_str`、
  派发/冒泡链、`is_high_frequency` 三处（历史教训：漏 `from_str` ⇒ DSL 写 `on-pinch:` 静默不响）。
- [ ] **H3 分档归属**：`Pan` / `Pinch` 归**高频**（走 M23 两级合并通道，不回灌数据）；
  `LongPress` / `Tap` 归低频 ⇒ 直接复用 M25·B4 的三档判据，不另立门。
- [ ] **H4 互斥仲裁表**：同一触点在手势识别期间的事件归属规则**定死成表** ——
  长按触发后不再发 tap；Pan 移动超阈值则取消 LongPress；`Pan` 与 `ScrollView` 滚动竞争按轴向归属；
  两指→一指降级为 Pan。此表是本条的正确性来源，先写文档再写实现。
- [ ] **H5 DSL**：`on-tap` / `on-double-tap` / `on-long-press` / `on-swipe` / `on-pinch` +
  `gesture-enabled` / `gesture-threshold`（进 `UNIVERSAL_ATTRS`，同 `draggable` 先例）。
- [ ] **H6 既有私有实现的迁移策略**：**不做大爆炸替换** —— `SwipeLayout` / `Slider` / `ScrollView`
  保持现状，只有新组件用识别器；迁移列为常设入口（一次性替换会把已验收的手感全部打回）。
- [ ] **五处同步**：H2/H3/H5 ⇒ `EventType` 表 + `UNIVERSAL_ATTRS` + ④⑤；H1/H4/H6 纯内部。

**验收判据**

1. 双指缩放：给定两指距离序列 ⇒ `scale` 单调正确、抬起后不残留、"两指→一指"降级为 Pan。
2. LongPress 与 Pan 竞争：按下后移动超阈值 ⇒ **不出** long-press；静止超时长 ⇒ 出且**只出一次**。
3. 高频分档：Pinch/Pan 期间**不回灌数据**（与 M25 判据 6 同族交叉测试）。
4. **事件表一致性**：新增的每个 `EventType` 在 `from_str` / 冒泡链 / 高频判据三处都登记
   （测试遍历枚举全变体断言，专防"漏一个 match 臂"）。
5. 无头可测：识别器纯函数化 —— 喂「坐标 + 时间戳序列」即可断言，不依赖真机。

**边界与不做**：不做学习式手势识别；不做 >2 指复杂姿态；不做 OS 原生拖出（M15 维持不做）；
**不做 `preventDefault` 类阻断语义**（M24 已定案，本条只做归属仲裁）。

---

## M34 · 样式与视觉能力补齐（P2）——待开工

> **触发来源**：QML `Style` / 样式块、`ShaderEffect`（对照后排除）、Qt Quick 粒子（盘点 P2 档）。
> **一句话目标**：选择器式样式块 + 跟随系统深浅色 + 效果层（模糊 / 发光 / 遮罩）+ 粒子。
> **优先级依据**：P2 —— 价值在"少写重复属性"与"观感"，不解锁能力面；其中 T4 效果层受三后端代价
> 差异制约，**必须先过成本闸门再动手**。
>
> **现状核实（2026-11-10）**：`theme.rs` 已有 `register_theme` / `get_registered_theme`（`:475` / `:480`）
> 与 DSL `Theme { ... }` 块声明（`:583` 注册路径）⇒ **主题底座已有，缺「选择器命中」与「系统外观跟随」**；
> `prefers-color-scheme` / `system_theme` 零命中；代码里的 `blur` 全是 focus-blur（与视觉模糊无关）；
> 粒子 / shader 零命中。

- [ ] **T1 样式块选择器**：`Style { selector: "Button.primary" background-color: ... }`，
  支持 **tag / `.class` / `#id` / 后代** 四类（**只做这四类**）；组件侧新增 `class` 属性（`UNIVERSAL_ATTRS`）。
- [ ] **T2 层叠与优先级定死**：`inline 属性 > #id > .class > tag > theme`；冲突时高优先级覆盖，
  同层后者胜。**这张表是 T1 的唯一正确性来源 ⇒ 先写文档再写实现**，否则样式命中不可推理。
- [ ] **T3 跟随系统深浅色**：core 只出一个 `system_color_scheme()` 抽象，四端各自实现
  （Win / mac 平台层查询 + 变更推送，web `matchMedia`，Android / iOS platform API）；主题切换后
  **已建视图**要重放（复用既有 theme 应用路径，**禁止重建 widget**）。
- [ ] **T4 效果层**：`backdrop-blur`（背景模糊）、`glow` / `outer-glow`、`alpha-mask`（alpha / 渐变遮罩）。
  **成本闸门（先做、不做完不许写实现）**：三后端各出一张「单件 800×600 模糊」帧耗时表；
  某后端超预算 ⇒ 该后端**降级为不实现 + 文档标注**（沿用 M19「桌面恒 tiny-skia 软路径、wgpu opt-in」
  的处置口径）。**禁止**为凑特性齐全在软渲染路径上硬做全帧模糊。
- [ ] **T5 粒子**：`Particle { texture: ... emitting: {{on}} rate: 40 life: 1.2 shape: "circle" }`
  ⇒ 走**离屏 + 一次性纹理**路径（离屏 key / 单 swapchain pass / 收集器时序等不变量见
  `documents/zh/scene3d.md`「渲染管线内部」节，**改动前必读**），**不逐粒子标脏**。
- [ ] **五处同步**：T1 的 `class` ⇒ `UNIVERSAL_ATTRS` + ④⑤；`Style` 新块 ⇒ catalog 登记 + designer
  A1 CST 无损；T5 新 tag ⇒ ①②③④⑤ 全适用。

**验收判据**

1. 选择器命中金标：≥ 20 例表（tag / class / id / 后代 × inline 覆盖 × 主题回退）逐例断言最终属性值。
2. 层叠表无歧义：同一属性被三个来源同时指定 ⇒ 结果与 T2 表一致（出现歧义即测试红）。
3. 系统切换联动：`set_system_scheme_mock(dark)` 喂参（仿既有 `should_sync_view` 测法）⇒ 已建视图
   属性重放且 **widget 实例数不变**。
4. T4 成本闸门表**进文档**，每个后端的「启用 / 降级」结论都有数字依据（**无数字不勾**）。
5. T5：粒子发射期间脏区仅覆盖粒子层矩形（不整页重绘），帧率不劣于同面积 Image 动画。

**边界与不做**：不做 CSS 伪类 / 媒体查询 / 动画时间轴；**自定义 shader 登记不做**（`ShaderEffect`
与四端一致性 + 「零 C/FFI」现状冲突，量级远超本条）；RTL 归 M35。

---

## M35 · 文本能力补齐（P2）——进行中（P1/P2/P4 已交付，P3 RTL 拆期）

> **触发来源**：用户诉求（designer《框架改造与待确认能力.md》§2.3 记录的 emoji 不落地）+
> QML `FontLoader` / `Text.elide` / `horizontalAlignment` 与 RTL（盘点 P2 档）。
> **一句话目标**：字体回退链与内联图标、RTL/bidi、**通用**省略号与最大行数、对外文本测量 API。
> **优先级依据**：P2，但 §2.3 是**已知用户体验缺口** ⇒ 本批 P2 里建议最先开工。
>
> **交付记录归档（维护规则第 4 条）**：现状核实（2026-11-10）/ 本轮范围（2026-11-13）/
> P1 字体回退链与 run 切段 · P2 通用 `elide`+`max-lines` 六件接线 · P4 `measure_text` 门面的落地明细 /
> 判据 1-3 / 偏差登记三条已全部移入 →
> **[RoadmapFinished · M35 已交付部分](RoadmapFinished.md#m35--文本能力补齐p2已交付部分回退链省略号与测量-api2026-11-13)**。
> 本段只留 **P3（阻塞拆期）**、判据 4 与 **五处同步**的 P3 余面。

- [ ] **P3 RTL/bidi**：**本轮不做（阻塞登记 + 拆期，保持 `[ ]`）**。
  - **依赖铁律冲突**：段落级镜像 + 文本 bidi 与「**零 C/FFI**」现状正面冲突（完整 Unicode bidi 须引 rustybinder/harfbuzz 量级依赖），须单独拍板另立条目；
  - **环境阻塞**：本机仅 **Windows**，判据 4「hit-test 与滚动边界正确」需 RTL 页面走查 + 四端取证**无法进行** ⇒ 不得在未取证下谎称支持；
  - 因此 `direction` 属性**本轮不进 `UNIVERSAL_ATTRS`**（避免登记无人消费的属性、触发⑭门禁）。
- [ ] **P3 的五处同步**（随 P3 本体一并推迟，本轮不做）：届时 `direction` 需过 ③ catalog + ④ 文档 + ⑤ 演示页；P1/P2/P4 的对应各档已交付并归档（见上指针）。

**验收判据**（1-3 已交付并归档，见上指针）

4. ⬜ RTL（P3）：**本轮不做**——镜像后 hit-test 与滚动边界正确无法在 Windows-only 无 RTL 页面下取证 ⇒ 保持 `[ ]`、拆期见 P3 条目；`direction` 不进 `UNIVERSAL_ATTRS`。

**边界与不做**：不做完整 Unicode bidi 算法与连字 shaping（需引入 rustybinder / harfbuzz 量级依赖，
与「零 C/FFI」冲突，须单独拍板另立条目）；不做富文本编辑能力增强；不做字形缓存重构（M12 已收口）。

---

## M36 · 应用级能力补齐（P3）——进行中（N1/N2/N4 已交付，N3 阻塞待排期）

> **触发来源**：Qt `Translations` / `Qt Settings` / `SystemTrayIcon` / 命令行与单实例（盘点 P3 档）。
> **一句话目标**：i18n + 设置持久化 + 系统托盘与 OS 通知 + 命令行参数与单实例。
> **优先级依据**：P3 —— 都是"发布才需要"的能力，不阻塞开发期体验；但 N1（i18n）与 M25 函数白名单
> 有耦合，**改动面小可搭车**。
>
> **交付记录归档（维护规则第 4 条）**：现状核实（2026-11-10）/ 本轮范围（2026-11-13）/
> N1 i18n · N2 `Settings` 持久化 · N4 argv 与单实例的落地明细 / 五处同步实测 / 判据 1、2、4 /
> 偏差登记五条已全部移入 →
> **[RoadmapFinished · M36 已交付部分](RoadmapFinished.md#m36--应用级能力补齐p3已交付部分i18nsettings-与单实例2026-11-13)**。
> 本段只留 **N3（阻塞拆期）**与判据 3。

- [ ] **N3 系统托盘 + OS 级通知**：**本轮未做（阻塞登记 + 拆期，保持 `[ ]`）**。
  - **依赖铁律冲突**：托盘与 OS 通知均须**平台原生 API**（Win `Shell_NotifyIcon`/Toast、mac `NSStatusItem`/`UNUserNotificationCenter`、Android `NotificationManager` via JNI、web `Notification` 需用户授权），与「**零 C/FFI**」铁律正面冲突，须单独拍板（同「完整 Unicode shaping」那类需引入原生桥的前置）；
  - **环境阻塞**：本机仅 **Windows**，mac / Android / web 三端**无法取证** ⇒ 判据 3「四端各自可用/降级/不适用三态结论 + 各有取证」本轮**无法满足**，不得在未取证下谎称支持；
  - **拆为独立子里程碑**（后续拍板 + 具备各端实机后逐子推进）：N3-a 桌面托盘（Win 先行取证）、N3-b Win Toast 通知、N3-c mac 托盘 + 通知、N3-d Android 通知渠道（含权限流程）、N3-e web 通知（用户授权）。

**验收判据**（1、2、4 已交付并归档，见上指针）

3. ⬜ 托盘 / 通知（N3）：**本轮未做**——依赖铁律冲突（零 C-FFI）+ 环境阻塞（本机仅 Windows），四端「可用/降级/不适用」取证无法进行 ⇒ 保持 `[ ]`、拆期见 N3 条目。

**边界与不做**：不做数据库 / SQL 接入（用户未选，且属独立能力域）；不做插件热加载；
不做多窗口工作区持久化；N3 的系统级前台焦点 API 与托盘/通知原生桥在拍板前不做（零 C-FFI）。

---

### 本批次建议开工顺序（依赖链，非排期）

> 原队列里的 M25 / M26 / M27 / M28 / M29 / M30 / M33 / M37 / M39 均已关闭 ⇒ 各章一行链接见文末
> [已关闭里程碑（指针）](#已关闭里程碑指针)，本节据此**只留在册各章**（2026-12-05 重排）。

1. **M31 收尾**：只剩判据 4（M25 脏集 × 可视区间交集，与 M25 已定接口强耦合）、判据 3（行件复用的
   「状态」口径须先定死，否则断言无对象）与判据 6（三后端矩阵）⇒ 越晚做两边接口改动越大，本批最先开工。
2. **M32 通用手势**：净新增「识别器 + 互斥仲裁」，不触核心渲染路径、无跨里程碑前置 ⇒ 可独立开工；
   但 **H4 仲裁表须先写文档再写实现**（它是本条的正确性来源）。
3. **M34 样式与视觉**：**T2 层叠表先行**（有歧义即测试红）；**T4 效果层必须先出三后端成本闸门表，
   无数字不写实现**（软渲染路径禁止硬做全帧模糊）。
4. **M35 · P3 RTL/bidi** 与 **M36 · N3 托盘/通知**：两条都被「**零 C/FFI**」铁律阻塞 ⇒
   须先单独拍板（是否引入原生桥 / 平台 API）才进队，未拍板前不排期、不搭车做。
5. **M36（P3）**其余项属发布期需求，优先级最低，可在上述各档之间搭车。

---

## M40 · 常驻层按窗口实例化（rail per-window）（P2）——待拍板

> **触发来源**：用户诉求（2026-11-15 把常驻层多窗缺陷分 A/B 两档推进；A 档「窗口级显示门控 + resize
> 串扰修复」已交付，提交 `dbb13c6`，**B 档即本条**——A 档注释里登记的那笔欠账）。
> **一句话目标**：把常驻 rail 从**进程单例**改为**每窗一份实例**，让「两个都显示 rail 的窗口各有各的
> 几何与高亮」成立；A 档遗留的「后 resize 者改写共享 rail」随之消失。
> **优先级依据**：定 **P2 而非 P1** —— A 档已掐断「不显示 rail 的窗污染别人」这条通道，剩余缺陷只在
> 「多窗同时显示 rail 且尺寸不同」这一形态出现；designer / example 当前均为单主窗，无痛点上报。
> 本条是**结构性改动**（实例表 + 生命周期），不是补门控，不得在其他里程碑里顺带做。
>
> **前置拍板（未确认不得开工）**：见 **W5** 三条语义 —— 尤其「多窗高亮各自独立」与「每窗一份 rail 视图
> 实例」两条是**对外语义变更**，先定死再动手（两套语义互相覆盖会表现为静默错乱，比缺功能更糟）。
>
> **现状核实（2026-11-15，A 档交付后，四条不读必做重复或撞名）**
> - 实例表**没有窗口维**：`PersistentLayer { view_id, ui_name, anchor }`（`persistent_layer.rs:237`）、
>   `PERSISTENT: Lazy<RwLock<Vec<PersistentLayer>>>`（`:251`）；`ensure_persistent_layer` 的幂等判重集合
>   取全局 `currents()` 的 `ui_name`（`widget_factory.rs:3655`）⇒ 同名 rail 全进程只建**一条**，
>   这正是串扰的物理来源（一条 rail 只可能有一份几何）。
> - **不需要新注册机制**：rail 视图本就每次经 `register_view_with_box("persistent_rail", ui_name, …)`
>   （`:3674`）拿一个**新** `ViewId` ⇒ 按窗建多份只是「少去重一次」，`ViewInfo` / widget_registry 天然隔离。
> - **几何层零改动**：`resolved_rect`（`persistent_layer.rs:497`）与 `content_area`（`:463`）都是吃
>   `win_w/win_h` 的纯函数 ⇒ 只欠「按窗把各自的尺寸喂进去」，数学不必重写。
> - **参数穿透 A 档已完成**：`window: Option<u64>` 已贯到全部六个入口 —— `ensure_persistent_layer`
>   （`:3638`）/ `build_view_content_with_persistent_inset`（`:3702`）/ `relayout_persistent_layers`（`:3733`）/
>   `render_persistent_tree_sync`（`:3812`）/ `event_recipient_ids_for`（`:3556`）/ `blocking_overlay_hit_for`
>   （`:3570`）/ `sync_persistent_active_for`（`:3798`）⇒ **本条不再新增任何参数穿透**，只换「集合从哪来」。
> - rail 自身 `ViewInfo` 的 `window_width/height` 存的是**条带矩形**尺寸（构建时用 `rw/rh` 去 locate，
>   `:3672`），**不是整窗尺寸** ⇒ 想按窗重算几何必须在实例上另存整窗 w/h，不能反读 rail 的注册表项。
> - **守卫与回收两处会破**：`is_persistent(view_id)`（`persistent_layer.rs:334`）被导航/注销两处守卫使用
>   （`widget_factory.rs:5522`、`:5708`）；`destroy_window`（`app.rs:1099`）现在只清窗口级策略、**不销毁
>   rail 视图**——单例时代这是正确的，按窗后就变成每开一窗泄漏一份 rail。

- [ ] **W1 实例表加窗口维（字段化，不分表）**：`PersistentLayer` 增 `window: u64` + `win_w: f32` + `win_h: f32`；
  `PERSISTENT` **保持 `Vec`**，读取统一走新增过滤入口 `built_for(window: Option<u64>) -> Vec<PersistentLayer>`
  （`None` ⇒ 全部，供热重载 / 无头 / 诊断）。**明确不采** `HashMap<u64, Vec<PersistentLayer>>`：那样要为
  `is_persistent(view_id)` 与「按 rail_id 反查所属窗」另养一张索引表，两处写入点迟早漂移（本项目最典型的
  静默错乱形态就是「两张表只改了一张」，见 `re_anchor` / `set_strip` 必须同改两表的先例，`persistent_layer.rs:380`）。
- [ ] **W2 构建判重按窗**：`ensure_persistent_layer` 的 `built` 集合改为 `built_for(window)` 的 `ui_name` ⇒
  每窗各建一份 rail（独立 `ViewId` / 独立运行期态）；落位几何一律用**本窗** `win_w/win_h` 并写回实例。
- [ ] **W3 五个读取入口换集合来源**：渲染叠加（`widget_factory.rs:3817`）、事件收件（`persistent_layer.rs:589`
  `event_recipient_ids`）、拦截命中（`:573` `blocking_overlay_hit` 的 `win_w/win_h` 改取该窗实例存储值）、
  高亮同步（`:3782`）、rail 重排循环（`widget_factory.rs:3744` 与 `app.rs:1996`）全部只遍历 `built_for(window)`。
  **A 档的显示门控一律保留**：两者语义不同 —— 门控管「该不该显示」，本档管「显示的是哪一份」。去掉任一侧
  都会把已修好的缺陷重新打开。
- [ ] **W4 生命周期**：`destroy_window` 在**投递 `UserEvent::DestroyWindow` 之前**、且不持 windows 锁的上下文里
  调 `teardown_persistent_layers_for_window(window_id)`：take 该窗条目 → 逐个 `unregister_view`。顺序必须是
  「先摘表再注销」，与 `clear_persistent_layers`（`widget_factory.rs:3477`）同法——否则 `is_persistent` 守卫会把
  销毁静默跳过（泄漏）。热重载路径的 `clear_persistent_layers` 保持清**全部**窗口。
- [ ] **W5 语义定案（三条，未拍板不得开工）**：
  ① 多窗 rail 的 `:active` 高亮**各自独立**（每窗 rail 只反映本窗内容页）。A 档 `sync_persistent_active_for`
  已按发起窗走，B 档后天然成立；若产品要「全局同步高亮」须另加跨窗广播，**默认不做**。
  ② 接受**每窗一份 rail View 实例**的状态复制：rail 页内 hover / 动画 / 字段态不再跨窗一致
  （designer 的 `ui/rail` 与 example 的 rail 页均无运行期字段态 ⇒ 现网零观感差异）。
  ③ DSL 仍**不暴露**窗口维（沿用 A 档 4 个 Rust 门面），不在本档开 `persistent-layer` 声明语法。
- [ ] **W6 多窗验证载体（判据 4 的前置）**：`huiyu-gui-example` 增一条「第二窗也显示 rail」的路径（经
  `navigate_to_view` 另开新窗 + `retain_persistent_on_window` 登记），并把 `scripts/verify_rail_overlay.ps1`
  扩出多窗分支：拖 A 窗改尺寸 → 采 B 窗 rail 条带像素，断言**不变位**（这是本档唯一能被像素证实的判据）。

**验收判据**

1. 单测：同 `ui_name` 在两窗 ⇒ 两条不同 `view_id`、各自 `win_w/win_h`；对 A 窗做 `resolved_rect` 重排后
   B 窗条目几何**逐字段不变**（串扰终判）。
2. 单测：`teardown_persistent_layers_for_window(A)` ⇒ A 的条目从实例表消失、B 的保留且
   `is_persistent(b_rail_id)` 仍为真（守卫不被误伤）。
3. 单测：单窗（`window` 恒同一 id）时集合与 A 档逐条一致 ⇒ **零回归**；`built_for(None)` 返回全部 ⇒
   热重载 / 无头路径不破（沿用 A 档 `RETENTION_TEST_LOCK` 那套串行 + 钉基准手法防并行 flaky）。
4. `cargo test -p huiyu-gui-core --lib` 全绿 + `cargo build -p huiyu-gui-example -p huiyu-gui-designer`；
   `scripts/verify_rail_overlay.ps1` **单窗分支仍 PASS**（不许为了多窗改动把 overlay 合成次序换掉）。

**边界与不做**：不做「每窗不同 rail 内容」（同 `ui_name` 同一份 DSL，只允许几何 / 高亮差异）；不做 rail
跨窗共享状态与同步高亮；不把常驻层重构为 `AppShell` / 嵌入式容器（那是另一桩结构性立项，与本条并列、
勿合并）；不动 M18 已归档的自由停靠 / 覆盖式语义；M15·C3 的拖把手改锚与厚度（`re_anchor`/`set_strip`）本档
仍按**当前窗**作用，不做「一次拖改全部窗」的多窗版。

**成本与风险**：改动集中在 `persistent_layer.rs`（结构 + 1 个过滤 API）与 `widget_factory.rs`（5 个入口的集合
来源）+ `app.rs`（destroy 一处回收；resize / nav 两处 A 档已就位）。风险最大两点：**W4 的销毁时机**（持错锁
⇒ ABBA，顺序反了 ⇒ rail 视图泄漏）与**实例数随窗口数线性增长**（`VIEW_REGISTRY` 条目、每窗首帧多一次整树
构建）——后者须靠判据 4 的 `HYGUI_PERF` 帧时无长尾来兜。

---

## M41 · 运行期态自述钩子（整树重建不丢态）（P1）——已完成（R1 已交付 2026-11-15，余 R2/R3 待迁评估）

> **触发来源**：用户报障（2026-11-14 designer 统计分析页 7 个子标签 `active-group: "stattab"`：点「危急值统计」后
> 内容页切过去了、高亮仍停在「工作量统计」）。根因不止 active-group 一处，而是**整个缺陷族**的冰山一角。
> **一句话目标**：把「整树重建不丢运行期态」从工厂里**逐组件手写快照对**改为**组件自述 + 一条通用递归**，
> 使新增有状态组件 / 容器时工厂零改动、覆盖面不再漂移。
> **优先级依据**：定 **P1** —— 这不是缺功能而是**静默缺陷族**：任何走到 `build_widgets_for_view_sync` 的属性变更
> （点选回调里改一处 `hidden:` 即触发）都会把 Splitter 折叠 / Collapse 展开 / DatePicker 选值 / Table 排序勾选 /
> Tab 选中页 / Input 光标 / Button `:clicked` 全部弹回初值，无告警、无 panic，只能靠肉眼走查发现。
>
> **交付记录归档（维护规则第 4 条）**：现状核实（2026-11-14 六条，含 `Video` 同名 inherent 对的撞名核实）/
> R1 三钩子与一条通用递归 · R1a 七件接入 · R1b 六容器覆写 · R1c 文档的落地明细 / 判据 1-4
> （含 872 passed 的当轮数字）已全部移入 →
> **[RoadmapFinished · M41 已交付部分](RoadmapFinished.md#m41--运行期态自述钩子整树重建不丢态p1已交付部分r1-三钩子与七件六容器2026-11-15)**。
> 本段只留 **R2 / R3 两条待迁评估项**。

- [ ] **R2 同类缺口待迁**：`TextArea`（`cursor` / `selection_start|end` / `cursor_visible`）、`Code`（`cursor_line` /
  `cursor_col`）、`RichEditor`（同族）—— 现均未覆写钩子，改造前后都不搬。迁前须逐件核实**是否真有绑定通道**
  （`usize` 在宏白名单内，`pub cursor: usize` 可能被生成了 `set_attr("cursor")` 臂 ⇒ 有通道者按铁律**不认领**）。
- [ ] **R3 手写对收敛评估**：`active-group`（跨件组态，记 `(group, active-value)` 而非 widget id，逐件自述会在同组
  成员间互相清零）与 Tab 数据驱动页（载荷是 `Vec<TabDynamicPage>` 且必须**先于**选中索引回注）**定案不迁**；
  `Video` 的同名 inherent 对、Tree / Select / SpeedDial / 滚动偏移 / Splitter 比例五对是否迁，待有实际痛点再评估
  （现都工作正常，为统一而统一只会新增回归面）。

**验收判据**：R1 的判据 1-4 已交付并归档（见上指针，含 2026-11-20 桌面腿首轮的 rail 基线像素
`#6f9bd8` 与 overlay 三条路径对照读数）；R2 / R3 属待迁评估，判据随本体开工时就地补。

**边界与不做**：不做「运行期态持久化到 settings」（跨会话是另一回事）；不认领指针瞬态（`is_pressed` / `is_hovered`）
与 Overlay 派生态（DatePicker `is_expanded` 只把标志置上会画出「看得见但点不动」的面板）；不给 `expand-all` 下
「折叠掉所有分支」这种边界加额外载荷位（会让**所有**树表都交载荷，代价不均衡，已作已知边界写进文档）；
**不新增 DSL 属性 / 事件 / tag** ⇒ 五处同步只动 ④（`ReadMe.md` §11.10），无 catalog / 工厂臂 / 演示页改动；
端到端不挂工厂级测（`build_widgets_for_view_sync` 需全局 view registry 夹具），由注册层契约测 + 实机闸门承担。

---

## M43 · Dropdown 下拉菜单（P2）——进行中

> **触发来源**：用户诉求（2026-11-16「仿照 Element UI Dropdown 新增独立下拉菜单组件」）。
> **一句话目标**：新增 `Dropdown` 组件——一个触发元素 + 一个浮层菜单面板，菜单项点击后派发 `@command`
> 事件并携带该项的 `command` 标识值，供业务侧按值分发动作。
> **优先级依据**：定 **P2** —— 现有 `Select` / `ContextMenu` / `SpeedDial` 各覆盖一档，但缺一个**通用的
> 「触发器 + 命令菜单」**组件；业务侧想让按钮点击后弹出「操作列表」并拿到被点击项的 command 值，
> 目前只能借 ContextMenu 绕路（需声明在 Window 根部 + 手动坐标传递）。
>
> **交付记录归档（维护规则第 4 条，三批）**：
>
> - [M43 已交付部分（D1-D7 一期，2026-11-16）](RoadmapFinished.md#m43--dropdown-下拉菜单p2已交付部分d1-d7-一期2026-11-16)：
>   立项原文（一期边界 / 与四个组件的分工 / 现状核实五条）/ D1-D7 交付实况表（逐项源码锚点）/
>   判据 1-8 实测状态 / 偏差登记七条；
> - [M43 余项核销（2026-11-18）](RoadmapFinished.md)（章正文随 2026-11-20 事故丢失，仅标题可考）：
>   X1 贴屏翻转与夹取 / X2 面板限高与滚动
>   （绘制高==命中高）/ X3 `separator` 定名 / X4 触发器 `icon` 口径（⚠ 病历前提证伪，只做了口径统一）/
>   X5 文档按实签改写，外加本轮新发现的 **X9**（鼠标移动路径上**完全没有** Dropdown 臂 ⇒ 面板项恒不高亮、
>   `trigger: "hover"` 永不展开），并顺手核销一处 master 既有门禁红（`DatePicker.icon` / `icon-size` 工厂未读）；
> - [M43 余项批次 X6 与 X11（2026-11-18 交付）](RoadmapFinished.md)（章正文同样随该事故丢失，仅标题可考）：
>   `@command` 派发链四条腿的常驻门禁；ScrollView 滚动不收起内嵌 `Dropdown` 面板的病例修复
>   与 `dropdown.md` / `scrollview.md` 两处文档纠误。
>
> 本段只留**未完成 `[ ]` 项**——下列每条在归档章都有对应的源码级依据，不得当作「已按立项交付」。

- [ ] **X7 演示页形态待定**：立项要求独立演示页 `ac/dropdown` + `launcher.ui` 入口，实交付为
  `all_components` 页的**分区 fragment**（`assets/ui/ac/dropdown.ui` + `src/view/all_components.rs`）。
  是否升格为独立 view **由用户定**；现有分区已可手测，且已有常驻门禁
  `example_dropdown_page_matches_factory_semantics` 钉住它与工厂口径一致。
- [ ] **X8 `command` 借用 `ContextMenuItem.shortcut` 字段（技术债）**：`item.shortcut = Some(command)`
  （`widget_trait.rs:18456`）点击时再取回。一期可用，但与 ContextMenu 的「行尾快捷键提示」共字段
  ⇒ 若日后 Dropdown 要显示 shortcut、或 ContextMenu 要按 command 派发，两处互相覆盖。
  独立数据字段（`ContextMenuItem::command` 或 Dropdown 自有项类型）为正解，待排期。
- [ ] **X10 catalog 两处按名判定的盲区（余项批次取证时发现，未动）**：
  ① 门禁 `every_catalog_attr_is_consumed` 是对工厂源码的**纯文本搜索** `FACTORY_SRC.contains("\"attr\"")`
  （`catalog.rs:1165-1189`）⇒ `icon` 这类通用属性名只要在**任何**工厂臂出现过就算「已消费」，
  真正没读的 `DatePicker.icon` 抓不到（本轮是靠专有名 `icon-size` 才暴露）。
  ② `guess_kind` 按属性名全局判类，`separator` 被归为 `AttrKind::Url`（沿 Breadcrumb 的用法），
  而 `DropdownItem` / `MenuItem` 的 `separator` 是 **bool** ⇒ 设计器侧属性分类会给出错的编辑器。
  正解是「按 `(tag, attr)` 二元组判定 + 逐 tag 的 kind 表」，改动面波及设计器，待排期。
- [ ] **X12（观察项，本轮只登记、未修未实测）Tab 页没有浮层冒泡通道**：`grep` 取证 ——
  `take_pending_overlay()` 的 7 个调用站点**全部**是 ScrollView；`tab.rs` 里 `dropdown::Dropdown` 零命中、
  `InnerSelectOverlayReq` 零命中，页内件的 Select 臂只做失焦/悬停清理。⇒ 把 `Dropdown`（以及 Select / DatePicker
  等浮层类件）**直接写在 `TabPage` 里**（不套 ScrollView）时，容器侧无 Overlay 注册/注销通道可走。
  现有示例与业务页一律 `TabPage { ScrollView { … } }`，故该形态是否真的不可用**未实测**（需一条端到端用例定生死：
  是直接不可点、还是被注册表 `find_expanded_dropdown` 兜底臂接住）。修法与 ScrollView 同构（`pending_overlay` +
  宿主代标脏 + 滚动/切页收起），改动面在 Tab 的事件转发链，待排期。

**验收判据**：判据 1-8 的逐条实测状态已归档（见上指针）。另，演示页「靠右缘弹出」在本仓夹具上
**结构性不可达**（`ac/dropdown` 的 `dd_edge_right` 右缘恒距窗口 40px，到不了夹取门槛）⇒ 已转列
[M103 · G6](#m103--回测期暴露的框架与工装缺口p12026-12-05-自-m90-摘出) 在册，勿按「判据 2 已真机证实」引用。

**边界与不做**：
- **不做级联子菜单**（M43 一期）：`DropdownItem` 内嵌套 `DropdownItem` 子节点的级联展开
  留给后续里程碑（ContextMenu 已有级联能力，但 Dropdown 的锚定方位与级联方向组合更复杂，
  一期不背这个复杂度）。
- **不做自定义触发器插槽**：触发器一期固定为 Button 外观（`label` + `icon`），不支持
  「任意子件作为触发器」（需要 `default` slot 机制，**原属 M28 自定义组件契约范畴 ⇒ M28 已于
  2026-11-20 明确不做，该范畴永不实现**，本条边界就此转为长期定案）。
- **不做 Checkbox / Radio 菜单项**：`MenuItemType` 已有变体但 Dropdown 一期不消费，
  待有实际业务场景再接入。
- **不做动画过渡**：面板展开/收起为即时显隐，不接 M26 的 `VisualState` / `ImplicitAnimation`
  （一期先保证功能正确，动画体验后续优化）。
- 五处同步 ⑤ 演示页不挂截图基线（Dropdown 无固定像素锚点判据，靠功能走查）。

---

## advice 驱动批次（外部 ecg-mis 台账 · M44–M69）——进行中（第二批已交付 + 真机走查已取证 + §31 衍生两缺口已修，余编号补齐与业务侧回退收尾）

**触发来源**：外部业务仓 `ecg-mis` 还原原型时登记的框架缺口台账 `advice.md`（维护规则第 2 条的「用户诉求」），
**非本仓自发立项**。源码注释里的 `Mxx·Hx（advice §N）` 即该批次编号，**与本文件自有编号至少在 M34 与 M43 两处重号**
（本文件 M34 = 样式与视觉能力补齐、M43 = Dropdown；注释 `M34·H1–H5` = 浮层宿主 HostScope、`M43·H3` = advice §6），
且 **H 号自身也重号**（`M34·H3` 孤儿浮层自愈 vs `M43·H3` Tab click）⇒ 引用时**以 `advice §N` 为唯一可靠键**。

该批次自 M44 起从未登记进本 Roadmap，**2026-11-17 按维护规则第 1/4 条补录**；编号映射（22 条，含 1 条属外部仓）、
逐条框架落点、M66·H26 浮层位置词表 / M67·H27 窗级模态的落地明细、门禁测试名与回归读数、
**第二批 12 条闭环小结**（含顺带修掉的 `asset_image` 竞态）、§31 业务四档 + 消息中心功能档的真机走查结论、
§31 衍生两条（M68·H28 动态建窗入队未唤醒、M69·H29 整树重建冲掉命令式灌数）的交付正文，以及
[真机端到端走查读数（2026-11-17 Windows 桌面 · 200 DPI）](RoadmapFinished.md#真机端到端走查读数2026-11-17windows-桌面--200-dpi)
已全部移入 →
**[RoadmapFinished · advice 驱动批次补充](RoadmapFinished.md)**（该章正文随 2026-11-20 事故丢失、仅标题可考；
同文件的 [advice 驱动批次 M44–M67 已交付部分（2026-11-17 补录）](RoadmapFinished.md#advice-驱动批次-m44m67外部-ecg-mis-台账已交付部分2026-11-17-补录)
正文完好，编号映射与 M66/M67 两条落地明细都在其中）；
取证、建议原文与业务侧绕过回退动作在外部仓 `ecg-mis/advice-finished.md`（§1~§33 已全部归档）。

> ⚠ 下面 `[~]` 两项**不是真机回测项**（一是台账编号对账、一是外部业务仓收尾），故**不随 2026-12-05
> 授权结清批次关闭**；本批 `[~]` 真机待验项已全部结清并随 M90 章归档。

**未完成项**

- [~] **编号补齐**（2026-11-17 第二轮对账，**扫全三仓** huiyu-gui / ecg-mis / huiyu-db-mapper）：
  已取证两条 —— **`M47·H7 = advice §11`**（`application.md §10` 正文标号 ↔ 台账 §11 的 ✅ 块反向指回该章）、
  **`M61·H21 = advice §10` 的 DML 行数问**（先前判「查无」是因为只扫了框架仓；标记在业务仓 6 处注释，
  落点 huiyu-db-mapper ⇒ **属排除范围**，本仓无交付物）。映射表已补登入归档。
  **仍查无：`M46`（H6）/ `M64`（H24）** —— 三仓 `.rs/.md/.ui/.toml/.ps1/.py` 全量扫描仍零标记
  ⇒ 保持待补，**不臆造映射、也不补齐成看起来连续**（需台账历史版本或当时会话记录）。
  ❗ 另发现重号面比原记的大（M34 也重号、H 号自身重号、本 Roadmap 里程碑内部子项是第三套 H）
  ⇒ 对账时字面搜 `H6` 会命中 M32 手势层子项，**不可误认**；详见归档「编号对账」一节。
- [~] **业务侧绕过回退**（外部仓，用户已拍板「全量按台账口径 / 只改不 commit」）：§21/§22/§25 核实早已回退、§33 26 处 Dialog 改 center、
  §30 删 81 颗转发壳、§31 两片段收敛模态窗 + 删旧片段（真机四档已复证）；§17 判不可回退、§24 判无需回退。余：业务仓 cargo check + 台账回写（不 commit）。
  各条回退动作写在 `ecg-mis/advice-finished.md` 对应节顶部的 ✅ 复核块，台账见该仓 `roadmap.md` §12。
- [ ] **advice 批次与本 Roadmap 的编号体系统一**：两套 M 号重号易误读，是否把 advice 批次改挂独立前缀
  （如 `A-Mxx`）或并入本 Roadmap 连续编号，待拍板；改动须同步全仓源码注释里的溯源标记。

**边界与不做**：
- **不做系统级模态**（不调 `EnableWindow` / GTK modal hint）：拦截只在框架输入链的两个漏斗，
  OS 仍会把焦点派给父窗，父窗标题栏的最小化/关闭按钮不在拦截范围。
- **模态只在真新开窗口时成立**：目标根不是 `Window`、`navigate_to_view_in_place`、Android 单窗口、
  Web 新标签页四种情形无父窗可挡 ⇒ 忽略声明并按 ui_name 去重告警一次，其余行为逐字不变；
  这些场景要挡底层请用页内 `Dialog { modal: true }`。
- **浮层位置只认单一权威 `huiyu-gui-ui/src/tree/locate.rs`**：不得在组件侧另写一套 position 计算
  （本轮曾在 `dialog.rs` 重复实现 133 行，已完整回退、该文件净零改动）。
- §10 / §26 / §28 属 **huiyu-db-mapper**（另一仓库），用户明确排除，不在本仓交付范围。

---


## M103 · 回测期暴露的框架与工装缺口（P1，2026-12-05 自 M90 摘出）

> **触发来源**：M90 真机测评（桌面腿第一至第九批 + 2026-11-26 环境复证）取证过程中顺带发现的**真实缺陷**。
> 它们不是「待验项」，而是已经证伪或已经咬人的缺口 ⇒ **不随 2026-12-05 授权结清批次关闭**，特摘出另立本章。
> **一句话目标**：让这六条在 M90 整章归档后仍然在册，避免随批静默丢失。（⚠ **2026-12-09 又入一条 G7**、
> 属门禁复跑而非真机回测发现 ⇒ 本章现七条，标题里的「六条」不改以免断链。）
> **优先级依据**：定 **P1** —— G1 / G4 / G5 直接决定「下一轮测试还能不能做真机取证」；G2 / G3 是已登记的
> 框架半成品，在业务侧表现为「设了不生效 / 写了不展开」的静默缺陷（本仓最忌讳的形态）；G6 会让观感判据
> 被误读为「已验」。

- [ ] **G1 · `--hy-start-view` 对非 `Window` 根页直接 panic**：`handler.rs::start_view` 断言
  `root must be Window tag, but found: VLayout`，而 `huiyu-gui-example` 的**全部组件演示页**
  （loader / dropdown / modal / table / list_tree …）根节点都是 `VLayout` ⇒ 框架保留位对这些页**完全不可用**，
  取证只能经 launcher 导航（多一层失焦与坐标漂移）。修法：非 `Window` 根时**降级为「首帧后导航」+ 一条 `warn!`**、
  禁止 panic；或明确该断言语义并让示例页统一以 `Window` 包裹根（两条路线二选一拍板）。
- [ ] **G2 · 宿主内部件的 `height` 类布局属性只做半**（M90「缺口 A」未覆盖面）：内部件经 `set_attr` 改的只是
  **自身矩形**、**不回流父级重排** ⇒「卡片展开把下方内容顶开」这类效果仍需宿主重排才成立
  （与 `opacity` 同性质，已转列「未接线」登记）。
- [ ] **G3 · `StackLayout` 建件只接了六家自绘宿主**（M90「缺口 D」未覆盖面）：ScrollView / Dialog / Drawer /
  FloatLayout / Splitter / Tab 已接，`list.rs` 的行模板测量族站点结构不同、未接叠放族 ⇒
  **List / Tree / Table 行模板内直写 `StackLayout` 仍不展开子件**（历轮真机复测只覆盖 ScrollView 站点）。
- [ ] **G4 · 桌面取证工装不可用**（原 M90「取证工具链缺口」整条）：
  ① `scripts/verify_rail_overlay.ps1` 采样原点跳变读出纯黑、`verify_floating_position.ps1` 直接红在入口
  （`row-0 entry buttons (184x22) not found in render log`）——两处症状原样仍在，新配方 `verify_m93_perf.ps1`
  的「坐标全部从运行时日志现取 + 每次 click 前统一前台化」口径**未回灌**；
  ② 2026-11-26 复证**无任何可用像素通道**：`Graphics.CopyFromScreen` 任意尺寸抛「句柄无效」
  （`GetInputDesktop()=0`）、`PrintWindow` 对本应用返回纯白/纯黑（桌面后端走 **wgpu GPU 交换链**合成，
  GDI 读不到帧缓冲），且本构建无 `Button::render` 绝对矩形日志 ⇒ 既有脚本的硬编码标定不可复现。
  修法方向：加**取证档 CPU softbuffer 构建开关**（绕开交换链）或在 `render-wgpu` 补一条 readback 出口；
  坐标一律现取、点击前统一前台化。
- [ ] **G5 · 取证脚本不进版本**：`.gitignore:8` 的 `*.ps1` 使历轮全部取证脚本（含 `verify_m93_perf.ps1`、
  `verify_m92_visual.ps1`）只存在于本机、换机不可复现 ⇒ 销项依据只能落在
  `target/**/leg/{report.txt,readings.txt}`。是否纳入版本（改 `.gitignore` 或迁 `scripts/` 白名单）
  **属仓库级策略、需单独拍板**，本条只登记不擅改。
  **2026-12-05 本批核实补一条**：曾入版本的两支真机 A/B 脚本 `scripts/huiyu_ab_driver_v4.py` /
  `scripts/parse_perf_v4.py` 已随「整理文件夹」提交 `ff9267d` **整目录删除**（`scripts/` 现已不存在），
  而 [CpuPerfReport.md](CpuPerfReport.md) §2.1/§6 原本按在册引用它们 ⇒ 真机复现当前只能靠 git 取回
  （删除前最后一版的取回命令已就地补进该报告 §6）。销项本条时须一并处置「脚本回灌入版本 + 报告引用指向实际路径」。
- [ ] **G6 · 演示用例名不副实**（M43 桌面腿第六批顺带钉死）：`ac/dropdown` 的 `dd_edge_right` 父 HLayout 为
  `justify-content: end` + 38px 内边距、面板宽恒等于触发器宽 ⇒ 右缘恒距窗口 40px，**永远到不了**
  `vw−pw−4` 的夹取门槛，「靠右缘弹出」在这份演示页上**结构性不可达**（横向夹取逻辑本体由单测
  `dropdown_panel_rect_adheres_to_viewport` 兜底）。修法：改夹具使其真能贴到夹取门槛并同步演示文案。
- [x] **G7 · 一横切闸位改完未复跑工作区门禁，把旧常驻单测留在红态**（2026-12-09 跑 M101·G0 门禁时撞见、
  本批已修）：提交 `6196557`（advice §8.1）给 `WidgetRegistry::get_input_bindings` 加了「`Input` 只在
  `editing` 闩位已置（用户真改过框内文本）时才参与 widget→model 反写」这道闸（`widget_trait.rs:12087`），而同批**没复跑工作区门禁**
  ⇒ 既有的 `advice7_state_tests::lock_contention_notes_pending_and_unregister_reclaims`（§7.1 的端到端钉子）
  仍按旧口径直接给 `input.text` 赋字段：快照变空 ⇒ `note_pending_input_sync` 按「空快照不建条目」早退
  ⇒ 断言 `left: None`，**单跑与全跑同红**（非并发抖动）。修法已落：**只改测试夹具**、走编辑原语
  `input.insert_str("…")` 置闩（与 §8.1 自带回归 `untouched_input_never_writes_back_to_model` 同一口径），
  生产代码零改动，复跑 1356/0/4 绿。
  **为何已修仍留册**：本条真正的缺口不是那行断言，而是「**改一个被多处消费的横切闸位（`editing` 这类）
  却只跑自己新写的回归**」⇒ 旧常驻单测可带着红进 HEAD。本仓同类纪律缺口已是第三次出现（§6 第 2 条的单测
  基线失效、G4 取证工装不可用、本条），故按维护规则第 3 条就地留例：改横切闸位一律跑
  `cargo test --workspace --exclude huiyu-gui-designer --exclude huiyu-gui-example`。

**验收判据**

1. G1：`--hy-start-view ui/ac/loader` 在 VLayout 根页不 panic 且真落页（留一条降级 `warn!` 日志）；
2. G2 / G3：各补一条无头金标（宿主重排回流 / 行模板内 `StackLayout` 展开子件），**修复前该金标必须为红**；
3. G4：至少一条像素判据在工装上自动跑通（非人工读图），旧脚本回灌后 `verify_rail_overlay.ps1` 单窗分支恢复 PASS；
4. G5 / G6：拍板或改夹具后就地 `[x]` 并按维护规则第 4 条整章归档；
5. G7 已于 2026-12-09 就地 `[x]`（测试侧），故它**不参与**本章「在册待复现」的六条口径，不得拿它当本章未收尾的证据。

**边界与不做**：不改 `.gitignore`（G5 只登记、等拍板）；不为 G4 引入外部截图依赖（与「零 C/FFI」取向冲突，
要引须单独立项）；G2 若需改布局引擎主循环做回流，另立条目，不在本条顺带扩面。

---


## M104 · 流媒体接入（拉流渲染 / 摄像头推流）（P2，2026-12-05 立项）

> **触发来源**：用户诉求（2026-12-05「服务端有推拉流服务器（RTMP / WebRTC / SRT），应用端需要拉流→解码→上屏、
> 采集摄像头→编码→推流；**这不是 Video 组件的职责**，整体作为待办事项记入 Roadmap，本轮不实现」）。
> **取证口径**：本章涉及的实测数字与缺陷证据**原**以仓库根的一份流媒体建议文档为唯一出处，
> **该文档已于 2026-12-08 删除** ⇒ S1 的论证 / 三层负对照 / 验收读数改以
> [RoadmapFinished · M104 已交付部分（S1）](RoadmapFinished.md#m104--流媒体接入s1-gpu-纹理陈旧命中修复2026-12-06-交付已交付部分)
> 为唯一出处；GPU 分段实测（原 §4.2）与复跑命令（原 §4.4）需要时**现跑现取**——工装是
> `wgpu_render.rs` 的 `#[ignore]` 用例 `perf_probe_gpu_frame_path`：
> `cargo test -p huiyu-gui-render-wgpu --release -- --ignored --nocapture perf_probe_gpu_frame_path`
> ⇒ 本章**不重复登记读数**，只登记待办、复用关系与验收判据。
> ⚠ **行号基线（2026-12-08 校准）**：本章原登记的行号在 **M101·G0 插桩批次**之后已全部漂移
> （`wgpu_render.rs` 逐段 +6~+107 非均匀、`app.rs` 统一 +81），本批已按**实测现行号**逐条改准：
> `request_redraw_dirty` `:2136`→**`:2217`**、`request_redraw_dirty_for_view` `:2109`→**`:2190`**、
> `coalesce_mouse_events` `:394-518`→**`:406-520`**、NV12 探针 `:3738/3746`→**`:3856-3872`**、
> `create_image_texture` 的 `Rgba8Unorm` `:1113`→**`:1119`**。后续再动这两个文件须同步复核；
> 锚点存疑时一律以 `Select-String` 命中的符号行重新测定，不得沿用本表旧值。
> **职责边界（用户定案，不得越界）**：**框架不做编解码、不做协议栈**。ffmpeg / MediaCodec / AVFoundation /
> WebCodecs 与 RTMP / WebRTC / SRT 会话全部由应用侧自行引入；框架只负责「接解码后的帧（RGBA8 / NV12 / …）
> → 纹理 → 缩放 → 裁剪 → 合成 → 上屏」，以及「提供摄像头采集帧出口」。
> **交付记录归档（维护规则第 4 条）**：**S1 · GPU 纹理陈旧命中修复**已于 **2026-12-06** 交付，
> 落地明细 / 方案取舍（为何不走 `ImageData` 加 `gen`）/ 正确性论证 / **三层负对照**表 / 验收读数 /
> 偏差登记五条已全部移入 →
> **[RoadmapFinished · M104 已交付部分（S1）](RoadmapFinished.md#m104--流媒体接入s1-gpu-纹理陈旧命中修复2026-12-06-交付已交付部分)**。
> 本段只留 **S2–S7**，S1 的判据与复跑命令以上述归档章为准。
>
> **优先级依据**：定 **P2** —— 拉流 / 推流是**新能力**而非已证伪缺陷，且强依赖应用侧解码库选型（未定）。
> 其中 **S1** 立项时是**已实测复现的画面正确性缺陷**（GPU 纹理陈旧命中，18 组采样 7 组命中 ≈39%），
> 故当时**建议随 M101·G5 提前处置、不必等本里程碑排期**；该条已于 2026-12-06 按此提前单独处置并归档
> （依维护规则第 3 条在此留原因，改优先级与拆章处置均系用户指令「先执行 6 的推荐 Surface 组件优化」触发）。

**与 M101 / M102 的复用关系（禁止重复立项）**

| 本章条目 | 复用的在册项 | 不在 M101 另开一条的理由 |
|---|---|---|
| S2 接帧降本（同列的 S1 已交付并归档，见上指针） | M101 §5 **G5 · 图像上传池化 + 预乘下沉**（现 **`[~]`**：2026-12-06 随 [M105](#m105--独立呈现面视频--摄像头帧的流层旁路p12026-12-06-立项并同日交付-p0) P0 同批落地「纹理复用池 + 零拷贝上传」，验收「连续 300 帧视频页 `create_texture` 次数为 0」以探针 12 帧/档「仅新建 1 块」间接闭合；**预乘下沉 shader 仍未做**，且 4K `stream` **未达** M105·P0 立项时定的 ≤12ms 目标，读数见本文件 §5 G5） | G5 的落点 `upload_texture`／现拆成 `acquire_texture` + `write_image_pixels`（`huiyu-gui-render-wgpu/src/wgpu_render.rs:1098/1158`，2026-12-08 校准）就是流媒体上屏的同一函数。⚠ **S1 没有替 G5 销项**：它只做到「持 `Weak` 判活 + 每 flush 回收 + 192MB 上限」；真正做池化的是 2026-12-06 的 M105 批 ⇒ G5 转 `[~]`，S2 剩余的降本（预乘下沉 + 4K 数值达标）仍落在它身上 |
| S2 的色转 / 预乘下沉 shader、满幅落帧固定开销 | M101 §4 **G6 · 瞬态图像逐帧建纹理**、**G4 · 每 flush 全屏 MSAA→resolve→合成** | 两条已把 4K 高频上屏的根因登记在册；YUV 只是新增一条管线分支，**不动** pass 编排，不构成新瓶颈项 |
| S3 交帧即刷 | core 现成入口 `Application::request_redraw_dirty()`（`huiyu-gui-core/src/app/app.rs:2217`，pub；**M105 P0 的交帧契约已在用它**） | 标脏通道**已存在**，本章只涉及**可见性与语义**（`request_redraw_dirty_for_view` 正主现为 `pub(crate)`，`app.rs:2190`；⚠ 但 `global_api::request_redraw_dirty_for_view`（`common/global_api.rs:1271`）**已是 `pub` 且经 `lib.rs:30`→`common/mod.rs:20` 对外可达** ⇒ 本条是「门面正主提 pub + 文档」而非新增能力），不是性能项 |
| S5 采集帧出口 | M102 的提交面口径（present 段）不在本章范围 | 桌面 `Surface` 是命令双缓冲、非独立 scanout（实测结论，论证见 [RoadmapFinished · M105](RoadmapFinished.md#m105--独立呈现面流层p0-已交付部分2026-12-06-交付)）；独立呈现面已另行立项 **M105** 并交付 P0，见下「边界与不做」 |

**条目**

- ✅ **S1 · 先修 GPU 纹理陈旧命中** —— **已于 2026-12-06 交付并整条归档**（见上「交付记录归档」指针），
  本文件不再重复登记判据与读数。一句话结论：**实际走的是第三条修法**——`image_cache` 的值改持源像素
  `Weak`，命中须同时过 `strong_count() > 0` 判活闸，外加每 flush 批量回收与 192MB 容量上限；
  立项时登记的两种（① 键里加内容版本 ② ＝G5 纹理池化）**均未采用**，故 **M101·G5 仍保持 `[ ]`**。
- [ ] **S2 · 接帧像素格式契约扩展（NV12 + GPU 色转）**：框架现契约**只有 RGBA8**——`Rgba8Unorm` **硬编码三处**
  （`wgpu_render.rs:1119` 在 `create_image_texture` 内、**流层 `stream.rs:707` 在 `StreamHub::make_slot` 内**、
  `render3d/texture.rs:32`），全仓 `render-wgpu` 内
  **无任何 YUV/NV12 实现**（M105 P0 只在探针里加了能力探测：`wgpu_render.rs:3856-3872`，只 `info!` 打日志、不可断言），device 也未申请 `TEXTURE_FORMAT_NV12`（实测本机 adapter **支持**、device **未申请**）。
  落地：新增 YUV 多平面纹理 + WGSL 色转分支（BT.601/709/2020 与 limited/full range 走 uniform，不再硬编码定点）；
  **必须**运行时探测 `adapter.features().contains(TEXTURE_FORMAT_NV12)` 并保留 RGBA8 回退——
  `request_device` 共**五站点**须逐处条件化（`window_parts.rs:64` 桌面、`window_parts.rs:136` wasm **一律不加**、
  `render3d/mod.rs:879`、`wgpu_render.rs:2983`、`stream.rs:904` 无头）：**无条件追加该 feature 会让不支持的驱动连 device 都建不起来**。
  **验收（2026-12-08 拆成三条，原句把三件事混在一句里）**：
  ① **字节数**——4K 单帧上传量 33.2MB → **12.4MB**（`w·h·1.5`，1/2.67）；此条可纯计算钉死、不依赖读数；
  ② **上传段耗时**——`upload_cpu` 中位相对**同批重测的 RGBA8 对照档**下降 ≥40%。⚠ 分母**不得**再用
  那组 **15.2-24.2ms** 的旧数：它**采于 S1 修复之前**，修复后同页 `stream` 列反升（31.8-39.0 → **42.3**），
  拿旧数当基线会凭空造出「达标」；
  ③ **后端矩阵**——`WGPU_BACKEND=vulkan|dx12|gl` 三档与 RGBA8 回退档截图通过（gl 档多半不认 NV12，
  回退必须**静默**、不得 warn 风暴）。
  ⚠ **跨章依赖（2026-12-08 用户定夺「真做全屏 4K 上屏」时一并登记）**：本条只覆盖**上传段**降本；
  「全屏 4K 整帧流畅」的剩余大头是 **M101·G4**（每 flush 全屏 MSAA→resolve→合成，见本文件 §4），
  而 G4 的排期又被 **M101·G0 真机读数**卡住 ⇒ **S2 判据不得写成整帧指标**，整帧达标随 G4 另账结清。
  ⚠ **2026-12-09 更新**：那个卡点已解除（G0 取证销项，见 [CpuPerfReport.md](CpuPerfReport.md) §5.4），§5 末
  「排期结论」也把 **G4 列为首位建议**——但那是**据读数的建议、未经用户拍板** ⇒ 上面「整帧达标随 G4 另账结清、
  S2 判据不写整帧指标」这两句**照旧生效**，不得拿「G0 已取证」当「G4 已排期」引用。
  开工前置与批次拆分见下「实施计划（2026-12-08 分批）」批次 2。
- [ ] **S3 · 交帧即刷（把 33ms 轮询改成事件驱动）**：解码 / 采集线程交出帧后**不做任何主动通知**
  （全仓 `video.rs` / `camera.rs` 零 `RenderDirtyRequest`），画面只能等下一个 `LoadingTick`
  （`huiyu-gui-platform-desktop/src/lib.rs:139-147`，33ms 常量在 **:142**，**无对外旋钮**）⇒ 有效上屏 ≤30fps。
  落地（**2026-12-08 定夺 = 「提 pub + 写清多窗路由」**）：把 `request_redraw_dirty_for_view`
  （`app.rs:2190`，`pub(crate)`）提为 `pub` 并补多窗口路由文档，或提供「帧序号变化即标脏」的组件侧钩子。
  ⚠ **本批实测校正一条现状**：`global_api::request_redraw_dirty_for_view`（`common/global_api.rs:1271`）**早已是 `pub`**
  且经 `lib.rs:30 pub mod common` → `common/mod.rs:20 pub mod global_api` 对外可达（designer 已在用它，
  `designer/src/view/designer.rs:800`）⇒ 本条**不是新增对外能力**，真实工作量只剩「门面正主提 pub + 一段口径统一的
  文档 + 一次代价登记」。四条入口须在文档里一次讲清：
  `request_redraw_dirty()`（`:2217`，打**当前活跃窗口**）、`request_redraw_dirty_static()`（`:2251`，同口径的零 panic 静态版）、
  `request_redraw_dirty_for_view()`（`:2190`，经 `get_window_id_by_view_id` 精确命中所属窗口）、
  `get_current_window_id()`（`:2331`，优先焦点窗口）；两步交帧契约见 `global_api.rs:1312`。
  **验收（2026-12-08 改写）**：高帧率源在 GPU 档实测上屏帧率不再被 33ms 地板压住（用现成夹具
  `ui/ac/m105_stream_probe` 的交帧路径即可取证）；`LoadingTick` **保持不删**（`camera.rs:565 has_active` 仍需它给
  权限等待期保活），口径改为「**事件优先、tick 兜底**」；且 `RenderDirtyRequest` 仍被
  `coalesce_mouse_events`（`app.rs:406-520`，注释在 `:393`，折叠臂在 `:468/:509`）折叠为**至多一条**——
  **不得**退化成每帧一次全量重绘（须配一条无头钉子：连投 100 条 dirty 只出 1 条）。
  ⚠ **代价登记**：`_for_view` 提 `pub` 后，「后台线程请求重绘」自此成为**对外契约**（该方法只 `send` 一条
  `UiMessage`、不触 GPU 不取窗口锁，故线程安全；但自此不得随意收窄其可见性）。
  ℹ **M105 P0 已把「交帧即刷」在流层路径上做实**（`push_frame` 受理 → 显式 `request_redraw_dirty()` →
  两级门放行，见[归档章「交帧契约」段](RoadmapFinished.md#m105--独立呈现面流层p0-已交付部分2026-12-06-交付)与夹具页 `ui/ac/m105_stream_probe`），但 `Video` / `Camera` **组件**
  仍靠 33ms `LoadingTick` 轮询、`_for_view` 可见性未开 ⇒ 本条**保持 `[ ]`**，可复用的部分是那条契约本身。
  **不做**：不给 33ms 加对外旋钮（原口径不变）。
- [ ] **S4 · 拉流 → 解码 → 上屏（配置面与样例）**：形态为「应用侧 SDK 拉流并解码 → 出 RGBA / NV12 帧 →
  走 S6 载体上屏」。框架侧要定的**只有配置面**：拉流地址属性、断线重连 / 超时 / 暂停的事件回投口径，
  以及与 `Video::src` 的职责分离（**不得复用 `Video` 组件承载拉流**；原内建「远程点播」的 `sys-hls` feature
  已于 2026-12-07 整条移除——拉流不属于 GUI 职责，`Video::src` 在原生端仍只读本地文件）。
  ✅ **载体已就绪（2026-12-08 实测，决策「复用 Surface 流层，不并 A3」）**：`Surface` 的 DSL 流层绑线**早已随
  M105 P0 交付**——`catalog.rs:154` 的属性对里有 `"stream"`、`surface.rs:537 attach_stream` / `:601 stream_handle`
  （`:701` 自动挂、`:755` 属性臂）、`global_api.rs:850 surface_stream_handle`、`widget_factory.rs:2729/2746`
  ⇒ 本条**没有载体阻塞**，样例页直接写 `Surface { stream: "true" }` + `surface_stream_handle("id")` 即可，
  不需要等 M105·A3（A3 的余项只是 `Camera`/`Video` 组件接线）。
  **验收**：example 新增一页拉流演示（`src/view/m104_pull_stream.rs` + `assets/ui/ac/m104_pull_stream.ui`，
  仿 `m105_stream_probe.rs:89` 的 `#[view(...)]` 并登记进 `view/mod.rs`；地址可填、可断线重连），
  预览档按 S6 的降采样口径跑通；帧源用**内置合成图案**（棋盘滚动 / 彩条），
  该页**不引入任何协议依赖**（协议在应用侧样例 crate 内自引）。
  ⚠ **待拍板 ③**：「拉流地址属性」是否真要在框架 DSL 上落一个属性（倾向**不落**——地址属应用侧 SDK 概念，
  框架只登记事件回投口径），见下「实施计划」小节末。
- [ ] **S5 · 摄像头采集 → 编码 → 推流（帧出口与预览解耦）**：现 `Camera` 只出「预览帧」，缺**喂编码器的原始帧出口**
  与「预览分辨率 ≠ 编码分辨率」的正式契约。⚠ **2026-12-08 实测校正（原登记的 `camera.rs:876-889` 只是链路的一半）**：
  `preview_target` 在 **`:552`**、`downsample_rgba` 在 **`:876-889`**、`tick_paint_all` 在 **`:576-645`**；
  桌面 nokhwa worker **已经在降采样之前**把原始分辨率帧喂给了分流口（**`:818-820`** `recorder.feed(&rgba, fw, fh, ts)`），
  但入库给 UI 的 `CameraFrame` 是**降采样后**的那一份（**`:844-853`**），而对外只有 `capture`（`:314`）/ `read`（`:321`）
  两个入口 ⇒ 真实缺口是「**对外的编码尺寸帧出口**」，**不是**「没有分流机制」（分流机制已存在、只是内建录像器专用）。
  好消息：`CameraFrame` 已带 `timestamp_us`（`:55`）与 `frame_seq`（`:78`，对外读口 `:329`）⇒
  「含时间戳 / 序列号」的判据**不需要新增字段**，只需换/加出口。落地：登记采集帧回调（或 `capture_full` 一类
  未降采样读口）、把 `preview_target` 的「建议而非命令、后端可忽略」语义文档化。**编码与推流协议本身不在框架内。**
  ⚠ 别把 S2 与 S5 混谈：摄像头路的色转是 **CPU 侧**由 nokhwa 做的（`camera.rs:924 nv12_to_rgb`），
  S2 的 GPU 色转**不覆盖**这条链路。
  **验收**：同一摄像头源可同时驱动「UI 预览（降采样）」与「编码喂帧（原始分辨率）」，且后者不阻塞 UI 泵
  （判据口径复用 `camera.rs:173-175` 已登记的「回调里禁长等待」——UI 消息循环单线程，任何阻塞冻整条循环）。
- [ ] **S6 · 上屏载体定案回写组件文档**：结论已定（**`Surface` + `Shape::Image(ImageData::new_premultiplied)`
  保持**；`Image` 组件**不可用**——`scaled_cache` 按 `(dst_w, dst_h)` 建键，内容换了键不变 ⇒ 高频帧必残影；
  `Canvas::draw_image` 可行但要多付一次 CPU 预乘、且**不绕过**纹理缓存）。
  待办是把它回写进 `huiyu-gui/documents/{zh,en}/camera.md`（zh 158 行 / en 192 行）并同步
  `documents/{zh,en}/video.md`（199 / 165 行）的职责边界；顺带在 `documents/{zh,en}/surface.md`（400 / 404 行）
  补一段 DSL `stream` 属性（载体已随 M105 P0 落地，文档尚缺）。免得后来者按「`Image` 也能贴帧」写业务。
  **验收**：文档明写三条载体的可用性。**zh 与 en 必须同批落地**（禁止只改一边造成双语漂移）。
  **前置「必须先修 S1」已随 S1 交付而解除**（2026-12-06），故本条现在可直接开工；回写时须同时写明
  「GPU 纹理陈旧命中已修」这一新前提（修复论证 / 三层负对照见上「交付记录归档」的 M104·S1 章），
  以及「高频上屏的正解是挂流层（`stream: "true"`）」这条更新后的载体结论。
- [ ] **S7 · 端到端延迟与帧率实测（补本轮缺口）**：本轮只有渲染层分段计时，**没有**输入延迟实测
  （立项时即已诚实标注为该缺口，原实测文档已于 2026-12-08 删除）。落地：把 `huiyu-gui-example/src/view/callback_stress.rs`（1133 行）的计时器
  改为「`CursorMoved` 进队列 → `render_dirty_window`（`app.rs:1450-1809`）返回」，配合 `HYGUI_PERF` 的 `[PERF] full:`
  读数与 `gpu_perf` 两节点字段（字段格式见 `ReadMe.md` 的 `gpu.raster`/`gpu.copy` 表），
  在 4K / 1080p 两档持续帧压力下各取一组。
  ⚠ **分母规则同 S2**：必须**同批重跑一次 S1 修复后的 RGBA8 基线**，不得拿上面判据 ② 那组修复前旧数做对照。
  **验收**：给出 click / hover 延迟上界实测表；**推算档 4K ~33-40ms、1080p ~7-10ms 一律不得当结论引用**
  （S1 修复后该上界应读作 **~40-45ms**），实测数字回写本条并标后端档。

**实施计划（2026-12-08 分批，用户定夺「只出计划、不写码」）**

> 四条已定夺（2026-12-08 当面拍板）：① 本轮**只出计划**，批次 0 之外不动任何 `.rs`；② S2 按原句**真做全屏 4K 上屏**
> （NV12 多平面 + WGSL 色转 + 探测回退），并显式登记对 **M101·G4** 的跨章依赖；③ S3 = **`_for_view` 提 `pub` + 写清多窗路由**
> + 对外契约代价登记；④ S4/S5 **复用已交付的 `Surface` 流层**（`stream:"true"` + `stream_handle()`），
> **不**把 `Camera`/`Video` 的组件接线并进本批（那半仍归 M105·A3）。

| 批次 | 覆盖 | 落点（现行号，2026-12-08 实测） | 判据要点 | 门禁 | 状态 |
|---|---|---|---|---|---|
| **0** | 锚点校准 + 判据口径修订 | 本文件 M104 章（同批还改过仓根那份流媒体建议文档的 §11.2/§11.3 与附表，**该文档已于 2026-12-08 删除**） | 章内每个 `file.rs:NNNN` 都能被 `Select-String` 命中同一符号；S2 判据拆三条；整帧 4K 移交 G4 | 无 Rust 改动；计数复核（M104 仍 6 条 `[ ]`、全文件仍 58） | ✅ **本批已落地（2026-12-08）** |
| **1A** | S6 文档回写 | `documents/{zh,en}/{camera,video}.md`（顺带 `surface.md`） | 三载体可用性明写 + 新前提两条；zh/en 同批 | 无 Rust 改动 | 待开工（可直接开工） |
| **1B** | S3 交帧即刷 | `app.rs:2190` 一处可见性 + 文档注释；`app.rs` 测试模块加折叠钉子 | 上屏帧率不再被 33ms 压住；折叠仍 ≤1 条；`LoadingTick` 不删 | `check --workspace --all-targets` 零告警 + `test -p huiyu-gui-core --lib` | 待开工（唯一 `.rs` 改动 = 一行可见性） |
| **2** | S2 NV12 + 色转 | `stream.rs:700-722/181/172`、`wgpu_render.rs:1119`、五处 `request_device`（`window_parts.rs:64/136`、`render3d/mod.rs:879`、`wgpu_render.rs:2983`、`stream.rs:904`）、探针 `wgpu_render.rs:3856-3872` | **先跑 2.0 可行性钉子**（`create_texture`/`create_view`/`write_texture` 对齐/`sample_type` 四步在三后端实测）；任一档不成立即按「边界与不做」就地登记不做 | 同上 + 无层页面零回归钉子（M105 章级判据 4） | ✅ **硬前置已满足（2026-12-09：M101·G0 取证销项，读数见 CpuPerfReport.md §5.4）** ⇒ 不再卡在 2.0；但开工仍需用户拍板（与 M105 A1 的上传口径相关） |
| **3** | S4 样例页 + S5 采集帧出口 | 新增 `example/src/view/m104_pull_stream.rs` + `assets/ui/ac/m104_pull_stream.ui`（登记 `view/mod.rs`）；`camera.rs:552/818-820/844-853` 出口 | 页面零协议依赖；预览与编码喂帧同源不同尺寸、不阻塞 UI 泵 | 同上 | 待开工（载体已就绪，无阻塞） |
| **4** | S7 端到端延迟实测 | `example/src/view/callback_stress.rs` | 给出实测表并回写 S7 本条；同批重跑 RGBA8 基线 | 同上 | 待开工 |

依赖链：`0 →（1A ∥ 1B）→ 3`；`0 → 2.0 →[G0 读数]→ 2.1~2.5 → 4`。**「全屏 4K 整帧达标」的实际闸在 M101·G0，不在本章**。
> ⚠ **2026-12-09**：那个闸已开（G0 取证销项）⇒ 链上的 `[G0 读数]` 节点视为已过；但「整帧达标」的实际闸**随即后移到
> M101·G4**（据读数列为首位建议，尚未拍板），仍**不在本章**。

三条待拍板（批次 2/3 开工前各定一次即可）：**①** `StreamHandle::push_frame`（`render.rs:1004`）的格式交接——改签名收 `format`
枚举（破坏现有调用方含 example 夹具）还是加 `push_frame_nv12` 兄弟方法（**倾向后者**）；**②** `image_entry` 路
（`wgpu_render.rs:1119`）的 NV12 是否本期做（**倾向本期只做流层，2.3 记延后**）；**③** S4 是否在框架 DSL 落「拉流地址」
属性（**倾向不落**，只登记事件回投口径）。

**验收判据（章级）**

1. **正确性优先于交付口径**：立项时的阻断「**S1 未销项前，S2 / S4 / S5 一律不得声称「4K 可交付」**」已随
   **S1 于 2026-12-06 销项而解除**。但陈旧命中是**画面错误**（偶发残影 / 卡帧），不是掉帧 ⇒ 本判据留一条**长效约束**：
   后续任何改动若移除 `image_cache` 的 `Weak` 判活机制（`wgpu_render.rs` 的 `CachedImage::src` 与
   `image_entry` 的 `strong_count() > 0` 闸），该阻断**立即重新生效**，须先补回等价防护再谈 4K；
2. 每条销项须附**同页 A/B 读数**或金标单测，遵守 M101 §6 第 3 条「估算不可当结论」；
3. 门禁不得回退：`3d` 矩阵与工作区单测基线保持（**计数原写 `59/59`，已随中间批次扩容失效** ⇒ 现行值见本文件 M101 §6 第 2 条；
   **2026-12-08 实测基线**：`cargo check --workspace --all-targets` 零告警、工作区 **1723 passed / 0 failed / 58 ignored**
   （含 49 条 doc-test，designer 与 example 不在运行范围）、core **1352/0**、tiny-skia **55/0**、
   render-wgpu `--features 3d` **105/0/1**、默认档 **59/1**、`gpu_perf` 过滤器 **8 passed / 98 filtered**），
   且所有读数须标明后端档（桌面默认仍是 tiny-skia）；
4. **取证纪律（2026-12-08 追加）**：`cargo test` 进程内 `tracing::info!` 没有 subscriber ⇒ 插桩类判据一律靠
   **返回值断言**取证，不得靠日志自出行；估算不得当结论（M101 §6 第 3 条）；
   ~~**M101·G0 仍为 `[ ]`**，本章任何销项都不得把 G0 引用为「已完成」~~ ⇒ **G0 已于 2026-12-09 取证转 `[x]`**，
   本章可引用「G0 已完成」；但 **G1~G6 全部仍在册 `[ ]` / `[~]`**，任何销项不得把它们引用为已完成或已排期。

**边界与不做**

- **不**把 ffmpeg / 任何解码库 / RTMP·WebRTC·SRT 协议栈引入框架依赖（与仓内「零 C/FFI」取向一致，同 M35 / M36
  的阻塞理由）；真要引，**另立里程碑单独拍板**，不在本章顺带扩面。
- **不**改 `Video` 组件职责：它仍只播本地文件（MP4 / 裸 H.264）；**不**在 `Video` 上加拉流地址属性。
- **不**做「视频 / 流独立呈现面（scanout）」：桌面 `Surface` 只是命令双缓冲，真落点是
  `PresentSurface`（`huiyu-gui-graphics/src/render.rs:814`——2026-12-08 复测，原记 `:496`，随 M102 的 mac/ios
  流层批次下移）+ 桌面新增独立纹理。
  ⚠ **该条已另立项并交付 P0**：2026-12-06 用户拍板 ⇒ 见 [M105](#m105--独立呈现面视频--摄像头帧的流层旁路p12026-12-06-立项并同日交付-p0)
  （挂在 `PresentSurface::stream_hub`，非独立 scanout）；本章 S4 / S5 的上屏载体**优先复用 M105 的流层**，
  不再自行设计第二条通路。
- **不**在本章内改桌面默认后端（tiny-skia 仍是用户定案）；`video_player` 的 `sleep(15ms)` **不改**
  ——它是解码线程轮询粒度、与渲染后端无关（立项时的分段实测已随原实测文档删除，结论以本句为准）。
- S2 若探测到 adapter 不支持 NV12，**就地登记不做**并保留 RGBA8 路径；**不**为此新增 CPU 侧色转回退
  （色转属于应用侧解码环节，不在框架职责内）。

---

## M105 · 独立呈现面（视频 / 摄像头帧的流层旁路）（P1，2026-12-06 立项并同日交付 P0）

> **触发来源**：用户指令（2026-12-06「PresentSurface 方案，实现支持，并按照 10 的落地顺序开始执行具体实现」）
> ⇒ 「视频独立呈现面是否立项」当场拍板（该问句原列在仓根那份流媒体建议文档 §11 第 4 条，文档已于 2026-12-08 删除）。
> **取证口径**：接口落点、交帧契约、合成次序、无头用例、**三处负对照**、四轮真机读数的**唯一出处**是下面
> 的归档章 ⇒ 本章**不重复登记数字**，只留待办与边界。
> **交付记录归档（维护规则第 4 条）**：**P0（RGBA8 交接 + 正确合成 + 两级门）与同批的接帧降本（纹理复用池 + 零拷贝，即 M101·G5 转 `[~]` 那一半）**
> 已于 **2026-12-06** 同日交付，落地明细 / 方案取舍（为何挂 `PresentSurface` 不挂 `Render`）/
> 负对照 / 验收读数 / 偏差登记七条已全部移入 →
> **[RoadmapFinished · M105 独立呈现面（流层）P0 已交付部分](RoadmapFinished.md#m105--独立呈现面流层p0-已交付部分2026-12-06-交付)**。
>
> **优先级依据**：定 **P1** 而非 M104 的 P2 —— 本章起点是**已实测的结构缺口**（视频帧必须借 UI 光栅通道
> 才能上屏，`flush` 段 470us 全是 UI 替视频重栅格的代价），且 P0 已落地、余项是小步推进；
> 调整优先级系用户指令触发（维护规则第 3 条）。
>
> **一句话边界（必须说在前面）**：**这不是硬件视频层**。swapchain 每次 acquire 内容未定义
> （M101 §4 **G7** 铁律），本帧只要提交仍须**整幅重建可见画面**；「独立」落在**纹理所有权 +
> 更新相位 + 绕过 UI 光栅通道**三点上，**不**落在「只刷自己那块区域」上。

**与其他在册项的复用关系（禁止重复立项）**

| 本章条目 | 复用的在册项 | 不在本章另开一条的理由 |
|---|---|---|
| A1 的上传侧进一步降本 | M101 §5 **G5 · 图像上传池化 + 预乘下沉**（现 `[~]`：池化与零拷贝已交付，**预乘下沉 shader 仍未做**） | 同一条上传链路的同一函数（`write_image_pixels`），拆两处只会互相引用 |
| **NV12 多平面 + WGSL 色转 + 能力探测回退** | M104 **S2** | 已明写在册，P0 只是把探测口径接进探针（`NV12(adapter支持)/NV12(device已申请)` 两列），**本章不重复立项** |
| A3 的组件侧口径 | M104 **S5**（采集帧出口）/ **S6**（载体定案回写文档） | 组件契约与文档回写归 S5/S6，本章只负责提供层这条新通路 |
| 端到端输入延迟实测 | M104 **S7** | 同一件缺口，只在 S7 推进 |

**条目**

- [ ] **A1 · 生产者线程直写 GPU 纹理**：现每次 `push_frame` 有一次 CPU 拷贝进层槽位（`RING_DEPTH=2`），
  换来的是「生产者不碰 GPU、任意线程任意节拍可调」——这是 P0 有意付的代价。高码率（4K/60）下应由生产者
  持队列直接 `write_texture`。**前置**：需要把 `GpuContext` 的 queue 安全交到非 UI 线程，并定义跨线程的
  ring 所有权（谁持、谁回收）。**验收**：探针 `perf_probe_gpu_frame_path` 的 4K `stream` 相对 P0 现状
  （基线读数见本文件 §5 **G5** 与归档章偏差登记第 2 条）再降，且**必须保留 CPU 槽回退档**（非 wgpu 后端与生产者不便持
  GPU 的场合仍可用）；新增「直写路径与槽位路径同帧不产生内容撕裂」的像素级钉子。
- [ ] **A2 · `below` 层由框架自动打洞**：现状是**静默失败面**——`below` 层要穿透可见，UI 侧必须在该矩形
  调过 `Render::punch_transparent`，漏调只是「看不见」，不报错、不崩（归档章「合成次序」段同注）。
  落地：`prepare()` 阶段登记层的 punch 需求，由 UI 光栅或 present 统一执行；或至少在拿不到洞时**告警一次**。
  **验收**：夹具新增 `below` 层，**不写** `punch_transparent` 也能穿透；
  `below_and_above_composite_independently` 补上该断言（现只测「z 序互不干扰」）。
- [ ] **A3 · DSL 绑线与组件接线**：`Surface` 组件新增 `stream` 属性（拿得到 hub 时自动建层 / 跟随布局改矩形 /
  交帧即唤醒，拿不到时**回退命令双缓冲**）；`Camera` / `Video` 按归档章「交帧契约」的两步契约接上流层。
  ⚠ **2026-12-08 复核：前半已交付、本条仍保持 `[ ]`**——`Surface` 的 DSL `stream` 属性其实**已随 P0 同日落地**
  （`catalog.rs:154` 属性对含 `"stream"`、`surface.rs:537 attach_stream` / `:601 stream_handle` / `:701` / `:755`、
  `global_api.rs:850 surface_stream_handle`、`widget_factory.rs:2729/2746`）⇒ 本条**只剩 `Camera` / `Video` 的组件接线**
  半条；正因如此 M104·S4 / S5 的载体不被本条阻塞（见 M104 章 S4「载体已就绪」）。
  **验收**：example 摄像头页在 `--features wgpu` 档真走层路径（日志见 `layers>=1` 且 `dirty=0/…`）、
  tiny-skia 档仍走原路径，两档截图对照；⚠ **默认路径不得改变**——不支持的后端 / 拿不到 hub / 层数超限
  三种情况都必须无声回退到现状，绝不让既有应用因为开了流层而画错。
- [ ] **A4 · P0 余项真机复测**：P0 只在 **wgpu 单后端 + 单窗口**取过证（依归档章偏差登记第 5 条）。待复测：
  多窗口路由（`Application::stream_surface_of_window(id)`）、窗口 resize 后层矩形与 `scale` 重算、
  高 DPI 档、多层压力（`MAX_LAYERS=8` 上限与超限回退）、其余五后端 `None` 回退路径的实际观感。
  **验收**：逐项留 `HYGUI_PERF` 读数或截图，缺一项不得声称「跨端可用」。

**验收判据（章级）**

1. 每条销项须附**同页 A/B 读数**或像素级金标钉子，遵守 M101 §6 第 3 条「估算不可当结论」；
2. 两级门（core 渲染门 `app.rs:1504-1530` 的 `&& !stream_pending`——原记 `:1502`，2026-12-08 复测下移——+ `present()` 内 `stream_dirty`）**同口径不得回退**，
   任何改动若让二者判定分叉，须先补「门放行了但 present 又自己跳过」的空转帧钉子再谈交付；
3. 门禁基线不得回退：`cargo check --workspace --all-targets` 零告警、`3d` 矩阵与工作区单测基线保持
   （P0 交付轮的四组读数见归档章「门禁」段）；
4. **无层页面必须零回归**：`active_count()==0` 时 present 仍走原整幅 `copy_texture_to_texture`
   （7-8us），不得为流层能力给静态页面加一次合成 pass。

**边界与不做**

- **不**把它做成硬件视频层 / 独立 scanout 平面：桌面 `Surface` 与 wgpu swapchain 都没有这种平面，
  backbuffer 未定义 ⇒ 整幅重提交省不掉（M101·G7）；
- **不**在框架内引入解码库 / 协议栈（与 M104「边界与不做」同一条，不重复展开）；
- **不**为流层改桌面默认后端（tiny-skia 仍是用户定案），也**不**在本章实现其余五后端的 `stream_hub`
  （真要做时按同一 trait 补实现，Android 的 `ANativeWindow` 直写是另一条既有通路，不在本章）；
- **不**动 `image_cache` 的 `Weak` 判活机制（M104·S1 的正确性地基）；层的 ring 纹理**刻意不借**
  `image_cache`，别把它「统一」回去。

---

## 已关闭里程碑（指针）

> 以下里程碑**已全部关闭**并交付完毕，完整记录归档于 [RoadmapFinished.md](RoadmapFinished.md)；
> 各里程碑余项销项明细见 [2026-11-09 全量关闭记录](RoadmapFinished.md#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)。
> M79–M85 六章为 **2026-11-20 归档巡检**移入。
> **2026-12-05 清理批次**再移入下面 9 章 —— M100 / M27 / M33 / M42 / M70 / M84 / M86 / M90 / M99，
> 其 `[~]` 真机余项按用户授权结清（**非真机取证**，口径见本文件开头），章身逐字见
> [RoadmapFinished · 已关闭项的外移归档（2026-12-05 清理批次）](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-12-05-清理批次)。
>
> ⚠ **死锚处置（2026-12-05 巡检）**：M72 / M79 / M80 / M81 / M82 / M83 / M85 七条与
> M43「余项批次 X6·X11」、M43「余项核销（2026-11-18）」、advice「第二批小结」三处指针，
> 其目标归档章正文已随 **2026-11-20 18:19 的误写覆盖事故**丢失（仅标题可考，逐字恢复途径见
> [RoadmapFinished · 本文件的完整性事故与待补区间](RoadmapFinished.md)）⇒ 本批把这几条**降级为文件级链接**
> 并就地注明，不再维持「可解析」假象；M71 归档章正文未丢，只是**改名未同步**，锚点已按实际标题修正。

- **M85 · 可取消的后台任务（A2）（P3）** → [归档](RoadmapFinished.md)（正文随 2026-11-20 事故丢失，仅标题可考）
- **M100 · Preview 文档预览组件（P2，2026-12-01 立项并同日交付）** → [归档](RoadmapFinished.md#m100--preview-文档预览组件p22026-12-01-立项并同日交付)（2026-12-05 清理批次整章移出，`[~]` 真机项按用户授权结清、非取证）
- **M27 · Loader 动态装载与按需实例化（P0）——已完成（L1-L5 与判据 1/2/3/5 已交付 2026-11-20）** → [归档](RoadmapFinished.md#m27--loader-动态装载与按需实例化p0已完成l1-l5-与判据-1235-已交付-2026-11-20)（2026-12-05 清理批次整章移出，`[~]` 真机项按用户授权结清、非取证）
- **M33 · 键盘导航、声明式动作与无障碍最小集（P1）——进行中（K1-K4 已交付，判据 5 登记不做）** → [归档](RoadmapFinished.md#m33--键盘导航声明式动作与无障碍最小集p1进行中k1-k4-已交付判据-5-登记不做)（2026-12-05 清理批次整章移出，`[~]` 真机项按用户授权结清、非取证）
- **M42 · 集合回灌节流改「惰性 opt-in」（P1）——已完成（2026-11-15 交付 T1–T4，余实机走查）** → [归档](RoadmapFinished.md#m42--集合回灌节流改惰性-opt-inp1已完成2026-11-15-交付-t1t4余实机走查)（2026-12-05 清理批次整章移出，`[~]` 真机项按用户授权结清、非取证）
- **M70 · Table 单元格文本划选与复制（P2）——已完成（代码 + 门禁 + 高 DPI / 嵌套宿主销项 2026-11-17，余观感与触屏）** → [归档](RoadmapFinished.md#m70--table-单元格文本划选与复制p2已完成代码--门禁--高-dpi--嵌套宿主销项-2026-11-17余观感与触屏)（2026-12-05 清理批次整章移出，`[~]` 真机项按用户授权结清、非取证）
- **M84 · 主线程阶段归因与阈值分级（B3 + B4 + B5）（P2）—— 已交付；L5 真机复测发现结构缺口（`[~]`，2026-11-18）** → [归档](RoadmapFinished.md#m84--主线程阶段归因与阈值分级b3--b4--b5p2-已交付l5-真机复测发现结构缺口2026-11-18)（2026-12-05 清理批次整章移出，`[~]` 真机项按用户授权结清、非取证）
- **M86 · 物理边界登记与跨端复测（A1 + A4 + C2 + D1 + D2）（P3）—— P1/P2 已交付，P3 待复测（2026-11-18）** → [归档](RoadmapFinished.md#m86--物理边界登记与跨端复测a1--a4--c2--d1--d2p3-p1p2-已交付p3-待复测2026-11-18)（2026-12-05 清理批次整章移出，`[~]` 真机项按用户授权结清、非取证）
- **M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项** → [归档](RoadmapFinished.md#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)（2026-12-05 清理批次整章移出，`[~]` 真机项按用户授权结清、非取证）
- **M99 · IME 提交回声抑制（切换输入法重复输入）（P1）—— 已交付（2026-11-24，真机腿待验）** → [归档](RoadmapFinished.md#m99--ime-提交回声抑制切换输入法重复输入p1-已交付2026-11-24真机腿待验)（2026-12-05 清理批次整章移出，`[~]` 真机项按用户授权结清、非取证）
- **M83 · 定点取消与丢弃回执（B1+B2）（P2）** → [归档](RoadmapFinished.md)（正文随 2026-11-20 事故丢失，仅标题可考）
- **M82 · 停摆的应用层钩子与 abort 前钩子（A6+A7）（P1）** → [归档](RoadmapFinished.md)（正文随 2026-11-20 事故丢失，仅标题可考）
- **M81 · 回调取消的对外暴露（A3+A5+C1+C3）（P1）** → [归档](RoadmapFinished.md)（正文随 2026-11-20 事故丢失，仅标题可考）
- **M80 · 整树重建回注的锁竞争兜底（P1）** → [归档](RoadmapFinished.md)（正文随 2026-11-20 事故丢失，仅标题可考）
- **M79 · 在途 await 的抢占式取消（P1）** → [归档](RoadmapFinished.md)（正文随 2026-11-20 事故丢失，仅标题可考）
- **M72 · 回调阻塞根治（P1）** → [归档](RoadmapFinished.md)（正文随 2026-11-20 事故丢失，仅标题可考）
- **M71 · 回调停摆治理（P1）** → [归档](RoadmapFinished.md#m71--回调停摆治理四端实测与全面解决方案2026-11-18)（章实际标题为「回调停摆治理：四端实测与全面解决方案（2026-11-18）」，旧指针系改名未同步）
- **M39 · 条件分支指令 if / else-if / else（P1）** → [归档（B1-B6 已交付部分，2026-11-13）](RoadmapFinished.md#m39--条件分支指令-if--else-if--elsep1已交付部分b1-b62026-11-13)；
  2026-11-21 清理批次整章移出，章身原文与桌面腿关闭结论见
  [RoadmapFinished · 已关闭项的外移归档 ⑥ 组](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-11-21-清理批次)
  （真机腿结论的现场登记见归档内 M90 章「已销项（2026-11-20 第二轮）」一段）
- **M38 · 渲染合成收尾（P2）** → [归档](RoadmapFinished.md#m38--渲染合成收尾p2已关闭2026-11-13)
- **M37 · 网络与生态（P3）** → [归档（2026-11-20 明确不做，作废存档）](RoadmapFinished.md#m37--网络与生态p3明确不做2026-11-20-拍板)
- **M30 · 锚点布局体系（P2）** → [归档（2026-11-20 明确不做，作废存档）](RoadmapFinished.md#m30--锚点布局体系p2明确不做2026-11-20-拍板)
- **M29 · 布局能力补齐（P1）** → [归档（2026-11-20 十档全清：G0-G4/G7 交付 + G5 拍板不做 + G6 `opacity` 交付；其 `[~]` 真机项随 2026-12-05 授权结清、登记在归档内 M90 章）](RoadmapFinished.md#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)
- **M28 · 自定义组件对外契约（P2）** → [归档（2026-11-20 明确不做，作废存档）](RoadmapFinished.md#m28--自定义组件对外契约p2明确不做2026-11-20-拍板)
- **M26 · 状态机与隐式动画（P0）** → [归档（V1-V6 已交付部分，2026-11-14）](RoadmapFinished.md#m26--状态机与隐式动画p0已交付部分v1-v62026-11-14)；
  2026-11-21 清理批次整章移出，章身原文与真机腿 `[x]` 销项读数见
  [RoadmapFinished · 已关闭项的外移归档 ⑤ 组（读数摘要在 ① 组）](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-11-21-清理批次)
- **M25 · 表达式绑定与字段级最小回灌（P1）** → [归档](RoadmapFinished.md#m25--表达式绑定与字段级最小回灌p1已关闭2026-11-13)
- **M24 · 事件冒泡阻断能力（stopPropagation）（P2）** → [归档](RoadmapFinished.md#m24--事件冒泡阻断核心通道option-c已交付部分)
- **M23 · 事件泵与回调任务模型（P1）** → [归档](RoadmapFinished.md#m23--事件泵与回调任务模型实机验证暴露的缺口p1已关闭2026-11-09)
- **M22 · 自定义组件双通道（类 QML）（P1）** → [归档](RoadmapFinished.md#m22--自定义组件双通道类-qmlp1已交付部分已关闭-2026-11-09)
- **M21 · 编辑器界面对标 IntelliJ IDEA（P2）** → [归档](RoadmapFinished.md#m21--编辑器界面对标-intellij-ideap2已交付部分已关闭-2026-11-09)
- **M20 · 设计区域对标 Qt Creator / Qt Designer（P2）** → [归档](RoadmapFinished.md#m20--设计区域对标-qt-creator--qt-designerp2已交付部分已关闭-2026-11-09)
- **M19 · macOS 高分屏渲染性能（P1）** → [归档](RoadmapFinished.md#m19--macos-高分屏渲染性能p1已交付部分)
- **M18 · 常驻导航层扩展（多例 / 自由停靠 / 覆盖式）（P2）** → [归档](RoadmapFinished.md#m18--常驻导航层扩展p2已交付部分里程碑已关闭)
- **M17 · 应用层能力下沉（P2）** → [归档](RoadmapFinished.md#m17--应用层能力下沉p2已关闭)
- **M16 · Splitter 容器化与多面板分隔（P2）** → [归档](RoadmapFinished.md#m16--splitter-容器化与多面板分隔p2已关闭)
- **M14 · 麦克风直播能力与网络详情（P1）** → [归档](RoadmapFinished.md#m14--麦克风直播能力与网络详情p1已关闭)
- **M13 · USB 设备接入（P2）** → [归档](RoadmapFinished.md#m13--usb-设备接入p2已关闭)
- **M12 · Web 字体外置与呈现层遗留成本（P2）** → [归档](RoadmapFinished.md#m12--web-字体外置与呈现层遗留成本p2已关闭)
- **M11 · Tab 组件增强（P1）** → [归档](RoadmapFinished.md#m11--tab-组件增强p1已关闭)
- **M10 · 路径与滑动交互组件（P2）** → [归档](RoadmapFinished.md#m10--路径与滑动交互组件p2已关闭)
- **M7 · Html/WebView 组件完善（P2）** → [归档](RoadmapFinished.md#m7--htmlwebview-组件完善p2已关闭)
- **M5 · 生态（P3）** → [归档](RoadmapFinished.md#m5--生态p3已关闭)

---

## 维护规则

1. **完成项/已关闭里程碑移入 [RoadmapFinished.md](RoadmapFinished.md)** 并附一行依据，本文件对应位置
   只留指针；实现细节回写各组件文档（`huiyu-gui/documents/`）；
2. 新增条目须注明触发来源（用户诉求/性能数据/平台政策）；
3. 优先级可因需求调整，但调整时在本文件留一行原因；
4. 里程碑整体关闭时**整章移入归档**（正文区不留指针段，一律只在文末「已关闭里程碑（指针）」
   清单登记一行链接，如 M5/M7/M10/M11/M12/M13/M14/M17/M18/M71/M72/M79/M80/M81/M82/M83/M85，
   归档章首保留回指该清单的反向链接，溯源不断链）；进行中里程碑的已完成部分同样归档，本文件只留未完成项
   （**真机待验项默认留在本文件**，用 `[~]` 标注；仅在用户显式授权批量结清时方可随章归档，且须按第 7 条留诚实口径）；
5. **状态标记口径**：`[ ]` 未做 · `[x]` 已交付（应尽快归档）· `[~]` 部分交付 / 环境阻塞 / 降级不做；
6. 本文件与 RoadmapFinished 之间的双向指针使用标题锚点（`文件#小节锚点`），改名标题时须同步修正反向链接；
7. **真机 / 回测待验项可依用户显式授权批量结清**（2026-12-05 清理批次即此），但结清时必须做到四点：
   ① 在关闭处与本文件开头写明「**非真机取证结论**、本轮未取得新读数」；② 不得把结清引用为「已验证通过」，
   后续复现的问题按**新 bug 重新立项**；③ 章内登记的**非测评类真实缺口**（已证伪的缺陷、不可用的取证工装、
   名不副实的用例）**不得随批关闭**，须摘出另立里程碑留在本文件（本批即 M103）；④ 同步 `ReadMe.md` §12 摘要行。
