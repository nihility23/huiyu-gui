# M101 · CPU 链路 C0–C6 落地执行清单（2026-12-04）

> **定位**：[Roadmap.md · M101 §3](Roadmap.md#m101--cpu--gpu-双链路性能瓶颈评估与优化路线p1-2026-12-04-立项待排期) 的「方案」到此细化为可直接派工的步骤。
> **2026-12-04 实施后状态**：在原未提交改动之上继续落地了 **C4 阻断项修复（帧代际 LRU）+ shaping/布局缓存**、C0 新增 shaping 计数与帧代际、C5 描边判定单测；C1/C2 拆分/C5 blit 外提沿用原实现并复测。**已交付 C2′ 浮层背景快照局部化**（实测 p50 −79.3%、逐位一致、默认开）、**C3 Table/Tree hover 行裁剪（限定场景）**（实测 p50 −71.5%、逐位一致）、**C6 alpha 补齐局部化（mac 路径）**（微基准 −98.3%，附逐像素单测）；两个遗留失败单测已修（单测全绿）。**C2 应用级静态底 / C6 mac IOSurface 双缓冲未实现**，原因见 [性能对比报告](CpuPerfComparison.md) §6 / §8。
> **推进顺序**：C0（已落地）→ C1 定档 → C2 拆分定档 + 静态底层 → C4 修容量闸 + shaping 缓存 → C5 泛化 → C3 → C6。
> **统一验收四件套**：① 逐位一致（容差 0）② burden 计数变化符合预期 ③ 同页 A/B 的 p50/p95 表 ④ 三后端（tiny-skia / vello-cpu / wgpu）与 Web 不回退。

## 0. 共用约定（先看这一节）

1. **开关**：`huiyu-gui-render-tiny-skia/src/perf.rs:15` 的 `TriKnob` 是三态（未决 / 强制开 / 强制关），必须能在**同一进程**来回切档；A/B 不能靠 `OnceLock<bool>`，否则缓存热度、CPU 调频、字体加载进度都不同，读数不可比。四把旋钮：
   | 旋钮 | 文件位置 | 环境变量 | 当前默认 | 作用 |
   |---|---|---|---|---|
   | `K_BAND_CULL` | `perf.rs:56` | `HYGUI_BAND_CULL` | 关 | C1 带级裁剪 |
   | `K_DAMAGE_SPLIT` | `perf.rs:58` | `HYGUI_DAMAGE_SPLIT` | 关 | C2 假全量拆多矩形 |
   | `K_TEXT_CACHE_CAP` | `perf.rs` | `HYGUI_TEXT_CACHE_CAP` | 开（已修，见 C4） | C4 位图缓存帧代际 LRU |
   | `K_TEXT_SHAPE_CACHE` | `perf.rs` | `HYGUI_TEXT_SHAPE_CACHE` | 开 | C4 shaping/布局缓存 |
   | `K_BLIT_CLIP_HOIST` | `perf.rs` | `HYGUI_BLIT_CLIP_HOIST` | 开 | C5 文本 blit 裁剪外提 |
   | `K_OVERLAY_PARTIAL_BG` | `perf.rs` | `HYGUI_OVERLAY_PARTIAL_BG` | 开（C2′，A/B 后定档） | 浮层背景区域快照，回退整幅路径 |
2. **基准命令**（已跑通，`EXIT=0`）：
   `CARGO_INCREMENTAL=0 cargo test --release -p huiyu-gui-render-tiny-skia --features hy-par-raster -- --ignored --nocapture ab_m101_bench`
   夹具见 `tiny_skia_render.rs:6616` 起：1920×1080、16 核、每档 4 轮 `off→on→off→on` 交叉，每轮 40/60 帧，首帧预热不计；逐位一致由 `assert_bytes_equal` 断言。
3. **插桩口径**：`HYGUI_PERF=1` 开；后端单行 `perf|raster.bands|us|bands=… drawn=…/… ratio=… text_hit=…/…`（`tiny_skia_render.rs:1548`）、`perf|text.cache.evict`（`:2965`）；core 侧 `perf|present.surface` 已有 `buffer_mut/raster_copy/submit/raster/swizzle` 五栏（`window.rs:219`）。**「无 bail 日志」不等于走快路**，成功路径必须打命中日志（M19 T3① 教训）。
4. **不要做的事**：不把 `perf|render.incr` 当帧间隔（M90 口径限制）；不把微基准的百分比直接写成产品帧率结论；`GpuPresent` 全幅 copy 的 backbuffer 未定义约束不适用于 CPU 链路，但反过来 CPU 脏区口径也不能照搬给 GPU。

---

## 1. C0 · 归因插桩 — 状态：已落地，待现场串表

**目标**：同页输出 `band_drawn/total`、`text hit ratio`、脏区提交决策，能直接进采样表。

1. `perf.rs`（新增模块，`lib.rs:10` 已 `pub mod perf`）：实现 `TriKnob`、`force_perf/peek/bump/bump_by/begin_frame/reset_all`、`Burden` 快照与 `band_ratio()/text_hit_ratio()`。刻意不反向依赖 core（会成环），但日志格式与 `HYGUI_PERF` 门控完全同构。
2. `tiny_skia_render.rs:4232` `render_to_buffer` / `:4444` `render_to_rgba` / `:4530` `present_rgba` 三入口帧首调 `begin_frame()`，保证 burden 表示「本帧」而非进程累计。
3. 行带循环 `:1471-1477` 累加 `BAND_DRAWN/BAND_TOTAL`；`rasterize_bands` 末尾 `:1548` 打 `perf|raster.bands`，字段含 `bands/band_h/drawn/total/ratio/text_hit/dirty_bands/sf/canvas`。
4. 文本命中在**真正决定是否付 shaping 成本的那一趟**计：带模式在 `warm_text_snapshot:2882`，单线程模式在 `draw_text_shape:2710`；两处口径必须一致，否则「同帧重复文本」会被记成 miss。
5. 缓存淘汰 `:2965` 打 `perf|text.cache.evict|0|cap=… dropped=…`；提交决策 `:4269` 打 `DAMAGE_FULL/RECTS/SKIP` 与 `SWIZZLE_PX`。
6. **剩余动作**：把上述单行接进现有采样脚本（与 `perf|render.incr`、`perf|present.surface` 同表）；在 `app.rs` 的 `render.full` 分支（`:1506` 附近）补一条「full 触发原因」字段，区分 `needs_full_render / !frame_reusable / overlay change / rail dirty / notification`。
7. **验收**：夹具页一行日志同时可抄出 `band_drawn/total` 与 `text hit ratio`；关插桩时计数器不跨帧增长。

## 2. C1 · 带级图元裁剪 — 状态：已落地（默认关），A/B 已通过，待定档与扩覆盖

**目标**：每条带只画包围盒落在本带内的图元，去掉「同一图元被 n 条带重复画」。

1. `warm_text_snapshot:2876` 在串行预热趟顺带产出 `spans: Vec<(i32,i32)>`，遍历序与绘制循环逐层逐图元一致；`rasterize_bands:1384` 用 `cull = spans.len() == shape_count` 守卫，对不上就退回全画，绝不错位剔除。
2. `shape_device_y_span:2922`：普通图元取 `bounding_box()`（已含描边外扩 + AA），乘 `scale_factor` 后 `floor-1 / ceil+1`；文本取位图高 + `physical_y - TEXT_CACHE_PAD`；无 bbox / 烘焙变换 / 查不到缓存 ⇒ 返回 `(i32::MIN, i32::MAX)` 一律绘制（保守不漏像素）。
3. 带循环 `:1443-1477` 每带 `[y0, y0+h)` 比较 `spans[gidx]`，命中才 `draw_one`；`drawn` 同时进 `RasterProfile` 与 burden。
4. **本轮实测**（`ab_m101_bench`，geo 40 行夹具，`HYGUI_PERF` 开，交叉 4 轮中位）：p50 **38 436→4 108 µs（−89.3%，9.4×）**，p95 **44 312→5 363 µs（−87.9%）**；`band_drawn/total` 340→176 / 340（ratio 1.000→0.518）；四把旋钮中 C1 逐位一致 OK。
5. **剩余动作**：
   - 用真实业务页复测（夹具是「图元铺满全高」的理想形态）；若 `band_ratio < 0.5` 且 p95 无回退，把 `K_BAND_CULL` 默认档从关改开（`TriKnob::with_default`），保留环境变量一键回退。
   - 扩覆盖：当前对带变换 / `Shape::Image` / 无 bbox 图元一律不裁；逐类补 `shape_device_y_span` 分支并加单测（判窄一行即掉像素），参考已有 `shape_y_span_covers_bounding_box:6484`。
   - 复核 AA 余量：描边、渐变、圆角切口在设备像素非整数边界上必须仍有 1px 余量；新增页型一律先跑逐位一致再谈收益。
6. **验收**：像素差 0；视口页 `band_ratio < 0.5`；真实页 p95 不劣化。

## 3. C2 · 静态底 / 假全量拆分 — 状态：拆分已落地（默认关，A/B 极优），静态底层尚未实现

### 3a 假全量拆多矩形（已落地）

1. `union_area():912` 计算脏区**真实并集**（重叠只算一次）；`DAMAGE_SPLIT_MAX_PERMILLE` 为比例闸。
2. `render_to_buffer:4254`：仅当 `bbox_over && K_DAMAGE_SPLIT && !full && union_area*1000 ≤ canvas_area*permille` 才 `split=true`；否则沿用 `use_full`；`present_rects` 按矩形列表提交。
3. Web/rgba 路径 `:4467` 同口径补一份，避免两条呈现腿一条拆、一条整幅。
4. **本轮实测**（「左上 + 右下各一条窄脏带」夹具）：p50 **592→16 µs（−97.3%）**，p95 **1 250→18 µs（−98.6%）**；`swizzle_px` **2 073 600→0**；提交决策 `full=1 → rects=1`；逐位一致 OK。
5. **剩余动作**：在真实 overlay 开关 / rail hover 序列上标定 `DAMAGE_SPLIT_MAX_PERMILLE`（当前值是保守起点）；确认 `window.rs:178` `buffer.age()!=1 → force_full_damage` 不会把拆分收益吃掉；达标后开默认档。注意该夹具刻意制造「包围盒 >60% 但并集很小」，收益是**该形态的上界**，不是所有全量帧都能这么降。

### 3b 静态底缓存（未实现，C2 的另一半）

1. 复用现成接口：`huiyu-gui-graphics/src/render.rs:374` `Render::rasterize_static_bitmap` + `StaticBitmap`，tiny-skia 实现在 `tiny_skia_render.rs:4687`；`Canvas`/`ScrollView` 已在控件级用它（`canvas.rs:721`、`scrollview.rs:907`）。**不要造第二套静态位图实现。**
2. 在 `app.rs:1506` 的 full 分支把图层分「静态底 / 动态件」：整窗背景渐变、固定装饰、常驻 rail 归静态；按 `(window_id, view_id, theme, width, height, scale_factor)` 作缓存键，主题切换 / `clear()` / `resize()` 置失效。
3. 小脏帧先 blit 静态底再画动态件；静态底失效或键不匹配则退回整树重绘。注意 z 序与 `alpha_stack`：静态底必须位于所有动态件之下，opacity 不能被吞掉。
4. 与 `Canvas::clear_canvas_damage_rects`（`widget_factory.rs:5087` 附近的全帧复位）对齐：静态底复用帧不得遗留上一帧的 damage_rects。
5. **验收**：同一交互序列 `perf|render.full` 次数下降、`swizzle_px` 不再每帧出现 2 073 600；静态底开关逐像素一致。

### 3c C2′ 浮层背景快照局部化（已落地，默认开，2026-12-04）

1. **接口**：`huiyu-gui-graphics/src/render.rs` 新增 `Render::save_background_regions(&[(f32,f32,f32,f32)])`（逻辑像素矩形），默认实现回退整幅 `save_background` —— wgpu / vello / Web 零改动。
2. **tiny-skia 后端**：新增 `saved_background_regions: RwLock<Option<Vec<(DamageRect, Vec<u8>)>>>`；`save_background_regions` 按 `scale_factor` 转物理像素、夹到画布、只拷贝这些区域；`restore_background` 优先按区域只读回写并登记**局部** damage（`full_damage` 不再置位），快照可重复恢复。整幅与区域两条路径互斥，`has/clear_saved_background` 同口径。
3. **调用点收口**：`WidgetRegistry::save_background_smart`（`widget_trait.rs`）是六处调用点的唯一口径 —— `app.rs` 5 处 + `window.rs` 1 处。有通知或无浮层时回退整幅；否则传 `get_overlay_bounds()`。通知没有统一 bounds API，局部化会留残影，故直接回退。
4. **安全回退**：旋钮关、区域为空、矩形 >16、面积 ≥80% 画布（Dialog 类）都自动回退整幅；`HYGUI_OVERLAY_PARTIAL_BG=0` 可一键关。
5. **实测**：整周期（基础层落像素 → 快照 → 画浮层 → restore → hover 重绘 → 提交）p50 **5 770→1 193µs（−79.3%）**、p95 **7 034→2 303µs（−67.3%）**；`swizzle_px` 2 073 600→0，`dmg(full/rects)` 1/0→0/1；逐位一致 OK（夹具含浮层横向位移 6px）。浮层 320×240 占画布 3.7%，是**放大上界**，不是产品 FPS。
6. **剩余门禁**：真机目视四态（dropdown 展开/收起、tooltip 跟随、notification 出现、rail 脏）确认无残影；三后端矩阵不回退。

## 4. C4 · 文本两级缓存 + 容量闸 — 状态：已实施（阻断解除，A/B 已验收）

**历史阻断**：原「512 条超限整表清空」在 700 条动态文本夹具下 p50 4.4ms → 303ms（+6748%，命中率 700/700→0/700）。**已修复并复测**：700 条夹具 p50 4 655→5 013µs（+7.7% 噪声）、p95 6 517→6 412µs（−1.6%），命中率保持 700/700，逐位一致。

1. **容量闸 → 帧代际 LRU（已落地）**：`TextLru<K,V>` 记录 `(V, 最近使用帧代际, tick)`；`perf::begin_frame()` 无条件递增 `FRAME_ID`，`begin_text_generation()` 在三个呈现入口同步代际。淘汰只挑「连续两帧未使用」的陈旧条目，本帧/上一帧工作集可临时超过 cap；另设 `cap*4` 硬上限防止全动态文本无界增长。淘汰日志改为每 600 次抽样一条。
2. **shaping/布局缓存（已落地）**：`TextLayoutCache` 的 key = `(文本, 族, 字号 bits, 字重, 样式, sf bits, max_width bits, flags|mode)`，**不含颜色**；value = `Arc<TextLayout { jobs: Arc<Vec<GlyphJob>>, line_w, block_h }>`。AA 超采样路径与 ClearType 子像素路径共用；AA 路径把 `Buffer::draw` 换成 `SwashCache::with_pixels` 重放缓存字形，坐标与 cosmic-text 逐像素一致。
3. **实测**：颜色逐帧变化页（位图必 miss）p50 21 499→17 633µs（−18.0%）、p95 −16.8%，`shape hit` 0/40 → 40/40，逐位一致 OK。
4. **仍未做到的部分**：key 含文本内容，因此「内容也变化」的动态文本（时钟、计数器）仍要重新 shaping；要拿到原 Roadmap 估计的 5~10×，还需做字形级 advance 缓存/按变化边界切 run，属于下一轮工作，不以本轮结果冒充。
5. **验收**：700 条夹具不再出现命中率归零；`text_lru_protects_recent_frames_and_evicts_stale` 单测通过；`ab_m101_bench` 全部逐位一致。

## 5. C5 · 免遮罩判定泛化 — 状态：文本 blit 外提已落地；stroke 判定已覆盖并补单测，image 原本就走求交免遮罩

1. `blit_axis_range():644` 与 `K_BLIT_CLIP_HOIST` 把逐像素的「画布边界 + clip 窗」比较外提为行/列区间；`blit_cached_text:3149` 使用；已有单测 `blit_axis_range_equals_per_pixel_filter:6420` 保证与逐像素判定同区间。
2. **本轮实测**（120 段文本夹具）：p50 **3 699→3 057 µs（−17.4%）**，p95 **6 014→4 681 µs（−22.2%）**，`hoist=148` 次 blit 走快路；逐位一致 OK。r0 轮 on 比 off 慢属交叉噪声，报告取两轮中位。
3. **剩余动作**：把 `shape_inside_clip:2180` 现在只覆盖圆角矩形的包含判定，扩展到 stroke 路径与 `draw_image_shape:2528` 的图像 blit；包含判定同样要求「包围盒（描边外扩 + 1px AA）完整落在 clip ∩ canvas 内」，且保持三道回退护栏（切口进圆弧 / 裁剪边非设备整像素 / 渐变填充继续走 mask）。
4. 复用 `clip_mask_hits/misses`（`tiny_skia_render.rs:93`）作为「遮罩访问下降」判据；每类新图元都要 `assert_bytes_equal`。
5. **验收**：clip mask 访问计数下降、逐位一致、视口切边页慢图元榜清空。

## 6. C3 · 控件内脏区下沉 — 状态：**已交付（限定场景 + 通用钩子双轨）**

> **2026-12-04 落地记录**：按评估结论走「控件内部自裁剪」切口，不给 Widget trait 加通用钩子。
> - `table.rs` / `tree.rs`：记录 hover 行/列前值；`handle_mouse_move_changed` 计算新旧差异并登记 `hover_damage`；`render()` 入口一次性消费剪裁。
> - `render_hover_rows_only`：清背景矩形 → `push_clip` → 只画新旧 hover 行 → `pop_clip`（Tree 按 `VisibleRange` 只遍历目标区间）。
> - **准入护栏**（`hover_damage_rect`）：合并单元格、距离 >30% 行高或 >2 行 pitch、跨 header、嵌套滚动、带 `cell_tooltip` 帧 → 一律回退整绘。
> - A/B：`c3_rows_frame` 8 行夹具，hover 前后**逐字节一致**；p50 **4 164→1 188µs（−71.5%）**、p95 −66.5%，band 60/328→0/0（只画 2 行）、swizzle 整幅→0。
>
> **通用钩子补齐（同日第二批）**：原方案 1–5 步已按轻量版落地——
> - Widget trait 新增 `dirty_region_hint() -> Option<Vec<(f32,f32,f32,f32)>>`（默认 `None`，绝对逻辑坐标行区间）；
> - Render trait 新增 `add_damage_hint`（默认 no-op；tiny-skia 与当前裁剪窗求交后并入脏区列表，不支持的后端零回归）；
> - `render_dirty_widgets` / `render_dirty_widgets_only` **收口到共用 `render_dirty_widget_one`**：透明度 + 增量标记 + ScrollView 视口注入 + hint 兜底 clip/局部脏区四件事单点维护（根治「两条腿口径漂移」）；
> - Table/Tree 实现该钩子（与 `hover_damage` 同源同回退条件），注册表层 `HYGUI_WIDGET_ROW_DIRTY=0` 一键回退；
> - 单测：Table/Tree hint 同源回退 2 条 + 注册表 clip/damage 登记 2 条；全量回归 core 1283/0、tiny-skia 55/0。
> - Code / ScrollView 的行区间 hint 待其具备脏行状态后接入（钩子机制已就位，只需覆写 `dirty_region_hint`）。

1. 现有基础：`Canvas::set_damage_rect/add_damage_rect/effective_clip`（`canvas.rs:189-215`）已能做画布内子区裁剪；`ScrollView::render_template_content(render, dirty: Option<(top,bottom)>)`（`scrollview.rs:6537`）已有滚动条带补绘；缺的是「控件把脏行区间告诉注册表」。
2. 给 `Widget` trait 增加默认实现 `fn dirty_region_hint(&self) -> Option<Vec<[f32;4]>> { None }`；在 `Table`（`table.rs:1597` `row_pitch`、`visible_range`）、`Tree`（`tree.rs:1875` `visible_row_range`）、`ScrollView`（模板布局 `positions`）、`Code`（行号 × 行高）各自返回受影响行区间（绝对逻辑坐标）。
3. 在 `widget_trait.rs:4688` `render_dirty_widgets` 与紧随其后的 `render_dirty_widgets_only` **两处同口径**接入：渲染前按 hint 调 `render.push_clip_f32` / `add_damage_logical`，渲染后 pop；`widget_alpha_effective` 与 ScrollView viewport 注入逻辑保持不变。遗漏其中一处会造成「走哪条脏路径画面不同」。
4. 与 `app.rs:2075` 起的 `request_redraw_dirty` 口径合流；全帧路径 `widget_factory.rs:5087` 复位 Canvas damage，避免脏行区间跨帧残留。
5. 加旋钮一键回退；只渲染可见受影响行，不遍历全部数据（M90 已证明虚拟化的 `walked` 是常数级，别把 C3 做成新的全量遍历）。
6. **验收**：M93 同页五段采样重跑，`list_big_top` p95 5.47ms → 2.5~3.5ms、p95/p50 ≤ 2；万行深滚 p50 1.61ms 不得回退；像素逐位一致。

## 7. C6 · 提交面减负 — 状态：**Windows 已交付（原状）+ alpha 补齐局部化已实现（mac 路径）**；IOSurface 双缓冲仍为平台里程碑

> **2026-12-04 落地记录（alpha 补齐局部化）**：
> - `window.rs` 新增 `force_opaque_in_damage(buf, w, h, &[DamageRect])`：只把 damage 矩形覆盖像素 `|= 0xFF00_0000`，越界矩形自动裁剪；附逐像素单测 `c6_opaque_fixup_touches_only_damage_rects`。
> - `mac_surface.rs`：`cpu_buf` 强制不透明从**整幅扫描**改为只补 `take_present_damage` 矩形；无 damage 回退整幅。
> - 微基准 `c6_opaque_damage_bench`（1920×1080，damage=320×240）：**full 352.0 → damage 5.8µs（−98.3%）**。
> - 原方案 1–4 步（IOSurface 双缓冲）未做，保留如下：

1. **macOS `MetalSurface`**（`mac_surface.rs:14/26/232`）：当前「常驻 `cpu_buf` + 整幅 `replaceRegion`」是 v1。升级路径：自建持久 `MTLTexture`（或 IOSurface 双缓冲）承载上一帧内容 → 从 Render 的脏矩形列表只更新对应 region → `nextDrawable` 上屏。drawable 内容未定义，不能直接对 drawable 做局部更新；alpha 强制 `0xFF00_0000` 的处理要保留（现已局部化）。
2. **softbuffer**：`window.rs:162-230` 每帧 `buffer_mut()` 可能新分配 12.4MB 冷页（in-app copy 9ms 的主体）。评估让渲染层直接写回可复用输出面，需给 `PresentSurface` 增加「取持久缓冲」接口，并保持 `buffer.age()!=1 → force_full_damage` 语义。
3. 风险与护栏：`HYGUI_METAL_XACT` 旧同步模式保留；`presentsWithTransaction=false` 下脏区上传的撕裂 / 闪烁必须真机验；任何一档出问题能一键回退到常驻 `cpu_buf`。**不要**把 GPU 链路的 backbuffer 约束套过来直接用局部 copy。
4. **验收**：`perf|present.surface` 的 `submit` 不再随窗口面积线性增长；2160×1440 copy 段 3~12.6ms → <1~3ms。

---

## 8. 检查点（派工粒度）

| 检查点 | 动作 | 通过条件 | 可回退旋钮 |
|---|---|---|---|
| CP0 | 把 C0 单行接进采样表，跑一次基准留档 | 一行同时有 band/text/damage 读数 | `HYGUI_PERF=0` |
| CP1 | C1 真实页复测并定默认档 | 逐位一致、`band_ratio<0.5`、p95 不劣化 | `HYGUI_BAND_CULL=0` |
| CP2 | C2 拆分阈值标定 + 静态底层 | `render.full` 次数下降、`swizzle_px` 非整幅 | `HYGUI_DAMAGE_SPLIT=0` |
| CP3 | C4 先修 LRU，再加 shaping 缓存 | 700 条夹具不再暴涨、60 帧 miss≈0 | `HYGUI_TEXT_CACHE_CAP=0` |
| CP4 | C5 stroke/image 免遮罩 | mask 访问下降、逐位一致 | `HYGUI_BLIT_CLIP_HOIST=0` |
| CP5 | C3 行区间脏（已落地限定场景） | hover 前后逐位一致、hover 帧 p50/p95 显著下降（实测 −71.5%） | 合并单元格/跨行/tooltip 自动回退整绘 |
| CP6 | C6 平台呈现面 | `submit` 不随面积线性增长（alpha 补齐已局部化 −98.3%；双缓冲待立项） | `HYGUI_METAL_XACT=1` / 旧表面 |

**最终交付门禁**：逐像素回归 0 差、`WGPU_BACKEND` 三端矩阵与现有 59/59、62/62 基线不回退、每档都有同页 A/B 表（见 [性能对比报告](CpuPerfComparison.md)），没有新读数前不改 Roadmap 的「预期收益」为结论。
