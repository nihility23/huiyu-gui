# CPU 链路真机基线报告（M102 T0.0 · 2026-12-05）

> **口径声明（最重要）**：本报告是 **CPU 提交链路（tiny-skia + softbuffer/GDI）的第一次真机基线**。
> 之前 [CpuPerfRealMachineReport.md](CpuPerfRealMachineReport.md) 的所有真机读数（含
> `present=13ms`）都是 **GPU 直出链路**（example 默认 `3d` 拉起 render-wgpu）的产物，
> 与本报告**不可直接比较**。链路切换的代码事实见 [M102SubmissionPlan.md](M102SubmissionPlan.md) §1。
>
> GPU 直出链路属独立里程碑，本报告不涉及。

---

## 1. 测试环境与两组定义

| 项 | 值 |
|---|---|
| 产物 | `target/release/huiyu-gui-example.exe`，提交 `11d48a7`（T0.0 移出默认 `3d`） |
| 渲染/提交 | tiny-skia 软渲 + SoftbufferSurface（常驻后备 DIB + GDI BitBlt） |
| 夹具 | `ui/ac/m93_perf_probe`，客户区 **2800×1960** 物理（sf=2.0） |
| 驱动 | `scripts/huiyu_ab_driver_v4.py`（PostMessage 注入，8 角度） |
| 日志 | `%TEMP%\huiyu_ab\v4_cpu_on.log` / `v4_cpu_off.log` |

| 组 | 定义 |
|---|---|
| **① HEAD·默认档** | 当前默认：C2′/C3/C4/C5 开，C1(BAND_CULL)/C2(DAMAGE_SPLIT) 关，**hy-par-raster 开** |
| **② HEAD·knobsoff** | 同一二进制，环境变量关 6 旋钮：DAMAGE_SPLIT / BAND_CULL / OVERLAY_PARTIAL_BG / TEXT_CACHE_CAP / BLIT_CLIP_HOIST / **PAR_RASTER**（强制单线程）。注：C3 hover 钩子与 TEXT_SHAPE_CACHE **未**在此集合内，两跑法均开 |

判读规则：①−② 是同二进制旋钮净效应，最干净。

---

## 2. 端到端读数（8 角度关键项）

### 2.1 滚动增量帧（sweep5，五段自动滚动，199~200 帧）

| 指标 | ① 默认档 | ② knobsoff | 差 |
|---|---:|---:|---:|
| `render.incr` p50 | 11.38ms | 11.73ms | **−3.0%** |
| `render.incr` p95 | 13.21ms | 14.21ms | −7.0% |
| 帧率 | 14.2fps | 14.3fps | 持平 |
| `ri_draw` p50 | 222µs | 226µs | 持平 |

### 2.2 hover 三区（List/Tree/GridView，全量帧连续触发）

| 指标 | ① 默认档 | ② knobsoff | 差 |
|---|---:|---:|---:|
| `window.draw` p50 | 26.5ms | 24.5ms | **反慢 +8%** |
| `window.draw` fps | 37.2~37.6 | 39.8~40.2 | 反慢 |
| 其中 present（`wd_present`）p50 | 20.6ms | 18.7ms | 反慢 +10% |
| 其中 tree walk（`wd_tree`）p50 | 0.6ms | 0.6ms | 持平 |

hover 每次移动触发**整窗全量重绘**（光栅 ≈ 全幅，见 §3 分相），~26ms/帧 → ~37fps 的持续负载。**默认档在 hover 上是净回退**。

### 2.3 滚轮深滚（wheel_list/wheel_grid，小脏帧）

| 指标 | ① 默认档 | ② knobsoff |
|---|---:|---:|
| `render.incr` p50 | 41µs | 29µs |
| 帧率 | 62.8~62.9fps | 62.7~62.9fps |

两侧都顶在 ~60Hz 的重绘调度地板上，帧本身 ~30µs，**该角度已无优化空间**。

### 2.4 resize / 点击 / 空闲

| 角度 | ① 默认档 | ② knobsoff |
|---|---:|---:|
| resize `render.full` p50 | 22.1ms | 19.8ms |
| click `window.draw` p50 | 19.7~21.1ms | 17.7~19.0ms |
| idle | 0 帧 | 0 帧（零重绘，两档一致） |

### 2.5 进程总 CPU（GetProcessTimes，~99s 墙钟）

| 组 | 总 CPU | 平均核占用 |
|---|---:|---:|
| ① 默认档（并行光栅） | **196.5s** | ~198% |
| ② knobsoff（单线程） | **55.0s** | ~56% |

**默认档烧 3.6× CPU 秒**，墙钟却持平甚至更慢（§2.2）——并行光栅在真机全帧场景是净损失。

---

## 3. present.surface 分相（判定门核心证据）

`present.surface` 现有拆相：`buffer_mut`（取后备缓冲等待）/ `raster_copy`（render_to_buffer 整体，
含 `raster` 光栅 + `swizzle` 像素重排两细分）/ `submit`（present_with_damage/present，Windows
softbuffer 后端内部即 **GDI BitBlt**）。

> ⚠️ 数据可信度注：`raster/swizzle` 细分来自渲染器「上一趟实际光栅」的相位计时；
> 对**无实际光栅的小脏帧**（如 wheel）该列是陈旧值，不可信。下表只收录确有光栅的角度。

| 角度 | 组 | total p50 | buffer_mut | raster_copy p50（raster + swizzle） | submit≈BitBlt p50 |
|---|---|---:|---:|---|---:|
| sweep5 | ① | 11.1ms | ≈0 | 7.46ms（2.19 + **4.85**） | 3.12ms |
| sweep5 | ② | 11.3ms | ≈0 | 7.53ms（1.99 + **5.18**） | 2.85ms |
| hover_list | ① | 20.5ms | ≈0 | 14.52ms（**9.54** + 4.78） | 6.78ms |
| hover_list | ② | 18.7ms | ≈0 | 13.48ms（6.57 + 6.99） | 5.14ms |
| hover_tree | ① | 20.4ms | ≈0 | 14.53ms（**9.60** + 4.75） | 6.41ms |
| hover_tree | ② | 18.4ms | ≈0 | 13.60ms（6.93 + 6.64） | 4.83ms |
| hover_grid | ① | 20.5ms | ≈0 | 14.73ms（**9.72** + 4.80） | 6.22ms |
| hover_grid | ② | 18.6ms | ≈0 | 13.68ms（6.96 + 6.72） | 4.98ms |
| resize | ① | 18.9ms | ≈0 | 13.44ms（8.55 + 4.79） | 4.48ms |
| resize | ② | 15.9ms | ≈0 | 12.87ms（6.17 + 7.41） | 3.17ms |

（`buffer_mut` p50 全部 ≈0.00ms——常驻后备 DIB 生效，无取缓冲等待，M101 C6 一系工作在该段已收干净。）

### 分相结论

1. **主导段是 `raster_copy`（CPU 光栅 + 像素重排），不是 GDI BitBlt**。
   BitBlt 只占 present 总量的 **25~35%**（sweep5 3.1/11.1ms；hover 6.5/20.5ms）。
   → **T1.2 DXGI 的启动前提（「BitBlt 本身主导」）在真机数据下不成立，暂缓**。
2. **swizzle（RGBA→BGRA 逐字节重排）是增量帧 raster_copy 的大头**：sweep5 占 65%
   （4.85/7.46ms）。滚动的 11.4ms 增量帧里，仅 swizzle 就 ~4.9ms。
   → 新增优化方向：**BGRA 直渲**（tiny-skia 目标格式直接产 BGRA，消掉重排趟）或 SIMD swizzle。
3. **并行光栅（hy-par-raster）在真机全帧场景是净损失**：hover 全帧 raster 9.6ms(并行) vs
   6.9ms(单线程)，且总 CPU 3.6×。此前微基准收益未在真机复现。
   → 建议后续把 `HYGUI_PAR_RASTER` 默认档改为**按帧面积/脏区面积自适应**（小脏区禁用并行），
   而非恒开。
4. C1 band cull（默认关）在两组 sweep5 raster 中均未产生差异（2.19 vs 1.99ms），
   保持默认关不动。

---

## 4. 与 GPU 直出链路读数对照（口径脱钩声明）

| 读数 | GPU 链路（旧报告） | CPU 链路（本报告） | 结构差异 |
|---|---:|---:|---|
| 滚动增量帧 p50 | 13.7ms（present=13ms 为 flush+present 合并） | 11.4ms | 量级接近，但成本结构完全不同 |
| hover 全量帧 p50 | 33~42ms | 26.5ms | CPU 链路更便宜，但同样被 present 主导 |
| present 内容 | WgpuRender flush + GpuPresent copy | CPU 光栅+swizzle + GDI BitBlt | 不可比 |
| wheel 小脏帧 | ~53µs@63fps（旧读数） | 30~41µs@63fps | 均贴重绘调度地板 |

**结论不变且更精确**：两条链路的端到端瓶颈都在提交/呈现段，但 M102 的优化对象按链路拆分后，
CPU 链路的主导段是 `raster_copy`，与 GPU 链路的 `flush+copy` 是两套问题、两套方案。

---

## 5. M102 路线修订建议（基于本基线）

| 优先级 | 项 | 依据 |
|---|---|---|
| **P0** | T1.1.3 hover 补偿去重（200ms 短窗） | hover 全帧 37fps 持续负载是最大单点浪费；去重后 hover 段几乎归零 |
| **P0** | swizzle 优化（BGRA 直渲或 SIMD） | 增量帧 raster_copy 的 65%；直击 11.4ms → 理论 ~7ms |
| **P1** | C2 damage split 标定（开/阈值） | sweep5 的 raster+swizzle 均按脏区包围盒面积走，拆分可再降 |
| **P1** | PAR_RASTER 自适应默认档 | 全帧并行实测净损失（§3.3） |
| **暂缓** | T1.2 DXGI 表面 | BitBlt 只占 25~35%，非主导（§3.1） |
| 不变 | T3 mac IOSurface | 本报告不涉及 mac |

---

## 6. 验收清单勾销（对应 M102SubmissionPlan §6）

- [x] example 默认依赖去掉 `3d`，CPU softbuffer 产物可单独构建并跑 v4 驱动（`11d48a7`）
- [x] 在 CPU softbuffer 产物上重建四角度基线，写入本报告
- [x] 真机报告口径修正：GPU 直出读数与 CPU 提交面方案脱钩，单独标注为另一链路
- [ ] `present.surface` 增加 `damage=n/area` 字段（判定「包围盒假全量」占比需要它）
- [ ] T1.1 改动像素一致性证据（待 T1.1 实施）
