//! 框架级「常驻导航层」PersistentLayer / Rail 核心状态与布局辅助。
//!
//! 背景：过去 5 个根视图各自 `Include` 一份 Activity Bar 片段，并在各自模型里重复维护
//! 5 个 `nav_bg_*` 字段 + 5 个 `nav_*` 回调（样板 25+25）。本模块提供一个**由框架独占、
//! 跨 [`navigate_to_view`](super::widget_factory::WidgetFactory::navigate_to_view) 不销毁**
//! 的常驻子视图原语：
//!
//! - 一个或多个 `RailView` 视图（各自自带模型/回调/widget 注册表）固定停靠在窗口一侧的条带
//!   （多例化：`set_spec` 可登记多条，各自独立构建、跨导航均不销毁）；
//! - 主内容视图布局自动内缩让位（[`inset_layouts`]）；
//! - 渲染与鼠标事件同时走「内容层 + 常驻层」，靠两层 widget 矩形在停靠轴上严格不相交
//!   做绝对坐标双发路由（无需坐标换算、不会双触发）——此不变式仅适用于**贴边/角落**锚
//!   （[`LayerAnchor::Edge`]/[`LayerAnchor::Corner`]）； 组覆盖式（[`LayerAnchor::Overlay`]）
//!   与内容矩形**允许重叠**，改走「命中优先」独占派发（[`LayerEventStrategy`] 按实例声明分派，F2 双轨）。
//!
//! 停靠侧 `Left/Right/Top/Bottom` 均已接通「内容内缩 + 常驻层落位」布局；designer 当前仅用 `Left`
//! （其余方位需配套朝向的 rail `.ui`：`Top/Bottom` 横条宜用 `HLayout` 且 `width: match_parent`）。
//!
//! 作域口径（四层，`is_retained_for` 按序短路）：保留门控由**运行期**与**声明期**两类口径合成——
//! 0. **运行期按页显隐** `RUNTIME_VISIBILITY`（命令式覆盖，[`set_runtime_visible`]；
//!    由 `WidgetFactory::set_persistent_visible` 或 `rail-visible: {{表达式}}` 的绑定驱动写入）；
//! 1. **窗口级** `WINDOW_RETENTION`（某窗做过窗口级登记则该窗整体改用其自身策略，[`set_retained_for_window`] 等）；
//! 2. **界面级 DSL 声明** `DSL_RETENTION`（`.ui` 的 `Window` 根自写 `persistent-layer: none` / `dialog: true`）；
//! 3. **进程级** `RETENTION`（应用装配期的名单，默认 `All` = 所有窗口、所有界面都叠）。
//!    窗口维不仅是显示开关，同时是**多窗 resize 串扰的门**：rail 实例仍为进程单例（几何烘死一份），
//!    故不显示 rail 的窗口必须早退于 rail 重排循环，否则拖动它会搬走别窗的条带（详见
//!    `WINDOW_RETENTION` 头注的口径边界）。

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::RwLock;

use once_cell::sync::Lazy;

use huiyu_gui_ui::tree::locate::{LayoutResult, WindowConfig};
use huiyu_gui_ui::tree::tokenizer::Component;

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

    ///  保持停靠边不变、只换条带厚度（「拖内缘改尺寸」的落值形态）。
    pub fn with_strip(&self, strip: f32) -> Dock {
        match self {
            Dock::Left(_) => Dock::Left(strip),
            Dock::Right(_) => Dock::Right(strip),
            Dock::Top(_) => Dock::Top(strip),
            Dock::Bottom(_) => Dock::Bottom(strip),
        }
    }

    /// 停靠侧（供按边归类条带厚度与 C3 换边判定）。
    pub fn side(&self) -> DockSide {
        match self {
            Dock::Left(_) => DockSide::Left,
            Dock::Right(_) => DockSide::Right,
            Dock::Top(_) => DockSide::Top,
            Dock::Bottom(_) => DockSide::Bottom,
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

/// 角落方位（供 [`LayerAnchor::Corner`] 占用型角落停靠）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// 常驻层停靠锚：既可是**四边通长条带**（[`LayerAnchor::Edge`]，内缩整个内容区一边），
/// 也可是**占用型角落块**（[`LayerAnchor::Corner`]，占据某角 `w × h` 矩形、内容沿其所触两边让位），
/// 还可是**覆盖式自由矩形**（[`LayerAnchor::Overlay`]，悬浮于内容之上、内容不让位，事件走命中优先）。
///
/// `Dock` 四边枚举保持不变、零改动地包进 `Edge`，`Corner` 为新增形态，避免把 `Dock`
/// 撑成巨石枚举。**内部自由矩形**（不在边/角、悬浮于内容之中）无法用「单一矩形内容区」表达，
///  组以 `Overlay` 形态落地：不再要求与内容不相交，事件去冲突改由命中优先独占派发保证。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LayerAnchor {
    /// 四边通长条带（沿用 [`Dock`] 语义：沿单一停靠轴扣一条带）。
    Edge(Dock),
    /// 占用型角落：贴 `corner` 放置 `w × h` 矩形，内容在其所触的两边各让位（过预留以保单一矩形不相交）。
    Corner { corner: Corner, w: f32, h: f32 },
    /// 覆盖式自由矩形（组）：贴 `(x, y)` 放置 `w × h`、悬浮于内容之上，**内容不让位**；
    /// `w`/`h` 传 `f32::INFINITY` 表示沿该轴拉伸到窗口边（如全宽顶条 = `Overlay{x:0., y:0., w:f32::INFINITY, h:32., ..}`）。
    /// 事件去冲突不走「矩形不相交」前提，而由 [`LayerPass`] 决定命中优先拦截或装饰穿透。
    Overlay { x: f32, y: f32, w: f32, h: f32, pass: LayerPass },
}

///  覆盖层命中粒度：覆盖层是否吃鼠标（与 §2.3 Mask/scrim 的拦截-穿透语义对齐）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerPass {
    /// 拦截：矩形范围内的按下/悬停/滚轮归本层（命中优先独占派发），被覆盖内容不收到事件。
    Blocking,
    /// 仅装饰穿透：本层不吃任何鼠标事件（事件落到被覆盖内容），只参与 overlay 绘制序叠加。
    Passthrough,
}

///  常驻层事件策略（双轨）：每个实例按其锚声明形态决定去冲突路由。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerEventStrategy {
    /// 不相交双发（[`LayerAnchor::Edge`]/[`LayerAnchor::Corner`]）：与内容矩形严格不相交，
    /// 绝对坐标向两层同时派发、仅命中层产事件（既有链路，零回归）。
    DualFire,
    /// 覆盖命中优先（[`LayerAnchor::Overlay`] + [`LayerPass::Blocking`]）：命中点落在本层矩形时
    /// **只**派发本层，内容层与其它层一律跳过（矩形可与内容重叠，不依赖不相交前提）。
    Exclusive,
    /// 装饰穿透（[`LayerAnchor::Overlay`] + [`LayerPass::Passthrough`]）：本层不吃鼠标，不参与事件派发。
    Ignored,
}

impl LayerAnchor {
    /// 由停靠方位构造四边条带锚。
    pub fn edge(dock: Dock) -> Self {
        LayerAnchor::Edge(dock)
    }

    /// 取四边条带形态的 `Dock`（角落块 / 覆盖块返回 None）。
    pub fn as_dock(&self) -> Option<Dock> {
        match self {
            LayerAnchor::Edge(d) => Some(*d),
            LayerAnchor::Corner { .. } | LayerAnchor::Overlay { .. } => None,
        }
    }

    /// 是否四边条带锚。
    pub fn is_edge(&self) -> bool {
        matches!(self, LayerAnchor::Edge(_))
    }

    /// 是否覆盖式锚（组：与内容矩形允许重叠、内容不让位）。
    pub fn is_overlay(&self) -> bool {
        matches!(self, LayerAnchor::Overlay { .. })
    }

    /// 覆盖式锚的便捷构造（默认**拦截**鼠标；需装饰穿透用 [`LayerAnchor::overlay_pass`]）。
    pub fn overlay(x: f32, y: f32, w: f32, h: f32) -> Self {
        LayerAnchor::overlay_pass(x, y, w, h, LayerPass::Blocking)
    }

    /// 覆盖式锚 + 指定命中粒度的便捷构造。
    pub fn overlay_pass(x: f32, y: f32, w: f32, h: f32, pass: LayerPass) -> Self {
        LayerAnchor::Overlay { x, y, w, h, pass }
    }

    ///  该锚沿「停靠轴」的厚度：四边条带 = 条带厚度；角落块按询问轴取其所触的宽或高；
    /// 覆盖块同理取其该轴尺寸（供把手「拖标题换边」把覆盖层改泊为边带时保住视觉宽度），
    /// 拉伸声明（`INFINITY`）无具体厚度、回退 [`MIN_STRIP`]，由 [`apply_layer_drag`] 按窗口尺寸夹住。
    pub fn strip_on(&self, horizontal: bool) -> f32 {
        match self {
            LayerAnchor::Edge(dock) => dock.strip(),
            LayerAnchor::Corner { w, h, .. } => {
                if horizontal {
                    *w
                } else {
                    *h
                }
            }
            LayerAnchor::Overlay { w, h, .. } => {
                let v = if horizontal { *w } else { *h };
                if v.is_finite() {
                    v
                } else {
                    MIN_STRIP
                }
            }
        }
    }
}

///  常驻层把手语义：拖起 rail 上的把手后，框架对本次拖放要做什么。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerHandleMode {
    /// 换停靠位（Qt Creator「拖标题换边」）：按释放点到窗口四边的最近距离重定锚。
    Move,
    /// 改条带厚度（「拖内缘改尺寸」）：按释放点在停靠轴上的坐标重设 strip，停靠边不变。
    Resize,
}

///  把手拖放收尾时由注册表排出的请求：`(层 ui_name, 语义, 释放点窗口坐标)`。
///
/// 注册表只**识别**把手并**排出**请求，不改全局表、不触发重排：窗口逻辑尺寸的权威源在 app/视图侧，
/// 且改锚后必须走与 resize 同源的整树重排（涉及 `VIEW_REGISTRY` 与异步回调），故落地归 app
/// （调 [`apply_layer_drag`] + [`super::widget_factory::WidgetFactory::relayout_persistent_layers`]）。
#[derive(Clone, Debug, PartialEq)]
pub struct LayerDragRequest {
    pub ui_name: String,
    pub mode: LayerHandleMode,
    pub x: f32,
    pub y: f32,
}

/// 常驻层运行时状态：已构建的 RailView 视图 id、ui 名与停靠锚。
#[derive(Debug, Clone)]
pub struct PersistentLayer {
    /// 所属窗口；0 仅供无窗口装配与兼容测试。
    pub window: u64,
    pub win_w: f32,
    pub win_h: f32,
    pub view_id: ViewId,
    pub ui_name: String,
    pub anchor: LayerAnchor,
}

/// configure 阶段登记的「规格」列表（每项 ui_name + 停靠锚），此时尚无真实窗口尺寸，`ensure` 前仅存此项。
///
///  多例化：由单槽 `Option` 改为 `Vec`，支持一次登记多条常驻层（如 `Left(48)` + `Top(32)`）。
/// 元素由 `Dock` 升级为 [`LayerAnchor`]，四边条带（Edge）与占用型角落（Corner）统一登记。
/// 登记顺序即构建顺序；[`set_spec`]/[`set_anchor`] 对同名 `ui_name` 去重（仅更新其锚），避免重复构建。
static PERSISTENT_SPEC: Lazy<RwLock<Vec<(String, LayerAnchor)>>> = Lazy::new(|| RwLock::new(Vec::new()));

/// 已构建的常驻层列表（首次有真实窗口尺寸时由 `ensure_persistent_layer` 逐条写入）。
static PERSISTENT: Lazy<RwLock<Vec<PersistentLayer>>> = Lazy::new(|| RwLock::new(Vec::new()));

/// 导航互斥选组组名：RailView 中各按钮统一挂 `active-group: "nav"`。
pub const NAV_GROUP: &str = "nav";

/// 登记四边条带常驻层规格（configure 阶段调用，仅记录不构建）。内部包成 [`LayerAnchor::Edge`]。
///
/// 多例化：可多次调用登记多条常驻层；同名 `ui_name` 去重（仅更新其锚），不会重复堆叠。
pub fn set_spec(ui_name: &str, dock: Dock) {
    set_anchor(ui_name, LayerAnchor::Edge(dock));
}

/// 登记任意停靠锚（四边条带或角落块）的常驻层规格。同名 `ui_name` 去重。
pub fn set_anchor(ui_name: &str, anchor: LayerAnchor) {
    let mut v = PERSISTENT_SPEC.write().unwrap();
    if let Some(pos) = v.iter().position(|(n, _)| n == ui_name) {
        v[pos] = (ui_name.to_string(), anchor);
    } else {
        v.push((ui_name.to_string(), anchor));
    }
}

/// 读取全部已登记规格（按登记顺序）。
pub fn specs() -> Vec<(String, LayerAnchor)> {
    PERSISTENT_SPEC.read().unwrap().clone()
}

/// 读取首个已登记规格（单例语义兼容点）。
pub fn spec() -> Option<(String, LayerAnchor)> {
    PERSISTENT_SPEC.read().unwrap().first().cloned()
}

/// 是否已登记常驻层规格。
pub fn has_spec() -> bool {
    !PERSISTENT_SPEC.read().unwrap().is_empty()
}

/// 读取全部已构建的常驻层（按构建顺序）。
pub fn currents() -> Vec<PersistentLayer> {
    built_for(None)
}

/// 按窗取实例；None 用于全量热重载、无头诊断。
pub fn built_for(window: Option<u64>) -> Vec<PersistentLayer> {
    PERSISTENT.read().unwrap().iter().filter(|l| window.is_none_or(|w| l.window == w)).cloned().collect()
}

pub fn window_of(view_id: ViewId) -> Option<u64> {
    PERSISTENT.read().unwrap().iter().find(|l| l.view_id == view_id).map(|l| l.window).filter(|w| *w != 0)
}

pub fn anchors_for(window: Option<u64>) -> Vec<LayerAnchor> {
    let layers = built_for(window);
    if layers.is_empty() { specs().into_iter().map(|(_, a)| a).collect() }
    else { layers.into_iter().map(|l| l.anchor).collect() }
}

pub fn update_window_size(window: u64, win_w: f32, win_h: f32) {
    for layer in PERSISTENT.write().unwrap().iter_mut().filter(|l| l.window == window) {
        layer.win_w = win_w;
        layer.win_h = win_h;
    }
}

/// 必须先摘表，再注销 view，避免 is_persistent 守卫跳过销毁。
pub fn take_built_ids_for(window: u64) -> Vec<ViewId> {
    let mut layers = PERSISTENT.write().unwrap();
    let ids = layers.iter().filter(|l| l.window == window).map(|l| l.view_id).collect();
    layers.retain(|l| l.window != window);
    ids
}

pub fn event_recipient_ids_for(window: Option<u64>) -> Vec<ViewId> {
    built_for(window).into_iter().filter(|l| strategy_of(&l.anchor) != LayerEventStrategy::Ignored).map(|l| l.view_id).collect()
}

pub fn blocking_overlay_hit_for(window: Option<u64>, x: f32, y: f32) -> Option<ViewId> {
    built_for(window).iter().rev().find_map(|l| {
        if strategy_of(&l.anchor) != LayerEventStrategy::Exclusive { return None; }
        let (rx, ry, rw, rh) = resolved_rect(&l.anchor, &[], l.win_w, l.win_h);
        (x >= rx && x <= rx + rw && y >= ry && y <= ry + rh).then_some(l.view_id)
    })
}

/// 运行期拖动只更新当前窗实例；装配规格仍是新窗口的默认值。
pub fn re_anchor_for(window: Option<u64>, ui_name: &str, anchor: LayerAnchor) -> bool {
    let Some(window) = window else { return re_anchor(ui_name, anchor); };
    let mut layers = PERSISTENT.write().unwrap();
    let Some(layer) = layers.iter_mut().find(|l| l.window == window && l.ui_name == ui_name) else { return false; };
    layer.anchor = anchor;
    true
}

/// 读取首个已构建的常驻层（单例语义兼容点）。
pub fn current() -> Option<PersistentLayer> {
    PERSISTENT.read().unwrap().first().cloned()
}

/// 追加一条已构建的常驻层（`ensure_persistent_layer` 内部逐条调用）。
pub fn set_built(layer: PersistentLayer) {
    PERSISTENT.write().unwrap().push(layer);
}

/// 全部已构建常驻层的视图 id（未构建则为空 Vec）。
pub fn persistent_view_ids() -> Vec<ViewId> {
    PERSISTENT.read().unwrap().iter().map(|l| l.view_id).collect()
}

/// 首个已构建常驻层的视图 id（未构建则 None）。单例派发兼容点，多例场景请用 [`persistent_view_ids`]。
pub fn persistent_view_id() -> Option<ViewId> {
    PERSISTENT.read().unwrap().first().map(|l| l.view_id)
}

/// 全部已构建常驻层的停靠锚（按构建顺序）。
pub fn persistent_anchors() -> Vec<LayerAnchor> {
    PERSISTENT.read().unwrap().iter().map(|l| l.anchor).collect()
}

/// 全部已构建常驻层的停靠方位（仅四边条带，角落块跳过——单例语义兼容点）。
pub fn persistent_docks() -> Vec<Dock> {
    PERSISTENT
        .read()
        .unwrap()
        .iter()
        .filter_map(|l| l.anchor.as_dock())
        .collect()
}

/// 首个已构建常驻层的停靠方位（未构建或首条为角落块则 None）。
pub fn persistent_dock() -> Option<Dock> {
    PERSISTENT.read().unwrap().first().and_then(|l| l.anchor.as_dock())
}

/// 判定某视图 id 是否为常驻层——供导航/注销守卫：常驻层跨导航不销毁。
pub fn is_persistent(view_id: ViewId) -> bool {
    PERSISTENT.read().unwrap().iter().any(|l| l.view_id == view_id)
}

/// 清空全部已登记规格（热重载/重装配前的重置）。
pub fn clear_specs() {
    PERSISTENT_SPEC.write().unwrap().clear();
}

/// 取出并清空全部已构建常驻层的视图 id（供 `clear_persistent_layers` 注销实例、重置多例状态）。
///
/// 先摘空实例表再注销，可使随后的 `is_persistent` 判定为假、放行 `unregister_view` 真正销毁这些
/// rail 视图（否则会被「常驻层跨导航不销毁」守卫静默跳过）。
pub fn take_built_ids() -> Vec<ViewId> {
    let mut v = PERSISTENT.write().unwrap();
    let ids: Vec<ViewId> = v.iter().map(|l| l.view_id).collect();
    v.clear();
    ids
}

// =====================  运行期可变的停靠规格 =====================

/// 条带厚度的最小值（逻辑像素）：拖内缘改尺寸时作为下限，避免把手拖出窗口后条带归零、
/// rail 内容（按钮/图标）被挤到不可见也无法再拖回来。
pub const MIN_STRIP: f32 = 24.0;

/// 某常驻层**当前**的停靠锚：已构建实例优先，未构建时回退 configure 期登记的规格。
pub fn anchor_of(ui_name: &str) -> Option<LayerAnchor> {
    // 显式限定守卫作用域：`if let`  scrutinee 的临时量活到整个块结束，
    // 若不在语句末释放读锁，块内/后续再取同一张表的写锁就会自死锁。
    let built = {
        let v = PERSISTENT.read().unwrap();
        v.iter().find(|l| l.ui_name == ui_name).map(|l| l.anchor)
    };
    if built.is_some() {
        return built;
    }
    let specs = PERSISTENT_SPEC.read().unwrap();
    specs.iter().find(|(n, _)| n == ui_name).map(|(_, a)| *a)
}

/// 重新停靠某常驻层（C3「拖标题换边」）：**同步改规格与已构建实例**，返回是否命中该层。
///
/// 两张表都必须改：`PERSISTENT` 供 resize/重排读当前锚，`PERSISTENT_SPEC` 是
/// [`ensure_persistent_layer`](super::widget_factory::WidgetFactory::ensure_persistent_layer)
/// 的幂等判准（`built` 按 `ui_name` 判重）——只改实例表会让热重载/重装配回到旧锚。
pub fn re_anchor(ui_name: &str, anchor: LayerAnchor) -> bool {
    let mut hit = false;
    {
        let mut specs = PERSISTENT_SPEC.write().unwrap();
        if let Some(pos) = specs.iter().position(|(n, _)| n == ui_name) {
            specs[pos].1 = anchor;
            hit = true;
        }
    }
    {
        let mut layers = PERSISTENT.write().unwrap();
        for layer in layers.iter_mut().filter(|l| l.ui_name == ui_name) {
            layer.anchor = anchor;
            hit = true;
        }
    }
    hit
}

/// 改某常驻层的**条带厚度**（C3「拖内缘改尺寸」）：保留停靠边、只换沿停靠轴的厚度。
///
/// 仅四边条带（[`LayerAnchor::Edge`]）有「整边通长条带」的厚度语义；角落块宽高由 DSL 显式声明
/// （内容沿两边让位），拖动改它会破坏单一矩形内容区假设，故返回 `false` 不介入。
pub fn set_strip(ui_name: &str, strip: f32) -> bool {
    let mut changed = false;
    {
        let mut specs = PERSISTENT_SPEC.write().unwrap();
        if let Some(pos) = specs.iter().position(|(n, _)| n == ui_name)
            && let LayerAnchor::Edge(dock) = specs[pos].1 {
                specs[pos].1 = LayerAnchor::Edge(dock.with_strip(strip));
                changed = true;
            }
    }
    {
        let mut layers = PERSISTENT.write().unwrap();
        for layer in layers.iter_mut().filter(|l| l.ui_name == ui_name) {
            if let LayerAnchor::Edge(dock) = layer.anchor {
                layer.anchor = LayerAnchor::Edge(dock.with_strip(strip));
                changed = true;
            }
        }
    }
    changed
}

/// 把内容视图的所有布局结果沿停靠轴平移让位条带（递归子节点）。
///
/// 约定：调用方先以 [`Dock::content_size`] 缩减后的可用区 `locate_with_size`，再调本函数
/// 把结果平移到条带之外。常驻层自身布局**不**经此平移，故两层矩形在停靠轴严格不相交
/// （内容 ≥ dock，常驻 < dock），事件路由用绝对坐标双发即可去冲突、无需坐标换算。
///
/// **单轴兼容点**：仅一条停靠带时等价于 [`inset_layouts_multi`] 传该带的 `content_offset`。
pub fn inset_layouts(layouts: &mut [LayoutResult], dock: Dock) {
    let (dx, dy) = dock.content_offset();
    inset_layouts_multi(layouts, (dx, dy));
}

/// 多停靠带合成内容平移：把内容布局按合成偏移 `(dx, dy)` 整体平移让位各条带（递归子节点）。
///
/// `dx = ΣLeft 宽`、`dy = ΣTop 高`（`Right`/`Bottom` 不改变原点，只缩减可用区宽高，
/// 由 [`content_area`] 在 `locate` 阶段扣除）。与 [`content_area`] 配套：先按合成可用区定位、再平移。
pub fn inset_layouts_multi(layouts: &mut [LayoutResult], offset: (f32, f32)) {
    let (dx, dy) = offset;
    if dx == 0.0 && dy == 0.0 {
        return;
    }
    for l in layouts.iter_mut() {
        translate_layout(l, dx, dy);
    }
}

/// 由多个停靠锚合成**内容可用区**与**平移量**，返回 `(dx, dy, avail_w, avail_h)`。
///
///  内缩核心：四边条带（Edge）对所触边**累加**（`ΣLeft`/`ΣRight`/`ΣTop`/`ΣBottom`）；
/// 占用型角落（Corner）对所触两边**取最大**后再叠加。内容原点 = `(left+角落左, top+角落上)`，
/// 可用宽高 = 窗口扣除四边合成内缩后的矩形。调用方先按 `(avail_w, avail_h)` `locate_with_size`、
/// 再以 `(dx, dy)` 经 [`inset_layouts_multi`] 平移。
///
/// 角落采「过预留」策略：受限于「内容 = 单一矩形」模型，无法只挖掉一角而保留其余 L 形区域，
/// 故角落块会连带把它所触的整条边带一并让出——保证与所有锚严格不相交（事件不双触发），
/// 代价是内容比理论最小值略小。真正的「贴合一角、其余内容照旧」需 overlay/L 形内容（C 组）。
/// 仅四边条带时角落贡献恒 0，结果与旧「Σ 四边」公式完全一致（零回归）。
pub fn content_area(anchors: &[LayerAnchor], win_w: f32, win_h: f32) -> (f32, f32, f32, f32) {
    let (mut l, mut r, mut t, mut b) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let (mut cl, mut cr, mut ct, mut cb) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for a in anchors {
        match a {
            LayerAnchor::Edge(dock) => match dock {
                Dock::Left(w) => l += *w,
                Dock::Right(w) => r += *w,
                Dock::Top(h) => t += *h,
                Dock::Bottom(h) => b += *h,
            },
            LayerAnchor::Corner { corner, w, h } => match corner {
                Corner::TopLeft => { cl = cl.max(*w); ct = ct.max(*h); }
                Corner::TopRight => { cr = cr.max(*w); ct = ct.max(*h); }
                Corner::BottomLeft => { cl = cl.max(*w); cb = cb.max(*h); }
                Corner::BottomRight => { cr = cr.max(*w); cb = cb.max(*h); }
            },
            // 覆盖式：悬浮于内容之上、内容**不让位**（贡献恒 0）——事件互斥由
            // 命中优先独占派发（[`blocking_overlay_hit`]）而非矩形不相交保证，与贴边/角落锚自洽共存。
            LayerAnchor::Overlay { .. } => {}
        }
    }
    let dx = l + cl;
    let dy = t + ct;
    let aw = win_w - dx - (r + cr);
    let ah = win_h - dy - (b + cb);
    (dx, dy, aw.max(1.0), ah.max(1.0))
}

/// 计算某个停靠锚实例在**多锚并存**下的实际矩形 `(x, y, w, h)`，保证各 rail 互不相交。
///
///  四边条带：垂直带占满高、水平带宽度扣除左右垂直带并从 `ΣLeft` 起算（角落归属垂直 rail）。
///  角落块：贴其角放置，并**内移至相邻边带之内**（`x` 越过 `ΣLeft`、`y` 越过 `ΣTop`，右边同理内移），
/// 从而与所触边的四边 rail 不重叠。仅四边条带时与旧 [`resolved_rail_rect`] 逐条一致（零回归）。
pub fn resolved_rect(target: &LayerAnchor, all: &[LayerAnchor], win_w: f32, win_h: f32) -> (f32, f32, f32, f32) {
    let edge_sum = |side: DockSide| -> f32 {
        all.iter()
            .filter_map(|a| a.as_dock())
            .filter(|d| d.side() == side)
            .map(|d| d.strip())
            .sum()
    };
    let left = edge_sum(DockSide::Left);
    let right = edge_sum(DockSide::Right);
    let top = edge_sum(DockSide::Top);
    let bottom = edge_sum(DockSide::Bottom);
    match target {
        LayerAnchor::Edge(dock) => match dock {
            Dock::Left(w) => (0.0, 0.0, *w, win_h),
            Dock::Right(w) => (win_w - *w, 0.0, *w, win_h),
            Dock::Top(h) => (left, 0.0, (win_w - left - right).max(1.0), *h),
            Dock::Bottom(h) => (left, win_h - *h, (win_w - left - right).max(1.0), *h),
        },
        LayerAnchor::Corner { corner, w: cw, h: ch } => {
            let x = match corner {
                Corner::TopLeft | Corner::BottomLeft => left,
                Corner::TopRight | Corner::BottomRight => (win_w - right - *cw).max(0.0),
            };
            let y = match corner {
                Corner::TopLeft | Corner::TopRight => top,
                Corner::BottomLeft | Corner::BottomRight => (win_h - bottom - *ch).max(0.0),
            };
            (x, y, cw.max(1.0), ch.max(1.0))
        }
        // 覆盖式矩形：无需避让他锚（可与边带/角落/内容矩形重叠），仅夹到窗口内；
        // 拉伸声明（w/h 为 INFINITY）= 沿该轴铺满剩余窗口。`all` 对其无影响。
        LayerAnchor::Overlay { x, y, w, h, .. } => {
            let ax = x.max(0.0).min(win_w);
            let ay = y.max(0.0).min(win_h);
            let aw = if w.is_infinite() {
                (win_w - ax).max(1.0)
            } else {
                (*w).max(1.0).min((win_w - ax).max(1.0))
            };
            let ah = if h.is_infinite() {
                (win_h - ay).max(1.0)
            } else {
                (*h).max(1.0).min((win_h - ay).max(1.0))
            };
            (ax, ay, aw, ah)
        }
    }
}

/// 兼容别名：单条四边停靠带在**多带并存**下的实际条带矩形（内部转 [`resolved_rect`]）。
pub fn resolved_rail_rect(target: &Dock, all: &[Dock], win_w: f32, win_h: f32) -> (f32, f32, f32, f32) {
    let anchors: Vec<LayerAnchor> = all.iter().map(|d| LayerAnchor::Edge(*d)).collect();
    resolved_rect(&LayerAnchor::Edge(*target), &anchors, win_w, win_h)
}

// =====================  组 覆盖式（overlay）：双轨事件策略 =====================

/// 按锚声明形态解析事件策略（F2 双轨的分派准绳）：贴边/角落 → 不相交双发；
/// 覆盖+拦截 → 命中优先独占；覆盖+穿透 → 不吃鼠标。
pub fn strategy_of(anchor: &LayerAnchor) -> LayerEventStrategy {
    match anchor {
        LayerAnchor::Edge(_) | LayerAnchor::Corner { .. } => LayerEventStrategy::DualFire,
        LayerAnchor::Overlay { pass, .. } => match pass {
            LayerPass::Blocking => LayerEventStrategy::Exclusive,
            LayerPass::Passthrough => LayerEventStrategy::Ignored,
        },
    }
}

/// 命中检测（F1 命中优先）：点 `(x, y)` 落在哪条**拦截型覆盖层**的当前矩形内。
///
/// 从后往前遍历（后构建的叠绘在上层，与 `WidgetRegistry::overlay_hit_test`
/// 「后注册在上层」同向），命中即返回该层 view_id——调用方据此**独占**派发，内容层与其它层
/// 一律跳过；穿透型覆盖层不参与命中（装饰只叠加、鼠标归内容，F3）。矩形按 [`resolved_rect`]
/// 现算（与叠绘几何同源），无需额外缓存落位矩形。
pub fn blocking_overlay_hit(x: f32, y: f32, win_w: f32, win_h: f32) -> Option<ViewId> {
    let layers = PERSISTENT.read().unwrap();
    for l in layers.iter().rev() {
        if let LayerAnchor::Overlay { pass: LayerPass::Blocking, .. } = l.anchor {
            let (rx, ry, rw, rh) = resolved_rect(&l.anchor, &[], win_w, win_h);
            if x >= rx && x <= rx + rw && y >= ry && y <= ry + rh {
                return Some(l.view_id);
            }
        }
    }
    None
}

/// 双发轮询的收件层集合（F2/F3）：全部已构建常驻层中剔除**装饰穿透型**覆盖层——
/// 拦截型覆盖层未命中时与其它层同样接受绝对坐标双发（点在其矩形外必不命中，无害）；
/// 穿透型则永不接收事件。贴边/角落锚全部保留（零回归）。
pub fn event_recipient_ids() -> Vec<ViewId> {
    PERSISTENT
        .read()
        .unwrap()
        .iter()
        .filter(|l| strategy_of(&l.anchor) != LayerEventStrategy::Ignored)
        .map(|l| l.view_id)
        .collect()
}

/// 停靠侧（用于按边归类条带厚度、 换边判定）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DockSide {
    Left,
    Right,
    Top,
    Bottom,
}

impl DockSide {
    /// 是否为**垂直停靠带**（Left/Right：停靠轴为 x，条带厚度即宽）。
    pub fn is_horizontal(self) -> bool {
        matches!(self, DockSide::Left | DockSide::Right)
    }

    /// 以本侧为停靠边、`strip` 为厚度构造停靠方位。
    pub fn with_strip(self, strip: f32) -> Dock {
        match self {
            DockSide::Left => Dock::Left(strip),
            DockSide::Right => Dock::Right(strip),
            DockSide::Top => Dock::Top(strip),
            DockSide::Bottom => Dock::Bottom(strip),
        }
    }
}


/// 释放点归属的窗口边（C3「拖标题换边」判据）：取点到四边距离**最小**者。
///
/// 并列时按 [`DockSide`] 声明序（Left→Right→Top→Bottom）取胜，结果稳定可测。
pub fn side_at(point: (f32, f32), win_w: f32, win_h: f32) -> DockSide {
    let (x, y) = point;
    let dist = |side: DockSide| -> f32 {
        match side {
            DockSide::Left => x.max(0.0),
            DockSide::Right => (win_w - x).max(0.0),
            DockSide::Top => y.max(0.0),
            DockSide::Bottom => (win_h - y).max(0.0),
        }
    };
    let mut best = DockSide::Left;
    let mut best_d = dist(best);
    for side in [DockSide::Right, DockSide::Top, DockSide::Bottom] {
        let d = dist(side);
        if d < best_d {
            best = side;
            best_d = d;
        }
    }
    best
}

/// 释放点 → 新停靠锚（四边条带）：按 [`side_at`] 定边，厚度沿用 `strip`。
pub fn dock_at(point: (f32, f32), win_w: f32, win_h: f32, strip: f32) -> LayerAnchor {
    LayerAnchor::Edge(side_at(point, win_w, win_h).with_strip(strip))
}

/// 现停靠锚 + 释放点 → 新条带厚度（沿停靠轴量到其所触窗口边的距离）。
///
/// 结果已夹到 `[MIN_STRIP, 停靠轴可用上限]`：上限取「窗口尺寸 − MIN_STRIP」，保证 rail 不会吃掉
/// 整个内容区（内容至少余 MIN_STRIP，与 [`content_area`] 的 `max(1.0)` 兵分两道防线）。
/// 角落块无条带语义 → `None`。
pub fn strip_at(anchor: &LayerAnchor, point: (f32, f32), win_w: f32, win_h: f32) -> Option<f32> {
    let dock = anchor.as_dock()?;
    let raw = match dock {
        Dock::Left(_) => point.0,
        Dock::Right(_) => win_w - point.0,
        Dock::Top(_) => point.1,
        Dock::Bottom(_) => win_h - point.1,
    };
    let axis = if dock.side().is_horizontal() { win_w } else { win_h };
    let cap = (axis - MIN_STRIP).max(MIN_STRIP);
    Some(raw.max(MIN_STRIP).min(cap))
}

/// 把手拖放落地的**唯一入口**：按语义改两张表，返回是否发生变化（变化后调用方需重排）。
///
/// Move：释放点定边、厚度沿用现值（角落块换边时取其同轴尺寸）；未换边 → 不算变化。
/// Resize：释放点定新厚度；与现值差小于 0.5px → 不算变化（避免无谓整树重建）。
pub fn apply_layer_drag(req: &LayerDragRequest, win_w: f32, win_h: f32) -> bool {
    apply_layer_drag_for(None, req, win_w, win_h)
}

pub fn apply_layer_drag_for(window: Option<u64>, req: &LayerDragRequest, win_w: f32, win_h: f32) -> bool {
    let current = window.and_then(|w| built_for(Some(w)).into_iter().find(|l| l.ui_name == req.ui_name).map(|l| l.anchor)).or_else(|| anchor_of(&req.ui_name));
    let Some(current) = current else {
        return false;
    };
    match req.mode {
        LayerHandleMode::Move => {
            let side = side_at((req.x, req.y), win_w, win_h);
            let horizontal = side.is_horizontal();
            // 覆盖层改泊为边带时 strip_on 给出其该轴尺寸（可能远大于合理条带）：按停靠轴窗口
            // 尺寸夹到 [MIN_STRIP, 轴长−MIN_STRIP]，既有边带/角落锚的厚度本就在区间内、不受影响。
            let axis = if horizontal { win_w } else { win_h };
            let strip = current
                .strip_on(horizontal)
                .clamp(MIN_STRIP, (axis - MIN_STRIP).max(MIN_STRIP));
            let target = LayerAnchor::Edge(side.with_strip(strip));
            if target == current {
                return false;
            }
            re_anchor_for(window, &req.ui_name, target)
        }
        LayerHandleMode::Resize => {
            let Some(strip) = strip_at(&current, (req.x, req.y), win_w, win_h) else {
                return false;
            };
            let now = current.as_dock().map(|d| d.strip()).unwrap_or(0.0);
            if (strip - now).abs() < 0.5 {
                return false;
            }
            re_anchor_for(window, &req.ui_name, LayerAnchor::Edge(current.as_dock().unwrap().with_strip(strip)))
        }
    }
}

fn translate_layout(l: &mut LayoutResult, dx: f32, dy: f32) {
    l.x += dx;
    l.y += dy;
    for c in &mut l.children {
        translate_layout(c, dx, dy);
    }
}

/// 把常驻层**自身**布局平移到 [`Dock::rail_rect`] 原点（`Right`/`Bottom` 停靠时原点非 `(0,0)`）。
///
/// 与 [`inset_layouts`] 互补：内容层「内缩让位」、常驻层「落位到条带」。调用方先以
/// [`Dock::rail_rect`] 的宽高 `locate_with_size` 得到从 `(0,0)` 起算的布局，再经本函数平移到
/// 条带真实位置。`Left`/`Top` 停靠 rail_rect 原点本为 `(0,0)`，早退不平移；`Right`
/// （`rx = win_w - w`）/`Bottom`（`ry = win_h - h`）才真正平移，从而与内缩后的内容矩形仍严格不相交。
pub fn place_rail_layouts(layouts: &mut [LayoutResult], dock: Dock, win_w: f32, win_h: f32) {
    let (rx, ry, _, _) = dock.rail_rect(win_w, win_h);
    place_rail_layouts_at(layouts, rx, ry);
}

/// 把常驻层**自身**布局平移到显式条带原点 `(rx, ry)`（多带并存时由 [`resolved_rail_rect`] 给出）。
///
/// 与 [`place_rail_layouts`] 同源，但原点显式传入而非从单条 `rail_rect` 推导——
/// 多边并存时水平带需从 `ΣLeft` 起算（让出角落），故调用方先按 [`resolved_rail_rect`] 的宽高
/// `locate_with_size`，再以该矩形原点经本函数落位，保证与内容矩形、与其它 rail 均严格不相交。
pub fn place_rail_layouts_at(layouts: &mut [LayoutResult], rx: f32, ry: f32) {
    if rx == 0.0 && ry == 0.0 {
        return;
    }
    for l in layouts.iter_mut() {
        translate_layout(l, rx, ry);
    }
}

/// configure 阶段登记的「内容视图 → rail 高亮项」映射表：`(内容 ui_name, active-value key)`。
///
/// 存在理由：哪些内容视图对应 rail 上哪个按钮，是**应用层业务约定**（视图命名、按钮分组
/// 随应用而异），不该硬编码进框架。故本表只存不改——由应用经
/// `global_api::register_rail_active_key` 在装配期登记，框架导航时查表点亮。
static RAIL_ACTIVE_KEYS: Lazy<RwLock<Vec<(String, &'static str)>>> = Lazy::new(|| RwLock::new(Vec::new()));

/// 登记一条「内容视图 → rail 高亮 key」映射（应用装配阶段调用）。同名 `ui_name` 去重（仅更新 key）。
pub fn register_rail_active_key(ui_name: &str, key: &'static str) {
    let mut v = RAIL_ACTIVE_KEYS.write().unwrap();
    if let Some(pos) = v.iter().position(|(n, _)| n == ui_name) {
        v[pos].1 = key;
    } else {
        v.push((ui_name.to_string(), key));
    }
}

/// 内容视图 ui_name → RailView 上应 active 的按钮 `active-value`（选组 "nav" 内）。
///
/// 查应用装配期登记的 `RAIL_ACTIVE_KEYS` 表；未登记的内容视图返回 `None`（不高亮）。
/// 集中置于本模块，使 `sync_persistent_active` 有单一映射源；内容视图无需感知常驻层高亮。
pub fn rail_active_key(ui_name: &str) -> Option<&'static str> {
    RAIL_ACTIVE_KEYS.read().unwrap().iter().find(|(n, _)| n == ui_name).map(|(_, k)| *k)
}

/// 清空「内容视图 → rail 高亮 key」映射表（热重载/重装配时随 [`clear_specs`] 一同重置）。
pub fn clear_rail_active_keys() {
    RAIL_ACTIVE_KEYS.write().unwrap().clear();
}

// ===================== 按内容界面门控常驻层保留（retain / exclude） =====================

/// 常驻层**保留策略**：按「内容界面 ui_name」决定 rail 在某界面是否显示。
///
/// 存在理由：rail 跨导航常驻、不销毁，但某些界面（如登录页、全屏向导）不希望出现常驻条带，
/// 且内容也不该为它让位。本策略即「哪些界面保留常驻层、哪些不保留」的可编程开关：
/// - [`RetentionPolicy::All`]：全部界面都显示（**默认**，与引入本特性前逐字节一致，零回归）；
/// - [`RetentionPolicy::Only`]：白名单——**只**在列出的内容界面显示；
/// - [`RetentionPolicy::Except`]：黑名单——除列出的内容界面外**都**显示。
///
/// `Only` 与 `Except` 互斥：后登记的覆盖先登记的（见 [`set_retain_only`]/[`set_retain_except`]）。
///
/// 同一形态既用于**进程级**默认策略（`RETENTION`），也用于**窗口级**覆盖策略
/// （`WINDOW_RETENTION`，见 [`is_retained_for`]）；后者按窗给出「这个窗口里哪些页面显示 rail」，
/// 未登记的窗口一律回落前者，故不加窗口登记时行为与改造前完全一致。
#[derive(Debug, PartialEq, Eq)]
pub enum RetentionPolicy {
    /// 全部界面都保留常驻层（默认）。
    All,
    /// 白名单：仅列出的内容界面 ui_name 保留常驻层。
    Only(Vec<String>),
    /// 黑名单：除列出的内容界面 ui_name 外均保留常驻层。
    Except(Vec<String>),
}

impl RetentionPolicy {
    /// 判定某内容界面 `content_ui_name` 是否保留常驻层。
    ///
    /// 纯函数、不触全局状态——供单测并行安全验证门控语义，亦为 [`is_retained_for`] 的唯一判准。
    /// `Only(空)`＝全部隐藏、`Except(空)`＝全部显示（与集合语义自洽）。
    pub fn retains(&self, content_ui_name: &str) -> bool {
        match self {
            RetentionPolicy::All => true,
            RetentionPolicy::Only(list) => list.iter().any(|n| n == content_ui_name),
            RetentionPolicy::Except(list) => !list.iter().any(|n| n == content_ui_name),
        }
    }
}

impl Clone for RetentionPolicy {
    fn clone(&self) -> Self {
        match self {
            RetentionPolicy::All => RetentionPolicy::All,
            RetentionPolicy::Only(v) => RetentionPolicy::Only(v.clone()),
            RetentionPolicy::Except(v) => RetentionPolicy::Except(v.clone()),
        }
    }
}

/// 进程级常驻层保留策略（默认 [`RetentionPolicy::All`]）：由应用装配期经
/// `global_api::{retain_persistent_on, exclude_persistent_on}` 设定，框架在渲染叠加 / 内容内缩 /
/// 事件收件三链路按内容界面 ui_name 查 [`is_retained_for`] 门控。
///
/// 这里是「**未做窗口级覆盖时**」的兜底口径；某窗口一旦在 [`WINDOW_RETENTION`] 里有登记，
/// 该窗即整体改用其自身策略、**不再看本表**（覆盖而非叠加，避免两窗策略求交后无人可读）。
static RETENTION: Lazy<RwLock<RetentionPolicy>> = Lazy::new(|| RwLock::new(RetentionPolicy::All));

/// **窗口级**保留策略覆盖表：`window_id`（winit 运行期窗口 id，见 `Window::id`）→ 该窗专属策略。
///
/// 为什么需要它（A 档 · 常驻层窗口级门控）：常驻层此前只有「按内容界面」一维，多窗并存时
/// 所有窗口共用一套门控——主窗想要 rail、独立编辑窗/弹层窗不想要，无法区分。更实际的是
/// 它同时是** resize 串扰**的门：rail 视图是进程单例、几何按「最后一次重排它的窗口尺寸」烘死，
/// 任何窗口 resize 都无条件重排全部 rail（旧 `handle_window_resize` 遍历全局 `currents()`），
/// 于是拖动无 rail 的窗口会把有 rail 窗口的条带搬位/压扁。有了「本窗是否显示 rail」这一判据，
/// 那些路径就能在门控处早退。
///
/// 口径边界（如实登记）：本表只决定**显示与否**；rail 实例仍是进程单例（一个 `ui_name` 一份
/// widget 树、一份几何），故「两个窗口都显示 rail 且尺寸不同」仍会共用一份几何、互相覆盖——
/// 那属 B 档「每窗一条 rail」，需给 [`PersistentLayer`] 加窗口维并按窗复制视图，不在本次范围。
///
/// `window_id` 由 OS/winit 分配，关窗后**可能被复用**：窗口销毁须调 [`clear_retention_for_window`]
/// 摘除条目（框架已在 `Application::destroy_window` 里代为调用），否则新窗口继承旧策略。
static WINDOW_RETENTION: Lazy<RwLock<HashMap<u64, RetentionPolicy>>> = Lazy::new(|| RwLock::new(HashMap::new()));

/// **界面级 DSL 声明**表：内容界面 `ui_name` → 本界面是否叠常驻层。
///
/// 与另两层的优先级（由 [`is_retained_for`] 按序短路）：窗口级 [`WINDOW_RETENTION`] ＞ **本表**
/// ＞ 进程级 [`RETENTION`]。本表压过进程级名单是有意的：「本页面不要顶栏」是**页面**的自述，
/// 比应用侧逐字维护一份黑名单更具体（正是本条要消灭的负担：漏一个名字＝多一个凭空长出顶栏、
/// 内容整体下移一个条带高度的对话框，且全程无告警）。
///
/// 为何按 `ui_name` 而不是 `window_id`：DSL 声明属于**页面**而非某个运行期窗口；这样四端零平台
/// 改动（建窗期不必持 window_id 回报），`navigate_to_view` 每次新建的对话框窗也自动生效。
/// 声明由 DSL 解析路径自动回报（见 [`declare_dsl_retention`]），业务不需手写。
static DSL_RETENTION: Lazy<RwLock<HashMap<String, bool>>> = Lazy::new(|| RwLock::new(HashMap::new()));

/// **界面级显隐绑定声明**：内容 `ui_name` → `rail-visible` 的表达式原文（带 `{{}}`）。
///
/// 与 [`DSL_RETENTION`] 同一回报点（[`declare_dsl_retention`]）、同一键口径（内容界面 `.ui` 名），
/// 差别在**生效时机**：静态开关在建窗期一次定死，本表里的表达式要随模型反复重求值——「有没有
/// 数据才显示常驻层」这类判据只能来自运行期。
///
/// ⚠ 本表**不参与** [`is_retained_for`] 的判定序。绑定不是第五层门控，而是**驱动**最上层
/// [`RUNTIME_VISIBILITY`] 的一个写入者（由 core `WidgetFactory::apply_rail_visible_expr` 求值后
/// 落值）。这样做的理由：① 判定序多一层 ⇒ 渲染/事件/内缩三处消费口每帧多一次表达式求值与克隆；
/// ② 「值翻转才重排」的边沿语义必须落在一个有当前值的表上，否则无从比较；③  那条
/// 「重排 + 全量重绘」的落地通路可以原样复用，不必再开第二条。
static DSL_RAIL_BINDING: Lazy<RwLock<HashMap<String, String>>> = Lazy::new(|| RwLock::new(HashMap::new()));

/// 本进程是否**出现过**任一 `rail-visible` 声明（零成本护栏）。
///
/// 存在理由：求值链的两个接线点（内容内缩重排、回调收尾）每一轮都会跑到，而全仓绝大多数应用
/// 一行 `rail-visible` 都没写——不该为此付「取 VIEW_REGISTRY 读锁 + 克隆 ui_name + 查表求值」的
/// 代价。接线点先用本原子位短路，未用本特性时逐字回到改造前成本剖面。
/// 只增不减是有意取舍：表被清空后多走一次查表不改变任何判定结果，而做成引用计数会引入
/// 「最后一个持有者释放」的顺序问题，收益为零。
static HAS_RAIL_BINDING: AtomicBool = AtomicBool::new(false);

/// 由 DSL 解析路径回报一次某界面的常驻层声明（`parse_cache::parse_layout_cached` 在**解析与命中**
/// 两条分支都调）。
///
/// 只认**顶层 `Window` 根**上的声明；同一 `.ui` 里多个 `Window` 根时以**最后一条显式声明**为准
///（未写开关的根不抹掉已写的）。一个显式声明也没有 ⇒ **摘除**旧条目，使「删掉 DSL 那一行 +
/// 热重载」能回到默认回落链（否则声明只增不减，改了 .ui 也不生效）。
///
/// 本函数**同时**回报 `rail-visible: {{表达式}}` 那张表
/// （`DSL_RAIL_BINDING`）——两类声明同认「顶层 Window 根 + 最后一条显式」的口径，且解析路径
/// 只有这一条，分两处回报必然漏一支。绑定条目被摘除时顺带回收该页各窗的运行期覆盖，
/// 理由见函数体内注释。
pub fn declare_dsl_retention(content_ui_name: &str, components: &[Component]) {
    if content_ui_name.is_empty() {
        // 无界面名（手拼的裸 DSL、测试内解析）⇒ 没有可登记的键，什么都不做
        return;
    }
    // 一趟遍历同时取两类声明：分开扫等于把 DSL 树白走两遍，还要各调一次 `from_component`。
    let configs: Vec<WindowConfig> = components
        .iter()
        .filter(|c| c.tag == "Window")
        .map(WindowConfig::from_component)
        .collect();
    let declared = configs.iter().filter_map(|c| c.persistent_layer).next_back();
    let bound = configs.iter().filter_map(|c| c.rail_visible.clone()).next_back();
    let mut table = DSL_RETENTION.write().unwrap_or_else(|p| p.into_inner());
    match declared {
        Some(retained) => {
            table.insert(content_ui_name.to_string(), retained);
        }
        None => {
            table.remove(content_ui_name);
        }
    }
    drop(table);

    // 显隐绑定声明：入表即置起 [`HAS_RAIL_BINDING`]，摘除时把该页在各窗的运行期覆盖
    // 一并收回。后一步是必需的——绑定曾写下的「收起」落在 [`RUNTIME_VISIBILITY`] 里，而静态声明
    // 从不写那张表，所以「删掉一行 + 热重载回到默认」这条既有口径只有在这里才成立；
    // 不做则删掉 `rail-visible` 后 rail 会永久停在最后一次求出的显隐态，交还不了三层策略。
    // 先释放 DSL_RAIL_BINDING 再取 RUNTIME_VISIBILITY：本模块内所有路径都按这个顺序加锁。
    let removed = {
        let mut table = DSL_RAIL_BINDING.write().unwrap_or_else(|p| p.into_inner());
        match bound {
            Some(expr) => {
                table.insert(content_ui_name.to_string(), expr);
                HAS_RAIL_BINDING.store(true, Ordering::Relaxed);
                false
            }
            None => table.remove(content_ui_name).is_some(),
        }
    };
    if removed {
        let mut visible = RUNTIME_VISIBILITY.write().unwrap_or_else(|p| p.into_inner());
        for per_view in visible.values_mut() {
            per_view.remove(content_ui_name);
        }
    }
}

/// 某界面当前的 DSL 声明（`None` = 未声明）。供诊断与单测。
pub fn dsl_retention_of(content_ui_name: &str) -> Option<bool> {
    DSL_RETENTION
        .read()
        .unwrap_or_else(|p| p.into_inner())
        .get(content_ui_name)
        .copied()
}

/// 某界面声明的**常驻层显隐表达式**（`None` = 未声明）。。
///
/// 返回带 `{{}}` 的原文，交 core 唯一的绑定求值出口
/// （`WidgetFactory::apply_rail_visible_expr``），
/// 本模块**不求值**、也不该求值：求值要持视图锁，而这里是渲染/重排每轮都会路过的门控读侧。
pub fn rail_visible_expr_of(content_ui_name: &str) -> Option<String> {
    DSL_RAIL_BINDING
        .read()
        .unwrap_or_else(|p| p.into_inner())
        .get(content_ui_name)
        .cloned()
}

/// 本进程是否出现过任一 `rail-visible` 声明（接线点的**零成本短路**判据，口径见 `HAS_RAIL_BINDING`）。
pub fn has_rail_binding() -> bool {
    HAS_RAIL_BINDING.load(Ordering::Relaxed)
}

/// **运行期按页显隐覆盖表**：`window_id` →（内容 `ui_name` → 显/隐）。。
///
/// 存在理由：下面三层（[`WINDOW_RETENTION`] / [`DSL_RETENTION`] / [`RETENTION`]）全是**登记制**的
/// 静态维度——改策略要等下一次导航 / resize / 整树重排才见效，且做不到「在当前页回调里
/// 命令式地收起 / 展开常驻层」。本表由 [`WidgetFactory::set_persistent_visible`](super::widget_factory::WidgetFactory::set_persistent_visible)
/// 写入并**当场**驱动「内缩重排 + 全量重绘」，在 [`is_retained_for`] 的短路序里排**最高优先**：
/// 运行期显式意图 ＞ 窗口级策略 ＞ 界面级 DSL 声明 ＞ 进程级名单。
///
/// 键仍是内容界面的 `ui_name` 而非视图实例 id：重新导航回同一页**保持收起态**（随窗、按页持久，
/// 符合「收起侧边导航」语义）。要交还三层策略请调 [`clear_runtime_visible`] 摘除条目。
///
/// 窗口 id 会被 OS 复用（同 [`WINDOW_RETENTION`] 的口径）：窗口销毁须 [`clear_runtime_visibility_for_window`]
/// 整窗回收，框架已在 `Application::destroy_window` 里代为调用。
/// 嵌套表（窗 → 页）保证渲染/事件每帧的该门控查询在**未命中覆盖时零 String 分配**（按 `&str` 查内层）。
static RUNTIME_VISIBILITY: Lazy<RwLock<HashMap<u64, HashMap<String, bool>>>> = Lazy::new(|| RwLock::new(HashMap::new()));

/// 清空**全部** DSL 声明（单测 / 全量重置用；下一次解析会重新回报）。
///
/// 连带清空显隐绑定表 `DSL_RAIL_BINDING`——两张表同由 [`declare_dsl_retention`] 回报，
/// 重置只清其一会让下一次解析「以为条目还在」而漏掉摘除分支（运行期覆盖的回收判据就是那次摘除）。
pub fn clear_dsl_retention() {
    DSL_RETENTION.write().unwrap_or_else(|p| p.into_inner()).clear();
    DSL_RAIL_BINDING.write().unwrap_or_else(|p| p.into_inner()).clear();
}

/// 内容界面 `content_ui_name` 是否应显示常驻层。
///
/// 四层按序短路（起，前一层命中即返回，不再往下）：
/// **运行期按页显隐 `RUNTIME_VISIBILITY` ＞ 窗口级 `WINDOW_RETENTION` ＞ 界面级 DSL 声明
/// `DSL_RETENTION` ＞ 进程级名单 `RETENTION`**。
///
/// `window` 语义（三态，判据写死以免调用点靠猜）：
/// - `Some(id)` 且该窗×该页在 `RUNTIME_VISIBILITY` 有登记 ⇒ 直接用该**显/隐**值（运行期命令式
///   意图最高优先，压过下面三层；见 [`set_runtime_visible`]）；
/// - `Some(id)` 且该窗在 `WINDOW_RETENTION` 有登记 ⇒ 用**该窗**策略（完全覆盖下面两层）；
/// - `Some(id)` 但未登记 ⇒ 往下走界面级 DSL 声明；
/// - `None` ⇒ 「不限定/未知窗口」，运行期覆盖与窗口级同样不看。
///
/// `None` 这一档是刻意保留的**降级出口**：`update_region`/Repeater 展开等站点手上只有 `view_id`、
/// 且可能正持有 `VIEW_REGISTRY` 锁，反查窗口须碰窗口表；那些场合拿不到窗口（或非桌面单窗
/// 应用）时传 `None` 即可，行为与引入本特性前逐字节一致。
pub fn is_retained_for(window: Option<u64>, content_ui_name: &str) -> bool {
    // 运行期按页显隐覆盖：「现在就收起 / 现在就展开」的
    // 命令式意图压过全部登记制策略；读锁在 if-let 语句尾即释放，不与下面的取锁嵌套。
    if let Some(w) = window
        && let Some(visible) = RUNTIME_VISIBILITY
            .read()
            .unwrap_or_else(|p| p.into_inner())
            .get(&w)
            .and_then(|m| m.get(content_ui_name))
            .copied()
        {
            return visible;
        }
    // 显式限定守卫作用域（同 [`anchor_of`] 的自死锁规避）：读锁在闭包末尾即释放，
    // 之后才允许再取 RETENTION，否则两张表若被同线程嵌套加读锁属多余风险。
    let scoped = window.and_then(|w| WINDOW_RETENTION.read().unwrap().get(&w).cloned());
    if let Some(policy) = scoped {
        return policy.retains(content_ui_name);
    }
    // 界面级 DSL 声明：`.ui` 自己说了要不要常驻层 ⇒ 压过进程级名单（口径见
    // [`DSL_RETENTION`]）；未声明时仍走名单，既有页面逐位不变（零回归）。
    if let Some(retained) = dsl_retention_of(content_ui_name) {
        return retained;
    }
    RETENTION.read().unwrap().retains(content_ui_name)
}

/// 设定**白名单**保留策略：rail 只在 `ui_names` 列出的内容界面显示（覆盖既有策略，含 [`set_retain_except`]）。
pub fn set_retain_only(ui_names: &[&str]) {
    *RETENTION.write().unwrap() = RetentionPolicy::Only(ui_names.iter().map(|s| s.to_string()).collect());
}

/// 设定**黑名单**保留策略：除 `ui_names` 列出的内容界面外均显示 rail（覆盖既有策略，含 [`set_retain_only`]）。
pub fn set_retain_except(ui_names: &[&str]) {
    *RETENTION.write().unwrap() = RetentionPolicy::Except(ui_names.iter().map(|s| s.to_string()).collect());
}

/// 清除**进程级**保留策略，回到「全部界面都显示」（[`RetentionPolicy::All`]）。
///
/// 注意：**不**动窗口级覆盖表——窗口级需逐个 [`clear_retention_for_window`] 或整表
/// [`clear_all_window_retention`]，否则「应用侧改了全局策略、某窗却因陈旧覆盖纹丝不动」。
pub fn clear_retention() {
    *RETENTION.write().unwrap() = RetentionPolicy::All;
}

/// **窗口级**白名单：`window` 这个窗口里，rail 只在 `ui_names` 列出的内容界面显示。
pub fn set_retain_only_for_window(window: u64, ui_names: &[&str]) {
    WINDOW_RETENTION
        .write()
        .unwrap()
        .insert(window, RetentionPolicy::Only(ui_names.iter().map(|s| s.to_string()).collect()));
}

/// **窗口级**黑名单：`window` 这个窗口里，除 `ui_names` 外的内容界面都显示 rail。
pub fn set_retain_except_for_window(window: u64, ui_names: &[&str]) {
    WINDOW_RETENTION
        .write()
        .unwrap()
        .insert(window, RetentionPolicy::Except(ui_names.iter().map(|s| s.to_string()).collect()));
}

/// **窗口级**总开关：`retained=false` ⇒ 本窗任何页面都不显示 rail；`true` ⇒ 全部页面都显示。
///
/// 常用形态（弹层窗 / 独立预览窗不要 rail）。要「按页面细控」用 [`set_retain_only_for_window`]/
/// [`set_retain_except_for_window`]。二者写同一张表，后设覆盖先设。
///
/// 实现即「空白名单」/ [`RetentionPolicy::All`]（空白名单＝全部隐藏，见 [`RetentionPolicy::retains`]），
/// 故与其它窗口、与进程级策略互不影响。
pub fn set_retained_for_window(window: u64, retained: bool) {
    let policy = if retained { RetentionPolicy::All } else { RetentionPolicy::Only(Vec::new()) };
    WINDOW_RETENTION.write().unwrap().insert(window, policy);
}

/// 摘除某窗的**窗口级**策略，使其回落到进程级 `RETENTION`（＝该窗行为回到改造前口径）。
pub fn clear_retention_for_window(window: u64) {
    WINDOW_RETENTION.write().unwrap().remove(&window);
}

/// 登记**运行期按页显隐**覆盖：`window` 窗里内容界面
/// `content_ui_name` 强制显示（`true`）/ 隐藏（`false`）常驻层，压过窗口级/DSL/进程级三层。
///
/// 本函数**只写表**、不重排不重绘——业务侧请一律走带动效闭环的
/// [`WidgetFactory::set_persistent_visible`](super::widget_factory::WidgetFactory::set_persistent_visible)。
pub fn set_runtime_visible(window: u64, content_ui_name: &str, visible: bool) {
    RUNTIME_VISIBILITY
        .write()
        .unwrap_or_else(|p| p.into_inner())
        .entry(window)
        .or_default()
        .insert(content_ui_name.to_string(), visible);
}

/// 摘除某窗某页的一条运行期显隐覆盖，使该组合回落三层登记制策略（同样只动表，调用方须自行触发重排）。
pub fn clear_runtime_visible(window: u64, content_ui_name: &str) {
    let mut table = RUNTIME_VISIBILITY.write().unwrap_or_else(|p| p.into_inner());
    if let Some(per_view) = table.get_mut(&window) {
        per_view.remove(content_ui_name);
        if per_view.is_empty() {
            table.remove(&window);
        }
    }
}

/// 某窗某页当前登记的运行期显隐覆盖（`None` = 未覆盖，走三层策略）。供诊断与单测。
pub fn runtime_visible_of(window: u64, content_ui_name: &str) -> Option<bool> {
    RUNTIME_VISIBILITY
        .read()
        .unwrap_or_else(|p| p.into_inner())
        .get(&window)
        .and_then(|m| m.get(content_ui_name))
        .copied()
}

/// 整窗回收该窗**全部**运行期显隐覆盖（`Application::destroy_window` 随窗调用；
/// 窗口 id 会被 OS 复用，不回收则新窗凭空继承旧窗的收起态——同 [`clear_retention_for_window`] 的理由）。
pub fn clear_runtime_visibility_for_window(window: u64) {
    RUNTIME_VISIBILITY
        .write()
        .unwrap_or_else(|p| p.into_inner())
        .remove(&window);
}

/// 摘除**全部**窗口级策略（热重载/重装配前的重置，与 [`clear_specs`] 同域）。
///
/// 同 [`clear_retention`]：只动运行期表，**不**动界面级 DSL 声明（[`clear_dsl_retention`]）——
/// 后者来自 `.ui` 本身，重置它不会让对话框窗拿回顶栏，只会把判定交回解析期回报（幂等）。
pub fn clear_all_window_retention() {
    WINDOW_RETENTION.write().unwrap().clear();
}

/// 某窗当前生效的策略（`None` = 未做窗口级登记、走进程级）。供诊断与单测。
pub fn window_retention(window: u64) -> Option<RetentionPolicy> {
    WINDOW_RETENTION.read().unwrap().get(&window).cloned()
}

/// 读取当前**进程级**保留策略快照（测试/诊断用）。
pub fn retention_snapshot() -> RetentionPolicy {
    RETENTION.read().unwrap().clone()
}

#[cfg(test)]
include!("../../core_tests/ui/persistent_layer.rs");
