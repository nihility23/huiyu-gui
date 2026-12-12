# PR 任务清单：修复 advice §10.12 —— Surface 流层句柄残留导致 punch 黑洞不自愈

> 台账来源：`huiyu-meetting/advice.md` §10.12（本项目因框架阻塞的跳过项）。
> 状态：**框架未实现**，本清单为可执行落地方案。12-12 复核 HEAD `583d9a0`。

## 0. 分层前提（决定方案形状，勿跳过）

`StreamSurface::drop_layer` 是 **graphics 层的 trait**
（`huiyu-gui-graphics/src/render.rs`，`drop_layer` 声明于 L972-L973），后端实现
`StreamHub::drop_layer`（`huiyu-gui-render-wgpu/src/stream.rs` L846-L855）
**无法反向触达 core 里的 `Surface` widget**——依赖方向是 core→graphics，反过来不成立。

因此"在 `drop_layer` 中清 widget 句柄"必须拆成三段：

1. **句柄清理**放在 core 能同时看到 hub 与 widget 注册表的地方（`release_stream_layers`）；
2. **`drop_layer` 本身**只需保证幂等（后端不越层反向找 widget）；
3. 真正兜住所有漏清路径的是 **punch 侧的在册复核**（防御性、覆盖一切）。

## 1. 问题与验收口径

**病灶链**：层被 `drop_layer` 从 hub 摘走后，widget 侧 `stream_layer` 仍持有已 `release()` 的 `Arc`，于是

1. `Surface::is_stream_attached()`（`surface.rs` L599-L601）恒为 `true`（句柄仍在）；
2. `render` 的 punch 判据（`surface.rs` L661）`self.below_ui && self.stream_layer.is_some()` 恒为真 → 持续打透明洞；
3. 但 hub 已不再合成该层 → 屏幕上留一块**永不自愈的黑洞**。

**验收**：任一路径 `drop_layer(id)` 之后，

- (a) 对应 Surface 的 `is_stream_attached()` 变 `false`；
- (b) 即便句柄未被清（例如应用绕过 core 直接调 hub.drop_layer），下一次 `render` 也不再 punch（黑洞自愈）。

## 2. graphics 层：新增在册查询能力（默认不改行为）

**文件**：`huiyu-gui-graphics/src/render.rs`

- [ ] **任务 1.1**：在 `trait StreamSurface`（`drop_layer` 之后，约 L973）新增带默认实现的方法：

  ```rust
  /// id 是否仍在册（有存活层）。默认 `true`：不认识"层"概念的后端保持既有行为，
  /// 供 core 侧 punch 判据复核句柄是否已失效（advice §10.12）。
  fn is_registered(&self, _id: &str) -> bool { true }
  ```

  - 默认返回 `true` 是关键——保证 tiny-skia / vello_cpu / wasm 等 dummy 实现
    （`render.rs` L1382-L1407）**零改动、零回归**。

## 3. wgpu 层：实现真实在册判定（不分配）

**文件**：`huiyu-gui-render-wgpu/src/stream.rs`

- [ ] **任务 2.1**：在 `impl StreamSurface for StreamHub`（`layer_ids` L837 附近）覆写：

  ```rust
  fn is_registered(&self, id: &str) -> bool {
      // live_layers 已剔除宿主消失的死项；短锁、无分配，供每帧 punch 判据廉价调用
      self.live_layers().iter().any(|e| e.id == id)
  }
  ```

- [ ] **任务 2.2**（可选加固，非必需）：核对 `drop_layer`（L846-L855）幂等语义文档到位
  （现逻辑已满足：`position()` 命中才 `remove` + `release()`，重复调用 no-op）。
  **不在后端清 widget 句柄**（分层不可达，见 §0）。

## 4. core 层（句柄清理）：release 时同步清 widget 侧

**文件**：`huiyu-gui-core/src/ui/widget_factory.rs`

- [ ] **任务 3.1**：改 `release_stream_layers`（L3154-L3159），摘层后**额外清 widget 侧句柄**：

  ```rust
  fn release_stream_layers(hub: &dyn StreamSurface, ids: &[String]) -> usize {
      for id in ids {
          hub.drop_layer(id);              // 后端摘表 + release()
          Self::detach_surface_stream(id); // 清 widget 侧 stream_layer（幂等，双 drop 无害）
      }
      ids.len()
  }
  ```

  - `detach_surface_stream`（L3057-L3059）→ `update_surface(id, |s| s.detach_stream())`；
    `detach_stream`（`surface.rs` L585-L596）两头都清，`if is_some()` 守卫 + `hub.drop_layer` 幂等，重复调用安全。
  - **必须保留 `hub.drop_layer(id)` 主干**：§10.6 孤儿层（宿主已离树、`detach_surface_stream` 命中不到 widget）
    仍靠它释放名额，否则回退 10.6。

- [ ] **任务 3.2**（覆盖内嵌宿主，建议）：`update_surface` 走 `with_widget_by_id_try`，对
  Dialog / Drawer / 插槽内的 Surface 命中有限。核对 `detach_surface_stream` 是否需额外覆盖 inner
  缓存路径（参考 `video_command` 的主表 + inner 双路径，L3241-L3264）。若确有内嵌 Surface，补一条
  遍历 inner 的清理；否则依赖 §5 punch 兜底并在注释点名。

## 5. core 层（punch 在册复核）：黑洞自愈

**文件**：`huiyu-gui-core/src/component/widget/surface.rs`

- [ ] **任务 4.1**：改 `render` 的 punch 判据（L661）：

  ```rust
  let punch = self.below_ui
      && self.stream_layer.is_some()
      && crate::app::app::Application::peek_stream_surface()
          .map(|hub| hub.is_registered(&self.id))
          .unwrap_or(true); // 无 hub / 后端不覆写 ⇒ 维持旧行为
  ```

  - 仅在 `below_ui && stream_layer.is_some()` 时才付出一次 `peek_stream_surface()` 只读探测
    （视频曲面专属，热路径开销可忽略；`is_registered` 短锁、无分配）。
  - `punch` 为假时，背景（L672-L682）与前台缓冲（L703-L709）走既有非 punch 分支正常绘制，
    黑洞消失、无残留。

- [ ] **任务 4.2**：`render` 是 `&self`，**不在这里重挂**。重挂交给 core GC / 应用下一次
  `attach_surface_stream`。若后续要做主动重挂自愈，另开子任务（需可变入口，本 PR 不含）。

## 6. 测试

- [ ] **5.1 wgpu 单测**（`stream.rs` `mod stream_tests`，L895 起）：
  `acquire_layer("a")` → `is_registered("a") == true` → `drop_layer("a")` → `is_registered("a") == false`
  → 再 `drop_layer("a")` 不 panic（幂等）。
- [ ] **5.2 core 单测**（widget_factory）：构造在册层，`release_stream_layers` 后断言
  (a) `hub.layer_ids()` 不含该 id，(b) 对应 Surface `is_stream_attached() == false`。
- [ ] **5.3 punch 回归钉**：`is_registered` 返 `false` 时 `Surface::render` 不调用 `punch_transparent`
  （用 mock Render 断言 punch 次数）。
- [ ] **5.4 默认实现钉**：dummy StreamSurface `is_registered` 恒 `true`，不挂层后端 `render` 行为逐字不变。

## 7. 兼容与回归边界（PR 描述须写明）

- **默认 `is_registered = true`** ⇒ 未覆写的后端与所有 CPU 通路零行为变化。
- **§10.6 不受影响**：`release_stream_layers` 保留 `hub.drop_layer(id)` 主干，孤儿层释放路径不变。
  **10.6 归档 ≠ 10.12 修复**：10.6 只回收"宿主 Surface 已离树"的孤儿层，而 10.12 是"widget 仍在、
  层被摘走"的句柄残留，二者不重叠。
- **项目侧绕行可退役（后置）**：`huiyu-meetting` 里成对 `detach_surface_stream` + `drop_layer` 的
  手工绕行与 stale 自愈，待本 PR 合入 + 真机验证后方可移除；**本 PR 不动应用仓库**。

## 8. 提交拆分建议

1. **commit A**：graphics `is_registered` 默认方法 + wgpu 覆写（§2、§3、§6-5.1）
2. **commit B**：core 句柄清理 + punch 复核（§4、§5、§6-5.2/5.3/5.4）
3. **commit C**：更新 advice.md / advice-finished.md 台账，把 10.12 标注为"已实现（`<hash>`）"

## 关键代码锚点速查

| 符号 | 文件 | 位置 |
| --- | --- | --- |
| `StreamSurface::drop_layer`（trait 声明） | huiyu-gui-graphics/src/render.rs | L972-L973 |
| dummy `StreamSurface` 实现 | huiyu-gui-graphics/src/render.rs | L1382-L1407 |
| `StreamHub::drop_layer` / `layer_ids` | huiyu-gui-render-wgpu/src/stream.rs | L846-L855 / L837 |
| `release_stream_layers` | huiyu-gui-core/src/ui/widget_factory.rs | L3154-L3159 |
| `detach_surface_stream` | huiyu-gui-core/src/ui/widget_factory.rs | L3057-L3059 |
| `Surface::detach_stream` | huiyu-gui-core/src/component/widget/surface.rs | L585-L596 |
| `Surface::render` punch 判据 | huiyu-gui-core/src/component/widget/surface.rs | L661 |
