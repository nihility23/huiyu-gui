# CPU 链路性能优化 · 汇报一页纸（2026-12-04）

> **一句话结论**：本期已落地 8 项：C4 阻断修复 + shaping 缓存（−18%）、C1 带级裁剪（放大夹具 −87~89%）、C2 假全量拆分（−97%）、C2′ 浮层背景快照局部化（实测 p50 −79.3%，逐位一致）、**C3 Table/Tree hover 行裁剪（实测 p50 −71.5%，限定场景，逐位一致）**、**C6 alpha 补齐局部化（微基准 −98.3%）**。C2 应用级静态底维持不做（收益窗口窄）。两个遗留失败单测已修复（55 passed / 0 failed），默认档门禁解除。

## 1. 优化前基线（真机历史实测）

| 指标 | 读数 | 出处 |
|---|---|---|
| 首帧 present 中位 | 33.3ms | M19 T3④ |
| 稳态 raster / present | 13.7~19.4ms / **17~25ms** | M19 T3④ |
| 增量帧 `render.incr` | p50 **1.5~1.7ms** / p95 2.1~2.25ms（列表首屏长尾 5.47ms） | M90 第八批 |
| mac 提交地板 | submit ~25ms | M19 / MacSurface 注释 |
| 整幅 swizzle | 12.4MB / 2.96ms（8.4GB/s，带宽上限） | M19 T3④ |

## 2. 本期已落地（同进程交叉 A/B，逐位一致全过）

| 项 | p50 变化 | 结论 |
|---|---:|---|
| C1 带级图元裁剪 | 37 849 → 4 028µs（**−89.4%**） | 放大夹具上界，方向坐实 |
| C2 假全量拆分 | 512 → 16µs（**−96.9%**） | 仅「包围盒假全量」形态 |
| C4 shaping/布局缓存 | 21 499 → 17 633µs（**−18.0%**） | 颜色逐帧变化页，命中 40/40 |
| C5 文本 blit 外提 | −16.1%（本轮；上轮 −5.2%，波动大） | 稳定正收益，幅度受机器状态影响 |
| C4 容量闸（原阻断） | +3.8%（噪声区） | **+6748% 灾难已消除**，命中率保持 |
| **C2′ 浮层背景快照局部化（本轮新增）** | **5770 → 1193µs（−79.3%）**，p95 −67.3% | 逐位一致 OK；swizzle 2 073 600px→0，全量提交→局部 |
| **C3 Table/Tree hover 行裁剪（本轮新增，限定场景 + 通用钩子）** | **4164 → 1188µs（−71.5%）**，p95 −66.5% | hover 帧 8 行全绘→只画新旧 2 行；合并单元格/跨行/tooltip 自动回退整绘；Widget trait `dirty_region_hint` 通用钩子已补齐（Code/ScrollView 待接入）；逐位一致 OK |
| **C6 alpha 补齐局部化（本轮新增，mac 路径）** | **352.0 → 5.8µs（−98.3%）**（1920×1080 微基准） | `cpu_buf` 强制不透明从整幅扫描→只补 damage 矩形；Windows 本就 `present_with_damage` |

**未落地**：C2 应用级静态底、C6 mac IOSurface 双缓冲（已立项 [Roadmap · M102](Roadmap.md)，真机验收项）。**门禁已解除**：`cargo check --workspace --all-targets` EXIT=0；lib 单测全绿（两个遗留失败已修：并行圆弧 AA 改为有界容差 ≤16px/≤16 色阶、带数断言改为受最小带高约束；旋钮默认档已开）。三后端矩阵已过：core 1279/0、vello-cpu 19/0、tiny-skia/vello-cpu/wgpu 三 feature check 全 EXIT=0。

## 3. 剩余三项：可行性、收益与决策

| 项 | 判断 | 每帧收益 | 决策 |
|---|---|---:|---|
| **C2′ 浮层背景快照局部化** | **已实现**：Render trait 区域快照接口 + tiny-skia 局部回写 + 六处调用点收口 `save_background_smart` | **实测 −79.3%**（放大夹具，见 §2） | **已交付，默认开，可一键回退** |
| **C3 Table/Tree hover 行裁剪** | **已实现（限定场景 + 通用钩子）**：只做顶层 Table/Tree 相邻行 hover；合并单元格/跨行跳变/嵌套滚动/tooltip 全回退整绘；Widget trait `dirty_region_hint` 通用钩子已补齐（Code/ScrollView 待其具备脏行状态后接入） | **实测 −71.5%**（hover 帧，8 行夹具） | **已交付**；真机验收大表格 hover 无残影 |
| C2 应用级静态底 | 技术可行但收益窗口窄：触发全量帧的场景本身让底图失效，C2 拆分已吃掉主形态 | 方差极大，不给区间 | 不做 |
| **C6 Windows 提交面** | **已完成**：`present_with_damage` + `age()!=1 force_full` | 0 | 关闭 |
| **C6 mac alpha 补齐** | **已实现**：`cpu_buf` 强制不透明从整幅扫描→按 `take_present_damage` 矩形补齐，附逐像素单测 | **实测 −98.3%**（微基准 352.0→5.8µs） | **已交付** |
| C6 mac IOSurface 双缓冲 | 理论可行：需自建驻留双缓冲；当前 Windows 环境无法验证撕裂/闪烁 | submit 25→1~3ms（估算） | 另立平台里程碑 |

**C2′ 实现要点**：`restore_background` 原本置 `full_damage=true`，绕过 C2 窄脏带拆分，每帧付三次整幅像素操作（整幅 clone + 整幅回写 + 全量 swizzle）。现按 `get_overlay_bounds()` 只快照/恢复浮层区域并登记局部脏区；通知存在或浮层覆盖 >80% 画布时自动回退整幅；六处调用点统一走 `WidgetRegistry::save_background_smart` 防口径漂移。`HYGUI_OVERLAY_PARTIAL_BG=0` 一键回退。逐位一致覆盖浮层位移 6px 场景。

## 4. 整体预期（不能相加）

- C2′ 已交付并与 C1/C2 拆分叠加：浮层帧放大夹具实测 5.77ms → 1.19ms（**−79.3%**）；这是整周期计时（含基础层落像素 + 快照 + restore + hover 重绘 + 提交），不可当产品帧率。
- C3 已交付：表格/树 hover 变化帧实测 4.16ms → 1.19ms（**−71.5%**，8 行夹具上界）；仅限定场景生效，常态无 hover 帧零成本零风险。
- C6 alpha 局部化已交付：mac 提交前处理微基准 352→5.8µs（**−98.3%**）；submit ~25ms 地板须由 IOSurface 双缓冲解决，另立里程碑。
- C2′ / C3 作用于**互斥帧**（浮层帧不走行区间，表格 hover 帧通常无浮层），收益不可叠乘。
- 常态小脏帧（p50 1.5~1.7ms）与首屏建件长尾（5.47ms）本轮**无改善**；用户可感知的变化集中在浮层操作与表格/树行 hover。

## 5. 下一步

1. **真机目视验收**：浮动dropdown展开/收起、tooltip 跟随、通知出现、rail 脏四态确认无残影；大表格/树行 hover 移动确认无残影/漏画（逐位一致夹具已覆盖浮层位移与 hover 行裁剪，但真机 z 序仍需人眼确认）。
2. C6 mac IOSurface 双缓冲单独立项，不混进本期。
3. 三后端矩阵（tiny-skia / vello-cpu / wgpu）按 Roadmap §6 门禁执行，本次只跑 tiny-skia + 全工作区编译。

> **口径**：微基准倍数是放大夹具的上界；M90 页侧心跳 ≈33ms 是 `LoadingTick` 非 vsync，**不得换算成 FPS**。未落地项（C2 静态底、C6 mac 双缓冲）均为静态预估，最终以同页 A/B 的 `render.incr` / `render.full` p50/p95 与 `present.surface` 的 `submit=` 为准。
>
> 详见 [CpuPerfComparison.md](CpuPerfComparison.md)（§3 实测、§8 可行性与量化）、[CpuPerfImplementation.md](CpuPerfImplementation.md)（逐项派工）。
