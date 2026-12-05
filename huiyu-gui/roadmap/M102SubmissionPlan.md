# M102 · 提交面优化实施方案（CPU 提交链路：softbuffer/GDI）

> **状态**：方案待评审。本文替代旧 M102「仅 mac IOSurface」的单一口径，聚焦 **CPU 提交链路**
> （tiny-skia 软渲 + softbuffer/GDI 提交）。**GPU 直出链路（WgpuRender + GpuPresent）是独立链路，
> 不在本方案范围内**，另行立项。
> 旧 mac IOSurface 双缓冲方案保留为 **T3**。

---

## 0. 结论先行

1. **口径问题先解决**。当前真机证据有一个关键口径问题：example 默认桌面依赖带 `3d`，
   而 `huiyu-gui-core/3d = ["render-wgpu", ...]`，因此 v4 真机 A/B 实际跑的是
   **GPU 直出链路**，不是 tiny-skia + softbuffer 的 CPU 提交链路。
   既然 GPU 是另一条链路（不在本方案处理），M102 的第一个动作就是：
   **把 example 默认 `3d` 移出，构建出纯 CPU softbuffer 产物，在真机上重新拿到 CPU 链路的基线读数**。
   之前报告里的 `present=13ms` 是 GPU 链路的读数，不能作为本方案的基线。
2. CPU 链路的 `present` 当前同样未拆相（`buffer_mut` / `render_to_buffer` / GDI `BitBlt` 混在一起），
   第二步仍是**拆相**，拿到 CPU 提交面各段的真实占比后再决定优化强度。
3. 在口径分清之后，按两条路线推进：
   - **T1 Windows CPU 提交面**（softbuffer/GDI）——真脏矩形、damage split、必要时 DXGI。
   - **T3 macOS IOSurface 双缓冲**——旧 M102 方案，独立真机里程碑。

---

## 1. 当前代码事实（方案依据）

| 路径 | 代码 | 现状 |
|---|---|---|
| Windows CPU softbuffer | `huiyu-gui-core/src/window/window.rs::SoftbufferSurface` + softbuffer 0.4.8 win32 后端 | 后备 DIB 常驻，`age()==1` 可增量；`present_with_damage` 走 **GDI `BitBlt` 逐脏矩形**。不是每帧冷分配，但 GDI/远程显示链路可能很慢 |
| macOS CPU 提交 | `huiyu-gui-core/src/window/mac_surface.rs::MacSurface` | 常驻 `cpu_buf`，C6 已做 damage 范围 alpha 补齐；仍**整幅 `replaceRegion` 到 drawable**，submit ~25ms 地板 |

**关键口径修正**：example 的桌面 target 依赖写了 `features = ["webview","camera","audio","video","3d"]`，
而 `3d` 会拉起 `render-wgpu`。因此 `cargo build -p huiyu-gui-example --features hy-par-raster`
构建出的产物默认走 GPU 直出链路。**GPU 直出是独立链路，不在本方案范围**；
M101 真机报告的 `present=13ms` 是 GPU 链路读数，**不能**当成 CPU softbuffer 提交段读数，
本方案的基线必须在 CPU softbuffer 产物上重新测得。

---

## 2. 目标与验收指标

### 2.1 总目标

把用户可感知的**端到端帧时**从当前瓶颈中解出来，而不是继续压光栅：

| 指标 | 当前真机读数 | 目标 | 说明 |
|---|---:|---:|---|
| 滚动增量帧 `render.incr` p50 | 13.7ms（GPU 链路读数，仅参考） | CPU 链路基线待测；目标**≤3ms**（软渲本地）；≤5ms（远程/RDP） | 先在 CPU softbuffer 产物上重建基线，分相后按主导段定，不预设 |
| hover 全量帧 p50 | 33~42ms（GPU 链路读数） | CPU 链路基线待测；目标 **≤8ms** | 需窗口稳定环境复测 |
| `present` 分相可解释度 | 0（合并） | **≥95% 帧时可归因到具体段** | T0 验收 |
| mac submit | ~25ms | **≤3ms** | 旧 M102 目标 |
| 像素正确性 | — | 逐像素/截图一致 | 所有路线共同验收 |
| 回退能力 | — | 一键回退 | 所有路线共同验收 |

### 2.2 不做的事

- **不做 GPU 直出链路优化**（dirty composite、present mode 等）：GPU 是独立链路，另行立项。
- 不做**无证据**的 DXGI/IOSurface 大改：T0 未拆相前不动核心提交面。
- 不追求把 swapchain 做成真增量：backbuffer 内容未定义，直接局部 copy 会黑屏（此结论留给 GPU 链路方案参考）。
- 不把 M101 微基准数字当真机承诺。

---

## 3. 分阶段方案

### T0 · 拆相与口径分清（先做，1~2 天工作量）

#### T0.0 建立 CPU softbuffer 产物（第 0 步，先于一切）

1. 把 example 的 `3d` 从默认依赖中移出，改成显式 `--features 3d`；否则 Cargo feature
   无法做减法，CPU 软渲产物跑不出来。
2. 在 CPU softbuffer 产物上重跑 v4 真机驱动，建立 **CPU 链路自己的基线**
   （滚动/hover/空闲/resize 四角度）。
3. 顺带确认窗口 `3d` 页面在无 `3d` feature 下的行为（隐藏/占位），避免功能回退。

#### T0.1 拆开 CPU 提交段

`app.rs` 里 `t2 = now(); win.present(); t3 = now()` 把所有提交段混在一起。改成
SoftbufferSurface / MacSurface 自己输出统一格式的 `present.surface`：

| 平台/后端 | 必须输出字段 |
|---|---|
| SoftbufferSurface | `buffer_mut`、`render_to_buffer`、`gdi_bitblt`、`submit`、`buf`、`damage=n/area` |
| MacSurface | `render_to_buffer`、`alpha_fill`、`acquire`、`replaceRegion/upload`、`present`、`buf`、`damage=n/area` |

字段命名统一，方便 `parse_perf_v4.py` 直接聚合。

#### T0.2 后端矩阵分开跑

| 构建 | 目的 |
|---|---|
| **CPU softbuffer 产物**（默认，去掉 `3d`） | 本方案的唯一目标链路：CPU 链路基线 + 提交段拆相 |
| 本地显示 vs 远程/RDP | 判断 present 是本机带宽还是远程显示协议，两者结论可能完全不同 |

（GPU 直出产物不在本方案矩阵内，属于独立链路。）

#### T0.3 判定门

| 主导段 | 处理路线 |
|---|---|
| `gdi_bitblt` / `buffer_mut` / `submit` 主导 | **T1 Windows CPU 提交面** |
| `render_to_buffer` 主导 | 回光栅侧，属 M101 已有优化延续，不在本方案展开 |
| `present_api`/vsync 接近 16.6ms 地板 | 属 vsync/帧调度，不做带宽优化；接受或改帧调度 |
| mac `upload` 主导 | **T3 IOSurface** |

### T1 · Windows CPU 提交面（softbuffer/GDI）

#### T1.1 低风险快速项（先做）

1. ~~**打开/标定 C2 damage split**~~：**已标定（2026-12-05 真机）——滚动场景不放行**
   （sweep 并集 >600‰，split=1 时仍 206/208 全幅），C2 设计目标（远距离小块脏区）与
   滚动不匹配，**维持默认关**。见 [CpuLinkBaselineReport.md](CpuLinkBaselineReport.md) §8.2。
2. **surface 感知的 damage 决策**：renderer 现在按自身阈值决定 `Some(rects)/None`。给
   `Render` 增加输出「本帧有效脏矩形面积/全幅比例」，present 层能据此决定走局部提交还是全量，
   避免滚动长列表时出现包围盒假全量。
3. ~~**补偿路径去重**~~：**已完成（`f8ce11e`）**——CursorEntered 200ms 短窗去重
   （`HYGUI_CURSOR_ENTER_DEDUP_MS`，0=回退）。真机 hover 三区 1814 次全帧重绘归零、
   进程总 CPU −94%；Occluded/Focused 不去重，恢复路径零变化。

#### T1.2 Windows DXGI/D3D11 表面（条件启动）

仅当 T0 证明 **GDI BitBlt 本身是主导**且本地非 RDP 也慢时启动：

1. 新建 `DxgiSurface`（或独立 crate），保持 `PresentSurface` 接口不变。
2. D3D11 device + `IDXGIFactory2::CreateSwapChainForHwnd`：
   - `DXGI_FORMAT_B8G8R8A8_UNORM`
   - `DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL`（必要时 FLIP_DISCARD）
   - BufferCount=2、Scaling=Stretch、AlphaMode=Ignore
3. 持久 staging 纹理（CPU 写入）承载上一帧，`render_to_buffer(mapped)` 只写 damage；
   age != 1 / resize 时强制全量。
4. staging → backbuffer 用 GPU copy；swapchain 仍整幅重建，但**CPU→GPU 上传只写脏区**。
5. `Present1` 带 dirty rects；同步间隔默认 1，避免撕裂。
6. 失败/不支持/RDP 间接适配器时回退 softbuffer；`HYGUI_SURFACE=dxgi|softbuffer` 显式选择。

**预期**：本地窗口从 GDI BitBlt 的整幅/大脏区提交降到 GPU copy + 小脏区上传。
远程/RDP 的收益必须单独测，可能仍受显示协议限制。

#### T1.3 回退与验证

- `HYGUI_SURFACE=softbuffer` 一键回退。
- 像素验证：同交互序列截图 diff（全量帧 + hover + 滚动 + resize）。
- 性能验证：`present.surface` 拆相 p50/p95；滚动/hover/空闲/resize 四角度。

### T3 · macOS IOSurface 双缓冲

沿用旧 M102 方案，但接入新拆相口径：

1. 建两个 `MTLTexture`（推荐 IOSurface 包装）承载上一帧内容，双缓冲轮换。
2. `render_to_buffer` 仍写 `cpu_buf`，但 `replaceRegion` 只上传 damage 到当前持久纹理。
3. `nextDrawable` 后从持久纹理整幅 blit 到 drawable（GPU 全幅拷贝很便宜）。
4. alpha 补齐继续走 `force_opaque_in_damage`。
5. resize 重建双缓冲，age != 1 时强制全量。
6. 真机验收：撕裂/闪烁/残影 + 截图对照 + submit p50。

---

## 4. 实施顺序与依赖

```text
T0 拆相/口径（T0.0 先建 CPU softbuffer 产物）
  ├─ T1 Windows CPU 提交面
  │    ├─ T1.1 damage split / 补偿去重
  │    └─ T1.2 DXGI（条件启动）
  └─ T3 macOS IOSurface（可并行，需 mac 真机）
```

建议顺序：**T0.0（CPU 产物 + 基线重测）→ T0.1 拆相 → T1.1 → 按 T0 数据决定 T1.2 → T3。**
GPU 直出链路不在本顺序内，另行立项。

---

## 5. 风险与回退

| 风险 | 缓解 |
|---|---|
| example `3d` 移出默认后 Scene3D 页面行为变化 | 无 `3d` feature 时 Scene3D 隐藏/占位；CI 补两种构建 |
| T0 拆相后 CPU 基线仍无法解释 | 加入 ETW/Trace 采样，不改业务代码 |
| DXGI 在远程桌面/间接适配器下不稳定 | 构建失败即回退 softbuffer；RDP 场景单独验收 |
| C2 damage split 改变像素 | 保持默认关，A/B 逐位一致后才定默认 |
| macOS 双缓冲撕裂/闪烁 | `HYGUI_SURFACE=softbuffer` / 旧整幅路径回退；真机验收 |

---

## 6. 验收清单

- [x] example 默认依赖去掉 `3d`，CPU softbuffer 产物可单独构建并跑 v4 驱动。（`11d48a7`）
- [x] 在 CPU softbuffer 产物上重建四角度基线，写入真机报告（替代之前 GPU 链路读数）。
      → **已完成，见 [CpuLinkBaselineReport.md](CpuLinkBaselineReport.md)**；判定门实测结论：
      主导段是 `raster_copy`（光栅+swizzle）而非 GDI BitBlt，**T1.2 DXGI 暂缓**，
      P0 改为 hover 补偿去重 + swizzle 优化。
- [ ] `present.surface` 在 SoftbufferSurface / MacSurface 两路径都有统一拆相日志。
- [ ] 真机报告能明确写出：本帧卡在 `buffer_mut`、`render_to_buffer`、`gdi_bitblt`、`submit` 中的哪一段。（SoftbufferSurface 已可：`submit` 字段即 GDI BitBlt 段）
- [ ] `present.surface` 增加 `damage=n/area` 字段。
- [ ] T1.1 改动有像素一致性证据。
- [ ] 所有新路径都有环境变量一键回退。
- [x] 真机报告口径修正：**GPU 直出的 `present=` 读数与 CPU 提交面方案脱钩，单独标注为另一链路**。
