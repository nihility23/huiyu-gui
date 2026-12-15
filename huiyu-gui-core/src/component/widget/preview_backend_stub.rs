//! 文档预览后端的「未启用渲染」空实现（未开 `preview` feature 时由 `mod.rs` 的
//! `#[path]` 顶替 `preview_backend.rs`）。
//!
//! 为什么要留同名 API：`Preview` 组件与后端的全部耦合点就是四个符号——
//! [`PreviewKind`] / [`RenderedPage`] / [`detect_kind`] / [`render_page`]，而组件本身要
//! **无条件编译**（DSL 里照常解析、布局照常参与、`@change`/`@load` 回调照常注册）。把后端
//! 做成空壳，组件与工厂/布局/热重载链路一行都不用 `#[cfg]` 分叉，行为降级为「占位色块 +
//! 一行提示文字」：[`render_page`] 恒返回 `None`，组件据此画未启用占位。
//!
//! 取舍：不链 zpdf / betteroffice / pulldown-cmark——关掉 `preview` 的构建里，这些重型
//! 渲染依赖根本不进依赖图/编译单元（zpdf/betteroffice 还是桌面 target 专属，非桌面本就不引入）。
//!
//! [`detect_kind`] 是纯字符串逻辑、无依赖，故与真实现逐字一致（保证占位文案能按扩展名
//! 显示对应类型名，且真/桩两版行为对齐）。

use std::sync::Arc;

/// 文档类型（按 `src` 扩展名探测，或 DSL 显式 `type` 指定）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PreviewKind {
    Pdf,
    Word,
    Excel,
    Markdown,
}

/// 渲染好的一页：RGBA 位图 + 页数信息。字段与真实现同形，组件读取无需分叉。
pub struct RenderedPage {
    /// RGBA8 像素（`w*h*4` 字节）。桩实现永不产出，保留字段与真实现对齐。
    pub rgba: Arc<Vec<u8>>,
    pub w: u32,
    pub h: u32,
    /// 文档总页数（分页导航用）。
    pub total_pages: u32,
    /// `rgba` 是否已预乘 alpha。真实现按后端各异（zpdf 预乘、PNG 直通），组件据此选
    /// `ImageData::new_premultiplied` / `new`。桩实现恒 false（无数据）。
    pub premultiplied: bool,
}

/// 按扩展名探测文档类型。纯逻辑、无依赖，与真实现完全一致。
///
/// 未知扩展名一律归为 [`PreviewKind::Markdown`]（最宽容：文本类内容至少能尝试按纯文本/
/// Markdown 渲染，而不是直接判死）。
pub fn detect_kind(path: &str) -> PreviewKind {
    let lower = path.to_ascii_lowercase();
    // 取最后一个 '.' 之后的扩展名（忽略查询串/锚点对末段的干扰有限，够用）。
    let ext = lower.rsplit('.').next().unwrap_or("");
    let ext = ext.split(['?', '#']).next().unwrap_or(ext);
    match ext {
        "pdf" => PreviewKind::Pdf,
        "doc" | "docx" => PreviewKind::Word,
        "xls" | "xlsx" | "xlsm" => PreviewKind::Excel,
        _ => PreviewKind::Markdown,
    }
}

/// 外部 Word 渲染器签名（与真实现同形）。桩实现不接受注册（恒返回 false）。
pub type WordRenderer = fn(&[u8], u32, u32, u32, f32) -> Option<RenderedPage>;

/// 注册 Word 渲染器：未开启 `preview` 的构建里无真实后端，恒返回 `false`。
pub fn register_word_renderer(_f: WordRenderer) -> bool {
    false
}

/// 渲染指定页为 RGBA 位图。桩实现恒返回 `None`（未启用能力 → 组件画占位）。
///
/// 签名与真实现严格同形：`page` 为 0 基页序号；`box_w`/`box_h` 为目标**物理像素**尺寸
/// （组件已按 DPI 折算）；`dpi` 供后端按分辨率出图。
#[allow(clippy::too_many_arguments)]
pub fn render_page(
    _bytes: &[u8],
    _kind: PreviewKind,
    _page: u32,
    _box_w: u32,
    _box_h: u32,
    _dpi: f32,
) -> Option<RenderedPage> {
    None
}

/// 该能力是否在当前构建中启用（真实现为 `true`）。组件据此区分「未启用」与「渲染失败」文案。
pub const PREVIEW_ENABLED: bool = false;
