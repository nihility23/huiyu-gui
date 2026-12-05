# M102 · 提交面优化实施方案（Windows / GPU / macOS 三路）

> **状态**：方案待评审。本文替代旧 M102「仅 mac IOSurface」的单一口径，把 M101 真机报告暴露的
> **present/提交段主导**问题按平台拆成三条可实施、可验收、可回退的路线。
> 旧 mac IOSurface 双缓冲方案保留为 **T3**，不再是 M102 的全部内容。

---

## 0. 结论先行

1. **先别直接动手改提交面**。当前真机证据有一个关键口径问题：example 默认桌面依赖带 `3d`，
   而 `huiyu-gui-core/3d = ["render-wgpu", ...]`，因此 v4 真机 A/B 实际跑的是
   **`WgpuRender + GpuPresent` GPU 直出**，不是 tiny-skia + softbuffer 的 CPU 提交链路
   （日志中有 `wgpu_core ... configuring surface` 为证）。
   所以：**M101 的 tiny-skia 光栅优化在该真机报告中基本未参与；报告中的 `present=13ms`
   也不是纯提交段，而是 `WgpuRender.flush()` + `GpuPresent.copy/present` 的合并值。**
2. M102 的第一步必须是**把 present 拆相、把后端口径分清**。否则任何提交面改造都可能优化错对象。
3. 在口径分清之后，按三条路线推进：
   - **T1 Windows CPU 提交面**（softbuffer/GDI）——真脏矩形、damage split、必要时 DXGI。
   - **T2 GPU 直出提交链**（`WgpuRender.flush` + `GpuPresent`）——拆相定位，重点做 dirty composite。
   - **T3 macOS IOSurface 双缓冲**——旧 M102 方案，独立真机里程碑。

---

## 1. 当前代码事实（方案依据）

| 路径 | 代码 | 现状 |
|---|---|---|
| Windows CPU softbuffer | `huiyu-gui-core/src/window/window.rs::SoftbufferSurface` + softbuffer 0.4.8 win32 后端 | 后备 DIB 常驻，`age()==1` 可增量；`present_with_damage` 走 **GDI `BitBlt` 逐脏矩形**。不是每帧冷分配，但 GDI/远程显示链路可能很慢 |
| Windows GPU 直出 | `huiyu-gui-render-wgpu/src/gpu_present.rs::GpuPresent` | 因 swapchain backbuffer 内容未定义，纯 2D/3D 都必须整幅重建 swapchain；但 `WgpuRender` 内部已有脏 scissor + 持久 framebuffer。`render.incr` 的 `present=` 当前把 **renderer flush + present 合并计时** |
| macOS CPU 提交 | `huiyu-gui-core/src/window/mac_surface.rs::MacSurface` | 常驻 `cpu_buf`，C6 已做 damage 范围 alpha 补齐；仍**整幅 `replaceRegion` 到 drawable**，submit ~25ms 地板 |
| 渲染器增量 | `WgpuRender` | `render_pass()` 两趟：msaa 渲染脏图元 → **全屏 composite 趟**写入持久 framebuffer。composite 目前没有 dirty scissor，可能成为增量帧的主要 GPU/CPU 成本 |

**关键口径修正**：example 的桌面 target 依赖写了 `features = ["webview","camera","audio","video","3d"]`，
而 `3d` 会拉起 `render-wgpu`。因此 `cargo build -p huiyu-gui-example --features hy-par-raster`
构建出的产物默认走 GPU 直出。M101 真机报告的 `present=13ms` **不能**当成 CPU softbuffer 提交段读数。

---

## 2. 目标与验收指标

### 2.1 总目标

把用户可感知的**端到端帧时**从当前瓶颈中解出来，而不是继续压光栅：

| 指标 | 当前真机读数 | 目标 | 说明 |
|---|---:|---:|---|
| 滚动增量帧 `render.incr` p50 | 13.7ms | **≤3ms**（软渲本地）；≤5ms（远程/RDP） | 分相后按主导段定，不预设 |
| hover 全量帧 p50 | 33~42ms | **≤8ms** | 需窗口稳定环境复测 |
| `present` 分相可解释度 | 0（合并） | **≥95% 帧时可归因到具体段** | T0 验收 |
| mac submit | ~25ms | **≤3ms** | 旧 M102 目标 |
| 像素正确性 | — | 逐像素/截图一致 | 所有路线共同验收 |
| 回退能力 | — | 一键回退 | 所有路线共同验收 |

### 2.2 不做的事

- 不做**无证据**的 DXGI/IOSurface 大改：T0 未拆相前不动核心提交面。
- 不追求把 swapchain 做成真增量：backbuffer 内容未定义，直接局部 copy 会黑屏。
- 不把 M101 微基准数字当真机承诺。

---

## 3. 分阶段方案

### T0 · 拆相与口径分清（先做，1~2 天工作量）

#### T0.1 拆开 `render.incr.present`

`app.rs` 里 `t2 = now(); win.present(); t3 = now()` 把所有提交路径混在一起。改成每个
`PresentSurface` 自己输出统一格式的 `present.surface`：

| 平台/后端 | 必须输出字段 |
|---|---|
| SoftbufferSurface | `buffer_mut`、`render_to_buffer`、`gdi_bitblt`、`submit`、`buf`、`damage=n/area` |
| GpuPresent | `renderer_flush`、`acquire`、`encode`、`copy/blit`、`submit`、`present_api`、`damage=n/area`、`mode=wgpu-2d/wgpu-3d` |
| MacSurface | `render_to_buffer`、`alpha_fill`、`acquire`、`replaceRegion/upload`、`present`、`buf`、`damage=n/area` |

字段命名统一，方便 `parse_perf_v4.py` 直接聚合。

#### T0.2 WgpuRender flush 拆相

`WgpuRender::render_pass()` 增加上报：`upload`（vbo/ibo/ubo/text vbo）、`encode`（命令编码）、
`submit`（queue.submit）、`composite_px`（本趟 composite 覆盖像素数）。目的：判断 13ms 里
GPU/CPU 哪段占主导。

#### T0.3 后端矩阵必须分开跑

| 构建 | 目的 | 结论含义 |
|---|---|---|
| **CPU softbuffer 产物**（去掉 example 默认 `3d`） | 验证 M101 真机端到端、GDI 提交 | M101 的真正目标链路 |
| **GPU 直出产物**（现有默认 `3d`） | 验证 GpuPresent/WgpuRender 提交 | M102 T2 的目标链路 |
| 本地显示 vs 远程/RDP | 判断 present 是本机带宽还是远程显示协议 | 两者结论可能完全不同 |

实施上需要把 example 的 `3d` 从默认依赖中移出，改成显式 `--features 3d`；否则 Cargo feature
无法做减法，CPU 软渲矩阵跑不出来。

#### T0.4 判定门

| 主导段 | 处理路线 |
|---|---|
| `renderer_flush` / `upload` / `composite` 主导 | **T2 GPU 直出优化** |
| `gdi_bitblt` / `buffer_mut` / `submit` 主导 | **T1 Windows CPU 提交面** |
| `present_api`/`acquire` 主导且接近 vsync | 属 vsync/帧调度，不做带宽优化；改 present mode 或接受 |
| mac `upload` 主导 | **T3 IOSurface** |

### T1 · Windows CPU 提交面（softbuffer/GDI）

#### T1.1 低风险快速项（先做）

1. **打开/标定 C2 damage split**：当前 `HYGUI_DAMAGE_SPLIT` 默认关。它能把「脏区包围盒假全量」
   拆成多矩形，直接减少 `render_to_buffer` 的整幅 swizzle 与 GDI BitBlt 面积。先 A/B，逐位一致后再决定默认档。
2. **surface 感知的 damage 决策**：renderer 现在按自身阈值决定 `Some(rects)/None`。给
   `Render` 增加输出「本帧有效脏矩形面积/全幅比例」，present 层能据此决定走局部提交还是全量，
   避免滚动长列表时出现包围盒假全量。
3. **补偿路径去重**：`Occluded(false)`/`Focused(true)`/`CursorEntered` 连续触发全量 `draw()`
   的 42ms/帧问题，加 200ms 短窗去重。虽属事件层，但它直接决定 hover 真机读数，与提交面验收强相关。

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

### T2 · GPU 直出提交链（WgpuRender + GpuPresent）

#### T2.1 dirty composite（优先）

`WgpuRender::render_pass()` 的 composite 趟目前每帧全屏写持久 framebuffer。对增量帧改成
**dirty scissor composite**：

- scissor = 本帧所有图元 scissor 的并集（或 damage 并集）。
- `fb_load` 已是 `Load`，其余区域保持不变，语义安全。
- 全量帧 / resize / clear 仍全屏 composite。

预期收益：增量帧 composite 从全屏 2800×1960 降到实际脏区，可能显著降低 13ms 中真正被
`WgpuRender.flush` 占用的部分。

#### T2.2 命令与上传优化

1. 相邻同管线命令合并 `set_pipeline` 调用；低风险、收益小但稳定。
2. flush 拆相后若 `upload` 主导：改成分块写入或 mapped ring buffer；仅在上传确实主导时做。
3. flush 拆相后若 `queue.submit` 阻塞主导：检查是否 vsync backpressure，而不是继续改提交结构。

#### T2.3 present mode 标定

- 默认保持 `Fifo`。
- 提供 `HYGUI_PRESENT_MODE=fifo|mailbox|immediate` 试验开关，用于区分「提交慢」与「等 vsync」。
- immediate 仅作为诊断档，不默认开（撕裂风险）。

#### T2.4 不做「swapchain 局部 copy」

backbuffer 内容未定义，直接局部 copy 会黑屏。若未来要消除 GPU 全幅 copy，正确方向是
**子交换链 / 应用自持合成层**，属于另一个里程碑，不混入 T2。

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
T0 拆相/矩阵
  ├─ T1 Windows CPU 提交面
  │    ├─ T1.1 damage split / 补偿去重
  │    └─ T1.2 DXGI（条件启动）
  ├─ T2 GPU 直出提交链
  │    ├─ T2.1 dirty composite
  │    └─ T2.2/T2.3 拆相后再定
  └─ T3 macOS IOSurface（可并行，需 mac 真机）
```

建议顺序：**T0 → T1.1 + T2.1（两个最大概率的实质收益）→ 按 T0 数据决定 T1.2 / T2.2 → T3。**

---

## 5. 风险与回退

| 风险 | 缓解 |
|---|---|
| T0 拆相后仍无法解释 13ms | 加入 ETW/Tracy 或 wgpu trace，不改业务代码 |
| DXGI 在远程桌面/间接适配器下不稳定 | 构建失败即回退 softbuffer；RDP 场景单独验收 |
| dirty composite 引入半透明残影 | 逐像素 A/B + 截图对照；失败回退全屏 composite |
| C2 damage split 改变像素 | 保持默认关，A/B 逐位一致后才定默认 |
| macOS 双缓冲撕裂/闪烁 | `HYGUI_SURFACE=softbuffer` / 旧整幅路径回退；真机验收 |
| example `3d` 默认行为变化 | 移出默认后所有依赖 Scene3D 的页面显式 `--features 3d`；CI 补两种构建 |

---

## 6. 验收清单

- [ ] `present.surface` 在 softbuffer / GpuPresent / MacSurface 三路径都有统一拆相日志。
- [ ] 真机报告能明确写出：本帧卡在 `renderer_flush`、`upload`、`gdi_bitblt`、`copy`、`present_api` 中的哪一段。
- [ ] CPU softbuffer 产物可以单独构建并跑 v4 驱动。
- [ ] T1.1 / T2.1 改动有像素一致性证据。
- [ ] 所有新路径都有环境变量一键回退。
- [ ] T0 后更新真机报告：**不再把 GPU 直出的 `present=` 当成 CPU softbuffer 提交段**。
