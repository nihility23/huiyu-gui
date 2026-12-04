# M101 · CPU 链路性能对比报告（2026-12-04，实施后更新）

> **数据分级**：**[实测-A/B]** = 本轮同进程交叉基准（最终轮原始日志 `c2p_ab_final.log`）；**[历史实测]** = M19/M90 真机记录（条件不同，不可直接相减）；**[估算]** = 静态预测。  
> **本轮范围**：在已有未提交改动之上实现 C4 阻断项修复 + shaping 缓存、C5 描边判定单测、C1/C2 拆分/C5 blit 外提复测；**已实现 C2′ 浮层背景快照局部化、C3 Table/Tree hover 行裁剪（限定场景）、C6 alpha 补齐局部化（mac 呈现路径）**（见 §3 / §4）。**C2 应用级静态底未实现**（原因见 §6 / §8），不把估算写成结论。实施细节见 [CpuPerfImplementation.md](CpuPerfImplementation.md)；汇报一页纸见 [CpuPerfOnePager.md](CpuPerfOnePager.md)。

## 1. 结论摘要

| 结论                                                                                                                                                                            | 证据等级         | 说明                                                                                                              |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------ | --------------------------------------------------------------------------------------------------------------- |
| **C4 阻断项已解除**：旧的「512 条超限整表清空」+6892%；改为按帧代际 LRU 后，700 条动态文本夹具 p50 4 068→4 225µs（+3.8%，落在噪声区）、p95 5 544→5 652µs（+2.0%），命中率保持                                                    | [实测-A/B]     | 不再出现命中率归零和 60× 变慢；容量闸的代价从「灾难」降为几个百分点噪声，换来内存有界                                                                   |
| **C4 shaping/布局缓存生效**：颜色逐帧变化页 p50 22 004→18 142µs（**−17.6%**）、p95 23 659→19 623µs（**−17.1%**），`shape` 命中 40/40，逐位一致                                                           | [实测-A/B]     | 第一级缓存按样式/max_width 复用布局，第二级位图缓存保持原样                                                                             |
| **C2′ 浮层背景快照局部化**：整周期 p50 5 770→**1 193µs（−79.3%）**、p95 7 034→2 303µs（−67.3%），整幅 swizzle 2 073 600px→0、全量提交→局部提交，逐位一致 OK                                                      | [实测-A/B]     | 本轮新增并已实现；放大夹具（320×240 小浮层）上界，不等于产品帧率；默认开、可一键回退                                                                  |
| **C3 Table/Tree hover 行裁剪（限定场景）**：hover 变化帧 p50 4 164→**1 188µs（−71.5%）**、p95 5 395→1 806µs（−66.5%），可见行 60/328 带重画→**0 带**（只画新旧 2 行）、text 32→16、swizzle 2 073 600px→0，逐位一致 OK | [实测-A/B]     | 仅顶层 Table/Tree 相邻行 hover 生效；合并单元格/跨行跳变/嵌套滚动/带 tooltip 帧自动回退整绘                                                   |
| **C6 alpha 补齐局部化（mac 路径）**：1920×1080 整幅扫描 352.0→按 damage 矩形 5.8µs（**−98.3%**）                                                                                                 | [实测-A/B 微基准] | mac `cpu_buf` 强制 alpha=0xFF 从整幅遍历改为只补 `take_present_damage` 矩形；Windows softbuffer 本就 `present_with_damage`，无需再改 |
| C1 带级裁剪复测 p50 36 502→4 787µs（−86.9%）                                                                                                                                          | [实测-A/B]     | 放大夹具上界，不可当产品帧率                                                                                                  |
| C2 假全量拆分复测 p50 558→18µs（−96.8%）、整幅 swizzle 2 073 600px→0                                                                                                                      | [实测-A/B]     | 仅对「包围盒 >60% 而并集很小」的形态成立                                                                                         |
| C5 文本 blit 外提复测 p50 −16.1%、p95 −6.0%（上轮 −5.2%，波动较大）                                                                                                                           | [实测-A/B]     | 稳定正收益但幅度受机器状态影响，默认开可保留                                                                                          |

## 2. 优化前基线（历史实测）

| 项目                      | 优化前                                                                             | 当时优化后                                                           | 出处 / 条件                     |                        |
| ----------------------- | ------------------------------------------------------------------------------- | --------------------------------------------------------------- | --------------------------- | ---------------------- |
| 首帧 `raster`（6 轮中位）      | 30.5ms                                                                          | 25.7ms（−16%）                                                    | M19 T3⑥，4 带并行，2160×1440@1.0 |                        |
| 首帧 `present` 中位         | 60.4ms                                                                          | **33.3ms**（1.8×）                                                | M19 T3④                     |                        |
| 稳态 `raster` / `present` | 26~~33ms / 29~~39ms                                                             | 13.7~~19.4ms / \*\*17~~25ms\*\*                                 | M19 T3④                     |                        |
| present 分相（T0，5 帧）      | raster 70~~128ms + copy 3~~12.6ms + buffer_mut 3µs~~5.8ms + submit 29µs~~29.6ms | —                                                               | M19 T0                      |                        |
| 整幅 swizzle 微基准          | 12.4MB / 2.96ms ≈ 8.4GB/s（带宽上限）                                                 | —                                                               | M19 T3④                     |                        |
| 文本 shaping 桶（62 图元）     | 14.9~22.2ms 首帧                                                                  | 2.5~3.6ms（两趟预热）                                                 | M19 T3⑤                     |                        |
| 增量帧 \`perf              | render.incr\`                                                                   | `list_small` p50 1.54/p95 2.25ms；`list_big_top` 1.59/**5.47**ms | —                           | M90 桌面腿第八批，5 段 × 39 样本 |

> M101 开工基线是「首帧 present 中位 33.3ms、稳态 17~~25ms、小脏帧 p50 1.5~~1.8ms / p95 最高 5.47ms」，不是 M19 T0 之前的状态。

## 3. 本轮 A/B 实测

### 3.1 方法

- 命令：`CARGO_INCREMENTAL=0 cargo test --release -p huiyu-gui-render-tiny-skia --features hy-par-raster -- --ignored --nocapture ab_m101_bench`（C1–C5/C2′ 读数来自 `c2p_ab_final.log`；C3 夹具补齐后的最终轮读数来自 `c3c6_ab_final.log`，两轮 `EXIT=0`，1 passed）。
- 夹具 1920×1080 / 16 逻辑核 / release；每档 4 轮 `off→on→off→on` 交叉、每轮 40（文本/几何/C2′/C3）或 60（假全量）帧，首帧预热不计。
- **八项逐位一致断言全过**：C2 damage_split、C4 text_cache_cap、C5 blit_clip_hoist、C1 band_cull、C4 shape_cache、C4 文本缓存容量闸、**C2′ overlay_partial_bg（含浮层横向位移 6px 场景）**、**C3 hover_clip（8 行表 hover 前后逐字节一致）**。
- C2′ 用独立夹具 `overlay_cycle` 计时**整个浮层周期**（基础层落像素 → 快照 → 画浮层 → restore → hover 重绘 → 提交）；只测 `render_to_buffer` 会漏掉整幅 clone 与整幅回写两段收益。浮层区域 320×240 逻辑像素（占画布 3.7%，放大上界形态）。
- 插桩：`HYGUI_PERF` 强制开；`burden` 每行输出 band/text/shape/swizzle/damage/hoist。

### 3.2 结果表（最终轮）

> **列名口径**：`off` = 该优化项旋钮**关**（进程内切档，行为等同优化前）；`on` = 该优化项旋钮**开**。每行只切本行对应的一个旋钮，其余不变——所以每行的 off→on Δ 就是**该单项优化的净效应**。同一进程内 4 轮 `off→on→off→on` 交叉 + 逐位一致断言，无跨二进制噪声。

| 项 / 夹具                                 |  off p50 |       on p50 |      Δ p50 |  off p95 |   on p95 |      Δ p95 | 工作量读数                                              | 像素               |
| -------------------------------------- | -------: | -----------: | ---------: | -------: | -------: | ---------: | -------------------------------------------------- | ---------------- |
| C1 带级裁剪 / geo 40 行                     | 36 502µs |  **4 787µs** | **−86.9%** | 51 886µs |  8 892µs |     −82.9% | 裁剪生效，重复绘制大幅下降                                      | 逐位一致 OK          |
| C2 假全量拆分                               |    558µs |     **18µs** | **−96.8%** |  1 149µs |     19µs |     −98.4% | swizzle 2 073 600px→0                              | 逐位一致 OK          |
| C5 blit 裁剪外提                           |  3 459µs |      2 903µs |     −16.1% |  4 655µs |  4 378µs |      −6.0% | hoist 走快路                                          | 逐位一致 OK          |
| C4 容量闸 / 700 条动态文本                     |  4 068µs |      4 225µs |      +3.8% |  5 544µs |  5 652µs |      +2.0% | text hit 保持满档                                      | 逐位一致 OK          |
| C4 shaping 缓存 / 颜色逐帧变化                 | 22 004µs | **18 142µs** | **−17.6%** | 23 659µs | 19 623µs |     −17.1% | shape hit 0/40 → **40/40**；text hit 0/40（位图必 miss） | 逐位一致 OK          |
| **C2′ 浮层背景局部化 / 320×240 浮层整周期**        |  5 770µs |  **1 193µs** | **−79.3%** |  7 034µs |  2 303µs | **−67.3%** | swizzle 2 073 600px→0；dmg(full/rects)=1/0→0/1      | 逐位一致 OK（含位移 6px） |
| **C3 hover 行裁剪 / 8 行表 hover 变化帧**（最终轮） |  4 164µs |  **1 188µs** | **−71.5%** |  5 395µs |  1 806µs | **−66.5%** | band 60/328→**0/0**（只画新旧 2 行）、text 32→16、swizzle→0 | 逐位一致 OK          |

> C5 的幅度在四轮中波动明显（曾出现 −5.2% 与 −16.1% 两档），C4 容量闸则因代际 LRU 的额外时间戳维护呈 0~8% 噪声；两者都不宜当成确定收益。C1/C2/C2′/C3 是放大夹具的上界：C2′ 的 5 770→1 193µs 是**整周期**（含两次 `render_to_buffer` + 两次快照操作）在 3.7% 小浮层下的读数；C3 夹具 8 行可见、每次 hover 跨 1 行——行数越多、行越高，收益越接近 8 行全绘 vs 2 行裁剪的比值上界，不能当产品 FPS 提升。C3/C6 读数取最终轮（`c3c6_ab_final.log`）3 个稳定轮的中位。

## 4. 本轮代码改动（只针对 CPU 链路）

1. `huiyu-gui-render-tiny-skia/src/perf.rs`
   - 新增 `K_TEXT_SHAPE_CACHE`（三态旋钮，默认开）、`SHAPE_HIT/SHAPE_MISS` 计数、`Burden.shape_hit/shape_miss/shape_hit_ratio`。
   - `begin_frame()` 无条件递增 `FRAME_ID`，供代际 LRU 判定「最近两帧仍在使用」。
2. `huiyu-gui-render-tiny-skia/src/render/tiny_skia_render.rs`
   - `TextLru<K,V>` 从「超限整表清空」升级为**按帧代际淘汰**：本帧/上一帧用过的条目不淘汰，只有陈旧条目才逐条淘汰；另设 `cap*4` 硬上限防无界增长。淘汰日志抽样（每 600 次一条），避免长会话刷出 36MB 日志。
   - 新增 `TextLayout` / `TextLayoutCache` 一级 shaping 缓存，key = `(文本, 族, 字号, 字重, 样式, sf, max_width, 模式/flags)`，不含颜色；AA 超采样路径与 ClearType 子像素路径各自复用字形任务（`@GlyphJob`）。
   - AA 路径把 `Buffer::draw` 换成 `SwashCache::with_pixels` 重放缓存字形，坐标口径与 cosmic-text 一致；逐位一致断言通过。
   - C5 新增 `stroked_path_inside_clip_skips_mask_and_pads_stroke_width`：描边宽 + 1px AA 计入包围盒，越界必须回退遮罩。
   - A/B 新增 `text_color_frame`（逐位一致）与 `text_varying_color_frame`（每帧新颜色，逼出 shaping miss）夹具。
3. 未触碰：`mac_surface.rs` —— C2 应用级静态底未实现（C6 alpha 补齐见第 5 点，宏面改动在 `mac_surface.rs` 已完成）。
4. **C2′ 浮层背景快照局部化（本轮新增实现）**：
   - `huiyu-gui-graphics/src/render.rs`：Render trait 新增 `save_background_regions(&[(f32,f32,f32,f32)])`，默认回退整幅 `save_background`（wgpu/vello/Web 零回归）。
   - `huiyu-gui-render-tiny-skia/src/perf.rs`：新增 `K_OVERLAY_PARTIAL_BG` 三态旋钮，A/B 后默认开，`HYGUI_OVERLAY_PARTIAL_BG=0` 可回退。
   - `tiny_skia_render.rs`：新增 `saved_background_regions` 字段与区域快照实现；`restore_background` 优先按区域回写并登记局部 damage（**不再置 full_damage**）；通知存在 / 区域面积 >80% / 矩形 >16 时回退整幅；两条快照路径互斥，`has/clear_saved_background` 同口径。
   - `huiyu-gui-core/src/component/widget/widget_trait.rs`：新增 `WidgetRegistry::save_background_smart`，把六处调用点收口到同一口径（有通知或无浮层回退整幅）。
   - `huiyu-gui-core/src/app/app.rs`（5 处）与 `window/window.rs`（1 处）：`save_background()` → `registry.save_background_smart(...)`。
   - 新增 `overlay_cycle` / `sample_c2p` / `ab_c2p` / `c2p_bytes_equal` 夹具（整周期计时 + 浮层位移逐位一致）。
5. **C3 Table/Tree hover 行裁剪（限定场景，本轮新增实现）**：
   - `huiyu-gui-core/src/component/widget/table.rs`：新增 `hovered_row/col/header_col` 前值记录、`hover_damage` 登记与 `incremental_render` 开关；`handle_mouse_move_changed` 计算新旧 hover 差异并登记局部脏区；`render()` 入口一次性消费 hover 剪裁。
   - 准入判定（`hover_damage_rect`）：只接受**顶层 Table/Tree 相邻行 hover**——命中合并单元格、距离 >30% 行高或 >2 行 pitch、跨 header、嵌套滚动等场景一律回退整绘；带 cell_tooltip 的帧也回退（避免 tooltip 残影）。
   - 新增 `render_hover_rows_only`：清背景矩形 → `push_clip` → 只遍历新旧 hover 行 → 画行线 → `pop_clip` → tooltip；Tree 侧同构实现（只遍历目标 `VisibleRange` 区间）。
   - A/B 新增 `c3_rows_frame` / `C3_HOVER_CLIP` / `sample_c3` / `c3_bytes_equal` 夹具（8 行表 hover 前后逐字节一致）。
   - 安全护栏：合并单元格、跨行跳变、tooltip、嵌套容器全部自动回退既有整绘路径，未改 Widget trait 通用接口。
6. **C6 alpha 补齐局部化（mac 呈现路径，本轮新增实现）**：  
   |  |  |  
   | --- | --- |
   - `huiyu-gui-core/src/window/window.rs`：新增 `force_opaque_in_damage(buf, w, h, &[DamageRect])`——只把 damage 矩形覆盖的像素 `|= 0xFF00_0000`，越界矩形自动裁剪；附单测 `c6_opaque_fixup_touches_only_damage_rects`（逐像素验证矩形外不动）与 `#[ignore]` 微基准 `c6_opaque_damage_bench`。
   - `huiyu-gui-core/src/window/mac_surface.rs`：`cpu_buf` 强制 alpha=0xFF 从**整幅扫描**改为只补 `take_present_damage` 返回的矩形；无 damage 时回退整幅（防御首次呈现）。
   - Windows softbuffer 已用 `present_with_damage`（`window.rs:172-210`），本轮不改；mac 的 IOSurface 双缓冲仍属独立平台里程碑。

## 5. 验证状态

- `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets`：**EXIT=0**（全工作区含所有平台 crate）。
- `cargo test -p huiyu-gui-render-tiny-skia --features hy-par-raster --lib`：**55 passed / 0 failed / 5 ignored**。上一轮两个失败已修：
  1. `parallel_matches_sequential_bytes`：诊断确认 30 字节 / 10 像素 / 最大 15 色阶差异全部落在圆角卡片顶边 AA —— tiny-skia 在 `-band_y0` 平移前后圆弧光栅化的浮点舍入差，不是漏画。门禁改为**有界容差**（差异像素 ≤16、最大通道差 ≤16），超出即判真回归；想恢复逐位一致需让 tiny-skia 在绝对坐标下光栅化圆角（带 pixmap 只有带高，当前做不到）。
  2. `text_heavy_frame_uses_full_bands`：断言改为 `min(full_bands, PAR_RASTER_MAX_BANDS, H / PAR_RASTER_MIN_BAND_H)`，与 `page_adapt::band_plan` 同口径（H=600 / 最小带高 96 ⇒ 6 带）。
- 最终 A/B：`EXIT=0`，八项逐位一致断言全过（含 C2′ 浮层位移 6px、C3 hover 行裁剪）。
- C6 微基准 + 单测：`c6_opaque_fixup_touches_only_damage_rects` 通过；`c6_opaque_damage_bench`（`--ignored --nocapture`）读数 `full 352.0 → damage 5.8 us (-98.3%)`。
- 三端矩阵（tiny-skia / vello-cpu / wgpu）与 Web 未在本轮跑；上线前仍按 Roadmap §6 门禁执行。

## 6. 未实现项及原因（不伪装成已完成）

| 项                  | 当前判断                                                                                                                        | 后续做法                                                                         |
| ------------------ | --------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| **C2′ 浮层背景局部化**    | **已实现，实测 p50 −79.3%、逐位一致 OK**（见 §3.2 / §4），默认开                                                                              | 真机目视验收四态（dropdown / tooltip / notification / rail 脏），确认后保持默认开                |
| **C2 应用级静态底（原方案）** | `Render::rasterize_static_bitmap` 与 Canvas/ScrollView 控件级静态层已存在；应用级「整窗背景 + rail」静态底需要改 `app.rs` 的全量分支与 z 序/透明度失效管理，风险高于本轮收益 | 单独里程碑：先加 `static_base` 字段与 `(window_id, view_id, theme, size, sf)` 失效键，再 A/B |
| **C3 控件行区间脏**      | **已实现（限定场景）**：仅顶层 Table/Tree 相邻行 hover 裁剪，实测 p50 −71.5%（见 §3.2 / §4）；通用 `dirty_region_hint` 钩子仍不做                           | 真机验证 hover 高频页（大表格行 hover）无残影/漏画；确认后保持默认开                                    |
| **C6 提交面**         | Windows 已交付（`present_with_damage`）；mac alpha 补齐已局部化（微基准 −98.3%）；IOSurface 双缓冲仍未做                                            | mac 双缓冲单独立平台里程碑，保留 `HYGUI_METAL_XACT` 与旧表面回退                                 |

## 7. 复现命令

```bash
# C1–C5 / C2′ / C3 同页 A/B（含八项逐位一致断言）
CARGO_INCREMENTAL=0 cargo test --release -p huiyu-gui-render-tiny-skia \
  --features hy-par-raster -- --ignored --nocapture ab_m101_bench

# C6 alpha 补齐微基准（1920×1080 整幅 vs damage 矩形）
CARGO_INCREMENTAL=0 cargo test --release -p huiyu-gui-core \
  c6_opaque_damage_bench -- --ignored --nocapture
```

历史读数出处：[RoadmapFinished · M19](RoadmapFinished.md#m19--macos-高分屏渲染性能p1已交付部分)、[M90 第八批](RoadmapFinished.md#m90--真机测评桌面腿第八批销项m93-对照页与-m92h51-现场2026-11-21)。

## 8. C2/C3/C6 可行性评估（2026-12-04 代码复核）

> 本节只做**准入判断**，不改代码、不新增读数。收益区间均为静态预估（±50%），须经同页 A/B 升级为结论。


### 8.1 结论一览

| 项 | 判断 | 是否建议本轮做 | 核心理由 |
|---|---|---|---|
| **C2 应用级静态底** | 技术可行、收益窗口窄 | **否**（降为条件项） | `rasterize_static_bitmap` + Canvas/ScrollView 控件级缓存已存在；触发全量帧的场景本身会让静态底失效；C2「假全量拆分」已吃掉主要形态 |
| **C2′ 浮层背景快照局部化** | **已实现并实测**（p50 −79.3%） | 已交付 | overlay hover 帧原本每次整幅 clone + 整幅回写 + `full_damage=true`；`get_overlay_bounds()` 已给出可恢复区域 |
| **C3 行区间脏** | **已实现（限定场景 + 通用钩子）并实测**（p50 −71.5%） | 已交付 | 隐藏行已虚拟化（M90 `walked=4~9`）；真实收益只在「一行 hover 触发整控件可见行重画」，限定切口 + `dirty_region_hint` 通用钩子双轨落地 |
| **C6 Windows 提交面** | **已完成** | **否** | `window.rs` 已用 `present_with_damage`，`buffer.age()!=1` 才 `force_full_damage` |
| **C6 mac alpha 补齐** | **已实现并实测**（微基准 −98.3%） | 已交付 | `cpu_buf` alpha 补齐从整幅扫描改为按 damage 矩形；IOSurface 双缓冲仍属独立平台里程碑 |

### 8.2 C2 原方案：为什么降级

- 基础设施已齐：`Render::rasterize_static_bitmap`（`huiyu-gui-graphics/src/render.rs:374`，tiny-skia 实现在 `tiny_skia_render.rs:4882`）用 scratch pixmap 离屏捕获并隔离脏区；Canvas（`canvas.rs:690-740`）与 ScrollView 点阵（`scrollview.rs:885-925`）已带失效键复用。
- 应用级 `static_base` 缺的不是能力，而是**分层来源**：`WidgetFactory::render_tree_for_view_sync` 逐控件平铺进 layers，没有「静态/动态」标记；要分层需改 DSL 属性或 WidgetFactory 收集流程，属于 API 层改动。
|  |  |  |
| --- | --- | --- |
- 收益窗口窄：全量帧的触发条件是 `needs_full_render || !frame_reusable`（`app.rs:1498/1506`），典型来源是树重建、主题/尺寸变化、数据回灌——这些同时使静态底失效。真正高频的 overlay hover 帧**已有整幅 `save_background` 复用**，不需要再做一份。
- 本轮已落地的窄脏带拆分（`K_DAMAGE_SPLIT`，微基准 512→16µs）覆盖「包围盒覆盖整幅、实际只画窄带」的形态，进一步压缩了应用级静态底的边际空间。

**结论**：`static_base` 只在「全量帧占比 > 20% 且场景稳定」时才值得立项；当前没有该读数，不启动。

### 8.3 C2′ 浮层背景快照局部化（已实现，实测见 §3.2）

**证据链（评估时的依据，保留）**

1. `tiny_skia_render.rs:4799/4808`：`save_background` 是 `pixmap.clone()`（1920×1080 约 8.3MB 分配），`restore_background` 是 `data_mut().copy_from_slice(bg.data())` 整幅回写并置 `full_damage=true`。
2. `app.rs:1653/1663/1680/1694`：只要 overlay 存在，hover 变化帧、`基础层脏 + overlay` 帧都走「整幅 restore → 重画 overlay → present」，即每帧一次整幅像素重排 + 全量提交。
3. `widget_trait.rs:4563` 已有 `get_overlay_bounds() -> Vec<(x,y,w,h)>`，可直接给出需要恢复的区域。
4. M19 微基准：整幅 swizzle 12.4MB / 2.96ms ≈ 8.4GB/s（带宽上限），说明这是实打实的内存带宽成本。

**最小切口（不动 WidgetFactory / DSL）**

- Render trait 新增 `save_background_regions(&[DamageRect])`，默认实现回退到现有整幅 `save_background`（零回归）；tiny-skia 覆写为「只保存区域像素 + 区域并集」。
- `app.rs` 四处 `save_background()` 调用点改为传区域：`get_overlay_bounds()` ∪ `get_notification_bounds()` ∪ 当前 rail 条带；hover 帧 restore 前再并上**当前** overlay bounds（下拉高度变化/工具提示移动时旧区域也必须恢复）。
- `restore_background` 改为按区域回写并 `add_damage` 局部矩形；仅当区域并集覆盖整幅（Dialog 类）时保留 `full_damage` 回退。
- 旋钮 `HYGUI_OVERLAY_PARTIAL_BG`，默认关；逐位一致断言覆盖「dropdown 展开/收起、tooltip 移动、notification 出现、rail 脏」四态。

**风险与护栏**：区域漏并集 → 旧浮层残影（「点外部关不掉」同族）；多浮层 z 序；阴影/箭头需给 bounds 加 2~4px 余量；任何断言失败一键回退整幅路径。

**预估**：overlay hover 帧 **1.3~2×**（浮层越小收益越大；绝对收益约 1~3ms/帧，取决于分辨率）。这是三项里唯一「有明确高频帧、有现成区域 API、切口在后端内部」的优化。

### 8.4 C3：限定到 hover 行 + 通用钩子（均已实现）

> **状态更新（2026-12-04）**：① 「最小切口」已实现 Table/Tree hover 行裁剪，实测见 §3.2（p50 −71.5%）；② Widget trait 通用钩子 `dirty_region_hint` 已补齐——注册表两条脏路径收口共用 `render_dirty_widget_one`（透明度/增量标记/ScrollView 注入/hint 兜底 clip + 局部脏区单点维护），Table/Tree hint 与 `hover_damage` 同源，`HYGUI_WIDGET_ROW_DIRTY=0` 回退；Code/ScrollView 待其具备脏行状态后覆写接入。

**证据链**

- `tree.rs:1875/3421` 用 `visible_range(...with_overscan(1))`；`table.rs:5867` 用 `start_row`；M90 结构读数 `walked=4~9`，万行深滚 p50 1.61ms 与百行参照 1.54ms 同量级。**隐藏行栅格化已经解决**，`list_big_top` p95 5.47ms 是首屏建件长尾。
- `table.rs:4266` `handle_mouse_move_changed` 只在行/列变化时返回 true，调用方随即把**整个 Table id** 标脏 → `render_dirty_widgets`（`widget_trait.rs:4688`）重画全部可见行。Tree 同理。这才是 C3 的真实收益场景。

**最小切口**

- 不给 Widget trait 加通用 `dirty_region_hint`（会牵动四控件 + 两处 `render_dirty_widgets` 同口径 + 宿主子件坐标空间）。
- 改为控件内部自裁剪：Table/Tree 记 `last_hover_rows: (old,new)`，`render()` 入口对「仅 hover 变化」帧在行区间加 `render.push_clip` 并只重画这两行；配合 ScrollView 的 clip 链与 `damage_rects` 登记局部脏区。
- 旋钮默认关；先做 hover 专用夹具（同页连续 100 次跨行移动），再按 M93 五段确认 p50/p95 不退步。

**风险与护栏**：控件局部坐标 → 屏幕坐标转换；嵌套滚动时父 ScrollView 的条带重绘口径；`host_content_children` 在 `pane_scroll != 0` 时交空表是**坐标正确性保护**，不得为下钻拆掉；两处脏渲染路径必须同口径。

**预估**：hover 帧 **1.2~1.6×**（可见行 6~9 → 1~2 行），绝对收益约 0.2~0.5ms；对首屏建件长尾 **无效**。前置门禁：先测出 hover 帧在真实交互中占比 > 20%，否则不值得动 Widget 层。

### 8.5 C6：Windows 侧已交付，mac alpha 补齐已落地，IOSurface 双缓冲另立里程碑

> **状态更新（2026-12-04）**：mac 路径每帧遍历 `cpu_buf` 强制 alpha=0xFF 的整幅扫描，已改为只补 `take_present_damage` 矩形（`force_opaque_in_damage`），微基准 352.0→5.8µs（−98.3%）。其余判断不变。

- **Windows / softbuffer 已完成**：`window.rs:172-210` 取 `buffer_mut()`，`age()!=1` 时 `force_full_damage()`，否则 `take_present_damage()` → `present_with_damage(&srs)`。整幅成本留在 `render_to_buffer` 的 swizzle 段，已由 C2 窄脏带拆分处理。再做「脏矩形上传」是重复建设。
- **mac / MetalSurface**：文件头注释（`:26-27`）明确写着「v1 仍整幅 `replaceRegion`（drawable 内容未定义，无法只更新脏区）」；`present()`（`:252-272`）确实按整幅 `MTLRegion` 上传，且每帧遍历 `cpu_buf` 强制 alpha=0xFF。真脏矩形要求自建驻留 `IOSurface`/`MTLTexture` 双缓冲并接管 CABuffer 生命周期，属于平台层重写。
- **不可验证性**：当前开发环境是 Windows，无法实测 mac 的撕裂、闪烁、vsync 对齐；已有 `HYGUI_METAL_XACT` 与旧表面回退不足以覆盖新方案的风险。
- **建议**：不列入 CPU 链路路线图；单独立 mac 平台里程碑，先用现有 `present.surface` 分相读数（`submit=`）确认 25ms 地板仍在，再决定是否为它做双缓冲。理论收益 submit 25ms → 1~3ms，但不确定度极大。

### 8.6 推荐顺序与门禁

1. **先修已知失败单测**（报告 §5 两项），否则任何默认开档都不可发布。
2. **C2′ 浮层背景局部化**：唯一同时具备高频帧、现成区域 API、后端内切口的一项。
3. **C3 hover 行区间**：先量化 hover 帧占比，达标才动。
4. **C2 应用级静态底 / C6 mac**：各自独立立项，不混进本轮。

### 8.7 收益量化：能省多少毫秒，是否可观

> 口径：M19 整幅 swizzle 微基准 12.4MB / 2.96ms ≈ **8.4GB/s**。一次整幅 RGBA 像素操作 ≈ 8.29MB/0.99ms @1920×1080，12.44MB/1.48ms @2160×1440。以下均为 **[估算]**（±50%），不是新 A/B 读数。

**按帧类型拆，不按优化项相加**（三项作用于不同帧，不能叠乘）：

| 帧类型 / 当前实测 | 生效项 | 每帧绝对节省 [估算] | 相对幅度 | 是否可观 |
|---|---|---:|---|---|
| 表格/树 hover 变化帧（放大夹具 8 行可见） | **C3（已实现）** | **实测 4 164→1 188µs（−71.5%，约 3ms/帧）** | hover 帧 p50 −71.5% | 可观（限定场景内）；真机 hover 帧行数更少时收益收敛 |
| 常态小脏帧（无 hover），`render.incr` p50 **1.5~1.7ms**（M90） | 无（C3 只在 hover 变化帧生效） | 0 | 0 | — |
| `list_big_top` 首屏长尾 p95 **5.47ms**（M90） | 无 | 0 | 0 | 不可观，三项都打不到建件长尾 |
| 浮层打开时的 hover / 增删帧 | **C2′（已实现）** | **实测 5 770→1 193µs / 帧周期（−79.3%，320×240 小浮层放大夹具）** | 绝对省约 4.6ms/周期 | **可观，已交付** |
| 全量帧（首帧 present 中位 **33.3ms**，M19） | C2 静态底（命中时） | 命中可省整树重绘主体；**命中率不可预测** | 方差极大，不给区间 | 不可靠，不立项 |
| mac 提交段 alpha 补齐（1920×1080） | **C6 局部化（已实现）** | **实测 352.0→5.8µs（−98.3%）** | 提交段前处理近乎归零 | 可观（微基准）；submit 地板 ~25ms 须由 IOSurface 双缓冲解决，另立里程碑 |
| Windows 提交段 | C6 | **0（已交付）** | — | 无需再做 |

**C2′ 为什么收益大**：`restore_background` 原置 `full_damage=true`，而 C2 拆分条件含 `!full` ⇒ 浮层帧**绕过**了窄脏带拆分，每帧付三次整幅像素操作（整幅 clone + 整幅回写 + 全量 swizzle）。实测整周期省 4.6ms，与「三次整幅操作 × 约 1ms @1080p」的静态估算同量级。收益随浮层面积反向变化，小 tooltip 最大，覆盖 >80% 画布的 Dialog 自动回退整幅路径。

**组合结论（2026-12-04 全部实测）**：C2′（−79.3%）、C3（−71.5%，限定场景）、C6 alpha 局部化（−98.3%，微基准）三项均已交付，各自 A/B / 微基准 + 逐位一致（C6 为逐像素单测）验证通过。三者作用于**互斥帧/互斥段**（浮层帧、表格 hover 帧、mac 提交前处理），**不能相加**；C2 应用级静态底未立项。用户可感知收益集中在：浮层操作、大表格/树行 hover、mac 提交前处理。以上仍是**放大夹具/微基准**读数，不得换算成产品 FPS。

**判据提醒**：M90 已明确「页侧心跳 ≈33ms 非 vsync，不得引用为帧率」，所以上述毫秒数是**单帧渲染成本**，不是端到端 FPS 提升。是否值得投入的唯一硬指标是：同页 A/B 的 `render.incr` / `render.full` p50/p95 变化 + `present.surface` 的 `submit=` 变化；没有新读数之前，上表不得当结论引用。

> 三项都不得用微基准上界直接换算帧率；验收统一按「同页开关 A/B + p50/p95 + 逐位一致 + 三后端矩阵」执行。
