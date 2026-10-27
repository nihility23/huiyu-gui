//! 框架级「常驻导航层」PersistentLayer / Rail 核心状态与布局辅助。
//!
//! 背景：过去 5 个根视图各自 `Include` 一份 Activity Bar 片段，并在各自模型里重复维护
//! 5 个 `nav_bg_*` 字段 + 5 个 `nav_*` 回调（样板 25+25）。本模块提供一个**由框架独占、
//! 跨 [`navigate_to_view`](super::widget_factory::WidgetFactory::navigate_to_view) 不销毁**
//! 的常驻子视图原语：
//!
//! - 一个 `RailView` 视图（自带模型/回调/widget 注册表）固定停靠在窗口一侧的条带；
//! - 主内容视图布局自动内缩让位（[`inset_layouts`]）；
//! - 渲染与鼠标事件同时走「内容层 + 常驻层」，靠两层 widget 矩形在停靠轴上严格不相交
//!   做绝对坐标双发路由（无需坐标换算、不会双触发）。
//!
//! 停靠侧 `Left/Right/Top/Bottom` 均已接通「内容内缩 + 常驻层落位」布局；designer 当前仅用 `Left`
//! （其余方位需配套朝向的 rail `.ui`：`Top/Bottom` 横条宜用 `HLayout` 且 `width: match_parent`）。

use std::sync::RwLock;

use once_cell::sync::Lazy;

use huiyu_gui_ui::tree::locate::LayoutResult;

use super::widget_factory::ViewId;

/// 常驻层停靠方位与条带尺寸。变体内值 = 条带沿停靠轴的厚度（Left/Right 为宽、Top/Bottom 为高）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Dock {
    /// 靠左停靠，条带宽度。
    Left(f32),
    /// 靠右停靠，条带宽度。
    Right(f32),
    /// 靠顶停靠，条带高度。
    Top(f32),
    /// 靠底停靠，条带高度。
    Bottom(f32),
}

impl Dock {
    /// 条带厚度（Left/Right=宽，Top/Bottom=高）。
    pub fn strip(&self) -> f32 {
        match self {
            Dock::Left(w) | Dock::Right(w) => *w,
            Dock::Top(h) | Dock::Bottom(h) => *h,
        }
    }

    /// 内容层在 locate 时应使用的「可用区」尺寸：沿停靠轴扣除条带厚度。
    pub fn content_size(&self, win_w: f32, win_h: f32) -> (f32, f32) {
        match self {
            Dock::Left(w) | Dock::Right(w) => (win_w - w, win_h),
            Dock::Top(h) | Dock::Bottom(h) => (win_w, win_h - h),
        }
    }

    /// 内容布局平移量：Left 右移、Top 下移；Right/Bottom 内容本就贴着原点，无需平移。
    pub fn content_offset(&self) -> (f32, f32) {
        match self {
            Dock::Left(w) => (*w, 0.0),
            Dock::Top(h) => (0.0, *h),
            Dock::Right(_) | Dock::Bottom(_) => (0.0, 0.0),
        }
    }

    /// 常驻层自身矩形（条带区域），供对其布局定位。
    pub fn rail_rect(&self, win_w: f32, win_h: f32) -> (f32, f32, f32, f32) {
        match self {
            Dock::Left(w) => (0.0, 0.0, *w, win_h),
            Dock::Right(w) => (win_w - w, 0.0, *w, win_h),
            Dock::Top(h) => (0.0, 0.0, win_w, *h),
            Dock::Bottom(h) => (0.0, win_h - h, win_w, *h),
        }
    }
}

/// 常驻层运行时状态：已构建的 RailView 视图 id、ui 名与停靠方位。
#[derive(Debug, Clone)]
pub struct PersistentLayer {
    pub view_id: ViewId,
    pub ui_name: String,
    pub dock: Dock,
}

/// configure 阶段登记的「规格」（ui_name + dock），此时尚无真实窗口尺寸，`ensure` 前仅存此项。
static PERSISTENT_SPEC: Lazy<RwLock<Option<(String, Dock)>>> = Lazy::new(|| RwLock::new(None));

/// 已构建的常驻层（首次有真实窗口尺寸时由 `ensure_persistent_layer` 写入）。
static PERSISTENT: Lazy<RwLock<Option<PersistentLayer>>> = Lazy::new(|| RwLock::new(None));

/// 导航互斥选组组名：RailView 中各按钮统一挂 `active-group: "nav"`。
pub const NAV_GROUP: &str = "nav";

/// 登记常驻层规格（configure 阶段调用，仅记录不构建）。
pub fn set_spec(ui_name: &str, dock: Dock) {
    *PERSISTENT_SPEC.write().unwrap() = Some((ui_name.to_string(), dock));
}

/// 读取已登记规格。
pub fn spec() -> Option<(String, Dock)> {
    PERSISTENT_SPEC.read().unwrap().clone()
}

/// 是否已登记常驻层规格。
pub fn has_spec() -> bool {
    PERSISTENT_SPEC.read().unwrap().is_some()
}

/// 读取已构建的常驻层。
pub fn current() -> Option<PersistentLayer> {
    PERSISTENT.read().unwrap().clone()
}

/// 写入已构建的常驻层（`ensure_persistent_layer` 内部调用）。
pub fn set_built(layer: PersistentLayer) {
    *PERSISTENT.write().unwrap() = Some(layer);
}

/// 常驻层视图 id（未构建则 None）。
pub fn persistent_view_id() -> Option<ViewId> {
    PERSISTENT.read().unwrap().as_ref().map(|l| l.view_id)
}

/// 常驻层停靠方位（未构建则 None）。
pub fn persistent_dock() -> Option<Dock> {
    PERSISTENT.read().unwrap().as_ref().map(|l| l.dock)
}

/// 判定某视图 id 是否为常驻层——供导航/注销守卫：常驻层跨导航不销毁。
pub fn is_persistent(view_id: ViewId) -> bool {
    PERSISTENT.read().unwrap().as_ref().map(|l| l.view_id == view_id).unwrap_or(false)
}

/// 把内容视图的所有布局结果沿停靠轴平移让位条带（递归子节点）。
///
/// 约定：调用方先以 [`Dock::content_size`] 缩减后的可用区 `locate_with_size`，再调本函数
/// 把结果平移到条带之外。常驻层自身布局**不**经此平移，故两层矩形在停靠轴严格不相交
/// （内容 ≥ dock，常驻 < dock），事件路由用绝对坐标双发即可去冲突、无需坐标换算。
pub fn inset_layouts(layouts: &mut Vec<LayoutResult>, dock: Dock) {
    let (dx, dy) = dock.content_offset();
    if dx == 0.0 && dy == 0.0 {
        return;
    }
    for l in layouts.iter_mut() {
        translate_layout(l, dx, dy);
    }
}

fn translate_layout(l: &mut LayoutResult, dx: f32, dy: f32) {
    l.x += dx;
    l.y += dy;
    for c in l.children.iter_mut() {
        translate_layout(c, dx, dy);
    }
}

/// 把常驻层**自身**布局平移到 [`Dock::rail_rect`] 原点（`Right`/`Bottom` 停靠时原点非 `(0,0)`）。
///
/// 与 [`inset_layouts`] 互补：内容层「内缩让位」、常驻层「落位到条带」。调用方先以
/// [`Dock::rail_rect`] 的宽高 `locate_with_size` 得到从 `(0,0)` 起算的布局，再经本函数平移到
/// 条带真实位置。`Left`/`Top` 停靠 rail_rect 原点本为 `(0,0)`，早退不平移；`Right`
/// （`rx = win_w - w`）/`Bottom`（`ry = win_h - h`）才真正平移，从而与内缩后的内容矩形仍严格不相交。
pub fn place_rail_layouts(layouts: &mut Vec<LayoutResult>, dock: Dock, win_w: f32, win_h: f32) {
    let (rx, ry, _, _) = dock.rail_rect(win_w, win_h);
    if rx == 0.0 && ry == 0.0 {
        return;
    }
    for l in layouts.iter_mut() {
        translate_layout(l, rx, ry);
    }
}

/// 内容视图 ui_name → RailView 上应 active 的按钮 `active-value`（选组 "nav" 内）。
///
/// 集中置于本模块，使 `sync_persistent_active` 有单一映射源；内容视图无需感知常驻层高亮。
pub fn rail_active_key(ui_name: &str) -> Option<&'static str> {
    match ui_name {
        "ui/welcome" => Some("welcome"),
        "ui/main" => Some("edit"),
        "ui/designer" => Some("designer"),
        "ui/wizard" => Some("wizard"),
        "ui/debug" => Some("debug"),
        _ => None,
    }
}
