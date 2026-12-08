# CPU 链路性能优化报告（M101 + M102 · 汇总版，2026-12-05）

> **本文件是唯一的 CPU 性能文档**，汇总了原 7 份分散报告（CpuPerfComparison / CpuPerfImplementation /
> CpuPerfOnePager / CpuPerfRealMachineReport / M101PlanAndValidation / M102SubmissionPlan /
> CpuLinkBaselineReport）的全部有效内容。原始数据均已合入本文件，历史明细可查 git 记录。

> **口径声明（最重要）**：本报告只涉及 **CPU 提交链路**（tiny-skia 软渲 + softbuffer/GDI）。
> **GPU 直出链路**（WgpuRender + GpuPresent，example 默认 `3d` 拉起 render-wgpu 的那条）
> 是独立链路、另行立项——早期真机报告的 `present=13ms` 就是 GPU 链路读数，已全部废弃，
> 不与本报告任何数字可比。链路切换的代码事实：`huiyu-gui-core/3d = ["render-wgpu", ...]`，
> `create_window_parts` 只要 render-wgpu 在依赖图内就整体切 GPU 直出（无运行时开关）；
> T0.0 已把 example 桌面默认依赖的 `3d` 移出（提交 `11d48a7`）。
>
> **口径红线**（M90 延续）：页侧节拍是 LoadingTick（≈33ms）非 vsync，所有毫秒数是**单帧渲染
> 成本分相**，不得换算 FPS；微基准百分比是放大夹具上界，不得写成产品帧率结论。

---

## 1. 优化项目清单（全部已交付，共 10 项）

### 1.1 M101 光栅侧优化（C0–C6，2026-12-04 交付）

> 下表读数是**交付轮（2026-12-04）**的微基准值。2026-12-05 本批做了一次全量复测，
> 同向但幅度普遍低 2~13pp（C5 差距最大）⇒ 引用时按 **§2.4.1** 的区间口径，勿再当单点结论。

| 编号 | 名称 | 解决什么问题 | 微基准实测（同进程 A/B，逐位一致） | 默认档 |
|---|---|---|---|---|
| C0 | 归因插桩 | 看不见每帧时间花在哪 | `perf.rs` TriKnob 旋钮 + `HYGUI_PERF=1` 单行日志 | 支撑设施 |
| C1 | 带级图元裁剪 | 同一图元被 n 条并行带重复光栅化 | geo 夹具 p50 **−89.3%**（38 436→4 108µs），band_ratio 1.0→0.52 | **关**（待真实页定档） |
| C2 | 假全量拆多矩形 | 脏区包围盒很大但实际并集很小，整幅提交 | 窄双带夹具 p50 **−97.3%**（592→16µs），swizzle 2 073 600px→0 | **关**（滚动场景不放行，已排除，见 §4） |
| C2′ | 浮层背景快照局部化 | 浮层每帧整幅 clone 背景 + 整幅回写 + 置全量 damage | 整周期 p50 **−79.3%**（5 770→1 193µs），含浮层位移 6px 场景 | 开 |
| C3 | Table/Tree hover 行裁剪 | 一行 hover 变化触发整个控件可见行重画 | 8 行夹具 hover 帧 p50 **−71.5%**（4 164→1 188µs），band 60/328→0/0；另有 Widget trait 通用钩子 `dirty_region_hint`（Code/ScrollView 待接入） | 开 |
| C4 | 文本两级缓存 + 帧代际 LRU | 位图缓存「超限整表清空」（曾 +6748% 阻断）；shaping 每帧重算 | 阻断修复（+6748%→噪声）；颜色逐帧页 p50 **−18.0%**，shape hit 0→40/40 | 开 |
| C5 | 文本 blit 裁剪外提 | 逐像素做画布边界 + clip 窗比较 | 120 段文本夹具 p50 **−17.4%**（3 699→3 057µs） | 开 |
| C6 | alpha 补齐局部化（mac 路径） | mac `cpu_buf` 每帧整幅扫描补 alpha | 1080p 微基准 **−98.3%**（352.0→5.8µs），附逐像素单测；Windows 本就 `present_with_damage` 无需改 | 开 |
| — | 假全量形态归因 | 「包围盒 >60% 判全量」误判 | 归入 C2 拆分解决（拆分夹具 −96.8%） | — |

**有意未立项（勿当成欠账）**：C2 应用级静态底（触发全量帧的场景本身让底图失效，收益窗口窄）。
~~C6 mac IOSurface 双缓冲~~ ⇒ 该项 2026-12-05 评审定为「保留不执行」，**2026-12-08 已按 M102·T3 落码**（见 §1.2 末行与 §5.1），
只剩真机取证未做。

> **2026-12-08 Roadmap 侧结清（本表读数不变）**：[Roadmap.md](Roadmap.md) M101 §3 的 **C0 / C1 / C2 / C4 / C5
> 五条已逐条结清 `[x]`** 并外移归档 →
> [RoadmapFinished · 2026-12-08 M101 CPU 侧结清批次](RoadmapFinished.md#roadmapmd-已结清项的外移归档2026-12-08-m101-cpu-侧结清批次)。
> 结清时按本报告既有读数**如实改写了四条判据**（未取新读数）：C1 `band_ratio` 实测 **0.518 未达判据线 0.5**、
> C2 的静态底半条转排除项、C4 的「60 帧 miss=0」不能归因给容量闸（off/on 两档 hit 同 1.00）、
> C5 的「clip mask 计数下降」按现行插桩不可判定。⇒ **引用本表时须同时带默认档与判据缺口**，
> 归档章末另登记一条 burden 出口缺口（五个计数器算了但没进日志）。

### 1.2 M102 链路级优化（2026-12-05 交付；T3 一行 2026-12-08 补）

| 项 | 内容 | 效果 | 提交 |
|---|---|---|---|
| T0.0 链路切换 | example 桌面默认依赖移出 `3d`，回归 CPU softbuffer 链路（tiny-skia + 常驻后备 DIB + GDI BitBlt）；需要 Scene3D 演示页显式 `--features 3d` | 让 CPU 链路优化真正参与端到端；未开 `3d` 时 DSL 中 Scene3D 标签按未知控件跳过、页面优雅降级 | `11d48a7` |
| T1.1.3 CursorEntered 兜底去重 | 光标进/出抖动把「低频兜底全量重绘」放大成 ~37fps × 26ms 持续负载（entered→TrackMouseEvent 补发 leave→entered 循环）。桌面 CursorEntered 分支按 **200ms 短窗去重**（窗内跳过且不续期，兜底频率仍 ≤1/窗）；**Occluded/Focused 不去重**（屏幕面确实被丢弃，真·低频），恢复路径零行为变化 | 真机 hover 三区 1814 次全帧重绘归零，**进程总 CPU 196.5s→11.8s（−94%）**；目视快速进出 5 次无留白无残影 | `f8ce11e` |
| T3 mac/iOS Metal 驻留纹理通路（**2026-12-08 落码，未取真机读数**） | CPU 只把本帧脏区 `replaceRegion` 进自建的常驻 `MTLTexture`（`Shared` 存储、**三缓冲**轮换）→ `nextDrawable` → 一条 blit **整幅**拷进 drawable（drawable 内容未定义，故 blit 不局部化）→ `presentDrawable:` + `commit`。折算规则、damage 内 alpha 补齐上移为 graphics 的 cfg-free 纯函数（`upload_regions` / `force_opaque_in_damage`，常驻单测 11 + 2 条在 Windows 真跑）；present 段插桩拆为六段并带 `regions=` / `path=[resident\|direct]`。**开关 `HYGUI_METAL_RESIDENT` 缺省关**，任一环节失败就地退回旧直写通路 | ⚠ **无读数**——设计目标是 mac 2160×1440 的 `submit` 3~12.6ms / ~25ms → <1~3ms，但该数字是**立项预测**；本机为 Windows，iOS 侧仅过 `cargo check --target aarch64-apple-ios` 类型校验，mac 侧逐行镜像不验证。**四条真机判据全部保持未勾**，见 [Roadmap.md · M102](Roadmap.md) | 待提交 |

### 1.3 旋钮清单（全量，含回退方式）

> 口径与实现已统一收敛到 `huiyu-gui-common/src/knob.rs`（布尔/数值/TriKnob/`HYGUI_PERF` 总门各一个实现，
> 各 crate 只调用不复刻）；使用侧速查表见 ReadMe「附录 A · 运行期开关速查」。本表保留性能标定结论视角。

| 环境变量 | 控制 | 默认档 |
|---|---|---|
| `HYGUI_BAND_CULL` | C1 带级裁剪 | 关 |
| `HYGUI_DAMAGE_SPLIT` | C2 假全量拆分 | 关（滚动场景不放行，已标定） |
| `HYGUI_OVERLAY_PARTIAL_BG` | C2′ 浮层背景局部化 | 开（`=0` 一键回退整幅） |
| `HYGUI_C3_HOVER_CLIP` | C3 hover 行裁剪（控件内） | 开 |
| `HYGUI_WIDGET_ROW_DIRTY` | C3 通用钩子（注册表级） | 开 |
| `HYGUI_TEXT_CACHE_CAP` | C4 位图缓存帧代际 LRU | 开 |
| `HYGUI_TEXT_SHAPE_CACHE` | C4 shaping/布局缓存 | 开 |
| `HYGUI_BLIT_CLIP_HOIST` | C5 blit 外提 | 开 |
| `HYGUI_CURSOR_ENTER_DEDUP_MS` | CursorEntered 兜底去重窗长 | 200（`=0` 回退旧行为） |
| `HYGUI_PAR_RASTER` | 带并行光栅化 | 随 feature（`=0` 强制单线程） |
| `HYGUI_PERF` | perf 插桩日志 | 关（`=1` 开） |
| `HYGUI_RENDER_SCALE` | 渲染分辨率封顶系数 | 默认 |
| `HYGUI_METAL_XACT` | mac 旧同步模式（仅 mac） | 关 |
| `HYGUI_METAL_RESIDENT` | M102·T3 Metal 驻留纹理 + 脏区局部上传通路（`TriKnob`，mac 与 iOS 共用一个出口 `window::metal_resident_enabled`） | **关**（未取真机读数，故按「改变帧时语义的新路默认关」定档；真机三场景验收后再翻默认档） |

> TriKnob 三态语义：**进程内强制档 > 环境变量 > 默认档**。同进程 A/B 必须用进程内切档，跨进程 A/B 用环境变量。

---

## 2. 优化前后 CPU 链路真机性能对比（核心数据）

### 2.1 测试环境与组定义

| 项 | 值 |
|---|---|
| 产物 | `target/release/huiyu-gui-example.exe`（无 3d = CPU softbuffer 链路） |
| 渲染/提交 | tiny-skia 软渲 + SoftbufferSurface（常驻后备 DIB + GDI BitBlt） |
| 夹具 | `ui/ac/m93_perf_probe`，客户区 **2800×1960** 物理（sf=2.0） |
| 驱动 | `scripts/huiyu_ab_driver_v4.py`（PostMessage 注入，8 角度）〔该脚本**已不在工作区**，见 §6 取回说明〕 |
| 采集 | `HYGUI_PERF=1`，`scripts/parse_perf_v4.py` 按 ANGLE 分段聚合 p50/p95〔同上〕 |

- **优化前基线**：提交 `11d48a7`（链路已切 CPU，但光栅/事件优化尚未含本轮 T1.1.3），默认档 vs knobsoff 两组。
- **优化后**：提交 `f8ce11e`（基线全部内容 + T1.1.3 CursorEntered 去重），同机同夹具默认档复测。

### 2.2 端到端对比（8 角度，优化前基线默认档 → 优化后默认档）

| 角度 | 优化前 | 优化后 | 变化 |
|---|---:|---:|---|
| **hover_list 全帧**（window.draw） | 367 帧 @37fps，p50 26.5ms | **0 帧**（剩 3 条增量 ~1.8ms） | **消除** |
| **hover_tree 全帧** | 660 帧 | **0 帧**（剩 8 条增量 ~1.7ms） | **消除** |
| **hover_grid 全帧** | 787 帧 | **0 帧**（剩 1 条增量 ~1.0ms） | **消除** |
| **进程总 CPU**（~99s 墙钟，默认档） | 196.5s | **11.8s** | **−94%** |
| **进程总 CPU**（knobsoff 组） | 55.0s | 7.25s | −87%（去重同样生效） |
| sweep5 滚动增量帧 p50 | 11.38ms | 11.48ms | 持平（未动，符合预期） |
| wheel 小脏帧 p50 | 41µs @62.8fps | 44µs | 持平（已贴 ~60Hz 重绘调度地板，无空间） |
| resize 全量 p50 | 22.1ms | 21.2ms | 持平 |
| 空闲静置 | 0 帧 | 0 帧 | 一致（零重绘，无空转） |

**一句话结论**：本轮优化消灭了唯一的持续性大浪费点（hover 全帧循环），端到端 CPU **−94%**；
滚动/滚轮/resize 帧时持平——滚动帧的成本在提交面（raster_copy），继续优化路径见 §5。

### 2.3 提交段拆相（present.surface，判定门核心证据）

拆相字段：`buffer_mut`（取后备缓冲等待）/ `raster_copy`（CPU 光栅 + `swizzle` 像素重排）/ `submit`（GDI BitBlt）。

> ⚠️ `raster/swizzle` 细分对无实际光栅的小脏帧（wheel）是陈旧值，不可信；下表只收录确有光栅的角度（优化前基线默认档）。

| 角度 | total p50 | buffer_mut | raster_copy p50（raster + swizzle） | submit≈BitBlt p50 |
|---|---:|---:|---|---:|
| sweep5 | 11.1ms | ≈0 | 7.46ms（2.19 + **4.85**） | 3.12ms |
| hover_list | 20.5ms | ≈0 | 14.52ms（**9.54** + 4.78） | 6.78ms |
| hover_tree | 20.4ms | ≈0 | 14.53ms（**9.60** + 4.75） | 6.41ms |
| resize | 18.9ms | ≈0 | 13.44ms（8.55 + 4.79） | 4.48ms |

**判定门结论**：
1. **主导段是 `raster_copy`（CPU 光栅 + swizzle），不是 GDI BitBlt**——BitBlt 只占 25~35%，
   **T1.2 DXGI 的启动前提不成立，暂缓**。
2. **swizzle（RGBA→BGRA 重排）是滚动增量帧 raster_copy 的 65%**（4.85/7.46ms）。
3. **并行光栅在真机全帧场景是净损失**：hover 全帧 raster 9.6ms（并行）vs 6.9ms（单线程），
   总 CPU 3.6×（196.5s vs 55.0s）——微基准收益未在真机复现。

### 2.4 微基准层证据（同进程 A/B，隔离光栅段）

M101 的光栅侧优化在**光栅段本身**全部有效（§1.1 表）；但真机整帧里光栅段占比小
（早期 GPU 链路实测滚动帧仅 3~4%、present 占 96%），**端到端提升要靠链路级优化兑现**——
这正是本轮 T1.1.3（−94%）远大于 M101 光栅项端到端收益的原因。

#### 2.4.1 交付后复测对照（2026-12-05，本批唯一一次全量复测）

> 夹具：`huiyu-gui-render-tiny-skia` 内 `#[ignore]` 的同进程 A/B（`m101_ab` 模块），画布
> **1920×1080 物理 / sf=1**、`--release`、**16 核**；每档 4 轮交叉复测（off→on 交替，用来压住
> 缓存热度与 CPU 调频这两个混杂因子），每轮 n=40 帧（C2 为 60），报告取四轮 p50/p95 的中位。
> ⚠ **该工装已随本批删除**（见 §2.4.4）⇒ 本表即最终读数。

| 旋钮 | 夹具形态 | off p50 | on p50 | Δp50 | off p95 | on p95 | Δp95 | 交付轮 Δp50 | 逐位一致 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|
| C1 `band_cull` | geo 40 行 + 带并行 | 36 983µs | 4 784µs | **−87.1%** | 47 561 | 6 111 | −87.2% | −89.3% | ✅ |
| C2 `damage_split` | 假全量（包围盒整幅、并集两窄条） | 516 | 16 | **−96.8%** | 806 | 24 | −97.1% | −97.3% | ✅ |
| C2′ `overlay_partial_bg` | 320×240 浮层整周期 | 6 198 | 1 178 | **−81.0%** | 10 484 | 1 670 | −84.1% | −79.3% | ✅ |
| C3 `hover_clip` | 8 行表重画 2 行 | 2 725 | 851 | **−68.8%** | 3 680 | 976 | −73.5% | −71.5% | ✅ |
| C4 `text_shape_cache` | 颜色逐帧变化 40 段 | 21 178 | 18 379 | **−13.2%** | 23 369 | 20 784 | −11.1% | −18.0% | ✅ |
| C4 `text_cache_cap` | 700 段动态文本 | 3 837 | 4 468 | **+16.5%（测不出收益）** | 4 674 | 5 057 | +8.2% | 阻断修复 | ✅ |
| C5 `blit_clip_hoist` | 120 段文本 | 3 321 | 3 174 | **−4.4%** | 3 918 | 3 813 | −2.7% | −17.4% | ✅ |

**burden 侧的机制证据**（与帧时同轮采得，不受计时噪声影响）：C1 `band 340/340 → 176/340`
（ratio 1.000 → 0.518）；C2 与 C2′ `swizzle 2 073 600px → 0`、`dmg full/rects 1/0 → 0/1`；
C3 `band 60/328 → 0/0` 且 `swizzle → 0`；C4 shaping `hit 0/0 → 40/40`；C5 `hoist 0 → 148`。

**三条复测结论（覆盖交付轮的表述）**：

1. **四项同向、量级一致**（C1/C2/C2′/C3 偏差 ≤3pp），C4 shaping −13.2% vs 交付 −18.0% 同向偏低
   ⇒ §1.1 的百分比今后一律按**区间**引用，不再当单点结论。
2. **C5 由 −17.4% 复测到 −4.4%**：两档 `hoist=0/148` 计数完全相同 ⇒ 机制成立，但收益幅度对缓存热度
   与 CPU 调频高度敏感（off 基数 3 699µs → 3 321µs）。该条今后只写 **−4~17%**，默认档仍**保持开**
   （无回归风险、无逐位变化）。
3. **C4 `text_cache_cap` 在常态页测不出收益**（本轮 +16.5%，且 off/on 两档 `text hit` 均 1.00
   ⇒ 夹具未触发淘汰路径）。它的价值**只在阻断**「超限整表清空」（交付轮实测 +6748% → 噪声区）。
   **禁止**引用成提速项；它的常跑门禁是单测 `text_lru_protects_recent_frames_and_evicts_stale`。

#### 2.4.2 逐位一致（判据③，容差 0）

本批共 **7 条**逐字节比对全过：C1 `band_cull`（geo 40 行）、C2 `damage_split`、
C2′ `overlay_partial_bg`（含浮层位移 6px 的 bounds 变化）、C3 `hover_clip`、C4 `text_cache_cap`、
C4 `text_shape_cache`（同文异色页）、C5 `blit_clip_hoist`——开/关后 1920×1080 输出缓冲**逐字节相同**。

> §2.4 标题原写「8 项」，本批日志实测为 7 条（4 把旋钮 + shape_cache + C3 + C2′），
> 第 8 项无从对应 ⇒ 已按实测改齐；`union_area_*` / `blit_axis_range_*` 是纯函数等价性断言，
> 不属「同一帧两档 buffer 比对」口径，不得混计。

#### 2.4.3 行带并行 vs 顺序的精度全貌（原 `diag_par_diff` 取证）

带渲染器把图元变换额外平移 `-band_y0` 后再交 tiny-skia 光栅化，同一条圆弧在大坐标（整幅）与
小坐标（带内）下的浮点舍入不同 ⇒ 边缘 AA 会差 1~2 个色阶。本批做了**全量逐像素枚举**
（夹具 W=160 / H=600，`band_plan = 6 带 × 100px`）：

| 指标 | 实测 |
|---|---|
| 差异字节数 | **30** / 384 000（0.0078%） |
| 差异像素数 | **10** / 96 000（0.0104%） |
| 最大通道差 | **15 / 255**（约 5.9%） |
| 位置分布 | 全在圆角卡片（radius 6）的**圆角弧 AA**：row 396 的 col 11/12/13、62/63、93/94/95；row 399 的 col 8、90 |
| 偏向 | 并行档普遍略「暗」：(255,255,255)→(240,240,240)、(122,123,127)→(108,109,113) |
| 其余区域 | 矩形内区、跨带渐变、被裁剪窗切到的圆角卡内区、文本 blit —— **全字节一致** |

- **归档更正**：该诊断早期写作「30 字节、**4 个像素**」，本批逐像素枚举实为 **10 个像素**
  （每像素三通道同差）；「4 像素」是只看首处差异邻域时的漏算。
- **门禁现状**：`parallel_matches_sequential_bytes` 用有界容差 `diff_px ≤ 16 && max_delta ≤ 16`
  （旧注释误写「≤8」，与本代码事实不符，已改齐）。本批实测 **10 / 15**——**贴上限**，
  AA 形态一旦变化就会误报 ⇒ 调容差前必须复测，不要凭旧数拍板。
- **不做逐位一致的原因**（条件仍未具备）：要让 tiny-skia 在绝对坐标下光栅化圆角，pixmap 必须达到
  整幅高度，与「带高只有 1/n」这一并行前提直接冲突 ⇒ 除非换光栅入口，否则不追。

#### 2.4.4 工装状态（本批已删除）

`ab_m101_bench`（`m101_ab` 内 `#[ignore]` 的同页 A/B）与 `diag_par_diff`（`par_raster_tests` 内
`#[ignore]` 的差异诊断）是 M101 交付期的临时取证工装，数据已全部收进本节，**本批连同样板夹具
（`geo_frame` / `text_frame` / `split_frame` / `c3_rows_frame*` / `overlay_cycle` 及 `sample`/`ab`/
`report`/`assert_bytes_equal` 一族）一并删除**。常跑门禁不受影响，全部保留在册：
`union_area_matches_pixel_marking`、`blit_axis_range_equals_per_pixel_filter`、
`shape_y_span_covers_bounding_box`、`text_lru_protects_recent_frames_and_evicts_stale`、
`parallel_matches_sequential_bytes`。

> 今后要复测微基准：从 git 记录取回工装源码
> `git show 8cff507:huiyu-gui-render-tiny-skia/src/render/tiny_skia_render.rs`（`mod m101_ab` /
> `fn diag_par_diff`），或改走 §2.1–§2.3 的真机 A/B——但驱动脚本也**已不在工作区**（随「整理文件夹」
> 提交 `ff9267d` 删除，取回见 §6），真机那条路的可复现性目前**并不优于**微基准，缺口登记在 M103 G5。
> 无论哪条路，**放大夹具的百分比都不得写成产品帧率结论**（口径红线）。

---

## 3. 关键教训（写在最前面给后来者）

1. **先拆相再优化**：早期真机报告把 GPU 直出的 `present=13ms` 当成 CPU 提交段读数，
   导致一轮「端到端无差异」的困惑。口径分清后才能判对优化对象。
2. **事件层浪费可能远大于像素层**：M101 把光栅段压到毫秒级，但 CursorEntered 抖动把
   「低频兜底」放大成 37fps 全帧重绘，一项 20 行的事件去重收益（−94%）超过全部 8 项光栅
   优化的端到端总和。**高频路径的触发面与像素成本同样重要。**
3. **真机复测微基准收益**：并行光栅微基准为正，真机全帧净损失——夹具形态≠产品形态，
   默认档必须以真机数据定档。

---

## 4. 已排除的方向（无优化空间，一句话备案）

swizzle SIMD（并行 copy 已达 ~12GB/s，贴内存带宽墙）；C2 damage split（滚动脏区并集 >600‰，
真机 206/208 帧仍全幅，与滚动场景不匹配）；T1.2 DXGI（BitBlt 仅占提交段 25~35%，非主导）；
滚轮小脏帧（~40µs@63fps，已贴 60Hz 重绘调度地板）；C2 应用级静态底（触发全量帧的场景本身
让底图失效，收益窗口窄）。以上均已实测/评估排除，**不再投入**。

---

## 5. 可继续优化建议（单独一栏）

> **评审用精简版**：[CpuOptReviewList.md](CpuOptReviewList.md)（已完成项确认表 + 待拍板决策表 D1–D6 + 排除项 + 口径红线，评审会直接用这份）。

### 5.1 建议总表

> **2026-12-05 优化轮 2 结果**：D2/D5 已交付（`4272f5a`），并推翻了两条旧结论——
> ①带并行路径的**整带脏区汇总**才是基线 sweep 11.38ms 的真正主因（假全量整幅 swizzle），
> 「swizzle 贴带宽墙」的判断只对「整幅拷贝」成立，而串行+紧致脏区根本不做整幅拷贝；
> ②D2 默认档（串行+紧致脏区局部提交）真机 **sweep 11.38→1.79ms（−84%）、fps 14.2→22.2、
> 进程总 CPU 11.8→2.0s**。同二进制 `HYGUI_PAR_RASTER=1` 对照证实为机制非环境。
> 详见 [CpuOptReviewList.md](CpuOptReviewList.md) §2。
>
> **2026-12-08 补记（T3，非实测轮）**：mac/iOS Metal 驻留纹理通路**已落码**（`HYGUI_METAL_RESIDENT` 缺省关），
> **零新读数**——本机 Windows，真机资源未到位，四条判据原样未勾。读数出来前**禁止**引用任何 submit 收益数字。

| 优先级 | 优化项 | 现状 | 结论 |
|---|---|---|---|
| ~~P1~~ | ~~滚动像素平移（scroll blit）~~ | 目标「整幅 swizzle 4.9ms」已被 D2 消除 | **取消立项**；后续方向改为「带路径紧致脏区汇总」预研（仅当恢复并行光栅时） |
| ~~P1~~ | ~~PAR_RASTER 自适应默认档~~ | **已完成**（`4272f5a`） | raster 段并行仅 C1 生效或显式环境变量时启用 |
| ~~P2~~ | ~~C1 真实页定档~~ | **已完成，结论=保持关** | 开 C1 连带带并行→整带脏区→sweep 5.2 vs 1.08ms 净负 |
| ~~P2~~ | ~~插桩补 damage=n/area~~ | **已完成**（`4272f5a`） | 已立功（暴露整带脏区机制） |
| **P2** | **C3 钩子扩展（Code/ScrollView）** | 钩子机制就位，两者未接入 | 具备脏行状态后各覆写一个方法即接入，零风险 |
| **待真机** | **T3 mac Metal 驻留纹理双缓冲**（原设想写的是 IOSurface，实际未采用） | mac submit ~25ms 地板 | 2026-12-05 评审「保留不执行」→ **2026-12-08 已落码**（驻留三缓冲 `MTLStorageModeShared` 纹理 + 脏区局部 `replaceRegion` + 整幅 blit，`HYGUI_METAL_RESIDENT` 缺省关）；**未取真机读数**，等 mac / iOS 真机资源验收，见 §1.2 末行 |
| ~~另行立项~~ | ~~GPU 直出链路~~ | **G 轮已完成基线与拆相**（`7980de3`） | 见下方 §5.3：无每帧瓶颈，端到端优于 CPU 链路；转默认链路属产品决策另行评审 |

### 5.3 GPU 直出链路基线（G 轮，2026-12-05，`7980de3`）

`--features 3d` 产物（WgpuRender + GpuPresent）首次拆相基线：`present.surface` 输出
flush/acquire/copy/submit/present_api/damage/mode 七段。2800×1960 真机读数：

| 指标 | CPU 链路（轮 2 优化后） | GPU 直出链路 |
|---|---:|---:|
| sweep 增量帧 p50 | 1.79ms | **1.13ms**（draw 585µs + present 505µs） |
| 提交段 | swizzle+BitBlt ~1.1ms | **copy+present ~0.5ms** |
| wheel 小脏帧 | ~0.4ms | **0.03ms** |
| resize 全量帧 | ~22ms | **~6.7ms** |

- present_api/acquire 无 vsync 阻塞（帧率远低于 60Hz 地板）；旧 `present=13ms` 读数系合并值，废弃。
- G1 composite 脏区 scissor（增量帧收窄到命令并集、逐位一致）真机收益在噪声内——GPU 全屏写本就廉价，
  保留为低算力 GPU 预防档（`HYGUI_GPU_COMPOSITE_SCISSOR=0` 回退）。
- **结论**：GPU 链路无剩余每帧优化空间；「转默认链路」涉及硬件兼容回退与 Scene3D 依赖口径，属产品决策另行评审。
  （⚠ **2026-12-08 校正适用范围**：这句只在**提交段**有拆相读数支撑，当时的**光栅段无分相插桩** ⇒ 不得引用为
  「GPU 全链路已无优化空间」，见下方补记与 §5.2 第 3 条。）

> **2026-12-08 补记（Roadmap §5·G0 落码，零新读数）**：上面那批 present 拆相在
> [CpuOptReviewList.md](CpuOptReviewList.md) §二′ 被记作「G0」，与 [Roadmap.md](Roadmap.md) M101 §5 的 **G0
> 同名不同物**——后者的主体是 **`wgpu_render.rs` 的编码 / pass / 上传 / 文本分相**，`present.surface` 只是它
> 原句四点位里已在 `7980de3` 交付的那半。本批（`gpu_perf.rs`）补齐了另外三段：新节点
> `perf|gpu.raster|<us>|…`（一次 `render_pass` 批次：`encode_us/submit_us/us_per_draw/draws(三类)/glyph_new/
> shape_calls/upload_bytes/tex_upload_bytes/atlas_upload_bytes/tex_created/pass_count/msaa/cs/win`）与
> `perf|gpu.copy|<us>|kind=save_bg|restore_bg|scroll_blit`（带 `bytes=`）。
> ⚠ 三条口径限制：`encode_us`/`submit_us` 是 **CPU 墙钟**（无 GPU 栅栏 ⇒ 答不了「GPU 跑了多久」）；
> 行是**批次边界不是帧边界**（一帧多 flush 出多行）；**vello-cpu 仍零插桩**。
> **状态**：Roadmap 的 G0 保持 `[ ]`——只落码 + 8 条常驻单测，**未取真机读数**；上面 §5.3 那条历史结论
> 的**提交段**部分依然成立，但**不得**再被引成「GPU 全链路已无优化空间」（光栅段至今没有一条分相读数）。
> 在读数补齐前，G1~G6 仍不得排期。取数：`HYGUI_PERF=1 cargo run -p huiyu-gui-example --features wgpu`（见 §6）。

### 5.2 推进建议

1. **CPU 链路剩余**：D4（C3 钩子扩展 Code/ScrollView）零风险穿插做；「带路径紧致脏区汇总」
   仅当未来需要恢复并行光栅时预研。
2. **mac Metal 驻留纹理（T3）**：2026-12-08 已落码、缺省关，只剩真机取证——先 `HYGUI_METAL_RESIDENT=1`
   跑三场景目视 + `submit` 六段拆相读数 + 与旧路（缺省档 `path=direct`）截图对照，三项全过再翻默认档；
   IOSurface 化留待有读数后再评估（本路未采纳，理由见 Roadmap M102 要点 1 的偏差登记）。
3. **GPU 链路**：**present 段**基线与拆相已完成（§5.3），该段的结论「无剩余每帧瓶颈」成立；
   但**光栅段（`render_pass` 的 encode/pass/upload/文本）此前没有分相插桩**，所以那半句「无剩余优化空间」
   只覆盖提交段、**不含光栅段**——`gpu_perf.rs` 的 G0′ 插桩 2026-12-08 已落码、**尚未取读数**，
   光栅段是否还有钱可挖要等这一批读数（见 §5.3 补记与 §6 取数命令）。「转默认链路」另行立项评审。

**回退预案**：所有优化项都有独立旋钮（§1.3 表）；整体异常兜底 = 全部旋钮 `=0` ≈ 回到优化前行为。
`HYGUI_CURSOR_ENTER_DEDUP_MS=0` 单独回退本轮去重；`HYGUI_GPU_COMPOSITE_SCISSOR=0` 回退 GPU composite 收窄。
T3 无需回退动作——`HYGUI_METAL_RESIDENT` **缺省即关**（保持缺省 = 完全走旧的整幅直写通路）。

## 6. 复现命令

```bash
# 构建（CPU 链路 = 默认，无 3d）
cargo build --release -p huiyu-gui-example

# 真机 A/B（消息注入驱动，8 角度，~100s/组；必须后台跑，前台超时会连带杀进程）
# ⚠ 这两个 .py 已随「整理文件夹」提交 ff9267d 从工作区删除（scripts/ 目录现已不存在、未纳管），
#   换机复现要先取回删除前的最后一版：
#     git show ff9267d^:scripts/huiyu_ab_driver_v4.py > scripts/huiyu_ab_driver_v4.py
#     git show ff9267d^:scripts/parse_perf_v4.py      > scripts/parse_perf_v4.py
python scripts/huiyu_ab_driver_v4.py target/release/huiyu-gui-example.exe <stdout.log> <TAG> [knobsoff]
python scripts/parse_perf_v4.py

# 微基准 A/B（2026-12-05 本批后**已删除**，读数见 §2.4；需复测先按 §2.4.4 从 git 取回工装）
# git show 8cff507:huiyu-gui-render-tiny-skia/src/render/tiny_skia_render.rs   # 含 mod m101_ab / fn diag_par_diff
# C6 alpha 补齐微基准（2026-12-08 起随 force_opaque_in_damage 一并迁到 graphics，不再在 core）
CARGO_INCREMENTAL=0 cargo test --release -p huiyu-gui-graphics c6_opaque_damage_bench -- --ignored --nocapture

# T3 的 Windows 常驻门禁（脏区→上传矩形折算 + damage 内 alpha 补齐等价性，普通 test）
cargo test -p huiyu-gui-graphics upload_regions_tests
cargo test -p huiyu-gui-graphics force_opaque_tests

# T3 Metal 通路的类型校验（本机唯一可跑的验证；mac 侧靠与 iOS 逐行比对，不装 darwin target）
cargo check -p huiyu-gui-platform-ios --target aarch64-apple-ios

# 保留在册的渲染侧门禁（普通 test，非 ignored）
cargo test -p huiyu-gui-render-tiny-skia --features hy-par-raster

# G0′ 光栅段分相插桩（2026-12-08 落码、读数待跑）：常驻单测先自证格式与归零纪律
cargo test -p huiyu-gui-render-wgpu --features 3d gpu_perf
# 真机取数（GPU 直出链路，必须带 --features wgpu）：日志里筛 gpu.raster / gpu.copy 两节点
$env:HYGUI_PERF = "1"
cargo run -p huiyu-gui-example --features wgpu --release
#   perf|gpu.raster|<us>|encode_us=…,submit_us=…,us_per_draw=…,draws=…,draws_text=…,glyph_new=…,
#                    shape_calls=…,upload_bytes=…,tex_upload_bytes=…,atlas_upload_bytes=…,
#                    tex_created=…,pass_count=…,msaa=…,cs=…,win=…
#   perf|gpu.copy|<us>|kind=scroll_blit|save_bg|restore_bg,bytes=…,…
# ⚠ 两条口径：`encode_us/submit_us` 是 CPU 墙钟（读不到 GPU 执行时长）；一行 = 一个落帧批次而非一帧
#   （一帧多 flush 会出多行，多窗口靠 `win=` 区分）。详见 Roadmap M101·G0 落码说明。
```

> 日志口径：`perf|render.incr|us|draw=X,present=Y` 中 `draw=` 是 CPU 光栅段、`present=` 是提交段；
> `present.surface` 的 `buffer_mut/raster_copy(raster+swizzle)/submit` 是提交段三段拆相。
> 真机目视验收注意：宿主反复最小化窗口会触发 Occluded/Focused/CursorEntered 补偿路径（该路径
> 已对 CursorEntered 去重，但 Occluded/Focused 仍会全帧），验证 hover 数据需窗口稳定可见。
