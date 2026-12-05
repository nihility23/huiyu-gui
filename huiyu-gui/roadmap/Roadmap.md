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
   G5 脚本不入版本 · G6 演示用例名不副实）。

**在册里程碑**（合计 **54** 条未完成 `[ ]`；状态口径见文末[维护规则](#维护规则)）：

| 章节 | 优先级 | 状态 | 未完成 `[ ]` |
|---|---|---|---|
| [M102 · 提交面优化](#m102--提交面优化cpu-提交链路softbuffergdi--macos-iosurface2026-12-05-立项) | P1 | 待排期（T1/T3 需 macOS 真机取证） | 4 |
| [M101 · CPU / GPU 双链路性能瓶颈评估与优化路线](#m101--cpu--gpu-双链路性能瓶颈评估与优化路线p12026-12-04-立项待排期) | P1 | 进行中（C2′ / C3 / C6 已交付并归档） | 13 |
| [M103 · 回测期暴露的框架与工装缺口](#m103--回测期暴露的框架与工装缺口p12026-12-05-自-m90-摘出) | P1 | 新立（自 M90 摘出的真实缺口） | 6 |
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
1. 自建持久 `MTLTexture`（`MTLStorageModeManaged/Private`，推荐 IOSurface 包装以进 CABuffer 生命周期）承载上一帧内容，双缓冲轮换；
2. Render 侧脏矩形列表 → `MTLRegion` 局部 `replaceRegion`，`nextDrawable` 后 blit 到 drawable（drawable 本身仍不做局部更新）；
3. `presentsWithTransaction=false` 下局部上传的**撕裂 / 闪烁 / vsync 对齐**是真机验收核心，本 Windows 开发机**无法取证** ⇒ 全部验收项必须真机执行；
4. alpha 补齐沿用已落地的 `force_opaque_in_damage`（只补 damage 矩形），双缓冲后「上一帧内容驻留」使局部上传语义成立。

**验收判据**：
- [ ] `perf|present.surface` 的 `submit` 不随窗口面积线性增长（2160×1440 拖拽缩放 + 常态小脏帧各留读数）；
- [ ] 真机目视：拖拽窗口 / 快速 hover / 浮层开合三场景无撕裂、无闪烁、无残影；
- [ ] 像素一致：与旧路径（`HYGUI_METAL_XACT=1` 旧同步模式）同交互序列截图对照；
- [ ] 回退：任何一档出问题一键回退常驻 `cpu_buf` 整幅上传。

**风险**：IOSurface 大小随窗口 resize 的重建抖动；多窗口 / display 链接（ProMotion）帧调度；Metal API 误用导致的层内容校验崩溃。均需真机，预估改动集中在 `mac_surface.rs` 单文件 + Render 脏矩形透传，不动 core 渲染管线。

---

## M101 · CPU / GPU 双链路性能瓶颈评估与优化路线（P1，2026-12-04 立项，待排期）

> **触发来源**：用户诉求（2026-12-04「通读代码，综合评定 CPU 目前的性能瓶颈、GPU 情况下的性能瓶颈、是否有优化空间、能大概提升多少，两个链路，最后分别给一个优化方案，放到 roadmap.md」）。
> **取证口径**：结论以**静态代码通读 + 仓内既有真机读数**为准；「预计提升」是按热点结构与既有 A/B 基线做的**区间估算**，不是本轮新实测。所有引用数字都带出处；开工第一件事是补齐插桩并跑 A/B（见 §6），**没有新读数不得把估算写成结论**。
> **范围**：2D 桌面 / Web 主路径；3D（feature `3d`）只登记、不列入本轮优化目标。

### 0. 两条链路（本次评估对象）

| 链路 | 代码路径 | 终点 |
|---|---|---|
| **A · CPU 软栅格**（桌面默认；Web 可 `--features tiny-skia`） | DSL 解析 / `locate` 布局 → `WidgetFactory::render_tree_for_view_sync` 或 `WidgetRegistry::render_dirty_widgets` → `Shape` 缓冲进 `Layer` → `TinySkiaRender::rasterize_layers`（顺序 / `hy-par-raster` 行带并行）→ 持久 `pixmap` → `render_to_buffer` 写 RGBA→0RGB → softbuffer / macOS `MetalSurface` `cpu_buf` 上屏 | `huiyu-gui-core/src/app/app.rs:1421` → `huiyu-gui-render-tiny-skia/src/render/tiny_skia_render.rs:1040/1266/3955` → `huiyu-gui-core/src/window/window.rs:162` |
| **B · GPU 直出**（Web 默认；桌面 `--features wgpu` opt-in） | 同一套树/脏件渲染 → `WgpuRender::draw_shape` 立即 lyon 剖分并入延迟流 → `render_pass` 上传 vbo/ibo/ubo、逐命令 draw → MSAA→resolve→合成进持久 framebuffer → `GpuPresent` 整幅 copy 到 swapchain | `huiyu-gui-render-wgpu/src/wgpu_render.rs:774/1112` → `huiyu-gui-render-wgpu/src/gpu_present.rs:280` |

**上游共用**：`render_dirty_window` 是全量/增量、overlay、常驻层（rail）、通知五路的分流点；两条链路共用同一份「要不要重画、重画哪些件」的决策。**该决策比后端像素成本更全局**，故 §1 与 §3 单列，不归到任何一条后端。

### 1. 已有基础（避免重复造轮子 / 重复立项）

- 插桩：`huiyu-gui-core/src/common/perf.rs` 的 `HYGUI_PERF` 门控；`perf|render.full` / `render.incr` (`app.rs:1565/1741`)、`perf|present.surface` (`window.rs:219`，含 `buffer_mut/raster_copy/submit/raster/swizzle` 四段)、RasterProfile 的 `raster cost …` / `slow shapes:` (`tiny_skia_render.rs:4121`)。**wgpu 与 vello-cpu 两个 crate 内零 `perf::` 调用**（本轮 grep 确认）——GPU 链路目前只有总时长，无分相。
- 已交付且不应回退：整窗渐变 1024 级 LUT 直填（`tiny_skia_render.rs:3230`）、clip mask 三槽 LRU + 跨带共享注册表（`:240/285`）、文本位图/宽度双缓存 + 行带两趟法（`:95/103/2692`）、滚动 `blit_scroll` 原地 memmove（`:3859`）、脏区并集 60% 判整幅（`:3977`）、行带并行与页面适配（`huiyu-gui-graphics/src/render.rs:626`）、macOS `MetalSurface` 常驻 `cpu_buf`（`huiyu-gui-core/src/window/mac_surface.rs:161`）、wgpu 持久 vbo/ibo/ubo 与字形 atlas（`wgpu_render.rs:230/143`）。
- 虚拟化已解决「数据量进循环上界」：万行 List 深滚 `walked=6~7/10000`、5 050 叶 Tree `walked=8`、2 000 项 GridView `walked=4`，`perf|render.incr` 与 100 行参照档同量级（p50 1.54~1.73ms，p95 最高 5.47ms 为首屏建件长尾）——出处 [RoadmapFinished · M90 桌面腿第八批](RoadmapFinished.md#m90--真机测评桌面腿第八批销项m93-对照页与-m92h51-现场2026-11-21)。**本轮不以「行数多」为瓶颈，也不得把 `render.incr` 当帧率。**

### 2. CPU 链路：瓶颈评定

| # | 瓶颈 | 代码证据 | 影响与量级（引用 / 静态推定） |
|---|---|---|---|
| C1 | **行带并行把整页图元在每条带重画一遍**：各带对 `lr` 全量 `draw_one`，只靠目标 pixmap 高度裁掉像素，路径构建 / 渐变 shader / 文本 blit 的 CPU 工作仍 ×带数 | `huiyu-gui-render-tiny-skia/src/render/tiny_skia_render.rs:1336-1346`；对照 `huiyu-gui-render-vello-cpu/src/render/vello_cpu_render.rs:182/556` 已按行区间过滤 | 历史 4 带并行对首帧 `raster` 仅 −16%（30.5→25.7ms，[M19](RoadmapFinished.md#m19--macos-高分屏渲染性能p1已交付部分) T3⑥）；几何密集页收益被重复工作吃掉 |
| C2 | **全量帧触发面宽**：`needs_full_render` / `!frame_reusable` / overlay 增、删、hover / rail 脏 / 通知，任一命中即整树重渲或整幅背景快照 | `app.rs:1506/1535/1580/1628/1659/1677`；`widget_factory.rs:5080/9137` | 整树递归 + 全窗渐变 + 全量 swizzle 一起付；Retina 2160×1440 稳态 `present` 17~25ms（M19 T3④ 后），首帧中位 33.3ms |
| C3 | **脏粒度是「整个控件」**：`render_dirty_widgets` 只按 widget id 调 `widget.render`，Table/Code/Tree 一动即整件重画 | `widget_trait.rs:4688-4708` | 小脏帧 p50 1.5~1.8ms 已不错，但 `list_big_top` p95 5.47ms 首屏长尾（M90 第八批），大控件局部更新无路可走 |
| C4 | **文本缓存按整段内容做 key**：动态文本（时间、计数、输入中文字）每帧 miss，重付 shaping + swash + 超采样盒式降采样；缓存无容量闸，仅 `resize` 清 | `tiny_skia_render.rs:2496-2548/2555-2679` | 首帧 62 个文本图元 shaping 桶 14.9~22.2ms（M19 T0/T3⑤）；静态文本预热后 2.5~3.6ms ⇒ 动态文本每帧都在付首帧价 |
| C5 | **边缘裁剪仍走 tiny-skia mask blitter**：完整落在 clip 内已免遮罩，被视口切到的图元仍要逐像素「读 u8 遮罩 + 混合」≈10ns/px | `tiny_skia_render.rs:2010-2175/3001-3230`；量级见 [M19](RoadmapFinished.md#m19--macos-高分屏渲染性能p1已交付部分) T3④ 根因 | 卡片/表格被视口切边密集时，慢图元重新上榜 |
| C6 | **提交面受内存带宽限制**：pixmap→0RGB 整幅 swizzle 12.4MB/帧，微基准 2.96ms 已到 8.4GB/s；in-app 9ms 主体是 softbuffer 每帧新分配冷页；mac `MetalSurface` 已省 CGImage，但仍整幅 `replaceRegion` | `tiny_skia_render.rs:4017-4032`；`window.rs:180-211`；`mac_surface.rs:14/26/232` | 全量提交时 copy 3~12.6ms（M19 T0），`render_scale<1` 还要逐行上采样 swizzle |
| C7 | **上游锁与整树重建**：`render_dirty_window` 多次按 window→registry 锁序取锁，rail 单独探测每个 registry，整树帧重置 Canvas damage / badge 表 | `app.rs:1445-1497/1522-1550`；`widget_factory.rs:5087-5099` | 常驻帧里锁等待被单列计量（`perf|render.incr` 的 `lock_wait=`），控件多时全帧标记放大；非像素瓶颈但会顶住交互 |

**综合结论（CPU）**：瓶颈已经从「早期少数巨兽图元」（渐变、遮罩，已各降 10×/2×）转移到 **「全量帧触发 + 行带重复工作 + 动态文本 miss + 提交带宽」** 四个结构性成本；虚拟化让「数据量」不再是瓶颈，`render.incr` p50 已压到毫秒级。

### 3. CPU 链路：优化方案（目标：全量帧变脏区帧、每带只画带内图元）

> 预期均指**同页 A/B 的 p50 / p95 变化**，区间为估算（不确定度约 ±50%），以 §6 的新读数为准；先做 C0 插桩，再按 C1→C2→C4/C5→C3→C6 顺序推进。
>
> **性能文档已收敛为一份**：[CpuPerfReport.md](CpuPerfReport.md)（原 CpuPerfOnePager / M101PlanAndValidation / CpuPerfRealMachineReport / CpuPerfImplementation / CpuPerfComparison / CpuLinkBaselineReport 六份已全部合入并删除）。该文档含：优化项目清单（M101 C0–C6 + M102 T0.0/T1.1.3）与全量旋钮表、优化前后 CPU 链路真机对比（hover 全帧 1814 次归零、进程总 CPU −94%）、提交段拆相与判定门结论、标定收口（swizzle 带宽墙 / C2 滚动不放行 / DXGI 暂缓）、剩余杠杆与逐项回退预案。
>
> **落地与实测速览（详见 CpuPerfReport.md）**：在册各条的既有读数为 C1 −86.9%、C2（假全量形态）−96.8%、
> C5 −16.1%、C4 shaping 缓存 −17.6%（均逐位一致）——**读数存在不等于该条已销项**，本文件仍按 `[ ]` 登记的
> 是「**判据全项闭合**」而非「做过一次实验」。**C2′ / C3 / C6 三条已交付并整条归档**
> → [RoadmapFinished · 已关闭项的外移归档（2026-12-05 清理批次）· 附 M101 §3 三条](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-12-05-清理批次)。
>
> **2026-12-05 微基准收口**：同页 A/B 已复测一次，连同「行带并行 vs 顺序」的精度全貌补入
> [CpuPerfReport.md](CpuPerfReport.md) §2.4.1–§2.4.3。复测与交付轮**同向但幅度普遍低 2~13pp**
> （C5 差距最大：−17.4% → −4.4%；C4 容量闸在常态页测不出收益）⇒ 上列百分比今后按**区间**引用，
> 不得再当单点结论。取证用的 `ab_m101_bench` / `diag_par_diff` 两个 `#[ignore]` 临时工装已随本批删除，
> 常跑门禁不受影响（保留清单与重建路径见该报告 §2.4.4）。

- [ ] **C0 · 补齐归因（P0）**：在 `rasterize_bands` 记录每带「实际绘制图元数 / 总图元数 / 带内被裁掉的字节数」，在 `draw_text_shape` 记录 `text_cache hit/miss`（含 miss 的文本 hash），把两者汇入 `HYGUI_PERF` 单行；延续 M19 教训——**「无 bail 日志」不等于「走快路」，成功路径也要打命中日志**。验收：同一夹具页可输出 `band_drawn/total`、`text hit ratio`，可直接进采样表。
- [ ] **C1 · 带级图元裁剪（P0，最大单点）**：在 `draw_shape` 入层时给 `Shape` 附逻辑包围盒（含描边宽度 + 1px AA 余量），`rasterize_bands` 第一趟按 `[y0-margin, y0+h+margin)` 过滤后再派发；全高背景等跨带图元只允许命中带绘制，避免 vello 那套「行区间」在 tiny-skia 缺席。预期：几何/渐变密集页 `raster` **−25~40%**（4 带理论上可压掉约 3/4 的重复几何工作，保守折算），首帧 17~33ms → 10~20ms。验收：开/关 `HYGUI_PAR_RASTER` 两路截图逐像素比对（容差 0），`band_drawn/total` 在视口页 < 0.5。
- [ ] **C2 · 静态底 / 背景缓存层（P0）**：把整窗背景、固定装饰等不随交互变化的图元栅格化为独立持久层，小脏帧直接复用；对 `damage_bounds` 超 60% 的「包围盒假全量」再拆成多矩形提交，而不是整幅 swizzle。预期：overlay 开关、rail hover 等「全量帧」**−30~50%**，稳态 17~25ms → 10~17ms。验收：同一交互序列 `perf|render.full` 次数下降、`present.surface.swizzle` 不再每帧出现整幅值。

- [ ] **C4 · 文本两级缓存 + 容量闸（P1）**：在整段位图缓存之前加 `(family,size,weight,style,sf,flags,max_width)` 的 shaping/布局缓存，动态内容变更只重排受影响行；`text_bitmap_cache` 加 LRU 上限（建议 512 条，超限淘汰最久未用）与命中日志。预期：动态文本桶 15~25ms → **2~4ms（5~10×）**，文本密集页整帧 10~20%。验收：输入/时钟夹具页连续 60 帧 `text miss` 为 0 或仅新字符首次出现一次。**2026-12-04 阻断已解除**：整表清空改为帧代际 LRU 后，700 条夹具 p50 4 655→5 013µs（噪声区）、p95 −1.6%，命中率保持 700/700；新增 shaping 缓存（颜色逐帧变化页 −18.0% p50，shape hit 40/40）。详见 [CpuPerfReport.md](CpuPerfReport.md) §1/§3。
   **2026-12-05 复测补充**：容量闸在 700 段动态文本夹具上**测不出收益**（+16.5%，且 off/on 两档 hit 均 1.00
   ⇒ 夹具未触发淘汰路径），它的价值只在「阻断整表清空」，**禁止**引用成提速项；shaping 缓存复测 −13.2%。
   读数全表见 [CpuPerfReport.md](CpuPerfReport.md) §2.4.1。
- [ ] **C5 · 免遮罩判定泛化（P1）**：把「包围盒完整落在 clip ∩ canvas 内 ⇒ clip=None」从圆角矩形扩到 stroke 路径、图像、`blit_cached_text` 的边界裁剪；被视口边缘切到的几何继续走既有「裁几何」路线。预期：`raster` 再 **−10~20%**，视口切边页慢图元榜清空。验收：clip mask 访问计数下降、像素逐位一致。
   **2026-12-05 复测**：同夹具 p50 **−4.4%**（交付轮 −17.4%），`hoist` 计数 0→148 两档稳定 ⇒ 机制成立、
   幅度对缓存热度与 CPU 调频敏感，引用区间取 **−4~17%**；默认档保持开。见 CpuPerfReport.md §2.4.1。

**CPU 链路合计预期**：几何/文本密集全量帧 **1.5~2.5×**（更大改动需 C1+C2+C4 全部落地）；常态小脏帧 **1.2~1.8×**；首屏长尾可压到 3ms 档。**不承诺 60fps 结论**：`perf|render.incr` 不是帧间隔（M90 口径限制继续生效）。

### 4. GPU 链路：瓶颈评定

| # | 瓶颈 | 代码证据 | 影响与量级 |
|---|---|---|---|
| G1 | **零分相插桩**：wgpu / vello-cpu crate 内没有任何 `perf::` 调用，只有 core 层 `render.incr` 总数 | `huiyu-gui-render-wgpu/src/*.rs` 与 `huiyu-gui-render-vello-cpu/src/*.rs` grep 无命中 | 目前**无法**把「CPU 编码 / draw call / GPU pass / present」分开，任何 GPU 优化都无法验收 |
| G2 | **一图元一 draw call、一字形一 draw call**：`DrawCmd`/`TextCmd`/`ImageCmd` 逐条 `set_pipeline`+`set_vertex_buffer`+`set_index_buffer`+`set_scissor_rect`+`set_bind_group`+`draw_indexed`；`DrawUniform` 224B 逐图元占一个动态 offset 槽 | `wgpu_render.rs:62-93/816-844/1246-1286`；`pipeline.rs:15-38`；`wgpu_render.rs:1510-1517` | 典型页 173 图元（M19 行带日志）+ 数百字形 ⇒ 每 flush 数百至上千 draw；overlay 路径一帧多次 flush（`app.rs:1542/1652/1693`）⇒ 翻倍。**瓶颈在 CPU 提交，不在像素着色** |
| G3 | **每段文字每帧重做 shaping**：`draw_text` 每次 `Buffer::new` + `set_text(Shaping::Advanced)` + `shape_until_scroll`；只有 `text_width_cache` 与 `glyph_cache`，没有 layout 缓存 | `wgpu_render.rs:1353-1392/1412-1448/1473-1518` | CPU 侧重复付 cosmic-text shaping；静态文本滚动时尤其不值；文本预热的收益只落在 atlas，不落在布局 |
| G4 | **每 flush 一组全屏 MSAA×4 → resolve → 全屏合成 pass**：`SAMPLE_COUNT=4`；msaa 每趟 Clear，合成整幅 quad 写 framebuffer；叠加 overlay 时多组 | `pipeline.rs:15`；`wgpu_render.rs:1112-1146/1289-1310` | 显存与带宽约 4× 单采样；全屏 quad 至少 1 次/flush；纯文本/图片页用不上几何 AA 也照付 |
| G5 | **overlay 背景快照与滚动 blit 都是整幅纹理 copy**：`save_background` / `restore_background` 全尺寸 copy 且 restore 置 `full_damage`；滚动还需 `scratch_texture` 两趟 copy | `wgpu_render.rs:2019-2087/2164-2225` | hover / 下拉 / 模态开关帧付 2~3 次全幅纹理拷贝 + 全量提交；2160×1440 单幅约 12MB |
| G6 | **瞬态图像逐帧建纹理**：视频帧等非缓存图像每帧 CPU 预乘（逐像素整数除法）+ `create_texture` + `create_view` + `create_bind_group` + `write_texture` | `wgpu_render.rs:969-1068/1073-1107` | Web 上每帧新建 `GPUBuffer`/纹理对象，是 GC / 驱动抖动源；视频密集页 CPU 与显存分配双高 |
| G7 | **呈现面整幅 copy 是设计约束，不是 bug**：`GpuPresent` 把持久 framebuffer 整幅 `copy_texture_to_texture` 到 swapchain，因为 acquire 的 backbuffer 内容未定义，局部搬会造成 hover 黑屏 | `gpu_present.rs:285-336` | 每帧一次全幅纹理 copy；**不要**按 CPU 脏区口径直接改成局部 copy（会引入黑屏回归） |
| G8 | **已验证的巨大基础优势**：同机同页 2160×1440@2.0，软路径首帧 present 107 993µs vs wgpu 5 帧 1 724~9 012µs（中位 ≈4.8ms，12~63×） | [RoadmapFinished · M19 N1](RoadmapFinished.md#m19--macos-高分屏渲染性能p1已交付部分) | GPU 链路**剩余**空间是命令/文本/ pass 编排，不是「换 GPU 光栅」；桌面默认仍 tiny-skia 是用户定案，本轮不改 |

**综合结论（GPU）**：GPU 直出已经把高 DPI 下 108ms 的首帧压到中位 4.8ms；当前瓶颈转移到 **CPU 侧 shaping + 逐图元/逐字形 draw call + 每 flush 的 MSAA/合成 pass + overlay 全幅纹理 copy**。物理 GPU 光栅本身没有明显结构性浪费。

### 5. GPU 链路：优化方案（目标：把 O(图元+字形) 的提交压成 O(状态切换)）

> 预期同样为静态估算；G0 未出读数前 G1~G6 一律不排期。顺序 G0 → G1/G2 → G3/G4 → G5 → G6。

- [ ] **G0 · 先补 GPU 分相插桩（P0，前置）**：在 `render_pass` / `draw_text` / `queue_image` / `GpuPresent::present` 内按 `perf::enabled()` 门控打点，至少输出 `draws=`、`glyph_new=`、`upload_bytes=`、`pass_count=`、`msaa=`、`encode_us`/`submit_us`；沿用 `perf|<节点>|<耗时us>|<附加指标>` 格式，Web(wasm32) 恒关。验收：同一页能看到一次 hover 帧的完整分相，能算出每个字形/图元摊到多少微秒。
- [ ] **G1 · 按状态合批 draw call（P0，最大单点）**：连续同管线 + 同 uniform 值的 `Shape` 合并为一个 draw（动态 offset 槽复用）；`TextCmd` 按相同 scissor 的连续段合并（顶点已在同一 `text_vertices`，只需把多字形索引拼进同一 `first_index..index_count`）；同 `ImageEntry` 的图像合并。保留流内顺序以守 z-order。预期：draw 数从 O(图元+字形) 降到 O(状态切换数)，文本密集页 CPU 提交 **−40~70%**、帧时 **1.5~2.5×**；简单页 10~25%。验收：G0 的 `draws` 在固定夹具页下降 ≥ 5×，截图与基线逐像素一致。
- [ ] **G2 · 文本布局缓存（P0）**：新增 `(content,family,size,weight,style,sf,max_width)` → glyph jobs 的缓存，命中直接跳到 `ensure_glyph` / 顶点生成；与既有 `glyph_cache`（atlas 落位）+ `text_width_cache` 形成三级缓存。预期：静态文本 shaping CPU **−80~95%**，文本密集页整帧 **20~40%**。验收：连续 60 帧 `Buffer::new` 调用次数为 0 或仅新文本首次出现时有。
- [ ] **G3 · pass 与 MSAA 策略化（P1）**：同一帧基础层/overlay 尽量合并为一次 `render_pass`；`SAMPLE_COUNT` 做成策略——几何密集页 4×、文本/图片主导页 1×（必要时配合线宽/分辨率为观感补偿）；合成 pass 用 scissor 限定到本帧脏区。预期：带宽 **−30~60%**、GPU 时间 **10~25%**。验收：`pass_count` 在 overlay 帧不再翻倍；`WGPU_BACKEND=vulkan|gl|dx12` 三端截图通过（现有 59/59 矩阵保留）。
- [ ] **G4 · overlay 背景快照局部化（P1）**：把 `backup_texture` 从全幅改为按 overlay bounds 的多槽局部快照；`restore_background` 只 copy 对应矩形，`full_damage` 改局部 damage；同时处理多 overlay / rail 覆盖的重叠口径。预期：overlay hover / 下拉开关帧 **−30~60%**。验收：同页 `upload/copy 字节数` 与 `full_damage` 次数下降，且无「收起后旧面板残影」回归（app.rs:1632-1638 那类历史 bug 的单测保留）。
- [ ] **G5 · 图像上传池化 + 预乘下沉（P1）**：按尺寸建 transient 纹理环形池，复用 `Texture`/`View`/`BindGroup`；非预乘像素的逐整数除法挪到 staging 批量写或 shader 完成。预期：视频/图片密集帧 **30~60%**，Web 侧对象分配抖动消失。验收：连续 300 帧视频页 `create_texture` 次数为 0（稳态），CPU `upload_texture` 段不再进慢榜。
- [ ] **G6 · 呈现面单 pass 直出实验（P2，可选）**：评估把「framebuffer→swapchain 全幅 copy」改为现有 3D 路径那种「单 swapchain pass + 2D blit 采样 framebuffer」，省掉一次全幅纹理 copy；须保持透明 punch 洞与预乘混合语义。预期：省一次 12~22MB 全幅 copy，帧时 **5~15%**；改动大，作为独立实验，**不通过就登记不做**，不得回退现网稳定性。
- [ ] **不做（本轮）**：不把桌面默认后端从 tiny-skia 切 wgpu（2026-10-28 用户定案）；不把 `GpuPresent` 改成按 CPU 脏区局部 copy（backbuffer 未定义 ⇒ hover 黑屏）；不动 Scene3D 的 3D 合成链；不为优化拆掉 `host_content_children` 的坐标保护。

**GPU 链路合计预期**：文本/控件密集页整帧 **1.5~2.5×**（G1+G2 落地后），overlay 密集帧再加 G4 的 **1.3~1.7×**；简单页 **1.1~1.3×**；显存占用随 G3 降 50~75%（仅 MSAA 纹理部分）。上限受 `GpuPresent` 全幅 copy 与 present 节拍约束，**不承诺线性叠加**。

### 6. 门禁、验收与不做

1. **基线夹具**：复用 `ui/ac/m93_perf_probe`（万行 List / 5 050 叶 Tree / 2 000 项 GridView + 100 行参照档），另加一页「overlay 开关 + 动态文本 + 视频帧」三合一压力页；`HYGUI_PERF=1` + 固定 scale（现有桌面腿 scale 2.00）、固定窗口几何、同页 A/B（开关用已有 `HYGUI_PAR_RASTER` / 新增局部旋钮）。
2. **每条优化的最小判据**：① 帧时 p50/p95 的 before/after 表（含样本数）；② 与后端无关 burden 指标（CPU：`band_drawn/total`、`text hit ratio`、`swizzle us`；GPU：`draws`、`glyph_new`、`pass_count`、`copy 字节数`）；③ 截图/单测逐位对照；④ 三条回归：`overlay 收起无残影`、多窗口 id 路由、`WGPU_BACKEND` 三端矩阵（现有 59/59〔`3d` 矩阵〕与 62/0〔工作区单测〕基线不得回退）。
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
> **一句话目标**：让这六条在 M90 整章归档后仍然在册，避免随批静默丢失。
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

**验收判据**

1. G1：`--hy-start-view ui/ac/loader` 在 VLayout 根页不 panic 且真落页（留一条降级 `warn!` 日志）；
2. G2 / G3：各补一条无头金标（宿主重排回流 / 行模板内 `StackLayout` 展开子件），**修复前该金标必须为红**；
3. G4：至少一条像素判据在工装上自动跑通（非人工读图），旧脚本回灌后 `verify_rail_overlay.ps1` 单窗分支恢复 PASS；
4. G5 / G6：拍板或改夹具后就地 `[x]` 并按维护规则第 4 条整章归档。

**边界与不做**：不改 `.gitignore`（G5 只登记、等拍板）；不为 G4 引入外部截图依赖（与「零 C/FFI」取向冲突，
要引须单独立项）；G2 若需改布局引擎主循环做回流，另立条目，不在本条顺带扩面。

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
