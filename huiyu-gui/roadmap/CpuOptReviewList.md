# CPU 链路优化清单（评审用，2026-12-05）

> 评审对象：`huiyu-gui` CPU 提交链路（tiny-skia + softbuffer/GDI）。GPU 直出链路独立评审，不在此列。
> 数据出处：[CpuPerfReport.md](CpuPerfReport.md)（唯一性能文档，全部为真机/同进程 A/B 实测）。
> 环境基线：Windows、2800×1960 物理（sf=2.0）、M93 探针页、v4 注入驱动 8 角度。

---

## 一、已完成项（评审确认，共 10 项）

| # | 项 | 一句话说明 | 实测结果 | 回退 |
|---|---|---|---|---|
| 1 | C0 归因插桩 | TriKnob 旋钮 + `HYGUI_PERF` 单行日志 | 支撑设施 | `HYGUI_PERF=0` |
| 2 | C1 带级图元裁剪 | 并行带只画带内图元 | 微基准 p50 **−89.3%**（复测 −87.1%，逐位一致） | `HYGUI_BAND_CULL=0` |
| 3 | C2 假全量拆多矩形 | 脏区按真实并集拆局部提交 | 微基准 p50 **−97.3%**（复测 −96.8%，逐位一致） | `HYGUI_DAMAGE_SPLIT=0` |
| 4 | C2′ 浮层背景局部化 | 浮层只快照/回写自身区域 | p50 **−79.3%**（复测 −81.0%，含位移 6px，逐位一致） | `HYGUI_OVERLAY_PARTIAL_BG=0` |
| 5 | C3 hover 行裁剪 + 通用钩子 | Table/Tree hover 只画新旧 2 行 | p50 **−71.5%**（复测 −68.8%，逐字节一致） | `HYGUI_C3_HOVER_CLIP=0` / `HYGUI_WIDGET_ROW_DIRTY=0` |
| 6 | C4 文本两级缓存 + 帧代际 LRU | 修 +6748% 阻断 + shaping 缓存 | 阻断解除（容量闸常态页复测 +16.5%，**只在阻断上有价值**）；颜色逐帧页 p50 **−18.0%**（复测 −13.2%） | `HYGUI_TEXT_CACHE_CAP=0` / `HYGUI_TEXT_SHAPE_CACHE=0` |
| 7 | C5 blit 裁剪外提 | 逐像素 clip 比较外提为行/列区间 | p50 **−17.4%**（复测 **−4.4%** ⇒ 引用区间 −4~17%，机制计数稳定） | `HYGUI_BLIT_CLIP_HOIST=0` |
| 8 | C6 alpha 补齐局部化（mac） | 整幅扫描改按 damage 矩形 | 微基准 **−98.3%**（附逐像素单测） | 无 damage 回退整幅 |
| 9 | T0.0 链路切换 | example 默认移出 `3d`，回归 CPU softbuffer | 依赖图零 wgpu；Scene3D 页优雅降级 | 页面显式 `--features 3d` |
| 10 | T1.1.3 CursorEntered 去重 | 200ms 短窗去重兜底全帧重绘 | **hover 1814 次全帧归零、进程总 CPU 196.5s→11.8s（−94%）**；目视无留白残影 | `HYGUI_CURSOR_ENTER_DEDUP_MS=0` |

**整体兜底**：全部旋钮 `=0` ≈ 回到优化前行为。验证状态：微基准 **7 项**逐位一致断言全过
（2026-12-05 复测同向、幅度普遍低 2~13pp，逐轮读数与「行带并行 vs 顺序」精度全貌见
[CpuPerfReport.md](CpuPerfReport.md) §2.4.1–§2.4.3；取证工装 `ab_m101_bench` / `diag_par_diff` 已随该批删除，
常跑等价性门禁保留）；单测全绿（core 1283/0、tiny-skia 55/0）；真机 8 角度端到端零回退。

> **2026-12-08 复核（M101 CPU 侧结清批次，未取新读数）**：上面那行括号里的计数是 2026-12-05 评审轮快照，
> 已随中间批次扩容 ⇒ 现行基线是 **core 1352/0（4 ignored）、tiny-skia 55/0（3 ignored）、
> 工作区合计 1723 passed / 0 failed / 58 ignored**（含 49 条 doc-test；`huiyu-gui-designer` 与
> `huiyu-gui-example` 不在该次工作区运行范围内）。同批 `cargo check --workspace --all-targets` 零告警通过。
> 逐 crate 计数见 [Roadmap.md](Roadmap.md) M101 §6 第 2 条，完整门禁表见
> [RoadmapFinished.md](RoadmapFinished.md) 的「2026-12-08 M101 CPU 侧结清批次」归档章。

---

## 二、待评审决策项（2026-12-05 优化轮 2 后更新）

> **本轮重大发现**（D5 插桩立功）：带并行路径把脏区汇总成**整带矩形**（宽=全画布×8 带），
> 触发「包围盒假全量」整幅 swizzle——这是基线 sweep 帧时 11.38ms 的真正主因，此前被误判为
> 「swizzle 已贴带宽墙」。D2 让默认档回归串行 + 紧致脏区局部提交后，**sweep 帧时 11.38→1.79ms
> （−84%）、fps 14.2→22.2、进程总 CPU 11.8→2.0s**。同二进制对照（`HYGUI_PAR_RASTER=1`）证实
> 是机制而非环境。微基准 7 项逐位一致全过、单测全绿、目视无残影。

| # | 项 | 状态 | 结果 / 结论 |
|---|---|---|---|
| D1 | 滚动像素平移（scroll blit） | **前提失效，重新评估** | 其目标「整幅 swizzle 4.9ms」已被 D2 消除（sweep raster_copy 现 1.08ms 局部提交）；sweep 帧时已 1.79ms，剩余成本 ≈ 紧致 swizzle 0.44ms + BitBlt ~0.7ms + 光栅 0.59ms，**无 35% 空间可挖**。潜在后续：若未来恢复带并行，先做「带路径紧致脏区汇总」而非像素平移 |
| D2 | PAR_RASTER 自适应默认档 | ✅ **已完成**（`4272f5a`） | raster 段并行仅 C1 生效或显式 `HYGUI_PAR_RASTER` 时启用；默认档 sweep −84%（见上） |
| D3 | C1 真实页定档 | ✅ **已完成，结论=保持关** | 开 C1 连带启用带并行→整带脏区→假全量回归：sweep raster_copy 5.2ms（vs 串行 1.08ms），**净负**。C1+带并行组合仅在「大工作量全帧」理论有益，而全帧已被 hover 去重消灭，无场景 |
| D4 | C3 钩子扩展（Code/ScrollView） | **评估完毕：无可观效益，保持现状**（2026-12-05 复核，`d4_hover_probe` 实测） | ① Code 控件无任何 hover 状态，hover 不触发其重画，钩子无的放矢；② ScrollView 容器已做子件级局部重绘（`dirty_children`），行级脏在内层 List/GridView——但两者只有 `hovered_index`、无 hover damage rect 状态，「各覆写一个方法即接入」前提不成立，实际需新增状态跟踪 + ScrollView 局部路径钩子消费 + 单测；③ 实测（`PROBE_DEDUP_MS=100000` 隔离补偿全帧）：List 整控件 hover 增量 p50 ≈1.9ms，为**每次行跨越一帧的事件驱动负载**——T1.1.3 消灭 37fps 循环后无持续负载，剩余收益每事件 ≤1ms 级，与 D3「无场景」同判 |
| D5 | 插桩补 `damage=n/area` | ✅ **已完成**（`4272f5a`） | 已立功：暴露整带脏区假全量机制 |
| D6 | mac Metal 驻留纹理双缓冲（T3，原设想写的是 IOSurface） | **已落码，待真机**（2026-12-08；原 2026-12-05 评审定「保留不执行」） | 实现改为**自建驻留三缓冲 `MTLTexture`（`Shared`）+ 脏区局部 `replaceRegion` + 整幅 blit**，未采用 IOSurface 包装（偏差理由见 Roadmap M102 要点 1）；开关 `HYGUI_METAL_RESIDENT` **缺省关**，任一环节失败自动退回旧直写通路。阻塞项未变——仍在 mac / iOS 真机资源；Windows 开发期只做实现不验收，四条判据原样未勾 |

### 推进顺序（轮 2 后）

- **本轮已完成**：D2 / D3（结论=不开）/ D5。
- **已评估不投入**：D1（前提失效取消）；D4（2026-12-05 复核无可观效益，保持现状，见上表）。
- **保留不执行**：~~D6 mac（等资源）~~ ⇒ **2026-12-08 已落码**（`HYGUI_METAL_RESIDENT` 缺省关），剩余部分仍是「等 mac / iOS 真机资源取证」。

### 排期（按优先级，工作日估算）

| 周次 | 项目 | 结果 |
|---|---|---|
| 第 1 周（已完成，提前） | D2 PAR_RASTER 自适应档 | ✅ `4272f5a`，sweep −84% |
| 第 1 周（已完成，提前） | D5 damage 插桩 | ✅ `4272f5a`，暴露整带脏区机制 |
| 第 1 周（已完成，提前） | D3 C1 定档 | ✅ 结论=保持关（开它连带带并行净负） |
| 第 2~3 周 | D1 滚动像素平移 | **取消立项**（前提被 D2 消除）；后续方向改为「带路径紧致脏区汇总」预研 |
| 已评估（2026-12-05） | D4 C3 钩子扩展 | **保持现状**（无可观效益：Code 无 hover 态；List/GridView 缺脏行状态、接入成本高于预期；行跨越增量 ~1.9ms 且事件驱动） |
| 2026-12-08 | D6 mac Metal 驻留纹理 | **已落码、缺省关**（评审原为「保留不执行」，本轮按用户指示提前实现）；`cargo check --target aarch64-apple-ios` 过，mac 侧逐行镜像不验证 |
| 2026-12-08 | M101 CPU 侧结清（C0/C1/C2/C4/C5） | **五条结清 `[x]`、无新读数**：判据按现有证据逐条改写（C1 旋钮名更正为 `HYGUI_BAND_CULL` 且 ratio **0.518 未达 <0.5**；C2 前半「静态底」转**排除项**；C4 的 60 帧判据**不能归因容量闸**；C5 的「clip mask 计数下降」按累计制插桩**不可判定**）。原文与结清口径已归档到 [RoadmapFinished.md](RoadmapFinished.md)，M101 整章**未关闭** |
| 2026-12-08 | G0′ 光栅段分相插桩（Roadmap §5·G0） | **已落码 + 8 条常驻单测 + 零告警门禁**，判据保持 `[ ]`（本轮明确「只落码、读数留给用户跑」）；取数命令见 [CpuPerfReport.md](CpuPerfReport.md) §5.3 补记 |
| 待用户跑读数 | G0′ 取证 ⇒ 再谈 G1~G6 | **Roadmap §5 的 G1/G2/G3/G4/G6 在 G0 拿到分相读数前一律不得排期**（无分相 ⇒ 谁也无法验收） |
| 真机到位后 | D6 验收 | 四条判据（submit 拆相、三场景目视、像素对照、回退）仍需 mac / iOS 真机，全部未勾 |

**关键依赖**：~~D5 → D1~~（D1 已取消）；D6 与其余项完全独立。
**总量**：第 1 周三项已全部完成；D4 复核无可观效益保持现状、D6 已落码（缺省关）但**四条判据待真机取证**——CPU 链路优化**无待开工项**，唯一在途是 D6 的真机验收（受 mac / iOS 资源阻塞，不是工作量）。

---

## 二′、GPU 直出链路（G 轮，2026-12-05，评审确认）

> 独立链路（WgpuRender + GpuPresent，`--features 3d` opt-in）。本轮完成拆相基线 + 一项预防性优化，
> **结论：GPU 链路在本机已无每帧瓶颈，端到端全面优于 CPU 链路**。

> ⚠ **两套 G 编号不是同一件事**（2026-12-08 澄清，避免交叉引用踩坑）：**本表 §二′ 的 G0/G1** 说的是
> 提交轮 `7980de3` 的两件事——**present 段拆相插桩**、**composite 趟脏区 scissor**；而
> [Roadmap.md](Roadmap.md) M101 **§5 的 G0~G6** 是 GPU 光栅链路的另一套排期编号，其中
> **G0 = `wgpu_render.rs` 的 encode/pass/upload/文本分相插桩**（G1~G6 的前置门）。
> 两组号**同名不同物**：本表的「G0 ✅」不等于 Roadmap 的「G0 ✅」——后者 2026-12-08 已**落码但仍未取证**，
> 状态保持 `[ ]`，因此 **Roadmap §5 的 G1~G6 依旧不得排期**。引用时务必带上「present 侧 / raster 侧」限定词。

| # | 项 | 状态 | 结果 / 结论 |
|---|---|---|---|
| G0 | 提交段拆相插桩 | ✅ 完成（`7980de3`） | `present.surface` 统一格式：flush/acquire/copy/submit/present_api/damage/mode；此前 GPU 链路只有 `present=` 合并值（旧 13ms 读数废弃） |
| G1 | composite 趟脏区 scissor | ✅ 完成（`7980de3`），收益=噪声 | 增量帧 composite 收窄到命令 scissor 并集（逐位一致，`HYGUI_GPU_COMPOSITE_SCISSOR=0` 回退）；真机开/关读数在噪声内——GPU 全屏写本就廉价，保留为**低算力 GPU 预防档** |
| — | GPU 链路基线（本轮产出） | 数据 | sweep 增量帧 p50 **1.13ms**（draw 585µs + present 505µs）、wheel 0.03ms、resize 全量 6.7ms；present_api/acquire 无 vsync 阻塞；wgpu 单测 16/0 + 62/0 全绿；滚动中目视无残影 |
| G0′ | **光栅段**分相插桩（= Roadmap §5·G0，非本表 G0） | **已落码、待取证**（2026-12-08） | 新建 `huiyu-gui-render-wgpu/src/gpu_perf.rs`（399 行 + 8 条常驻单测）：`perf|gpu.raster` 17 字段（`encode_us/submit_us/us_per_draw/draws{,_shape,_image,_text}/glyph_new/shape_calls/upload_bytes/tex_upload_bytes/atlas_upload_bytes/tex_created/pass_count/msaa/cs/win`）+ `perf|gpu.copy` 三 kind（`scroll_blit/save_bg/restore_bg`）。⚠ 口径限制：`encode_us/submit_us` 是 **CPU 墙钟**（wgpu 异步、无栅栏 ⇒ 读不到 GPU 执行时长）、批次边界 ≠ 帧边界；**未取任何新读数**，上面那行基线数字与本行无涉 |

> ⚠ **本表 `16/0 + 62/0` 是 M105 交付轮快照、已失效**（2026-12-08 复核）：现行基线为
> `cargo test -p huiyu-gui-render-wgpu --features 3d` **105/0（1 ignored）**、默认档 **59/1**、
> 工作区 **1723/0（58 ignored）**；现行号见本表「一、已完成项」末尾的 2026-12-08 复核块。

**GPU vs CPU 链路同口径对比**（2800×1960，同驱动同角度）：

| 指标 | CPU 链路（轮 2 优化后） | GPU 直出链路 |
|---|---:|---:|
| sweep 增量帧 p50 | 1.79ms | **1.13ms** |
| 提交段（swizzle+BitBlt / copy+present） | ~1.1ms | **~0.5ms** |
| resize 全量帧 | ~22ms | **~6.7ms** |

**建议**：GPU 直出已具备转默认链路的性能条件，但涉及硬件兼容（无 wgpu 环境回退 CPU）、
wasm/移动端口径与 Scene3D 页面默认依赖，属**产品决策**，建议单独立项评审而非并入性能里程碑。

---

## 三、已排除方向（评审知晓即可，不再投入）

| 方向 | 排除原因 |
|---|---|
| swizzle 显式 SIMD | 并行 copy 已达 ~12GB/s 有效带宽，贴内存带宽墙 |
| C2 damage split 开默认档 | 滚动脏区真实并集 >600‰，真机 206/208 帧仍全幅 |
| T1.2 DXGI 表面 | BitBlt 仅占提交段 25~35%，非主导段 |
| 滚轮小脏帧优化 | ~40µs@63fps，已贴 60Hz 重绘调度地板 |
| C2 应用级静态底 | 触发全量帧的场景本身让底图失效，收益窗口窄 |

---

## 四、口径红线（评审讨论时统一）

1. 所有毫秒数是**单帧渲染成本分相**（页侧节拍 ≈33ms 非 vsync），不得换算 FPS。
2. 微基准百分比是**放大夹具上界**，不得直接当产品帧率结论；默认档以真机数据定档。
   同夹具轮间差实测可达 13pp（C5 −17.4% → −4.4%）⇒ 一律按**区间**引用，且隔离微基准工装
   已于 2026-12-05 删除，新读数须先按 [CpuPerfReport.md](CpuPerfReport.md) §2.4.4 重建夹具或改走真机 A/B。
3. 真机数据均在 CPU softbuffer 链路（无 `3d`）采集；GPU 链路历史读数（`present=13ms`）已废弃不可比。
   GPU 链路新基线见 §二′（拆相后各段均 <1ms，无 vsync 阻塞）。
