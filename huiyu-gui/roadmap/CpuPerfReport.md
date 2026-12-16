# CPU / GPU 性能报告（M101 + M102，更新 2026-12-09）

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
> [RoadmapFinished · 2026-12-08 M101 CPU 侧结清批次](RoadmapFinished.md#m101)。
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
| `HYGUI_BAND_CULL` | C1 带级裁剪 | **已固化恒开**（2026-12-12，环境变量删除；原「关」为表与源码漂移的过时结论） |
| `HYGUI_DAMAGE_SPLIT` | C2 假全量拆分 | 关（滚动场景不放行，已标定） |
| `HYGUI_OVERLAY_PARTIAL_BG` | C2′ 浮层背景局部化 | 开（**已固化恒开**，环境变量删除） |
| `HYGUI_C3_HOVER_CLIP` | C3 hover 行裁剪（控件内） | 开 |
| `HYGUI_WIDGET_ROW_DIRTY` | C3 通用钩子（注册表级） | 开 |
| `HYGUI_TEXT_CACHE_CAP` | C4 位图缓存帧代际 LRU | 开（**已固化恒开**，环境变量删除） |
| `HYGUI_TEXT_SHAPE_CACHE` | C4 shaping/布局缓存 | 开（**已固化恒开**，环境变量删除） |
| `HYGUI_BLIT_CLIP_HOIST` | C5 blit 外提 | 开（**已固化恒开**，环境变量删除） |
| `HYGUI_CURSOR_ENTER_DEDUP_MS` | CursorEntered 兜底去重窗长 | 200（**已固化常量 200**，环境变量删除） |
| `HYGUI_LABEL_TEXT_INCR` | **C8**：Label 绑定文本变更是否按自擦除判据放行增量（不再无条件整帧） | **开**（**已固化恒开**，环境变量删除；进程内 `set()` 保留 A/B；出口 `Label::text_change_needs_full_render`） |
| `HYGUI_PAR_RASTER` | 带并行光栅化 | 随 feature（`=0` 强制单线程；未设 = 按页面工作量自适应） |
| `HYGUI_PERF` | perf 插桩日志 | 关（`=1` 开） |
| `HYGUI_RENDER_SCALE` | 渲染分辨率封顶系数 | 默认 |
| `HYGUI_METAL_XACT` | mac 旧同步模式（仅 mac） | 关 |
| `HYGUI_METAL_RESIDENT` | M102·T3 Metal 驻留纹理 + 脏区局部上传通路（`TriKnob`，mac 与 iOS 共用一个出口 `window::metal_resident_enabled`） | **关**（未取真机读数，故按「改变帧时语义的新路默认关」定档；真机三场景验收后再翻默认档） |

> TriKnob 三态语义：**进程内强制档 > 环境变量 > 默认档**。同进程 A/B 必须用进程内切档，跨进程 A/B 用环境变量。
> ⚠ **2026-12-12 A 组固化批次**：上表标「已固化」的旋钮已删除环境变量读取（恒开/恒 200），`TriKnob::fixed` 保留进程内
> `set()` 供同进程 A/B；环境变量方式只在标定历史（§2/§5.4/§6）中有效，当前版本设置它们不再改变行为。

---

## 2. 优化前后 CPU 链路真机性能对比（核心数据）

### 2.1 测试环境与组定义

| 项 | 值 |
|---|---|
| 产物 | `target/release/huiyu-gui-example.exe`（无 3d = CPU softbuffer 链路） |
| 渲染/提交 | tiny-skia 软渲 + SoftbufferSurface（常驻后备 DIB + GDI BitBlt） |
| 夹具 | `ui/ac/m93_perf_probe`，客户区 **2800×1960** 物理（sf=2.0） |
| 驱动 | `scripts/huiyu_ab_driver_v4.py`（PostMessage 注入，8 角度）〔历史脚本，当前仓未含，需从历史取回〕 |
| 采集 | `HYGUI_PERF=1`，`scripts/parse_perf_v4.py` 按 ANGLE 分段聚合 p50/p95〔历史脚本，当前仓未含〕 |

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
> `git show 8cff507:huiyu-gui-render-tiny-skia/src/render/tiny_skia_render.rs`（mod m101_ab / fn diag_par_diff），或使用 §2.1–§2.3 真机 A/B。驱动和解析脚本为历史取证脚本（被 `.gitignore` 忽略，当前仓 `scripts/` 下只有 README.md），命令见 §6，需先从历史提交取回脚本。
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
| ~~另行立项~~ | ~~GPU 直出链路~~ | **G 轮已完成基线与拆相**（`7980de3`）；**2026-12-09 光栅段分相 G0 也已取证**（§5.4） | 见下方 §5.3：**提交段**无每帧瓶颈、端到端优于 CPU 链路；但 §5.4 证明**光栅段仍有钱**（§5·G4 浮层全幅快照、§5·G5① 每帧上传与预乘、以及一条不在 GPU 侧的全量退化）；转默认链路属产品决策另行评审 |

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
  保留为低算力 GPU 预防档（原 `HYGUI_GPU_COMPOSITE_SCISSOR=0` 回退）。⚠ **2026-12-12 已固化恒启用**：
  环境变量删除，该回退通道不再存在。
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
>
> **2026-12-09 续（上一段的「零新读数」已解除）**：压力页 `ui/ac/m101_gpu_probe` 落地并跑了两轮真机，光栅段
> 分相读数见 **§5.4**，Roadmap 的 G0 已转 `[x]`、「G1~G6 不得排期」这条门禁同时解除。上面那句「光栅段至今
> 没有一条分相读数」作为 12-08 的历史记录保留，不再是当前状态。

### 5.4 G0 光栅段分相真机读数（2026-12-09，三合一压力页）

这一节补上 §5.3 缺的另一半：**光栅段**（`render_pass` 的 encode / pass / 上传 / 文本）第一次有分相读数。
Roadmap M101·G0 由此转 `[x]`，G1~G6 的排期依据也全部来自这张表。

> ⚠ **本节的 G 编号一律指 [Roadmap.md](Roadmap.md) M101 §5 的「方案清单」**（G0 插桩 / G1 合批 draw / G2 布局缓存 /
> G3 pass 与 MSAA 策略 / G4 overlay 快照局部化 / G5 上传池化与预乘下沉 / G6 呈现面单 pass 直出），
> **不是同章 §4「瓶颈清单」的 G1~G8**——两套编号错位一格（§4·G5 = §5·G4、§4·G6 = §5·G5…），另
> [CpuOptReviewList.md](CpuOptReviewList.md) §二′ 还把 present 拆相叫「G0」、composite scissor 叫「G1」，
> 与本节又是同名不同物（该冲突已在 Roadmap M101·G0 就地登记）。

**夹具**（纯测试页，不动任何渲染码）：`huiyu-gui-example/assets/ui/ac/m101_gpu_probe.ui` +
`src/view/m101_gpu_probe.rs`。五段各 40 tick、每 tick 一个采样窗，段间用 `phaseBegin name=…` 锚点切开：
`dyn_text`（只改一个 Label 的文本）/ `video_frame`（只推一帧 480×270 合成视频）/ `overlay_toggle`（只开合一个
300×200 浮层）/ `all_three`（三条腿同开）/ `idle`（负对照，写 `#[state]` 字段不标脏，验证「无事时真零提交」）。

**环境**：Windows 22H2 · Intel(R) UHD Graphics（`device_type: IntegratedGpu`，Vulkan 后端，驱动 32.0.101.7077）·
窗口 1080×720 · **scale=1.00**（logical==physical）· `cargo build --release -p huiyu-gui-example --features wgpu` ·
`HYGUI_PERF=1` · `--hy-start-view=ui/ac/m101_gpu_probe`。硬判据取日志 `perf|present.surface|…mode=wgpu-2d`，
`Instance::new: created Vulkan backend` + `Request adapter result … Intel(R) UHD Graphics`。

> ⚠ **口径红线**：§5.3 那张基线表是 2800×1960 / scale 2.00，本节是 1080×720 / scale 1.00，**两节的绝对毫秒
> 不可直接比大小**（本节数值天然更小）。本节只回答「同一环境下光栅段的钱分散在哪一相、哪一腿」，
> 跨节对照要先等窗口等 scale 重跑（本批未做）。

**主读数（第二轮，`gpu.raster` 157 行 / `gpu.copy` 40 行，单位 µs）**：

| 段 | raster 批数 | total p50 / p95 / max | encode p50 | submit p50 / p95 | draws p50（shape/image/text 总和） | 关键累加量 | core 渲染支 |
|---|---:|---|---:|---|---:|---|---|
| `dyn_text` | 40 | 480 / 946 / 1349 | 156 | 311 / 563 | 356（600 / 0 / 13648） | glyph_new=28、shape_calls=548、atlas=75 008B | **full 40 / incr 0**，p50 5827 / max 20604 |
| `video_frame` | 40 | 382 / 2192 / 2260 | 73 | 303 / **2084** | 3（80 / 40 / 0） | **tex_upload=22 118 400**（=40×552 960）、tex_created=2、`cs=1`×40 | **incr 40 / full 0**，p50 3298 / max 5382 |
| `overlay_toggle` | **10** | 423 / 633 / 633 | 146 | 271 / 532 | 59（140 / 0 / 450） | glyph_new=34、atlas=95 488B；save_bg n=10 p50 204 / bytes **31 104 000**、restore_bg n=10 p50 184 / bytes 31 104 000 | **full 0 且 incr 0**（缺口①） |
| `all_three` | 60 | 463 / 3409 / 6170 | 156 | 328 / 2115 | 360（880 / 40 / 14660） | tex_upload=22 118 400、tex_created=0；save_bg n=20 p50 74 / bytes 62 208 000、**restore_bg=0**（缺口②） | **full 40 / incr 0**，p50 9047 / max 27508；overlay 子段 p50 1159 / max 11059 |
| `idle` | 1 | 1200 / — / — | 138 | 1062 / — | 753（15 / 1 / 737） | 其后 **16s 零提交** | full×1（4753，页自身 `finish()` 写 readout 所致） |

两段恒定：`pass_count=2`（msaa 光栅 + 合成，G3 的基线）、`msaa=4`、`win` 单值。

**两轮视频腿的差（这条比读数本身更值得记）**：第一轮夹具写成「页面自持 3 块缓冲轮转」，结果 40 帧只换来
`tex_created=3`、`tex_upload=1 658 880` = **3×552 960**——`wgpu_render::ImageKey` 的第一位是 **`Arc` 指针**，
且命中还额外要求 `src.strong_count() > 0`（M104·S1 的防陈旧机制），页面强持有那三个 `Arc` ⇒ 渲染侧判
「同一张还活着的图」⇒ 整帧跳过上传。第二轮改每 tick 交新建 `Arc` 后才是真上传。**夹具纪律已写进页头注释
+ 常驻单测**（`tex_upload_accounts_for_row_padding` 把 552 960 这个折算除数钉死：`bpr=(480×4) 补齐 256 = 2048`，
`2048×270=552 960`）。

**六条结论**：

1. **G1 的分母量化出来了**：动态文本一帧 **341 次逐字形 draw**（`draws_text` 13648/40，占该批 draws 的 96%），
   `us_per_draw` p50≈1。批数不变、每 draw 单价已近地板 ⇒ G1 的收益只可能来自「合并/批处理」而非「让单次更便宜」。
2. **G2 的对象是 shaping 复用，不是 atlas 扩容**：40 tick 只有 **28 次字形重光栅**、atlas 只上传 75 008B（扩容早非瓶颈）；
   但 `shape_calls=548` ≈ **13.7 次/帧**，而页面上只有 3 个静态 + 1 个动态 Label ⇒ 大头在布局/测量的重复 shaping，
   判据该盯 `shape_calls` 而不是 `atlas_upload_bytes`。
3. **G4 严重，且是本轮最贵的 GPU 侧条目**（§5·G4 = overlay 快照局部化，对应 §4·G5 那条瓶颈）：开一个 **300×200** 的浮层 ⇒ 每帧一次 **31 104 000B = 1080×720×4 全幅快照**
   （与浮层面积无关），关浮层再付一次全幅恢复 + `full_damage=1`；压力档（`all_three`）下浮层存在期**每帧重复 save**
   （20 次 / 40 tick，62 208 000B）。快照带宽按 3.11MB/帧算，比整段 raster 的 `total_us` p50 463µs 更值得动。
4. **§5·G5 主判据已达成，未做的仍是它自己的 ①**：每 tick 新 `Arc` 的 40 帧只新建 **2** 块纹理（`all_three` 段 `tex_created=0`）
   ⇒ 复用池命中、稳态不再新建纹理，G5 的验收计数（原句「连续 300 帧 `create_texture` 为 0」）在 40 帧尺度上成立。
   仍没做的是 **G5① 预乘下沉 shader**：未预乘像素每帧付 **552 960B** 的 CPU 侧代价（预乘 + `write_texture`），
   直接把 `submit_us` p95 从 563 顶到 **2084**（`all_three` 同段 p95 2115）——这就是 G5 剩下的全部收益面。
5. **本轮最大的一条不在 GPU 侧**：只要动态文本腿开着（一帧只改**一个** Label），40/40 帧全部退化成
   `render.full`（p50 5827 / p95 16095 / max 20604µs），而纯视频腿同页 40/40 走 `render.incr`（p50 3298）——
   相差约 **1.8×**（`all_three` 混合段更达 9047 vs 3298）。根因在 `huiyu-gui-core/src/component/widget/widget_trait.rs`
   的 `set_widget_attr`：Label 的 `text` 只要实际变化就无条件 `needs_full_render = true`（原注释理由「防残影」），
   而 `app.rs` 的分支序把它排在所有增量/overlay 分支之前 ⇒ **脏区约定里最常规的动态文本被当成全量事件**。
   M101 现有 C 组与 G 组条目都没有覆盖这一条，已单列为待议项（见 Roadmap M101·G0 落码说明末段）。
   ✅ **2026-12-09 本条已结清（即 C8）**——修复后的同 exe 旋钮 A/B（同机 / 同页 / 1080×720 / scale 1.00）：
   | `dyn_text` 段 | `HYGUI_LABEL_TEXT_INCR=0`（旧语义） | `=1`（新语义，缺省） |
   |---|---|---|
   | 分支计数 | `render.full` ×39 / `render.incr` ×0 | `render.incr` ×39 / `render.full` ×0 |
   | 帧时 | p50 **4 595** / p95 8 228 / max 14 793µs | p50 **2 050** / p95 6 997 / max 11 525µs |
   | `gpu.raster` 的 `draws_text` | **341/帧** | **27/帧** |
   | `all_three` 段 | full ×39（p50 8 656），`gpu.copy` ×20 | full ×0（incr/ovl 四腿分流），`gpu.copy` ×39 |
   ⇒ **帧时 p50 降 2.2×、逐字形 draw 降 12.6×**（上面的 5827 / 3298 是修复前那轮存档读数，与本轮 `=0` 档的 4 595
   同形态不同轮，**不可拼成一张表比大小**）。修复原理与常驻单测见 [M101·C8 归档](RoadmapFinished.md#m101)。
   ⚠ 未被本修复兑现的两点：`cs`（composite scissor）两档**仍恒 0**（收窄另有一道未查的门，结论 6 只成立一半）；
   残影的逐像素等价只有**常驻单测**撑住，**真机目视截图本批未取**。
6. **composite scissor 收窄实测只在纯增量段生效**（属 §5·**G3** 的第三条，非 G1；CpuOptReviewList 把它叫「G1」）：
   `cs=1`（本批真收窄）在 157 批里只出现 **40 次，全部落在 `video_frame` 段**；文本腿一开就把帧打成全量，`cs` 恒 0。
   也就是说 G3 收窄项的收益窗口被结论 5 直接封死——先解全量退化，收窄才有可挖的帧。
   ⚠ **2026-12-09（C8 同批复采）校正上句后半**：全量退化已解（结论 5），但 `dyn_text` 段改走 `render.incr` 后
   `cs` **仍恒 0**（`=0`/`=1` 两档实测均然）⇒ 本句只成立了一半，**收窄另有一道未查的门**（不在全量标记/overlay 上），
   不得据 C8 结清声称 G3 收窄已解锁。

**两个 G0 自身的可观测性缺口（据实登记，不影响上面读数的可用性）**：
① `overlay_toggle` 段 40 tick 只有 **10 批** `gpu.raster`，且 `render.full` / `render.incr` **一条都没有**——
`app.rs` 里 overlay 单独开合走的两个分支没有包 `perf|render.*` 计时（只有全量支与增量支有），光栅批数少是
因为浮层开合期多数 tick 无像素变化 ⇒ 这一段的 core 侧耗时目前**测不到**；
✅ **2026-12-09 已关闭（随 C8 同批）**：四条 overlay 腿各补门控计时，新节点 `render.ovl_removed`（带
`path=restore|refull`）/ `render.ovl_add` / `render.ovl_only`（`base_redraw=false`）/ `render.ovl_base`（`base_redraw=true`），
`render.full` / `render.incr` 的 extra 另加 `ovl=`（新出口 `WidgetRegistry::overlay_count()`）。真机实读：
`overlay_toggle` 段得 `ovl_add ×10`（p50 2 194）/ `ovl_removed ×10`（p50 1 625，均 `path=restore`）——旧日志里这一段是零行。
另新增一组常驻单测 `overlay_count_tracks_register_and_unregister` 钉住计数口径。
② `stream_layer_capacity()` 在建件时刻恒为 0（呈现面在 `on_create` 之后才创建：实测建件 03:22:11.351、
wgpu instance 03:22:11.431），**不能**用作「是不是 wgpu」的判据，硬判据只有日志里的 `mode=wgpu-2d`。

### 5.2 推进建议

1. **CPU 链路剩余**：D4（C3 钩子扩展 Code/ScrollView）零风险穿插做；「带路径紧致脏区汇总」
   仅当未来需要恢复并行光栅时预研。
2. **mac Metal 驻留纹理（T3）**：2026-12-08 已落码、缺省关，只剩真机取证——先 `HYGUI_METAL_RESIDENT=1`
   跑三场景目视 + `submit` 六段拆相读数 + 与旧路（缺省档 `path=direct`）截图对照，三项全过再翻默认档；
   IOSurface 化留待有读数后再评估（本路未采纳，理由见 Roadmap M102 要点 1 的偏差登记）。
3. **GPU 链路**：**present 段**基线与拆相已完成（§5.3），该段的结论「无剩余每帧瓶颈」成立；
   但**光栅段（`render_pass` 的 encode/pass/upload/文本）此前没有分相插桩**，所以那半句「无剩余优化空间」
   只覆盖提交段、**不含光栅段**——这一半已在 **2026-12-09 补齐**：`ui/ac/m101_gpu_probe` 压力页跑出两轮光栅段分相
   读数（§5.4），结论是**光栅段确实还有钱可挖**（§5·G4 全幅快照、§5·G5① 每帧 552 960B 上传与预乘、以及一条把增量打成全量的
   core 侧退化），「GPU 全链路无优化空间」不成立。「转默认链路」仍另行立项评审。

**回退预案**：所有优化项都有独立旋钮（§1.3 表）；整体异常兜底 = 全部旋钮 `=0` ≈ 回到优化前行为。
⚠ **2026-12-12 固化后**：A 组旋钮（§1.3 标「已固化」）的环境变量通道已删除，`=0` 回退不再可用；未固化的回退通道保留。
（历史：`HYGUI_CURSOR_ENTER_DEDUP_MS=0` 单独回退本轮去重；`HYGUI_GPU_COMPOSITE_SCISSOR=0` 回退 GPU composite 收窄——两条均已于固化批次失效。）
T3 无需回退动作——`HYGUI_METAL_RESIDENT` **缺省即关**（保持缺省 = 完全走旧的整幅直写通路）。

## 6. 复现命令

```bash
# 构建（CPU 链路 = 默认，无 3d）
cargo build --release -p huiyu-gui-example

# 真机 A/B（消息注入驱动，8 角度，~100s/组；必须后台跑，前台超时会连带杀进程）
# 两支脚本为历史取证脚本，当前仓未含（.gitignore 忽略 *.py），需先从历史提交取回；坐标读运行时日志，点击前前台化。
python scripts/huiyu_ab_driver_v4.py target/release/huiyu-gui-example.exe <stdout.log> <TAG> [knobsoff]
python scripts/parse_perf_v4.py <stdout.log>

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

# G0′ 光栅段分相插桩（2026-12-08 落码、**2026-12-09 已取读数，见 §5.4**）：常驻单测先自证格式与归零纪律
#   压力页夹具的常驻门禁（五段真相表 / 帧像素差异 / 上传字节折算）：cargo test -p huiyu-gui-example --lib m101
cargo test -p huiyu-gui-render-wgpu --features 3d gpu_perf
# 真机取数（GPU 直出链路，必须带 --features wgpu）：日志里筛 gpu.raster / gpu.copy 两节点
#   §5.4 那批读数是「直接进压力页」跑的，加 `--hy-start-view=ui/ac/m101_gpu_probe` 可免手工导航（参数只认 `=` 形式）；
#   聚合脚本按 `phaseBegin` 锚点切段（§5.4 的表就是它打的），它不在册，需要时现写：剥 ANSI 色码 → 切窗 → p50/p95/max
$env:HYGUI_PERF = "1"
cargo run -p huiyu-gui-example --features wgpu --release
#   perf|gpu.raster|<us>|encode_us=…,submit_us=…,us_per_draw=…,draws=…,draws_text=…,glyph_new=…,
#                    shape_calls=…,upload_bytes=…,tex_upload_bytes=…,atlas_upload_bytes=…,
#                    tex_created=…,pass_count=…,msaa=…,cs=…,win=…
#   perf|gpu.copy|<us>|kind=scroll_blit|save_bg|restore_bg,bytes=…,…
# ⚠ 两条口径：`encode_us/submit_us` 是 CPU 墙钟（读不到 GPU 执行时长）；一行 = 一个落帧批次而非一帧
#   （一帧多 flush 会出多行，多窗口靠 `win=` 区分）。详见 Roadmap M101·G0 落码说明。

# C8 · 动态文本全量退化的修复（2026-12-09 落码）：常驻门禁先自证判据与像素等价
#   8 条：界口径 / 六守卫真值表×旋钮两档 / 三项记账 / 增量帧==全量帧逐像素 / overlay_count / 主腿接入 ×3
cargo test -p huiyu-gui-core --lib label::
cargo test -p huiyu-gui-core --lib label_text_incr_leg_tests
# 真机 A/B（**同一 exe**、仅旋钮不同，两档各跑一轮；夹具 900ms 后自动开跑五段，~10s）
# ⚠ 2026-12-12 起该旋钮已固化（环境变量删除、恒开）——以下两行命令只在 2026-12-09 标定历史中有效；
#   现行版本做 A/B 用进程内 `TriKnob::set()`（或按需临时改代码），环境变量不再改变行为。
$env:HYGUI_PERF = "1"; $env:HYGUI_LABEL_TEXT_INCR = "0"   # =0 旧语义（走 full）；=1 新语义（走 incr）
#   target\release\huiyu-gui-example.exe --hy-start-view=ui/ac/m101_gpu_probe   重定向 stdout 到日志
#   再改 $env:HYGUI_LABEL_TEXT_INCR = "1" 跑同命令→ 得新语义（incr）
#   判读：`dyn_text` 段 `render.full` vs `render.incr` 的计数翻转（实测 ×39/×0 → ×0/×39）、
#         `gpu.raster` 的 `draws_text`（341 → 27）、`overlay_toggle` 段现在有 `render.ovl_*` 行（旧日志为零）
#   新节点格式：perf|render.ovl_removed|<us>|lock_wait=…us,draw=…us,present=…us,path=restore|refull,dirty=x/y,ovl=n
#             perf|render.ovl_add|… / perf|render.ovl_only|…|…,base_redraw=false,… / perf|render.ovl_base|…|…,base_redraw=true,…
#   （`render.full` / `render.incr` 的 extra 末尾另带 `,ovl=<浮层条目数>`）
```

> 日志口径：`perf|render.incr|us|draw=X,present=Y` 中 `draw=` 是 CPU 光栅段、`present=` 是提交段；
> `present.surface` 的 `buffer_mut/raster_copy(raster+swizzle)/submit` 是提交段三段拆相。
> 真机目视验收注意：宿主反复最小化窗口会触发 Occluded/Focused/CursorEntered 补偿路径（该路径
> 已对 CursorEntered 去重，但 Occluded/Focused 仍会全帧），验证 hover 数据需窗口稳定可见。

## 7. 2026-12-09 GPU 实现与本机验证

本批完成 G1 合批、G2 布局缓存、G3 MSAA/pass 策略、G4 局部多槽快照、G5 compute 预乘和 G6 呈现采样实验。默认仍 tiny-skia / GPU 4× MSAA；呈现采样默认关。

| 回退/实验开关 | 默认 | 用途 |
|---|---|---|
| HYGUI_GPU_BATCH | 1 | 0 关闭连续同状态合批（⚠ **已固化恒开**：环境变量删除，2026-12-12） |
| HYGUI_GPU_TEXT_CACHE | 1 | 0 关闭文本布局缓存（⚠ **已固化恒开**：环境变量删除，2026-12-12） |
| HYGUI_GPU_MSAA_1X | 0 | 1 选择 1×；默认 4× |
| HYGUI_GPU_PREMULTIPLY | 1 | 0 回 CPU 预乘；设备能力不足也自动回退（⚠ **已固化恒开**：环境变量删除，2026-12-12） |
| HYGUI_GPU_PRESENT_SAMPLE | 0 | 1 实验性采样 framebuffer 直出 |

固定像素夹具合批 draws 46→2（23×），输出逐字节相同；静态文本连续 60 帧 shape_calls=0。1×/4× 两档、多局部快照和双 renderer 隔离均有 readback 判据。预乘 A/B 覆盖原始/已预乘、alpha 0/1/127/173/255 与缩放采样。

原生 4K（3840×2160）探针每帧新 Arc，前 10 帧预热、后 300 帧计入，1× MSAA；本机 AMD Ryzen 7 8845H / Radeon 780M：

| 预乘路径 | 样本 | 绘制及提交 CPU 墙钟 p50 | p95 | 稳态纹理创建 |
|---|---|---|---|---|
| CPU 回退 | 300 | 18596µs | 21788µs | 0 |
| shader | 300 | 3886µs | 6321µs | 0 |

这是探针绘制与异步提交的 CPU 墙钟，**不是 GPU 时间、真实视频页整帧耗时或帧间隔**。本次旧探针读数未固定后端，不能据硬件名称推断 DX12/Vulkan；固定 DX12 的复采见下表。不能据此销掉 G5 视频页 ≤12ms 验收。

固定 WGPU_BACKEND=dx12 复采（与构建任务并行，存在 CPU 竞争，不能跨批比较绝对值）：

| 预乘路径 | 样本 | CPU 墙钟 p50 | p95 | 稳态纹理创建 |
|---|---|---|---|---|
| CPU | 300 | 23924µs | 32162µs | 0 |
| shader | 300 | 7572µs | 14175µs | 0 |

该批同样只证明上传路径探针与池复用；p95 超过 12ms，不能登记整帧达标。日志 target/m103-evidence/stream-dx12.log。

后端矩阵：render-wgpu --features 3d 的 DX12 / Vulkan 各 109 passed、2 ignored；GL 为 97 passed、12 failed、2 ignored。失败集中于原有 pbr-pipeline 的 WGSL depth textureLoad→GLSL 转换（本轮 render3d 文件未修改）；新增 2D 像素夹具在 GL 通过，完整 3D GL 兼容仍在 Roadmap。

工装（历史脚本，当前仓未含，已被 `.gitignore` 忽略）：scripts/verify_rail_overlay.ps1 以 GPU framebuffer 自动像素断言验证 overlay/rail 和多窗 renderer 隔离；verify_floating_position.ps1 解析真实 Dropdown 演示几何。无头 framebuffer 不是 OS 窗口截图。tiny-skia 新增 perf|cpu.burden 单行；HYGUI_PERF 门控不变，负担计数沿现有 snapshot 语义解释，不能当 GPU 计时。

## 8. M106 建件侧（Repeater 增量）真机读数（2026-12-11，E 复验）

> **口径**：本节测的是**建件腿墙钟**（`perf|repeater.full` / `perf|repeater.incremental`，从进函数到出锁），
> 不是帧时、不是渲染读数（判据 4）。两档跑**同一个 exe**（`target\release\huiyu-gui-example.exe`，含 C/D 接线
> 与 E 取数设施），唯一差异是 `HYGUI_REPEATER_STRICT=1`（该旋钮短路闸门、恒走整树重建）。同页同交互序列、
> 两档各起一进程；窗口固定 1240×880（客户区 1214×809 物理，dpi=192 / sf=2.0）。

### 8.1 `ui/ac/repeater`（两个 Repeater，行均住在宿主 `ScrollView` 内层——由 f2–f6 的 `survivor-unbuilt` 反证）

交互序列 append×3 → remove → reset → append（f0 为首帧展开，窗段起点取进程启动，故 f0 含启动两轮）：

| 帧 | 默认档建件腿 | strict 档 | 默认档闸门判词（`repeater.gate:` / `repeater.bail:` 原文摘要） |
|---|---:|---:|---|
| f0 | 12 478µs | 8 674µs | rid=17/25 同时「签名无账」⇒ **拒于①（本轮变化的 Repeater 有 2 个）** |
| f1 | 9 825µs | 10 083µs | 同上，仍拒于① |
| f2 | **29 701µs** | 18 791µs | 走增量（新建 4 / 摘除 0 / 复用 16）⇒ **落空 `survivor-unbuilt`**、回落全量 |
| f3 | 11 181µs | 15 406µs | 走增量（4/0/20）⇒ 落空 `survivor-unbuilt` |
| f4 | 11 330µs | 9 828µs | 走增量（0/4/20）⇒ 落空 `survivor-unbuilt` |
| f5 | 13 578µs | 9 067µs | 走增量（0/8/12）⇒ 落空 `survivor-unbuilt` |
| f6 | 13 491µs | 13 005µs | 走增量（4/0/12）⇒ 落空 `survivor-unbuilt` |

- **做成率 0/7**：五轮闸门放行、无一做成，`admitted=true` 的轮次 `bail` 全为 `survivor-unbuilt`（日志里
  `repeater.incremental` 行为零，`repeater.full` 七轮全在）。
- **两档均值**：默认 14 512µs / strict 12 122µs，Δ+2 390µs；但逐帧差值正负混杂（−4 225 … +10 910µs），
  **不足以断定闸门本身净增成本**，能断定的只有「收益为零、白付了一遍差分与对账」。
- **像素 A/B**：f0–f6 **七帧逐帧 diffPix=0、maxDelta=0**，两档客户区 PNG 的 sha256 前缀逐帧相同
  （如 f1 两档均 `8caf3547d1eb845e5c43`）⇒ 判据 3 在真机为**绿**，但绿得平凡：两档跑的是同一条全量路。

### 8.2 `ui/ac/conditional_branch`（单 Repeater 在 `ScrollView` 内、行模板用 `if/else` 语法糖）

交互为点「翻转各行 done」两次（g0 初帧 / g1 翻转后 / g2 翻回）：

| 帧 | 默认档建件腿 | strict 档 | 默认档闸门判词 |
|---|---:|---:|---|
| g0 | 11 852µs | 12 256µs | rid=32 签名无账 ⇒ **拒于⑤b/⑤c（布局族 / 伪类属性带了行绑定）** |
| g1 | 9 051µs | 10 236µs | 同 ⑤b/⑤c（`if/else` 折成的行作用域 `hidden` 属布局族） |
| g2 | 14 185µs | 11 894µs | 同 ⑤b/⑤c |

- **默认档连闸门都进不去**：行模板里的 `if: {{done}}` / `else: true` 在建窗注册时被折成 `hidden: {{…}}`，
  而 `hidden`/`padding` 这类布局族属性既进 locate 又进控件字段、`baked_attrs_of` 却不覆盖（A 阶段偏差 2）
  ⇒ ⑤b 恒拒。**「Repeater 行内条件显隐」这条极常见的写法整体落在 M106 收益面之外**，须随结论一并登记。
- 两档均值 11 696µs / 11 462µs（Δ+234µs，噪声）；像素 A/B：g0/g1/g2 **三帧 diffPix=0**。
  ⚠ 取证坑（已修）：首轮 g0 曾差 14 596 像素（≈按钮面积、maxDelta=50），成因是上一档脚本把光标留在
  flip 按钮上、新进程窗口在该位置下生成 ⇒ `:hover` 态不对称。**截图前必须先把光标挪出客户区**，且挪动要发生在
  窗口创建之前，否则 `g0` 这帧不可比。

### 8.3 复现命令（E 批次工装，F 批次沿用）

```powershell
# 工装（本地产物，.gitignore 隐藏 *.ps1/*.png/*.log）：
#   target\e106_ab.ps1   -Arm default|strict   ui/ac/repeater（7 帧 + 按 UTC 时间戳切段的 perf_S/perf_D.csv）
#   target\e106_cb.ps1   -Arm default|strict|diff  ui/ac/conditional_branch（3 帧 + cb_perf_*.txt + cb_diff.txt）
#   target\e106_diff.ps1 -ArmA D -ArmB S        逐帧像素比对（diffPix / maxDelta / sumDelta / sha）
# 两档各自起进程（`HYGUI_REPEATER_STRICT` 是 OnceLock 每进程只读一次，不是 TriKnob，不能同进程切档）
$env:HYGUI_PERF = '1'; .\target\e106_ab.ps1 -Arm default   # → perf_D.csv / cli_D_f*.png
.\target\e106_ab.ps1 -Arm strict                            # → perf_S.csv / cli_S_f*.png
.\target\e106_diff.ps1                                      # → ab_result.txt（本批七帧全 0）
```

> 日志侧注意：`repeater.gate:` / `repeater.bail:` 是不受 `HYGUI_PERF` 门控的 `tracing::debug!`，而
> `perf|repeater.*` 受门控；子进程 stdout 块缓冲 ⇒ 分段一律按行首 UTC 时间戳，不按文件字节偏移。

### 8.4 F 修后复采（判据⑧ 显式拒，2026-12-11 同日两轮）

**唯一变量**：`widget_factory.rs` 的闸门在 ① 之后新增判据⑧（锚点祖先链上有宿主 tag ⇒ 拒），release 重建
后跑**同一套工装、同一交互序列、同一窗口尺寸**（1240×880 / 客户区 1214×809 / dpi=192）。

`ui/ac/repeater`（建件腿墙钟，µs；一轮 = `target\e106f`，二轮 = `target\e106f2`）：

| 帧 | 一轮默认 | 一轮 strict | 二轮默认 | 二轮 strict | 默认档闸门判词（两轮同） |
|---|---:|---:|---:|---:|---|
| f0 | 9 317 | 8 369 | 8 380 | 8 536 | rid=17/25 签名无账 ⇒ **拒于①（变化的 Repeater 有 2 个）** |
| f1 | 18 572 | 12 760 | 10 465 | 9 578 | 同上，仍拒于① |
| f2 | 18 362 | 9 587 | 16 210 | 13 300 | **拒于⑧（rid=17 在 ScrollView 内层，注入件不进主注册表）** |
| f3 | 11 810 | 9 865 | 10 971 | 12 515 | 同 ⑧ |
| f4 | 11 419 | 10 684 | 13 088 | 12 419 | 同 ⑧ |
| f5 | 15 290 | 8 987 | 10 134 | 8 917 | 同 ⑧ |
| f6 | 11 744 | 13 371 | 10 842 | 12 733 | 同 ⑧ |
| **均值** | **13 788** | **10 518** | **11 441** | **11 143** | 二轮逐帧差 −156/+887/+2 910/−1 544/+669/+1 217/−1 891 |

`ui/ac/conditional_branch`（默认档三轮全 **拒于⑧（rid=32 在 ScrollView 内层…）**）：一轮/唯一轮
默认 12 625 / 10 253 / 10 154µs，strict 15 749 / 10 413 / 11 425µs；`cb_diff.txt` 三帧 **diffPix=0 /
maxDelta=0**（两侧 `distinct` 与 `luma` 逐帧相同：900/913/912）。

**结论**：
1. **⑧ 确实生效**：E 批次 f2–f6 那五条「`走增量（新建 4 / 摘除 0 / 复用 16…）` + `落空于 survivor-unbuilt`」
   在两轮里全部换成一条 `拒于⑧`；perf CSV 从 44 行（gate16+repeater7+render7/9+**bail5**）变 39 行
   （同类目但 **bail=0**），`repeater.full` 的 `admitted` 由 `true` 回 `false`、`created/removed/survivor` 归零
   ⇒ 白付的差分与对账真的省掉了。
2. **做成率仍是 0/7**：`repeater.incremental` 行为零，`admitted=true` 一次都没有——只是落空点从 C 的前置
   复核前移到闸门。判据 4 的结论不变（建件成本一分没省）。
3. **像素跨批次可重复**：两轮 7+7 帧、每帧 `diffPix=0 / maxDelta=0 / sumDelta=0`，且第二轮客户区 PNG 的
   sha256 前缀**与第一轮逐帧相同**（f0 `49c15b04aa06047dd9bd`、f1/f6 `8caf3547d1eb845e5c43`…）⇒ 闸门改动
   未扰动画面，也说明这套夹具本身稳定。
4. **耗时差属噪声**：跨轮抖动（一轮默认 13.79ms → 二轮 11.44ms）大于跨档差（二轮仅 −298µs），逐帧符号混杂
   ⇒ 两档同路，本批仍**不能**据此断定闸门净增成本。若将来要量它，需同轮多次重复取中位数。
5. **⑤b/⑤c 那条欠债没被修掉**：conditional_branch 页在 E 批次拒于⑤b/⑤c，现在只是被执行更靠前的 ⑧ 盖住
   （`if/else` 折成的行作用域 `hidden` 仍不覆盖烘值通道）。一旦放开宿主内层，它会立刻重新成为主瓶颈。

复现（与 §8.3 同工装，只是带 `-OutDir` 分开存放两轮产物）：

```powershell
$env:HYGUI_PERF = '1'                                       # perf|repeater.* 受该门控（gate/bail 行不受）
.\target\e106_ab.ps1 -Arm default -OutDir target\e106f   # 再跑一次 -OutDir target\e106f2 得第二轮
.\target\e106_ab.ps1 -Arm strict  -OutDir target\e106f
.\target\e106_cb.ps1 -Arm default -OutDir target\e106f   # cb_perf_C.txt / cb_*_g*.png
.\target\e106_cb.ps1 -Arm strict  -OutDir target\e106f
.\target\e106_cb.ps1 -Arm diff    -OutDir target\e106f   # → cb_diff.txt
.\target\e106_diff.ps1 -OutDir target\e106f              # → ab_result.txt
```

> 产物：`target\e106f\`（第一轮 repeater + conditional_branch）、`target\e106f2\`（第二轮 repeater）；
> E 批次原始证据 `target\e106\` 完整保留未覆盖。

### 8.5 归档后再确认（第三轮，2026-12-11 同日，附带修掉一处取证工装缺陷）

用户裁定「再跑一轮真机复采验证」后，前两次复跑**没有**复现 §8.4 的七帧全 0，追下来根因不在被测代码，
而在工装。三条偏差记录按实登记：

| 轮次（产物目录） | 现象 | 判定 |
|---|---|---|
| `target\e106f3_aborted_locked\` | 七帧 PNG sha **全等于** `49c15b04…`、`seg f1–f6 rows=0`、日志里 `Registered Click handler` 只在启动出现 | **工作站锁屏**：`qwinsta` 显示 console 活动但 LogonUI（pid 22092，15:46:35 起）在场；探针实测 `GetForegroundWindow()=0`、`SetForegroundWindow→False`、`SetCursorPos 578,490 → GetCursorPos 0,0`。输入注入全被吞，而 `PrintWindow` 仍能拿到锁屏前最后一帧 ⇒ 整档作废，**未写入任何读数** |
| `target\e106f3\`（第三轮真跑） | `diffPx`：f0 68 / **f1 284 960** / f2 561 / f3 501 / f4 359 / f5 0 / f6 0 | **整列滞后一次交互**，非两档画面不同：D 档 f1 与 f0 **同帧**（均 `49c15b04…`）且该窗段 `rows=0`；目视 `cli_D_f1.png` 仍是「反查回显：(尚未点击任何 Repeater 项)」，同序号 `cli_S_f1.png` 已是「已追加：现共 7 项（前 6 项复用原节点）」并列出三张行卡片。f0 那 68px 是稀疏抗锯齿边缘（bbox 192×68 落在文本/按钮带、四角与中心同色），非结构差异 |
| `target\e106f4\`（`-SettleMs 2400`） | f0 归 0，但 f1 **273 023** 依旧，D 档 f1 仍等于 f0 | 排除「渲染没停稳」⇒ 钉死为 **Windows 前台锁 click-through**：`SetForegroundWindow` 从后台进程失败时，注入的首次点击只用于激活窗口、不派发给控件，此后每一帧都错位一格 |

**工装修法（`e106_ab.ps1` 与 `e106_cb.ps1` 同修，不改任何运行时代码）**——四道守卫：
1. `LogonUI` 在场直接拒跑（`diff` 一类的纯比对模式除外），不再产出「七帧全等」的假象数据；
2. `Fore()` 改为返回成败并校验 `GetForegroundWindow()==hwnd`：`AttachThreadInput` 接前台线程输入队列 →
   `LockSetForegroundWindow(LSW_UNLOCK)` → `BringWindowToTop` → `SetForegroundWindow`，仍不行才补一次
   `VK_MENU` 轻击兜底；开跑前重试 12×250ms，拿不到前台就**中止该档**；
3. `Click()` 用 `GetCursorPos` 回读确认光标真落在目标上（回读失败=会话已断），否则不发按键；
4. 每次点击以「日志新增一条 repeater 行」为**落地判据**（该夹具空闲时静默，任何真实数据变化必发一行），
   未落地则重取前台后重试（≤3 次），`tries/landed/cursor` 一并写进 `index_*.txt`。

**第五轮读数**（`target\e106f5\`，同一 exe、同一交互序列、同一窗口 1240×880 / 客户区 1214×809 / dpi=192；
12 次交互**全部 `tries=1 landed=1`**，两档 `foreground acquired=True`）。`ui/ac/repeater` 建件腿墙钟（µs）：

| 帧 | 默认档 | strict 档 | 两档客户区 sha（逐帧相同） | 默认档闸门判词 |
|---|---:|---:|---|---|
| f0 | 14 076 | 8 770 | `49c15b04aa06047dd9bd` | rid=17/25 签名无账 ⇒ **拒于①（变化的 Repeater 有 2 个）** |
| f1 | 10 163 | 13 492 | `8caf3547d1eb845e5c43` | 同上，仍拒于① |
| f2 | 10 427 | 10 488 | `5d871c2715aa4aa40630` | **拒于⑧（rid=17 在 ScrollView 内层，注入件不进主注册表）** |
| f3 | 12 371 | 18 950 | `e89f800851bfccdd7518` | 同 ⑧ |
| f4 | 9 580 | 19 415 | `a6509ea059e603d95443` | 同 ⑧ |
| f5 | 14 079 | 13 666 | `c0f16d6214bb8386f651` | 同 ⑧ |
| f6 | 11 549 | 10 979 | `8caf3547d1eb845e5c43` | 同 ⑧ |
| **均值** | **11 749** | **13 680** | 逐帧 `diffPx=0 / maxDelta=0 / sumDelta=0` | 七帧全 0 |

`ui/ac/conditional_branch` 同轮复采：默认档 65 970 / 10 530 / 14 956µs、strict 档 12 733 / 14 695 / 12 890µs
（默认档 g0 是**冷启动首轮**，与 §8.1/§8.4 的暖帧读数不可比，故单列不入均值）；三帧 **`diffPix=0 / maxDelta=0`**，
`distinct` 900/913/912 与 §8.4 逐帧相同；三行判词全部是 **`拒于⑧`**（rid=32 在 ScrollView 内层）。

**结论（对 §8.4 的再确认与加固）**：
1. **判据 3 仍是绿，且这次不再平凡**：七帧 sha 只有 f1==f6 一处重复（reset 后再 append 回到同状态，属合理
   重复），其余五帧各不相同，说明每一格交互都真被应用接收并改了画面，而两档在**逐帧、逐位**上完全一致 ⇒
   强开/强关对画面零影响这一条是带着「点击已落地」证明成立的。前两轮（§8.1/§8.4）的序列本身没有重复帧，
   故其全等结论同样站得住，只是当时缺这一层验证。
2. **做成率仍是 0/7**：`repeater.incremental` 行为零、`admitted=false` 七轮全在、`created/removed/survivor` 归零；
   strict 档连 gate 行都不产生（闸门被短路）却依旧走全量路 ⇒ 判据 4 不变，建件成本一分没省。
3. **两档耗时差仍是噪声，且更明确**：跨轮 Δ(默认−strict) 依次为 **+3 270 / +298 / −1 931µs**，符号在三轮间翻转，
   量级小于同一档位的跨轮抖动（默认档 13 788 → 11 441 → 11 749）⇒ **不能**据此断定闸门的净增成本。
4. **⑧ 依旧是主拒因**，⑤b/⑤c 那条欠债仍被它盖住（conditional_branch 三帧全拒于⑧）——与 §8.4 结论 5 一致。
5. **本轮零运行时代码改动**：偏差全部出在取证工装；修好工装后第一次就取到与 §8.1/§8.4 逐位一致的序列，
   反过来证明前几轮的数据本身可信。教训值得单列：**GUI 像素 A/B 必须验证「输入已落地」，否则采到的是时序
   错位而不是差异**——单靠 `diffPx≠0` 无法区分「两档不同」与「一档少一次交互」。

复现（本轮命令，`-SettleMs` 可调；工装现在会在拿不到前台或点击未落地时直接中止而不是产出脏数据）：

```powershell
.\target\e106_ab.ps1 -Arm default -OutDir target\e106f5      # 读 run 输出里的 foreground acquired / landed / tries
.\target\e106_ab.ps1 -Arm strict  -OutDir target\e106f5
.\target\e106_diff.ps1 -OutDir target\e106f5                # → ab_result.txt（本轮七帧全 0）
.\target\e106_cb.ps1 -Arm default -OutDir target\e106f5
.\target\e106_cb.ps1 -Arm strict  -OutDir target\e106f5
.\target\e106_cb.ps1 -Arm diff    -OutDir target\e106f5     # → cb_diff.txt（三帧全 0）
```

> 产物：`target\e106f5\`（本轮，可作准）；`target\e106f3\` / `target\e106f4\`（工装缺陷轮，仅留作根因证据）；
> `target\e106f3_aborted_locked\`（锁屏废轮，含 `ABORTED.txt` 说明）。E/F 批次原始证据未覆盖。


