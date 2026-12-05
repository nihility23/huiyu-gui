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

| 编号 | 名称 | 解决什么问题 | 微基准实测（同进程 A/B，逐位一致） | 默认档 |
|---|---|---|---|---|
| C0 | 归因插桩 | 看不见每帧时间花在哪 | `perf.rs` TriKnob 旋钮 + `HYGUI_PERF=1` 单行日志 | 支撑设施 |
| C1 | 带级图元裁剪 | 同一图元被 n 条并行带重复光栅化 | geo 夹具 p50 **−89.3%**（38 436→4 108µs），band_ratio 1.0→0.52 | **关**（待真实页定档） |
| C2 | 假全量拆多矩形 | 脏区包围盒很大但实际并集很小，整幅提交 | 窄双带夹具 p50 **−97.3%**（592→16µs），swizzle 2 073 600px→0 | **关**（已标定：滚动场景不放行，见 §4.2） |
| C2′ | 浮层背景快照局部化 | 浮层每帧整幅 clone 背景 + 整幅回写 + 置全量 damage | 整周期 p50 **−79.3%**（5 770→1 193µs），含浮层位移 6px 场景 | 开 |
| C3 | Table/Tree hover 行裁剪 | 一行 hover 变化触发整个控件可见行重画 | 8 行夹具 hover 帧 p50 **−71.5%**（4 164→1 188µs），band 60/328→0/0；另有 Widget trait 通用钩子 `dirty_region_hint`（Code/ScrollView 待接入） | 开 |
| C4 | 文本两级缓存 + 帧代际 LRU | 位图缓存「超限整表清空」（曾 +6748% 阻断）；shaping 每帧重算 | 阻断修复（+6748%→噪声）；颜色逐帧页 p50 **−18.0%**，shape hit 0→40/40 | 开 |
| C5 | 文本 blit 裁剪外提 | 逐像素做画布边界 + clip 窗比较 | 120 段文本夹具 p50 **−17.4%**（3 699→3 057µs） | 开 |
| C6 | alpha 补齐局部化（mac 路径） | mac `cpu_buf` 每帧整幅扫描补 alpha | 1080p 微基准 **−98.3%**（352.0→5.8µs），附逐像素单测；Windows 本就 `present_with_damage` 无需改 | 开 |
| — | 假全量形态归因 | 「包围盒 >60% 判全量」误判 | 归入 C2 拆分解决（拆分夹具 −96.8%） | — |

**有意未立项（勿当成欠账）**：C2 应用级静态底（触发全量帧的场景本身让底图失效，收益窗口窄）；
C6 mac IOSurface 双缓冲（见 §5 剩余杠杆）。

### 1.2 M102 链路级优化（2026-12-05 交付）

| 项 | 内容 | 效果 | 提交 |
|---|---|---|---|
| T0.0 链路切换 | example 桌面默认依赖移出 `3d`，回归 CPU softbuffer 链路（tiny-skia + 常驻后备 DIB + GDI BitBlt）；需要 Scene3D 演示页显式 `--features 3d` | 让 CPU 链路优化真正参与端到端；未开 `3d` 时 DSL 中 Scene3D 标签按未知控件跳过、页面优雅降级 | `11d48a7` |
| T1.1.3 CursorEntered 兜底去重 | 光标进/出抖动把「低频兜底全量重绘」放大成 ~37fps × 26ms 持续负载（entered→TrackMouseEvent 补发 leave→entered 循环）。桌面 CursorEntered 分支按 **200ms 短窗去重**（窗内跳过且不续期，兜底频率仍 ≤1/窗）；**Occluded/Focused 不去重**（屏幕面确实被丢弃，真·低频），恢复路径零行为变化 | 真机 hover 三区 1814 次全帧重绘归零，**进程总 CPU 196.5s→11.8s（−94%）**；目视快速进出 5 次无留白无残影 | `f8ce11e` |

### 1.3 旋钮清单（全量，含回退方式）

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

> TriKnob 三态语义：**进程内强制档 > 环境变量 > 默认档**。同进程 A/B 必须用进程内切档，跨进程 A/B 用环境变量。

---

## 2. 优化前后 CPU 链路真机性能对比（核心数据）

### 2.1 测试环境与组定义

| 项 | 值 |
|---|---|
| 产物 | `target/release/huiyu-gui-example.exe`（无 3d = CPU softbuffer 链路） |
| 渲染/提交 | tiny-skia 软渲 + SoftbufferSurface（常驻后备 DIB + GDI BitBlt） |
| 夹具 | `ui/ac/m93_perf_probe`，客户区 **2800×1960** 物理（sf=2.0） |
| 驱动 | `scripts/huiyu_ab_driver_v4.py`（PostMessage 注入，8 角度） |
| 采集 | `HYGUI_PERF=1`，`scripts/parse_perf_v4.py` 按 ANGLE 分段聚合 p50/p95 |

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
滚动/滚轮/resize 帧时持平——这些角度的成本在提交面（raster_copy），属 §4/§5 的剩余杠杆。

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

### 2.4 微基准层证据（同进程 A/B，隔离光栅段，8 项逐位一致断言全过）

M101 的光栅侧优化在**光栅段本身**全部有效（§1.1 表）；但真机整帧里光栅段占比小
（早期 GPU 链路实测滚动帧仅 3~4%、present 占 96%），**端到端提升要靠链路级优化兑现**——
这正是本轮 T1.1.3（−94%）远大于 M101 光栅项端到端收益的原因。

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

## 4. 标定收口（已验证，避免白干的方向）

### 4.1 swizzle SIMD：无收益空间，方向关闭

全幅并行切带 copy ≈ **12GB/s 有效带宽**（3.7ms@5.49MP），单线程 0.94ns/px；此前离线 SIMD
实测已拿过 1.6×（现实现为 lane-wise 掩码版）。**已贴内存带宽墙，再上显式 SIMD 无空间。**

### 4.2 C2 damage split：滚动场景不放行，维持默认关

真机 A/B `HYGUI_DAMAGE_SPLIT=1` 跑滚动：仍 206/208 帧 `use_full=true`——滚动脏区**真实并集**
>600‰ 阈值（列表滚动占大半窗口）。C2 的设计目标（远距离小块脏区）与滚动场景不匹配。
基线日志 99.1% 帧走 `use_full=true` 的主因是滚动/全帧形态，不是 C2 阈值太紧。

### 4.3 T1.2 DXGI 表面：暂缓

BitBlt 仅占提交段 25~35%（§2.3），非主导段。启动前提不成立。

---

## 5. 剩余杠杆与建议

| 优先级 | 项 | 依据 | 说明 |
|---|---|---|---|
| **P1** | **滚动像素平移（scroll blit）** | sweep 11.4ms 中整幅 swizzle ~4.9ms 不可避，唯有少拷 | copy 层把已渲染 buffer 按滚动 delta memmove，只 swizzle 新暴露带；涉及 Render trait 与 age 语义，**另立项** |
| **P1** | **PAR_RASTER 自适应默认档** | 全帧并行净损失（raster 9.6 vs 6.9ms、总 CPU 3.6×）；sweep 增量收益 <10% 但 CPU 1.6× | 按帧面积/脏区面积自适应：小脏区禁用并行，大帧才开 |
| **P2** | `present.surface` 补 `damage=n/area` 字段 | 判定「包围盒假全量」占比需要它 | 插桩小改 |
| **P2** | 滚轮角度已贴 60Hz 调度地板 | wheel 帧 ~40µs @63fps | 该角度无优化空间，不再投入 |
| **立项待定** | T3 mac IOSurface 双缓冲 | mac submit ~25ms 地板（drawable 内容未定义，真脏矩形上传必须自建驻留缓冲） | 需 mac 真机验撕裂/闪烁；Windows 开发机无法取证 |
| **另行立项** | GPU 直出链路（WgpuRender+GpuPresent） | 独立链路，与本报告脱钩 | 不在本里程碑范围 |

**回退预案**：所有优化项都有独立旋钮（§1.3 表）；整体异常兜底 = 全部旋钮 `=0` ≈ 回到优化前行为。
`HYGUI_CURSOR_ENTER_DEDUP_MS=0` 单独回退本轮去重。

## 6. 复现命令

```bash
# 构建（CPU 链路 = 默认，无 3d）
cargo build --release -p huiyu-gui-example

# 真机 A/B（消息注入驱动，8 角度，~100s/组；必须后台跑，前台超时会连带杀进程）
python scripts/huiyu_ab_driver_v4.py target/release/huiyu-gui-example.exe <stdout.log> <TAG> [knobsoff]
python scripts/parse_perf_v4.py

# 微基准 A/B（含 8 项逐位一致断言）
CARGO_INCREMENTAL=0 cargo test --release -p huiyu-gui-render-tiny-skia --features hy-par-raster -- --ignored --nocapture ab_m101_bench
# C6 alpha 补齐微基准
CARGO_INCREMENTAL=0 cargo test --release -p huiyu-gui-core c6_opaque_damage_bench -- --ignored --nocapture
```

> 日志口径：`perf|render.incr|us|draw=X,present=Y` 中 `draw=` 是 CPU 光栅段、`present=` 是提交段；
> `present.surface` 的 `buffer_mut/raster_copy(raster+swizzle)/submit` 是提交段三段拆相。
> 真机目视验收注意：宿主反复最小化窗口会触发 Occluded/Focused/CursorEntered 补偿路径（该路径
> 已对 CursorEntered 去重，但 Occluded/Focused 仍会全帧），验证 hover 数据需窗口稳定可见。
