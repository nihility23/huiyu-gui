//! 框架级「常驻导航层」PersistentLayer / Rail 核心状态与布局辅助。
//!
//! 背景：过去 5 个根视图各自 `Include` 一份 Activity Bar 片段，并在各自模型里重复维护
//! 5 个 `nav_bg_*` 字段 + 5 个 `nav_*` 回调（样板 25+25）。本模块提供一个**由框架独占、
//! 跨 [`navigate_to_view`](super::widget_factory::WidgetFactory::navigate_to_view) 不销毁**
//! 的常驻子视图原语：
//!
//! - 一个或多个 `RailView` 视图（各自自带模型/回调/widget 注册表）固定停靠在窗口一侧的条带
//!   （M18·D1 多例化：`set_spec` 可登记多条，各自独立构建、跨导航均不销毁）；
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

    /// M15·C3 保持停靠边不变、只换条带厚度（「拖内缘改尺寸」的落值形态）。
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
/// 也可是**占用型角落块**（[`LayerAnchor::Corner`]，占据某角 `w × h` 矩形、内容沿其所触两边让位）。
///
/// M18·E1：`Dock` 四边枚举保持不变、零改动地包进 `Edge`，`Corner` 为新增形态，避免把 `Dock`
/// 撑成巨石枚举。**内部自由矩形**（不在边/角、悬浮于内容之中）无法用「单一矩形内容区」表达，
/// 只能走覆盖式（overlay，见 C 组），故不在此列。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LayerAnchor {
    /// 四边通长条带（沿用 [`Dock`] 语义：沿单一停靠轴扣一条带）。
    Edge(Dock),
    /// 占用型角落：贴 `corner` 放置 `w × h` 矩形，内容在其所触的两边各让位（过预留以保单一矩形不相交）。
    Corner { corner: Corner, w: f32, h: f32 },
}

impl LayerAnchor {
    /// 由停靠方位构造四边条带锚。
    pub fn edge(dock: Dock) -> Self {
        LayerAnchor::Edge(dock)
    }

    /// 取四边条带形态的 `Dock`（角落块返回 None）。
    pub fn as_dock(&self) -> Option<Dock> {
        match self {
            LayerAnchor::Edge(d) => Some(*d),
            LayerAnchor::Corner { .. } => None,
        }
    }

    /// 是否四边条带锚。
    pub fn is_edge(&self) -> bool {
        matches!(self, LayerAnchor::Edge(_))
    }

    /// M15·C3 该锚沿「停靠轴」的厚度：四边条带 = 条带厚度；角落块按询问轴取其所触的宽或高。
    ///
    /// 用于换边停靠时保住视觉尺寸：左右停靠取宽、上下停靠取高，避免角落块换边后厚度跳变。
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
        }
    }
}

/// M15·C3 常驻层把手语义：拖起 rail 上的把手后，框架对本次拖放要做什么。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerHandleMode {
    /// 换停靠位（Qt Creator「拖标题换边」）：按释放点到窗口四边的最近距离重定锚。
    Move,
    /// 改条带厚度（「拖内缘改尺寸」）：按释放点在停靠轴上的坐标重设 strip，停靠边不变。
    Resize,
}

/// M15·C3 把手拖放收尾时由注册表排出的请求：`(层 ui_name, 语义, 释放点窗口坐标)`。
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
    pub view_id: ViewId,
    pub ui_name: String,
    pub anchor: LayerAnchor,
}

/// configure 阶段登记的「规格」列表（每项 ui_name + 停靠锚），此时尚无真实窗口尺寸，`ensure` 前仅存此项。
///
/// M18·D1 多例化：由单槽 `Option` 改为 `Vec`，支持一次登记多条常驻层（如 `Left(48)` + `Top(32)`）。
/// M18·E1：元素由 `Dock` 升级为 [`LayerAnchor`]，四边条带（Edge）与占用型角落（Corner）统一登记。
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
    PERSISTENT.read().unwrap().clone()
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

/// 清空全部已登记规格（热重载/重装配前的重置，M18·D1）。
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

// ===================== M15·C3 运行期可变的停靠规格 =====================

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
/// 两张表都必须改：[`PERSISTENT`] 供 resize/重排读当前锚，[`PERSISTENT_SPEC`] 是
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
        if let Some(layer) = layers.iter_mut().find(|l| l.ui_name == ui_name) {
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
        if let Some(pos) = specs.iter().position(|(n, _)| n == ui_name) {
            if let LayerAnchor::Edge(dock) = specs[pos].1 {
                specs[pos].1 = LayerAnchor::Edge(dock.with_strip(strip));
                changed = true;
            }
        }
    }
    {
        let mut layers = PERSISTENT.write().unwrap();
        if let Some(layer) = layers.iter_mut().find(|l| l.ui_name == ui_name) {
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
pub fn inset_layouts(layouts: &mut Vec<LayoutResult>, dock: Dock) {
    let (dx, dy) = dock.content_offset();
    inset_layouts_multi(layouts, (dx, dy));
}

/// 多停靠带合成内容平移：把内容布局按合成偏移 `(dx, dy)` 整体平移让位各条带（递归子节点）。
///
/// M18·D2：`dx = ΣLeft 宽`、`dy = ΣTop 高`（`Right`/`Bottom` 不改变原点，只缩减可用区宽高，
/// 由 [`content_area`] 在 `locate` 阶段扣除）。与 [`content_area`] 配套：先按合成可用区定位、再平移。
pub fn inset_layouts_multi(layouts: &mut Vec<LayoutResult>, offset: (f32, f32)) {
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
/// M18·D2/E1 内缩核心：四边条带（Edge）对所触边**累加**（`ΣLeft`/`ΣRight`/`ΣTop`/`ΣBottom`）；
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
/// M18·D2 四边条带：垂直带占满高、水平带宽度扣除左右垂直带并从 `ΣLeft` 起算（角落归属垂直 rail）。
/// M18·E1 角落块：贴其角放置，并**内移至相邻边带之内**（`x` 越过 `ΣLeft`、`y` 越过 `ΣTop`，右边同理内移），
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
    }
}

/// 兼容别名：单条四边停靠带在**多带并存**下的实际条带矩形（内部转 [`resolved_rect`]）。
pub fn resolved_rail_rect(target: &Dock, all: &[Dock], win_w: f32, win_h: f32) -> (f32, f32, f32, f32) {
    let anchors: Vec<LayerAnchor> = all.iter().map(|d| LayerAnchor::Edge(*d)).collect();
    resolved_rect(&LayerAnchor::Edge(*target), &anchors, win_w, win_h)
}

/// 停靠侧（用于按边归类条带厚度、M15·C3 换边判定）。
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
    let Some(current) = anchor_of(&req.ui_name) else {
        return false;
    };
    match req.mode {
        LayerHandleMode::Move => {
            let side = side_at((req.x, req.y), win_w, win_h);
            let strip = current.strip_on(side.is_horizontal());
            let target = LayerAnchor::Edge(side.with_strip(strip));
            if target == current {
                return false;
            }
            re_anchor(&req.ui_name, target)
        }
        LayerHandleMode::Resize => {
            let Some(strip) = strip_at(&current, (req.x, req.y), win_w, win_h) else {
                return false;
            };
            let now = current.as_dock().map(|d| d.strip()).unwrap_or(0.0);
            if (strip - now).abs() < 0.5 {
                return false;
            }
            set_strip(&req.ui_name, strip)
        }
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
    place_rail_layouts_at(layouts, rx, ry);
}

/// 把常驻层**自身**布局平移到显式条带原点 `(rx, ry)`（多带并存时由 [`resolved_rail_rect`] 给出）。
///
/// M18·D2：与 [`place_rail_layouts`] 同源，但原点显式传入而非从单条 `rail_rect` 推导——
/// 多边并存时水平带需从 `ΣLeft` 起算（让出角落），故调用方先按 [`resolved_rail_rect`] 的宽高
/// `locate_with_size`，再以该矩形原点经本函数落位，保证与内容矩形、与其它 rail 均严格不相交。
pub fn place_rail_layouts_at(layouts: &mut Vec<LayoutResult>, rx: f32, ry: f32) {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// 两个矩形 (x,y,w,h) 是否严格不相交（边界接触不算重叠）。
    fn disjoint(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> bool {
        a.0 + a.2 <= b.0 + 1e-6
            || b.0 + b.2 <= a.0 + 1e-6
            || a.1 + a.3 <= b.1 + 1e-6
            || b.1 + b.3 <= a.1 + 1e-6
    }

    /// 便捷构造：把若干 `Dock` 包成四边条带锚数组。
    fn edges(docks: &[Dock]) -> Vec<LayerAnchor> {
        docks.iter().map(|d| LayerAnchor::edge(*d)).collect()
    }

    #[test]
    fn content_area_single_left_matches_legacy() {
        // 单条 Left(48) 于 800×600：原点右移 48、宽减 48、高不变 —— 与改造前 content_size+offset 一致。
        let docks = [Dock::Left(48.0)];
        assert_eq!(content_area(&edges(&docks), 800.0, 600.0), (48.0, 0.0, 752.0, 600.0));
    }

    #[test]
    fn content_area_left_top_insets_both_axes() {
        // D2 核心：左 + 顶并存，内容在**两轴**同时内缩。
        let docks = [Dock::Left(48.0), Dock::Top(32.0)];
        assert_eq!(content_area(&edges(&docks), 800.0, 600.0), (48.0, 32.0, 752.0, 568.0));
    }

    #[test]
    fn content_area_four_edges_accumulates() {
        let docks = [Dock::Left(48.0), Dock::Right(40.0), Dock::Top(32.0), Dock::Bottom(24.0)];
        // dx=ΣLeft=48, dy=ΣTop=32, aw=800-48-40=712, ah=600-32-24=544
        assert_eq!(content_area(&edges(&docks), 800.0, 600.0), (48.0, 32.0, 712.0, 544.0));
    }

    #[test]
    fn single_rail_rect_unchanged_by_resolution() {
        // 单条停靠带时 resolved_rail_rect 应与旧 Dock::rail_rect 完全一致（零回归）。
        for (dock, win) in [
            (Dock::Left(48.0), (800.0f32, 600.0f32)),
            (Dock::Right(48.0), (800.0, 600.0)),
            (Dock::Top(32.0), (800.0, 600.0)),
            (Dock::Bottom(32.0), (800.0, 600.0)),
        ] {
            let all = [dock];
            assert_eq!(
                resolved_rail_rect(&dock, &all, win.0, win.1),
                dock.rail_rect(win.0, win.1),
                "单条 {:?} 落位漂移",
                dock
            );
        }
    }

    #[test]
    fn corner_rail_yields_to_vertical_and_content_is_disjoint() {
        // 左条带 + 顶条带并存：顶带让出左上角（x 从 ΣLeft 起、宽扣左右），
        // 于是 左 rail ⊓ 顶 rail = ∅、二者各自 ⊓ 内容 = ∅，事件双发不会双触发。
        let (w, h) = (800.0f32, 600.0f32);
        let docks = [Dock::Left(48.0), Dock::Top(32.0)];
        let left_rect = resolved_rail_rect(&docks[0], &docks, w, h);
        let top_rect = resolved_rail_rect(&docks[1], &docks, w, h);
        assert_eq!(left_rect, (0.0, 0.0, 48.0, 600.0));
        assert_eq!(top_rect, (48.0, 0.0, 752.0, 32.0));
        assert!(disjoint(left_rect, top_rect), "左/顶条带在角落重叠：{:?} vs {:?}", left_rect, top_rect);

        // 内容矩形 (dx,dy,aw,ah) 与两条 rail 均不相交。
        let (dx, dy, aw, ah) = content_area(&edges(&docks), w, h);
        let content = (dx, dy, aw, ah);
        assert!(disjoint(content, left_rect), "内容与左条带重叠");
        assert!(disjoint(content, top_rect), "内容与顶条带重叠");
    }

    #[test]
    fn content_area_corner_reserves_two_axes() {
        // E1 角落占用：左上角 100×50 使内容原点右移 100、下移 50（过预留整条所触边带）。
        let anchors = [LayerAnchor::Corner { corner: Corner::TopLeft, w: 100.0, h: 50.0 }];
        assert_eq!(content_area(&anchors, 800.0, 600.0), (100.0, 50.0, 700.0, 550.0));
    }

    #[test]
    fn corner_block_yields_to_edge_and_content_is_disjoint() {
        // E1：左条带 + 左上角块并存——角落块内移至左条带之内（x 从 ΣLeft 起），
        // 于是角落块 ⊓ 左 rail = ∅、二者各自 ⊓ 内容 = ∅。
        let (w, h) = (800.0f32, 600.0f32);
        let anchors = [
            LayerAnchor::edge(Dock::Left(48.0)),
            LayerAnchor::Corner { corner: Corner::TopLeft, w: 100.0, h: 50.0 },
        ];
        let left_rect = resolved_rect(&anchors[0], &anchors, w, h);
        let corner_rect = resolved_rect(&anchors[1], &anchors, w, h);
        assert_eq!(left_rect, (0.0, 0.0, 48.0, 600.0));
        // 角落块贴左上并内移：x=ΣLeft=48, y=ΣTop(边带)=0
        assert_eq!(corner_rect, (48.0, 0.0, 100.0, 50.0));
        assert!(disjoint(left_rect, corner_rect), "左条带与角落块重叠：{:?} vs {:?}", left_rect, corner_rect);

        let (dx, dy, aw, ah) = content_area(&anchors, w, h);
        let content = (dx, dy, aw, ah);
        assert!(disjoint(content, left_rect), "内容与左条带重叠");
        assert!(disjoint(content, corner_rect), "内容与角落块重叠");
    }

    // ===== M15·C3 拖拽改停靠位 / 改条带厚度 =====

    #[test]
    fn side_at_picks_nearest_edge() {
        let (w, h) = (800.0f32, 600.0f32);
        assert_eq!(side_at((10.0, 300.0), w, h), DockSide::Left);
        assert_eq!(side_at((790.0, 300.0), w, h), DockSide::Right);
        assert_eq!(side_at((400.0, 8.0), w, h), DockSide::Top);
        assert_eq!(side_at((400.0, 596.0), w, h), DockSide::Bottom);
        // 窗口外（拖出边界）仍归最近边，不因负距离错判
        assert_eq!(side_at((-40.0, 250.0), w, h), DockSide::Left);
        assert_eq!(side_at((900.0, 250.0), w, h), DockSide::Right);
    }

    #[test]
    fn dock_at_uses_given_strip_and_nearest_side() {
        // 与 side_at 同源，仅额外把厚度回填；验证四边各自的 Dock 形态与 strip。
        assert_eq!(dock_at((600.0, 300.0), 800.0, 600.0, 48.0), LayerAnchor::Edge(Dock::Right(48.0)));
        assert_eq!(dock_at((100.0, 560.0), 800.0, 600.0, 120.0), LayerAnchor::Edge(Dock::Bottom(120.0)));
    }

    #[test]
    fn strip_at_measures_from_docked_side_and_clamps() {
        let (w, h) = (800.0f32, 600.0f32);
        let left = LayerAnchor::edge(Dock::Left(48.0));
        // 停靠轴上从所触边量起：释放点 x=180 → 条带宽 180
        assert_eq!(strip_at(&left, (180.0, 300.0), w, h), Some(180.0));
        // 右停靠从右边量：x=650 → 宽 150
        assert_eq!(strip_at(&LayerAnchor::edge(Dock::Right(48.0)), (650.0, 300.0), w, h), Some(150.0));
        // 顶/底停靠沿 y 量
        assert_eq!(strip_at(&LayerAnchor::edge(Dock::Top(32.0)), (400.0, 200.0), w, h), Some(200.0));
        assert_eq!(strip_at(&LayerAnchor::edge(Dock::Bottom(32.0)), (400.0, 400.0), w, h), Some(200.0));
        // 夹住下限与上限（不超 MIN_STRIP、不吃掉整窗）
        assert_eq!(strip_at(&left, (2.0, 300.0), w, h), Some(MIN_STRIP));
        assert_eq!(strip_at(&left, (5000.0, 300.0), w, h), Some(w - MIN_STRIP));
        // 角落块无条带语义
        let corner = LayerAnchor::Corner { corner: Corner::TopLeft, w: 100.0, h: 50.0 };
        assert_eq!(strip_at(&corner, (200.0, 200.0), w, h), None);
    }

    #[test]
    fn re_anchor_and_set_strip_keep_both_tables_in_sync() {
        // 取专属 ui_name 避免与其它并行用例互干扰（全局表为进程级）。
        let name = "ui/c3-dock-sync";
        set_anchor(name, LayerAnchor::edge(Dock::Left(48.0)));
        assert_eq!(anchor_of(name), Some(LayerAnchor::edge(Dock::Left(48.0))));
        // 未构建时 re_anchor 仅改规格（命中→ true）
        assert!(re_anchor(name, LayerAnchor::edge(Dock::Bottom(120.0))));
        assert_eq!(anchor_of(name), Some(LayerAnchor::edge(Dock::Bottom(120.0))));
        assert!(specs().iter().any(|(n, a)| n == name && *a == LayerAnchor::edge(Dock::Bottom(120.0))));
        // 构建后两张表都要跟着改
        set_built(PersistentLayer { view_id: 900_001, ui_name: name.to_string(), anchor: LayerAnchor::edge(Dock::Bottom(120.0)) });
        assert!(set_strip(name, 200.0));
        assert_eq!(anchor_of(name), Some(LayerAnchor::edge(Dock::Bottom(200.0))));
        assert!(
            currents().iter().any(|l| l.ui_name == name && l.anchor == LayerAnchor::edge(Dock::Bottom(200.0))),
            "已构建实例的锚未同步"
        );
        // 未登记的层：两个入口均返回 false（不静默新建）
        assert!(!re_anchor("ui/c3-not-registered", LayerAnchor::edge(Dock::Left(48.0))));
        assert!(!set_strip("ui/c3-not-registered", 64.0));
    }

    #[test]
    fn apply_layer_drag_moves_and_resizes_then_reports_change() {
        let (w, h) = (800.0f32, 600.0f32);
        let name = "ui/c3-apply";
        set_anchor(name, LayerAnchor::edge(Dock::Left(48.0)));

        // Move：拖到窗口右侧 → 改靠右停靠，厚度沿用 48
        let move_req = LayerDragRequest { ui_name: name.to_string(), mode: LayerHandleMode::Move, x: 760.0, y: 300.0 };
        assert!(apply_layer_drag(&move_req, w, h));
        assert_eq!(anchor_of(name), Some(LayerAnchor::edge(Dock::Right(48.0))));
        // 同一侧再拖 → 未换边，不算变化（避免无谓整树重建）
        assert!(!apply_layer_drag(&move_req, w, h));

        // Resize：停靠轴上 x=700 → 右停靠条带宽 100
        let resize_req = LayerDragRequest { ui_name: name.to_string(), mode: LayerHandleMode::Resize, x: 700.0, y: 300.0 };
        assert!(apply_layer_drag(&resize_req, w, h));
        assert_eq!(anchor_of(name), Some(LayerAnchor::edge(Dock::Right(100.0))));
        // 同位置再拖 → 厚度未变，不算变化
        assert!(!apply_layer_drag(&resize_req, w, h));
        // 角落块不参与 Resize
        let corner_name = "ui/c3-corner";
        set_anchor(corner_name, LayerAnchor::Corner { corner: Corner::TopLeft, w: 100.0, h: 50.0 });
        let corner_req = LayerDragRequest { ui_name: corner_name.to_string(), mode: LayerHandleMode::Resize, x: 300.0, y: 300.0 };
        assert!(!apply_layer_drag(&corner_req, w, h));
        // 未知层 → false
        let ghost = LayerDragRequest { ui_name: "ui/c3-ghost".to_string(), mode: LayerHandleMode::Move, x: 10.0, y: 10.0 };
        assert!(!apply_layer_drag(&ghost, w, h));
    }
}


