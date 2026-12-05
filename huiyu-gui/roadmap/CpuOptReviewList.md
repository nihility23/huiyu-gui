# CPU 链路优化清单（评审用，2026-12-05）

> 评审对象：`huiyu-gui` CPU 提交链路（tiny-skia + softbuffer/GDI）。GPU 直出链路独立评审，不在此列。
> 数据出处：[CpuPerfReport.md](CpuPerfReport.md)（唯一性能文档，全部为真机/同进程 A/B 实测）。
> 环境基线：Windows、2800×1960 物理（sf=2.0）、M93 探针页、v4 注入驱动 8 角度。

---

## 一、已完成项（评审确认，共 10 项）

| # | 项 | 一句话说明 | 实测结果 | 回退 |
|---|---|---|---|---|
| 1 | C0 归因插桩 | TriKnob 旋钮 + `HYGUI_PERF` 单行日志 | 支撑设施 | `HYGUI_PERF=0` |
| 2 | C1 带级图元裁剪 | 并行带只画带内图元 | 微基准 p50 **−89.3%**（逐位一致） | `HYGUI_BAND_CULL=0` |
| 3 | C2 假全量拆多矩形 | 脏区按真实并集拆局部提交 | 微基准 p50 **−97.3%**（逐位一致） | `HYGUI_DAMAGE_SPLIT=0` |
| 4 | C2′ 浮层背景局部化 | 浮层只快照/回写自身区域 | p50 **−79.3%**（含位移 6px，逐位一致） | `HYGUI_OVERLAY_PARTIAL_BG=0` |
| 5 | C3 hover 行裁剪 + 通用钩子 | Table/Tree hover 只画新旧 2 行 | p50 **−71.5%**（逐字节一致） | `HYGUI_C3_HOVER_CLIP=0` / `HYGUI_WIDGET_ROW_DIRTY=0` |
| 6 | C4 文本两级缓存 + 帧代际 LRU | 修 +6748% 阻断 + shaping 缓存 | 阻断解除；颜色逐帧页 p50 **−18.0%** | `HYGUI_TEXT_CACHE_CAP=0` / `HYGUI_TEXT_SHAPE_CACHE=0` |
| 7 | C5 blit 裁剪外提 | 逐像素 clip 比较外提为行/列区间 | p50 **−17.4%** | `HYGUI_BLIT_CLIP_HOIST=0` |
| 8 | C6 alpha 补齐局部化（mac） | 整幅扫描改按 damage 矩形 | 微基准 **−98.3%**（附逐像素单测） | 无 damage 回退整幅 |
| 9 | T0.0 链路切换 | example 默认移出 `3d`，回归 CPU softbuffer | 依赖图零 wgpu；Scene3D 页优雅降级 | 页面显式 `--features 3d` |
| 10 | T1.1.3 CursorEntered 去重 | 200ms 短窗去重兜底全帧重绘 | **hover 1814 次全帧归零、进程总 CPU 196.5s→11.8s（−94%）**；目视无留白残影 | `HYGUI_CURSOR_ENTER_DEDUP_MS=0` |

**整体兜底**：全部旋钮 `=0` ≈ 回到优化前行为。验证状态：微基准 8 项逐位一致断言全过；单测全绿（core 1283/0、tiny-skia 55/0）；真机 8 角度端到端零回退。

---

## 二、待评审决策项（可继续优化，需逐项拍板）

| # | 项 | 依据（真机实测） | 建议做法 | 预期收益 | 风险 | 建议排期 |
|---|---|---|---|---|---|---|
| D1 | **滚动像素平移（scroll blit）** | sweep 增量帧 11.4ms，整幅 swizzle ~4.9ms 占 65%；基线 99.1% 帧走整幅路径 | copy 层按滚动 delta memmove 平移，只重排新暴露带 | sweep 11.4ms → ~7ms（**−35%±**） | 改 Render trait 与 buffer age 语义；需逐位一致验证 | **立项**（先做 D5 拿数据） |
| D2 | **PAR_RASTER 自适应默认档** | 全帧并行净损失：raster 9.6 vs 6.9ms、总 CPU 3.6×；增量收益 <10% 但 CPU 1.6× | 按帧面积/脏区面积自适应开关并行 | 全帧 raster −25%±、总 CPU 显著降 | 低（保留手动档） | **立即做** |
| D3 | **C1 真实页定档** | 微基准 −89.3%，默认仍关（保守） | 真实页复测 `band_ratio<0.5` 且 p95 不劣化即改默认开 | 视口页光栅收益兑现 | 低（有旋钮可回退） | 顺手做 |
| D4 | **C3 钩子扩展（Code/ScrollView）** | `dirty_region_hint` 机制已就位，两者未接入 | 具备脏行状态后各覆写一个方法 | 编辑器/长文档 hover 收益 | 低（与 Table/Tree 同源口径） | 按需 |
| D5 | **插桩补 `damage=n/area`** | 现拆相缺脏区面积，无法判「包围盒假全量」占比 | `present.surface` 加字段（小改） | 为 D1 立项提供判定数据 | 无 | **先行**（D1 前置） |
| D6 | **mac IOSurface 双缓冲（T3）** | mac submit ~25ms 地板；drawable 内容未定义 | 自建驻留缓冲双缓冲 + 局部 `replaceRegion` | mac submit 25ms → <1~3ms | 高：撕裂/闪烁/vsync 必须 mac 真机验收，Windows 机无法取证 | 待 mac 资源 |
| — | GPU 直出链路 | 独立链路，与本清单脱钩 | 另行立项 | — | — | 不在本轮 |

### 推进顺序建议

**D5 → D1**（滚动，最大单点）与 **D2**（自适应档，小改动大收益）并行启动；**D3/D4** 零风险顺手做；**D6** 等 mac 资源单独立项。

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
3. 真机数据均在 CPU softbuffer 链路（无 `3d`）采集；GPU 链路历史读数（`present=13ms`）已废弃不可比。
