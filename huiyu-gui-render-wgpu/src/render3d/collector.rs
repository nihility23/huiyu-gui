//! 全局 3D 视口收集器与整树渲染标志（按 window_id 分桶，M8·F5）
//!
//! 生产端：core 的 Scene3D 组件在 2D 树渲染阶段推入视口 / widget_factory 在整树
//! 渲染入口置位全帧标志；消费端：本 crate 的 `GpuPresent::present()` 按同窗 id
//! drain 与消费。类型随 render3d 归属本 crate，呈现层与采集侧同库闭环。

use super::types::Viewport3DEntry;

/// 全局 3D 视口收集器：Scene3D.render() 在 2D 光栅化阶段按**所属窗口 id** 注册视口数据，
/// GpuPresent.present() 用同一渲染器的 window_id 只 drain 本窗条目并进行 3D 渲染。
/// 分桶键 = `Render::window_id()`（采集与合成同持一个 Window 的渲染器，天然一致），
/// 多窗口各自 present 不再互窃取对方视口（M8·F5）。单窗口下所有条目同键，行为与旧一致。
pub static VIEWPORT_COLLECTOR: std::sync::Mutex<Vec<(u64, Viewport3DEntry)>> = std::sync::Mutex::new(Vec::new());

/// 取出本帧指定窗口注册的 3D 视口并从收集器移除该窗条目（其余窗口条目保留待各自 present）。
/// 保序：按注册顺序返回本窗条目，收集器内剩余条目相对顺序不变。
pub fn drain_3d_viewports_for(window_id: u64) -> Vec<Viewport3DEntry> {
    VIEWPORT_COLLECTOR
        .lock()
        .map(|mut v| {
            let mut rest = Vec::with_capacity(v.len());
            let mut taken = Vec::new();
            for (wid, entry) in std::mem::take(&mut *v) {
                if wid == window_id {
                    taken.push(entry);
                } else {
                    rest.push((wid, entry));
                }
            }
            *v = rest;
            taken
        })
        .unwrap_or_default()
}

/// 「本帧跑过整树渲染」的**窗口集合**（M8·F5 每窗独立）：core 的
/// `render_tree_for_view_sync` / `render_with_layout` 等全量入口在递归绘制前按本窗 id
/// 置位，`GpuPresent::present()` 消费后按同 id 清除。
///
/// 用途：present 收集器为空时区分两种语义——
/// - 整树帧没推视口 ⇒ Scene3D 确实不在页面上（切页/整树重建），视口缓存必须清空；
/// - 增量帧没推视口 ⇒ 只是 Scene3D 本帧不脏（如 hover 其它控件），必须沿用上一帧
///   缓存继续合成，否则 3D 区域闪回 2D 占位底色（hover 闪烁的根因）。
///
/// 旧为单一全局 AtomicBool：多窗下 A 窗置位会被 B 窗 present 误消费（互相清缓存）。
/// 改为按窗口 id 的集合后各窗独立判定，单窗行为不变。
pub fn mark_full_tree_render(window_id: u64) {
    if let Ok(mut v) = FULL_TREE_WINDOWS.lock() {
        if !v.contains(&window_id) {
            v.push(window_id);
        }
    }
}

pub fn take_full_tree_render(window_id: u64) -> bool {
    FULL_TREE_WINDOWS
        .lock()
        .map(|mut v| match v.iter().position(|&w| w == window_id) {
            Some(pos) => {
                v.remove(pos);
                true
            }
            None => false,
        })
        .unwrap_or(false)
}

static FULL_TREE_WINDOWS: std::sync::Mutex<Vec<u64>> = std::sync::Mutex::new(Vec::new());

/// 「3D 视口缓存已失效」的**窗口集合**（与 [`FULL_TREE_WINDOWS`] 同款按窗分桶）：core 的
/// `update_region` 在拆除含 Scene3D 的插槽子树时置位，`GpuPresent::present()` 消费后清空
/// 对应窗的视口缓存并强制整幅重合成。
///
/// 为什么需要独立失效位：切页若走 `update_region` 局部重建（非整树渲染入口），本帧既不会
/// 推新视口、也不会置 full_tree——present 只能沿用上一帧缓存继续合成旧姿态，Scene3D widget
/// 已被 drop 但缓存里的旧 id 视口永远无人剔除，残影「去不掉」且每帧仍做 3D 离屏渲染。
/// 失效位补上「3D 组件被显式拆掉」这一语义缺口；重复置位按窗去重（消费一次即全清）。
pub fn invalidate_3d_viewports(window_id: u64) {
    if let Ok(mut v) = INVALIDATED_3D_WINDOWS.lock() {
        if !v.contains(&window_id) {
            v.push(window_id);
        }
    }
}

/// 取走（消费）本窗的失效标志：置位过则返回 true 并清除，下次调用返回 false。
pub fn take_3d_viewports_invalidated(window_id: u64) -> bool {
    INVALIDATED_3D_WINDOWS
        .lock()
        .map(|mut v| match v.iter().position(|&w| w == window_id) {
            Some(pos) => {
                v.remove(pos);
                true
            }
            None => false,
        })
        .unwrap_or(false)
}

static INVALIDATED_3D_WINDOWS: std::sync::Mutex<Vec<u64>> = std::sync::Mutex::new(Vec::new());

#[cfg(test)]
mod tests {
    use super::*;

    /// 置位 → 消费一次 → 再消费为空：一次置位只触发一次「清缓存 + 强刷」。
    #[test]
    fn invalidation_flag_set_then_take_once() {
        const W: u64 = 0xC0FF_EE01;
        invalidate_3d_viewports(W);
        assert!(take_3d_viewports_invalidated(W));
        assert!(!take_3d_viewports_invalidated(W));
        // 未置位的窗不受影响。
        assert!(!take_3d_viewports_invalidated(W + 1));
    }

    /// 重复置位同窗去重：多次 invalidate 不叠加，单次 take 即清干净。
    #[test]
    fn invalidation_flag_dedupes_same_window() {
        const W: u64 = 0xC0FF_EE02;
        invalidate_3d_viewports(W);
        invalidate_3d_viewports(W);
        invalidate_3d_viewports(W);
        assert!(take_3d_viewports_invalidated(W));
        assert!(!take_3d_viewports_invalidated(W));
    }

    /// 多窗隔离：A 窗失效不影响 B 窗标志（对齐 FULL_TREE_WINDOWS 的 per-window 语义）。
    #[test]
    fn invalidation_flag_isolated_per_window() {
        const A: u64 = 0xC0FF_EE03;
        const B: u64 = 0xC0FF_EE04;
        invalidate_3d_viewports(A);
        assert!(!take_3d_viewports_invalidated(B));
        assert!(take_3d_viewports_invalidated(A));
        assert!(!take_3d_viewports_invalidated(A));
    }
}
