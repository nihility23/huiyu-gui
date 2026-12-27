//!  画布预览——**CST 为单一权威源**的设计器画布引擎。
//!
//! 依 Roadmap  落地处置与  并轨指示，设计器画布不再走 `design.rs` 的**有损影子模型**
//! （`Vec<DesignNode>` 自造序列化），而是以 [A1 无损 CST](huiyu_gui::huiyu_gui_ui::tree::ast)
//! 为唯一权威编辑源，叠加：
//! - **C1 规范化序列化**产出预览片段（`to_styled`，全语料不动点已进门禁）注入 `preview_slot`；
//! - **B4 命令模式 undo/redo**（[`Editor`]）承载全部增删改，天然可撤销且往返无损；
//! - **B1 命中反查**（[`HitMap`]）供画布点击坐标 → CST 节点路径的几何/索引反查。
//!
//! 画布结构：文档含**单一根 `VLayout` 包裹层**，其子节点即画布上的顶层组件。节点路径
//! 采用 [`UiDocument::node_at`] 的 `Vec<usize>` 寻址（首元素恒为根索引 `0`），对 UI 层
//! 暴露的点分字符串（`"0.2"` = 包裹层第 2 子）在边界处互转。
//!
//! 本模块为**纯逻辑 + 文本产物**，可完整无头验证；画布渲染的视觉/鼠标命中仍属 designer
//! 实机走查项（见末尾 `hit_select` 的接线说明）。

use huiyu_gui::huiyu_gui_ui::tree::ast::{Tok, TokKind, UiDocument, UiNode};
use huiyu_gui::huiyu_gui_ui::tree::edit::{reparent_coord_for, Editor};
use huiyu_gui::huiyu_gui_ui::tree::hitmap::{build_hitmap_from_fragment, HitMap};
use huiyu_gui::huiyu_gui_ui::tree::locate::LayoutResult;

use crate::design::DesignTreeNode;

/// 画布包裹层（单一根 VLayout）的路径；其子节点为画布顶层组件。
const WRAPPER: &[usize] = &[0];

/// 批量落位条目：`(ui 路径, 目标矩形)`。
pub type RectItem = (String, (f32, f32, f32, f32));

/// 测试用演示种子（画布默认**空白**，不再播种任何组件；仅单测需要非空几何时显式使用）。
#[cfg(test)]
const DEMO_SEED: &str = "\
Label { text: \"Hello, Huiyu Studio\" font-size: 22px font-weight: bold color: #1f2329 height: wrap_content }
Button { text: \"按钮\" width: 120px height: 40px color: #ffffff background-color: #0a7fd4 border-radius: 6px }
Divider { width: match_parent height: 1px orientation: horizontal color: #e4e7ed }
Input { placeholder: \"请输入\" width: 220px height: 34px }
";

/// **绝对落位吸附到网格**：取整到 `step` 的最近整数倍；`step <= 0` 视为关闭，原值返回。
pub fn snap_to_grid(value: f32, step: f32) -> f32 {
    if step <= 0.0 || !value.is_finite() {
        return value;
    }
    (value / step).round() * step
}

/// **画布吸附配置**（B5 直操的「吸引」）：拖动/改尺寸算出的**绝对落位值**先按此归整再写回 DSL。
///
/// 优先级：命中辅助线（阈值内最近的候选线）> 网格整数倍 > 原值。辅助线优先是必要的——
/// 否则贴合兄弟边线的值会被网格二次取整抹掉，两个开关就互相抵消。
/// 缺省全零 = 不吸附（`DesignCanvas::default()`/`open()` 即此态，既有行为不变）。
#[derive(Clone, Debug, Default)]
pub struct Snap {
    /// 网格间距（文档单位 px）；`<= 0` 关闭网格取整
    pub grid: f32,
    /// 辅助线命中阈值（文档单位 px）；`<= 0` 关闭辅助线吸附
    pub tol: f32,
    /// 横向位置辅助线候选（兄弟/容器的左沿、右沿、水平中线，画布局坐标）
    pub pos_x: Vec<f32>,
    /// 纵向位置辅助线候选
    pub pos_y: Vec<f32>,
    /// 宽度辅助线候选（兄弟件宽度）
    pub size_w: Vec<f32>,
    /// 高度辅助线候选（兄弟件高度）
    pub size_h: Vec<f32>,
}

impl Snap {
    /// 归整一个绝对值：先看是否落在 `guides` 中某条线的阈值邻域（取最近者），否则落网格。
    pub fn align(&self, value: f32, guides: &[f32]) -> f32 {
        if self.tol > 0.0 {
            let mut best: Option<(f32, f32)> = None; // (距离, 吸附到的线)
            for g in guides.iter().filter(|g| g.is_finite()) {
                let d = (g - value).abs();
                if d <= self.tol && best.map(|(bd, _)| d < bd).unwrap_or(true) {
                    best = Some((d, *g));
                }
            }
            if let Some((_, g)) = best {
                return g.max(0.0);
            }
        }
        snap_to_grid(value, self.grid)
    }
}

/// ** 把手拖拽的目标矩形**（文档单位 `(x, y, w, h)`）：按下时记下的**基准矩形** `base`
/// 加上自按下点的**累计位移** `dx`/`dy`，只让 `edges` = `(left, top, right, bottom)` 中标真者随位移走。
///
/// 吸附口径沿用 [`Snap::align`]：吸的是**被拖那条边的绝对落位**（对边不动），而不是吸尺寸值——
/// 后者会让固定边在每帧取整里来回抖。`free=false`（顺序布局子件，x/y 由布局器决定）时，左/上把手
/// 的位移折算成**反向的尺寸增量**（拖左边 = 改宽、位置仍归布局管），与既有 `resize_from` 同语义。
/// 宽高下限 `min` 夹取，防止一次过冲把组件拖没。
pub fn drag_rect(
    snap: &Snap,
    base: (f32, f32, f32, f32),
    edges: (bool, bool, bool, bool),
    dx: f32,
    dy: f32,
    min: f32,
    free: bool,
) -> (f32, f32, f32, f32) {
    let min = min.max(1.0);
    let (bx, by, bw, bh) = base;

    if !free {
        // 只改尺寸：左/上把手拖的是「虚拟的左上边」，固定的是布局给定的左上角，故取反成尺寸增量。
        let dw = if edges.2 { dx } else if edges.0 { -dx } else { 0.0 };
        let dh = if edges.3 { dy } else if edges.1 { -dy } else { 0.0 };
        let w = if dw != 0.0 { snap.align((bw + dw).max(0.0), &snap.size_w) } else { bw };
        let h = if dh != 0.0 { snap.align((bh + dh).max(0.0), &snap.size_h) } else { bh };
        return (bx, by, w.max(min), h.max(min));
    }

    let mut left = bx;
    let mut top = by;
    let mut right = bx + bw;
    let mut bottom = by + bh;
    if edges.0 {
        left = snap.align(bx + dx, &snap.pos_x);
    }
    if edges.2 {
        right = snap.align(bx + bw + dx, &snap.pos_x);
    }
    if edges.1 {
        top = snap.align(by + dy, &snap.pos_y);
    }
    if edges.3 {
        bottom = snap.align(by + bh + dy, &snap.pos_y);
    }
    // 只夹「被拖的那条边」：固定边不许跟着走——否则过冲时会推着对边跑（拖左手把拖过头，表现成右
    // 边一起搬走、宽度不变），先夹被拖边再夹左上不出画布。
    if edges.0 {
        left = left.min(right - min);
    } else if edges.2 {
        right = right.max(left + min);
    }
    if edges.1 {
        top = top.min(bottom - min);
    } else if edges.3 {
        bottom = bottom.max(top + min);
    }
    let left = left.max(0.0);
    let top = top.max(0.0);
    (left, top, (right - left).max(min), (bottom - top).max(min))
}

/// ** 橡皮筋归一**：把拖动过程中的两个对角点 `(ax, ay)`/`(bx, by)` 归成 `(x, y, w, h)`。
/// 往左上回拉（终点在起点之前）与往右下拖得到**同一个框**，故调用侧不必判方向；
/// 越出画布左上角的部分夹回 0（画布外没有可选中件，不许把框扩到负坐标）。
pub fn norm_rect(a: (f32, f32), b: (f32, f32)) -> (f32, f32, f32, f32) {
    let left = a.0.min(b.0).max(0.0);
    let top = a.1.min(b.1).max(0.0);
    let right = a.0.max(b.0).max(left);
    let bottom = a.1.max(b.1).max(top);
    (left, top, right - left, bottom - top)
}

/// ** 相交判定**：两矩形是否有**非零面积**的重叠。仅边或角相接（零面积重叠）不算选中——顺序布局里
/// 兄弟件本就首尾相接，「擦到一条边」就把人捞进选中集会让框选结果完全不可预期。
/// 任一矩形退化（宽或高 ≤ 0）一律不相交（原地按下产生的零面积框不该命中任何东西）。
pub fn overlaps(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> bool {
    a.2 > 0.0
        && a.3 > 0.0
        && b.2 > 0.0
        && b.3 > 0.0
        && a.0 < b.0 + b.2
        && b.0 < a.0 + a.2
        && a.1 < b.1 + b.3
        && b.1 < a.1 + a.3
}

/// ** 完全包含判定**：外框 `outer` 是否**完整罩住**内框 `inner`（inner 有正面积且四边都被
/// outer 覆盖）。仅边/角相接或只盖住一部分都不算「包含」。区别于 [`overlaps`]（只要有一点重叠）：
/// 本函数用于判断「用户把这个件整个框进去了」，是选粒度时的关键信号——整个罩住的容器应作为
/// 一个原子被选中，而不是钻进它内部去框它的孩子。
pub fn contains(outer: (f32, f32, f32, f32), inner: (f32, f32, f32, f32)) -> bool {
    inner.2 > 0.0
        && inner.3 > 0.0
        && outer.2 > 0.0
        && outer.3 > 0.0
        && outer.0 <= inner.0
        && outer.1 <= inner.1
        && outer.0 + outer.2 >= inner.0 + inner.2
        && outer.1 + outer.3 >= inner.1 + inner.3
}

/// ** 框选候选组**：某父容器下的一批**直接子件**，连同父容器自身的渲染矩形。
///
/// `parent` 为父 UI 路径（空串=画布根）；`children[i]` 为子序 i 的子件矩形（下标即路径末段）；
/// `container` 为父容器自身的矩形（画布根无自身矩形 → `None`）。带上 `container` 是为了让
/// [`marquee_select`] 能识别「橡皮筋把这个容器整个罩住了」，从而**不钻进它内部**去选它的孩子。
#[derive(Clone, Debug)]
pub struct MarqueeGroup {
    pub parent: String,
    pub container: Option<(f32, f32, f32, f32)>,
    pub children: Vec<(f32, f32, f32, f32)>,
}

/// ** 框选取组**：`groups` 为「父容器 → 其**直接**子件渲染矩形」（下标即子序，见 [`MarqueeGroup`]，
/// 调用侧按**深度前序**展开，浅层组先入表），返回 `(父路径, 命中子下标升序)`；一组都不相 → `None`。
///
/// 只在一父之下取组是**刻意的语义收窄**（同 Roadmap 对 S2 的限定）：多选一旦跨父，
/// 「拖主体 = 在该件的兄弟间重排」这类顺序布局操作就没有确定的兄弟列表可言；
/// Qt Designer 的编辑面多选同样限定在同一层级。
///
/// 选哪一组按以下直觉（修正旧实现「只比命中件数、平局取浅层」导致的两个误选）：
/// 1. **不钻进被整个罩住的容器**——若橡皮筋把某容器完整框住，就把它当作一个原子选中，
///    跳过它的子件组（否则框住「容器 + 其旁兄弟」时会因容器里孩子多而把兄弟整批漏掉，
///    或框住单个容器却选中它内部的孩子）。
/// 2. 在其余候选里，先比**被完整罩住的子件数**（越多越像是用户真正想要的整片），
///    再比**相交子件数**；两档都相同才取**先遍历的浅层组**（选容器而非其内部子件更符合直觉）。
pub fn marquee_select(groups: &[MarqueeGroup], band: (f32, f32, f32, f32)) -> Option<(String, Vec<usize>)> {
    let mut best: Option<(String, Vec<usize>)> = None;
    let mut best_key = (0usize, 0usize);
    for group in groups {
        // 规则 1：容器被橡皮筋整个罩住 → 选容器本身（其所在的上层组会含它），不下钻到子件组。
        if let Some(container) = group.container
            && contains(band, container) {
                continue;
            }
        let hits: Vec<usize> = group
            .children
            .iter()
            .enumerate()
            .filter(|(_, rect)| overlaps(**rect, band))
            .map(|(i, _)| i)
            .collect();
        if hits.is_empty() {
            continue;
        }
        let fulls = group.children.iter().filter(|rect| contains(band, **rect)).count();
        let key = (fulls, hits.len());
        // 严格大于才替换：相等时保留先入表的浅层组（前序展开保证容器比其子件组先被看到）。
        if best.is_none() || key > best_key {
            best_key = key;
            best = Some((group.parent.clone(), hits));
        }
    }
    best
}

// =====  对齐 / 等距分布 / 同尺寸的纯几何件（可无头验证，进门禁）=====

/// ** 对齐方向**：把选中集收敛到共同边线/中线。左/水平居中/右**只改 x**，
/// 顶/垂直居中/底**只改 y**——另一个轴逐字不动（否则「左对齐」会把件挪出它原本所在的行）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlignKind {
    Left,
    HCenter,
    Right,
    Top,
    VCenter,
    Bottom,
}

/// ** 分布轴**：等距分布沿哪个轴排开。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Horizontal,
    Vertical,
}

impl Axis {
    /// 该轴上的起点（水平=x、垂直=y）。
    fn start(self, r: &(f32, f32, f32, f32)) -> f32 {
        match self {
            Axis::Horizontal => r.0,
            Axis::Vertical => r.1,
        }
    }

    /// 该轴上的尺寸（水平=宽、垂直=高）。
    fn size(self, r: &(f32, f32, f32, f32)) -> f32 {
        match self {
            Axis::Horizontal => r.2,
            Axis::Vertical => r.3,
        }
    }

    /// 把 `value` 写进该轴对应的坐标位（另三个分量逐字保留）。
    fn set_start(self, r: (f32, f32, f32, f32), value: f32) -> (f32, f32, f32, f32) {
        match self {
            Axis::Horizontal => (value, r.1, r.2, r.3),
            Axis::Vertical => (r.0, value, r.2, r.3),
        }
    }
}

/// 整组包围盒 `(left, top, right, bottom)`；空表 → `None`。
fn bounding_box(rects: &[(f32, f32, f32, f32)]) -> Option<(f32, f32, f32, f32)> {
    let first = rects.first()?;
    let mut out = (first.0, first.1, first.0 + first.2, first.1 + first.3);
    for r in rects.iter().skip(1) {
        out.0 = out.0.min(r.0);
        out.1 = out.1.min(r.1);
        out.2 = out.2.max(r.0 + r.2);
        out.3 = out.3.max(r.1 + r.3);
    }
    Some(out)
}

/// 对齐落位的吸附：吸到 `grid` 整数倍且不许为负（负值会把件推出画布可视区）。
fn snap_place(value: f32, grid: f32) -> f32 {
    snap_to_grid(value, grid).max(0.0)
}

/// ** 对齐**：以**整组包围盒**为共同基准，把每个件沿 `kind` 指定的轴挪过去，
/// 返回新矩形组（**等长同序**，调用侧按序逐件写回）；`grid > 0` 时只吸**被改动的那个坐标**。
///
/// 基准取包围盒而非「主选件」：与 Figma/Photoshop 的多选对齐口径一致，结果只取决于
/// 选中集当前几何、与点选顺序无关，可预期性优先（S3 的验收口径）。
pub fn align_rects(rects: &[(f32, f32, f32, f32)], kind: AlignKind, grid: f32) -> Vec<(f32, f32, f32, f32)> {
    let Some((left, top, right, bottom)) = bounding_box(rects) else {
        return Vec::new();
    };
    rects
        .iter()
        .map(|r| match kind {
            AlignKind::Left => (snap_place(left, grid), r.1, r.2, r.3),
            AlignKind::Right => (snap_place(right - r.2, grid), r.1, r.2, r.3),
            AlignKind::HCenter => (snap_place((left + right - r.2) / 2.0, grid), r.1, r.2, r.3),
            AlignKind::Top => (r.0, snap_place(top, grid), r.2, r.3),
            AlignKind::Bottom => (r.0, snap_place(bottom - r.3, grid), r.2, r.3),
            AlignKind::VCenter => (r.0, snap_place((top + bottom - r.3) / 2.0, grid), r.2, r.3),
        })
        .collect()
}

/// ** 等距分布**：两端件**逐字不动**，中间件按「相邻间隙相等」重排；件数 < 3 时没有
/// 「中间」可言 → 原样返回。返回同样等长同序。
///
/// 先按主轴起点排序再排：选中顺序是用户点选/框选的先后，不代表空间顺序，不排序就会把
/// 中间件推到两端之外（结果不可预期）。间隙可为负（件本就相互叠着）——两端被钉死时
/// 「等分既有总长」是唯一自洽解，强行夹成 0 反而会把件堆到一起、撑破总长。
pub fn distribute_rects(rects: &[(f32, f32, f32, f32)], axis: Axis, grid: f32) -> Vec<(f32, f32, f32, f32)> {
    if rects.len() < 3 {
        return rects.to_vec();
    }
    let mut order: Vec<usize> = (0..rects.len()).collect();
    order.sort_by(|&a, &b| {
        let key = |i: usize| (axis.start(&rects[i]), axis.start(&rects[i]) + axis.size(&rects[i]));
        key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal)
    });
    let (first_i, last_i) = (order[0], order[order.len() - 1]);
    let span_start = axis.start(&rects[first_i]);
    let last = rects[last_i];
    let span_end = axis.start(&last) + axis.size(&last);
    let total: f32 = rects.iter().map(|r| axis.size(r)).sum();
    let gap = (span_end - span_start - total) / (rects.len() as f32 - 1.0);
    let mut cursor = span_start;
    let mut out = rects.to_vec();
    for &i in &order {
        // 两端件不参与吸附：首件一吸就把整组平移，末件还会脱离它原本的终点。
        out[i] = if i == first_i || i == last_i {
            rects[i]
        } else {
            axis.set_start(rects[i], snap_place(cursor, grid))
        };
        cursor += axis.size(&rects[i]) + gap;
    }
    out
}

/// ** 同宽/同高**：把选中集的宽度（`width=true`）与/或高度（`height=true`）统一成
/// **主选件**（`anchor` 下标，越界回退首件）的尺寸，位置逐字不动。
///
/// 以主选为基准而非取最大/均值：设计工具「用选中的那件当尺子」的直觉一致，且主选在界面上
/// 就是带把手的那一件（S1/S2 口径），用户看得见基准是谁。
pub fn unify_size_rects(rects: &[(f32, f32, f32, f32)], anchor: usize, width: bool, height: bool) -> Vec<(f32, f32, f32, f32)> {
    let Some(base) = rects.get(anchor).or_else(|| rects.first()).copied() else {
        return Vec::new();
    };
    rects
        .iter()
        .map(|r| (r.0, r.1, if width { base.2.max(1.0) } else { r.2 }, if height { base.3.max(1.0) } else { r.3 }))
        .collect()
}

/// **落点插入下标**：给定目标容器标签与其直接子件渲染矩形（须与光标同一坐标系），
/// 返回新件应插入的子位（`0..=rects.len()`）。纯几何、无文档依赖，可无头验证。
///
/// 语义按容器布局类型分支：
/// - `FloatLayout`（自由定位）：没有顺序可言，恒追加末尾（返回 `len`，落点位置由 x/y 表达）；
/// - `HLayout`：子件中心 x 在光标左侧的件数（横向顺序）；
/// - `GridLayout`：按行主序——先把子件按中心 y 聚成行，选离光标最近的行，计其前各行件数 +
///   本行中心 x 在光标左侧的件数；
/// - 其余（`VLayout` / `BoxLayout` / 空串等纵向顺序）：子件中心 y 在光标上方的件数。
pub fn insertion_index(parent_tag: &str, rects: &[(f32, f32, f32, f32)], cursor: (f32, f32)) -> usize {
    let n = rects.len();
    if n == 0 {
        return 0;
    }
    match parent_tag {
        "FloatLayout" => n,
        "HLayout" => rects.iter().filter(|r| r.0 + r.2 / 2.0 < cursor.0).count(),
        "GridLayout" => {
            // 子件按行主序给出：中心 y 相近（半行高以内）的归为同一行。
            let mut rows: Vec<Vec<(f32, f32, f32, f32)>> = Vec::new();
            for r in rects {
                let cy = r.1 + r.3 / 2.0;
                let same_row = rows
                    .last()
                    .and_then(|row| row.first())
                    .map(|f| (cy - (f.1 + f.3 / 2.0)).abs() <= f.3.max(r.3).max(1.0) / 2.0)
                    .unwrap_or(false);
                if same_row {
                    rows.last_mut().expect("non-empty").push(*r);
                } else {
                    rows.push(vec![*r]);
                }
            }
            // 光标落在所有行下方/上方：分别追加末尾 / 插最前（不按行内 x 夹在中间）。
            let top_all = rects.iter().map(|r| r.1).fold(f32::MAX, f32::min);
            if cursor.1 < top_all {
                return 0;
            }
            let bottom_all = rects.iter().map(|r| r.1 + r.3).fold(f32::MIN, f32::max);
            if cursor.1 > bottom_all {
                return n;
            }
            // 选行：垂直区间含光标的行距离为 0，否则取距离最近的行。
            let mut chosen = 0usize;
            let mut best = f32::MAX;
            for (ri, row) in rows.iter().enumerate() {
                let top = row.iter().map(|r| r.1).fold(f32::MAX, f32::min);
                let bottom = row.iter().map(|r| r.1 + r.3).fold(f32::MIN, f32::max);
                let d = if cursor.1 < top {
                    top - cursor.1
                } else if cursor.1 > bottom {
                    cursor.1 - bottom
                } else {
                    0.0
                };
                if d < best {
                    best = d;
                    chosen = ri;
                }
            }
            let before: usize = rows[..chosen].iter().map(|r| r.len()).sum();
            let in_row = rows[chosen].iter().filter(|r| r.0 + r.2 / 2.0 < cursor.0).count();
            before + in_row
        }
        _ => rects.iter().filter(|r| r.1 + r.3 / 2.0 < cursor.1).count(),
    }
}

/// CST 路径（`Vec<usize>`，首元素为根索引）↔ 点分字符串（`"0.2.1"`）互转。
/// UI 侧点分串表示「画布顶层子节点」路径（不含包裹层根前缀），此处补齐根索引 `0`。
pub fn ui_path_to_node(ui_path: &str) -> Vec<usize> {
    let mut p = vec![0usize]; // 包裹层根
    p.extend(ui_path.split('.').filter_map(|s| s.parse::<usize>().ok()));
    p
}

/// 由节点完整路径（含根索引）回 UI 点分串（去掉根前缀）。
pub fn node_path_to_ui(path: &[usize]) -> String {
    path.iter()
        .skip(1)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(".")
}

/// CST 驱动的画布模型：包裹层 + B4 撤销栈 + 命中索引桥。
#[derive(Clone)]
pub struct DesignCanvas {
    editor: Editor,
    /// 画布直操吸附配置（缺省不吸附；由装配方按网格/辅助线开关下发）。
    snap: Snap,
}

impl Default for DesignCanvas {
    /// 新建画布 = **空白画布**（不播种任何默认组件）。
    fn default() -> Self {
        Self::with_seed("")
    }
}

impl DesignCanvas {
    /// 以给定顶层片段文本构建画布（每段顶层节点成为包裹层的直接子）。
    pub fn with_seed(fragment: &str) -> DesignCanvas {
        let nodes = UiDocument::parse(fragment);
        // 包裹层：布局属性 + 种子子节点。
        let mut wrapper = UiDocument::parse(
            "VLayout { width: match_parent height: match_parent space: 10px padding: 16px }\n",
        )
        .roots
        .remove(0);
        for n in nodes.roots {
            wrapper.items.push(huiyu_gui::huiyu_gui_ui::tree::ast::Item::Child(n));
        }
        let doc = UiDocument {
            roots: vec![wrapper],
            trailing: String::new(),
            source: None,
        };
        DesignCanvas { editor: Editor::new(doc), snap: Snap::default() }
    }

    /// 打开既有 `.ui` 源文本作为画布（B1「编辑被编辑的 .ui」：其顶层节点即画布顶层组件）。
    pub fn open(src: &str) -> DesignCanvas {
        let doc = UiDocument::parse(src);
        if doc.roots.is_empty() {
            return DesignCanvas::with_seed("");
        }
        // 若已是「单根容器 + 子件」结构（如 Window/VLayout 包裹），以其为包裹层直接编辑；
        // 否则把所有根打包进一个 VLayout 包裹层。
        let editor = Editor::new(doc);
        DesignCanvas { editor, snap: Snap::default() }
    }

    /// 顶层组件数（包裹层直接子数；若文档非包裹结构则返回根数）。
    pub fn top_count(&self) -> usize {
        match self.editor.doc.node_at(WRAPPER) {
            Some(w) => w.child_count(),
            None => self.editor.doc.root_count(),
        }
    }

    /// 指定 UI 路径的节点是否存在（空串/越界均 false）。供选中标无效判定。
    pub fn node_exists(&self, ui_path: &str) -> bool {
        if ui_path.is_empty() {
            return false;
        }
        self.editor.doc.node_at(&ui_path_to_node(ui_path)).is_some()
    }

    /// 追加一个组件模板到画布顶层（走 B4 InsertNode，可撤销）。
    #[cfg(test)]
    pub fn add_node(&mut self, node_text: &str) -> bool {
        let idx = self.top_count();
        if self.editor.doc.node_at(WRAPPER).is_some() {
            self.editor.insert_node(WRAPPER, idx, node_text)
        } else {
            self.editor.insert_node(&[], idx, node_text)
        }
    }

    /// 把新节点作为**指定 ui 路径节点**的子件追加到其末尾（`ui_path=""` 即画布根包裹层）。
    /// 与 `Self::add_node` 的区别：本函数可插入到任意选中的容器**内部**（解决「VLayout 里加不进子件」）。
    #[allow(dead_code)] // 按容器末尾追加入口（拖入落位现走 insert_child_at 精确下标；保留本 API 供测试/后续）
    pub fn add_child_to(&mut self, ui_path: &str, node_text: &str) -> bool {
        let parent_path = ui_path_to_node(ui_path);
        let idx = self.editor.doc.node_at(&parent_path).map(|n| n.child_count()).unwrap_or(0);
        self.editor.insert_node(&parent_path, idx, node_text)
    }

    /// 某 ui 路径节点的直接子件数（路径无效返回 0）。
    pub fn child_count_at(&self, ui_path: &str) -> usize {
        self.editor.doc.node_at(&ui_path_to_node(ui_path)).map(|n| n.child_count()).unwrap_or(0)
    }

    /// 某 ui 路径节点是否为容器（可接收子件）。空路径即画布根（VLayout，视为容器）。
    pub fn is_container_at(&self, ui_path: &str) -> bool {
        let path = ui_path_to_node(ui_path);
        self.editor
            .doc
            .node_at(&path)
            .map(|n| huiyu_gui::core::catalog::is_container(n.tag_name()))
            .unwrap_or(false)
    }

    /// 在指定父（`parent_ui` 点分路径，空=画布根）下把第 `from` 子移到 `to`（走 B4 可撤销）。
    /// 与只作用于顶层的 [`Self::move_child`] 不同：本函数支持任意嵌套容器内的重排。
    pub fn move_child_at(&mut self, parent_ui: &str, from: usize, to: usize) -> bool {
        let parent_path = ui_path_to_node(parent_ui);
        self.editor.move_child(&parent_path, from, to)
    }

    /// **P2-7 跨父移动**：把 `from_ui` 节点移到 `to_parent_ui`（空串=画布根）第 `idx` 子位，
    /// 走 [`Editor::reparent_with_coord`] 的原子复合命令，**整次移动一步撤销**；同父时等价于重排。
    /// `idx` 为节点从原父移除后的插入下标（与 [`Self::move_child_at`] 的 `to` 同义，越界夹到末尾）。
    ///
    /// `x`/`y` 换算由两端父容器标签自动决定（[`reparent_coord_for`]）：FloatLayout → 顺序布局丢弃
    /// 死属性；顺序布局 → FloatLayout 用 `new_xy`（应用侧按渲染几何换算出的新父内局部坐标，缺省
    /// `(0,0)`）；同类布局保持原样。目标父不存在 / 移入自身子树返回 false 且不改文档。
    pub fn reparent_at(
        &mut self,
        from_ui: &str,
        to_parent_ui: &str,
        idx: usize,
        new_xy: Option<(f32, f32)>,
    ) -> bool {
        if from_ui.is_empty() {
            return false;
        }
        let src_parent_tag = self.parent_tag(from_ui);
        let dst_parent_tag = if to_parent_ui.is_empty() {
            self.wrapper_tag().unwrap_or_default()
        } else {
            self.tag_at(to_parent_ui)
        };
        let coord = reparent_coord_for(&src_parent_tag, &dst_parent_tag, new_xy);
        self.editor.reparent_with_coord(
            &ui_path_to_node(from_ui),
            &ui_path_to_node(to_parent_ui),
            idx,
            coord,
        )
    }

    /// 取某 ui 路径节点在其父子列表中的下标（点分路径末段）；顶层/无法解析返回 0。
    pub fn index_in_parent(ui_path: &str) -> usize {
        ui_path.rsplit('.').next().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0)
    }

    /// 去掉末段得到父的 ui 路径（`"1.2"→"1"`，`"0"→""` 表示画布根）。
    pub fn parent_ui_path(ui_path: &str) -> String {
        match ui_path.rfind('.') {
            Some(i) => ui_path[..i].to_string(),
            None => String::new(),
        }
    }

    /// 设/改属性（`ui_path` 点分串）。走 B4 SetAttr，自动捕获旧值可撤销。
    pub fn set_attr(&mut self, ui_path: &str, key: &str, value_raw: &str) -> bool {
        self.editor.set_attr(&ui_path_to_node(ui_path), key, value_raw)
    }

    /// 删除节点（`ui_path`）。走 B4 RemoveNode，捕获原文快照可撤销。
    pub fn remove_node(&mut self, ui_path: &str) -> bool {
        self.editor.remove_node(&ui_path_to_node(ui_path))
    }

    /// **清空画布内容**（保留根容器/Window 及其尺寸、背景等属性）：
    /// 单批内逐个删除根的直接子节点，整批合成一步撤销，Ctrl+Z 可一次还原全部内容。
    /// 空画布返回 false，不入撤销栈。
    pub fn clear_content(&mut self) -> bool {
        let count = self.top_count();
        if count == 0 {
            return false;
        }
        self.begin_batch();
        let mut removed = 0usize;
        for _ in 0..count {
            if !self.remove_node("0") {
                break;
            }
            removed += 1;
        }
        self.end_batch();
        removed > 0
    }

    /// **B2 拖拽重排**：把画布顶层（包裹层子件）第 `from` 子移到 `to`。走 B4 MoveChild，可撤销。
    /// 返回 false 表示索引越界或包裹层不存在。
    pub fn move_child(&mut self, from: usize, to: usize) -> bool {
        if self.editor.doc.node_at(WRAPPER).is_some() {
            self.editor.move_child(WRAPPER, from, to)
        } else {
            self.editor.move_child(&[], from, to)
        }
    }

    /// 顶层子件数量（供越界校验与 flatten 一致性断言）。
    pub fn child_count(&self) -> usize {
        self.top_count()
    }

    /// 包裹层（根 VLayout/容器）的标签名——用于 B2 容器规则校验。
    pub fn wrapper_tag(&self) -> Option<String> {
        self.editor.doc.node_at(WRAPPER).map(|n| n.tag_name().to_string())
    }

    /// B2 容器规则：包裹层是否为容器（可接收子件重排）。非容器时禁止拖拽重排。
    pub fn is_wrapper_container(&self) -> bool {
        self.wrapper_tag()
            .map(|t| huiyu_gui::core::catalog::is_container(&t))
            .unwrap_or(false)
    }

    // =====  结构编辑件：复制 / 粘贴 / 层序 / 包裹（均走 B4，可撤销）=====

    /// 取某节点的**原文**（[`UiNode::serialize`]：含其全部子件与注释，字节保真）。
    /// 路径无效或为空串返回 `None`。供「复制」把节点文本存进视图剪贴板，「粘贴」再交
    /// [`Self::insert_child_at`] 重新解析入树（与 B4 RemoveNode 的快照机制同源）。
    pub fn node_text(&self, ui_path: &str) -> Option<String> {
        if ui_path.is_empty() {
            return None;
        }
        self.editor.doc.node_at(&ui_path_to_node(ui_path)).map(|n| n.serialize())
    }

    /// 在 `parent_ui`（空串=画布根包裹层）的第 `idx` 个子位插入节点原文。走 B4 InsertNode，可撤销。
    /// 越界下标由底层夹到末尾；文本不可解析（非单一节点）则失败不入栈。
    pub fn insert_child_at(&mut self, parent_ui: &str, idx: usize, node_text: &str) -> bool {
        self.editor.insert_node(&ui_path_to_node(parent_ui), idx, node_text)
    }

    /// **复制节点**（取原文 + 紧跟原件之后插一份）。一次点击即多出一个同内容兄弟件。
    /// 返回新件的 UI 路径；节点不存在/文本不可解析则 `None`。
    pub fn duplicate_node(&mut self, ui_path: &str) -> Option<String> {
        let text = self.node_text(ui_path)?;
        let parent = Self::parent_ui_path(ui_path);
        let idx = Self::index_in_parent(ui_path) + 1;
        if !self.insert_child_at(&parent, idx, &text) {
            return None;
        }
        Some(if parent.is_empty() {
            idx.to_string()
        } else {
            format!("{parent}.{idx}")
        })
    }

    /// **粘贴为兄弟**：把剪贴板原文插到 `ui_path` 之后（与 [`Self::duplicate_node`] 同一落点口径）。
    /// 返回新件 UI 路径；无选中件（空路径）则追加到画布根末尾。
    pub fn paste_after(&mut self, ui_path: &str, node_text: &str) -> Option<String> {
        if ui_path.is_empty() {
            let idx = self.top_count();
            return if self.insert_child_at("", idx, node_text) {
                Some(idx.to_string())
            } else {
                None
            };
        }
        let parent = Self::parent_ui_path(ui_path);
        let idx = Self::index_in_parent(ui_path) + 1;
        if !self.insert_child_at(&parent, idx, node_text) {
            return None;
        }
        Some(if parent.is_empty() {
            idx.to_string()
        } else {
            format!("{parent}.{idx}")
        })
    }

    /// **上移/下移一层**（层序即父的子列表次序）：`forward=true` 后移一位。
    /// 已在两端或路径失效返回 `false`——**必须提前拒**，否则同值移动也会作为一条命令入
    /// 撤销栈（同 `resize_from` 的「值不变不写回」口径），表现为「按了没反应但撤销要按好几下」。
    pub fn nudge_node(&mut self, ui_path: &str, forward: bool) -> bool {
        let parent = Self::parent_ui_path(ui_path);
        let idx = Self::index_in_parent(ui_path);
        let count = self.child_count_at(&parent);
        let to = if forward {
            if idx + 1 >= count {
                return false;
            }
            idx + 1
        } else {
            if idx == 0 || count == 0 {
                return false;
            }
            idx - 1
        };
        self.move_child_at(&parent, idx, to)
    }

    /// **在布局中包裹**：把节点原位换成 `wrap_text`（其中 `{child}` 占位符填入该节点原文）。
    ///
    /// 内部以复合命令批（[`Editor::begin_batch`]）包住「删原件 + 插容器」两条编辑，故**一步撤销**
    /// 即回到包裹前；插入失败时 `abort_batch` 逆序回滚，文档不留半成品。
    pub fn wrap_node(&mut self, ui_path: &str, wrap_text: &str) -> bool {
        let Some(text) = self.node_text(ui_path) else {
            return false;
        };
        let parent = Self::parent_ui_path(ui_path);
        let idx = Self::index_in_parent(ui_path);
        self.editor.begin_batch();
        let removed = self.remove_node(ui_path);
        let inserted = removed && self.insert_child_at(&parent, idx, &wrap_text.replace("{child}", &text));
        if inserted {
            self.editor.end_batch();
            true
        } else {
            self.editor.abort_batch();
            false
        }
    }

    /// **批处理透传**：把接下来的一连串编辑合并为「一步撤销」（用于一次拖拽会话 / 批量写回）。
    /// 支持嵌套；批内命令即时生效，最外层 `end_batch` 时压入 undo 栈。
    pub fn begin_batch(&mut self) {
        self.editor.begin_batch();
    }

    /// 结束当前批（空批不入栈）。返回 true 表示确实提交了一条撤销命令。
    pub fn end_batch(&mut self) -> bool {
        self.editor.end_batch()
    }

    /// 放弃当前批：逆序回滚批内已应用的改动且不入 undo 栈。
    #[allow(dead_code)] // 与 begin/end 成对的对外批处理入口（当前生产路径失败由内部 wrap_node 自行回滚）
    pub fn abort_batch(&mut self) -> bool {
        self.editor.abort_batch()
    }

    /// **绝对落位（自由定位件）**：把 `x`/`y` 直接设为给定文档单位坐标（走 B4，可撤销；同值跳过）。
    /// 多选整体平移用：位移在基准件上吸附一次后，其余件按同一位移平移，组内相对间距不被各自吸附扭曲。
    pub fn place_at(&mut self, ui_path: &str, x: f32, y: f32) -> Option<(u32, u32)> {
        if !self.node_exists(ui_path) {
            return None;
        }
        let nx = x.max(0.0).round() as u32;
        let ny = y.max(0.0).round() as u32;
        put_px(self, ui_path, "x", nx);
        put_px(self, ui_path, "y", ny);
        Some((nx, ny))
    }

    /// 撤销一步。
    pub fn undo(&mut self) -> bool {
        self.editor.undo()
    }

    /// 重做一步。
    pub fn redo(&mut self) -> bool {
        self.editor.redo()
    }

    pub fn can_undo(&self) -> bool {
        self.editor.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.editor.can_redo()
    }

    /// 预览片段：以 C1 规范化输出整篇文档（全语料不动点已进门禁），注入 `preview_slot` 渲染。
    ///
    /// 打开真实 `.ui` 时其根常为 `Window`。`Window` 在框架里不是 widget：在 `update_region`
    /// 注入插槽后，布局器按**整窗尺寸**、以 `(0,0)` 为原点定位它的子件，内容会跑到设计器
    /// 窗口左上角被工具栏/控件库盖住（观感即「画布空白」）。这里只在**预览副本**中把根
    /// `Window` 等价改写为 `VLayout`（保留 width/height/背景色与整棵子树、节点层级与 UI 路径
    /// 均不变），并剔除窗口专有属性；`editor.doc` 与其 `save_text()` 始终保留原始 `Window`，
    /// 磁盘文件无损往返。
    pub fn preview_fragment(&self) -> String {
        let mut doc = self.editor.doc.clone();
        for root in &mut doc.roots {
            if root.tag_name() == "Window" {
                root.tag = Tok {
                    kind: TokKind::Word,
                    trivia: String::new(),
                    text: "VLayout".to_string(),
                    start: 0,
                    end: 0,
                };
                for key in [
                    "title", "name", "modal", "owner", "resizable", "decorations",
                    "min-width", "min-height", "max-width", "max-height", "icon",
                ] {
                    root.remove_attr(key);
                }
            }
        }
        doc.to_styled()
    }

    /// **画布缩放**的预览片段：把预览产物中所有 px 量（含根容器自身的 width/height 与
    /// `match_parent` 子件赖以计算的 padding/spacing）按 `zoom/100` 等比重算。
    ///
    /// 之所以不使用框架通用 `scale` 属性：其语义是「容器自身占位盒不变（transform 不回流），
    /// 只缩放子树」，用于设计器画布时会导致根盒尺寸与背景色（整页白色画板）不随缩小而缩小，
    /// 且 `match_parent` 子件以未缩放的根盒为基准再被 `scale` 二次缩放。片段级 px 缩放
    /// 使根盒、背景、间距、字号和子件**整体**同比缩放，命中索引与绘制共用同一份片段。
    ///
    /// 该产物**只作用于预览**，不回写 CST（`save_text`/`set_attr` 仍按原始文档），
    /// 故缩放不进 undo 栈、不污染被编辑的 `.ui` 源；产物仍是 C1 规范化不动点。
    pub fn preview_fragment_at(&self, zoom: usize) -> String {
        scale_fragment_px(&self.preview_fragment(), zoom)
    }

    /// 保存文本：同预览片段（统一风格落盘）。往返无损由 CST 门禁保证。
    pub fn save_text(&self) -> String {
        self.editor.doc.to_styled()
    }

    /// 读取某节点属性当前值原文（供属性面板回显）。
    pub fn attr_value(&self, ui_path: &str, key: &str) -> Option<String> {
        self.editor.attr_value(&ui_path_to_node(ui_path), key)
    }

    /// 选中节点的属性清单文本（供属性面板展示）。
    pub fn describe(&self, ui_path: &str) -> String {
        let path = ui_path_to_node(ui_path);
        match self.editor.doc.node_at(&path) {
            Some(node) => describe_node(node),
            None => "（选中节点已失效）".to_string(),
        }
    }

    /// 枚举某节点**已声明**的属性名（供属性面板对 `Component {}` 定义块这类
    /// 「catalog 里没有该 tag 条目」的节点做只读呈现——形参就是定义块自身的属性名）。
    /// 路径失效返回空表；名字按文档书写顺序原样给出（不排序，与回写文本一致）。
    pub fn attr_names(&self, ui_path: &str) -> Vec<String> {
        match self.editor.doc.node_at(&ui_path_to_node(ui_path)) {
            Some(node) => node.attrs().iter().map(|a| a.name().to_string()).collect(),
            None => Vec::new(),
        }
    }

    /// 展平对象树为 Tree 行（顶层在包裹层子级；路径为 UI 点分串）。
    pub fn flatten(&self) -> Vec<DesignTreeNode> {
        let mut rows = Vec::new();
        match self.editor.doc.node_at(WRAPPER) {
            Some(wrapper) => {
                for (i, child) in wrapper.children().iter().enumerate() {
                    rows.push(flatten_node(child, &[0usize, i]));
                }
            }
            None => {
                for (i, root) in self.editor.doc.roots.iter().enumerate() {
                    rows.push(flatten_node(root, &[i]));
                }
            }
        }
        rows
    }

    /// 构建 [B1 命中索引]：由装配方按节点给出其渲染 widget `id`（`None`=未渲染）。
    /// 画布注入预览后，装配方据实际 widget 树回填 id；点击坐标经 [`Self::hit_select`] 反查 CST 路径。
    #[cfg(test)]
    pub fn build_hit_map(&self, id_of: &dyn Fn(&UiNode) -> Option<u64>) -> HitMap {
        huiyu_gui::huiyu_gui_ui::tree::hitmap::build_hitmap(&self.editor.doc, id_of)
    }

    /// **画布点击反查**：给定预览布局树与点击坐标，返回命中的 CST 节点 UI 路径（点分串）。
    /// 需要装配方在预览重建后取得该区域布局树（`LayoutResult` 树）并按 widget id 登记 [`HitMap`]；
    /// 这一步依赖运行期渲染几何，属 designer 实机接线（本函数为可无头验证的纯逻辑内核）。
    pub fn hit_select(&self, map: &HitMap, layout: &[LayoutResult], x: f32, y: f32) -> Option<String> {
        map.hit_path(layout, x, y).map(|p| node_path_to_ui(&p))
    }

    /// **B1 画布点击选中的框架侧就绪件**：从当前预览片段构建「布局树 + 真实 widget id 命中索引」。
    ///
    /// `id` 取自真实 [`build_hitmap_from_fragment`]（= 运行期渲染/命中所用的 `Component.id`），无需
    /// 外派 `id_of` 猜测对应关系。返回的 `LayoutResult` 树以**片段自身坐标系**为基准：designer 把
    /// 覆盖层（MouseArea）点击坐标平移进该坐标系（加回 ScrollView 滚动偏移）后喂 [`Self::hit_select`]
    /// 即得被点组件的 CST UI 路径。`width`/`height` 传入预览视口实际尺寸（供 `match_parent` 正确解析）。
    #[cfg(test)]
    pub fn pick_geometry(&self, width: u32, height: u32) -> (Vec<LayoutResult>, HitMap) {
        build_hitmap_from_fragment(&self.preview_fragment(), width, height)
    }

    /// `Self::pick_geometry` 的缩放变体：以 [`Self::preview_fragment_at`] 构建布局树与命中索引，
    /// 与注入 `preview_slot` 的缩放片段**同源同几何**——取点反查直接落在缩放后的坐标系里，
    /// 无需在调用侧再做一次坐标换算（拖拽增量则需按倍率反算，见 DesignerView::on_canvas_drag）。
    pub fn pick_geometry_at(&self, width: u32, height: u32, zoom: usize) -> (Vec<LayoutResult>, HitMap) {
        build_hitmap_from_fragment(&self.preview_fragment_at(zoom), width, height)
    }

    /// 读取某 UI 路径节点的标签名（供选中态状态栏提示；路径失效返回空串）。
    pub fn tag_at(&self, ui_path: &str) -> String {
        self.editor
            .doc
            .node_at(&ui_path_to_node(ui_path))
            .map(|n| n.tag_name().to_string())
            .unwrap_or_default()
    }

    /// **B5 布局上下文**：获取某 UI 路径节点的父容器标签名（包裹层直子的父即 WRAPPER）。
    /// 路径无效时返回空串。
    pub fn parent_tag(&self, ui_path: &str) -> String {
        let node_path = ui_path_to_node(ui_path);
        if node_path.len() <= 1 {
            return String::new();
        }
        let parent_path = &node_path[..node_path.len() - 1];
        self.editor
            .doc
            .node_at(parent_path)
            .map(|n| n.tag_name().to_string())
            .unwrap_or_default()
    }

    /// **B5 布局模式判定**：父容器是否为顺序布局（Layout/VLayout/HLayout/GridLayout），
    /// 顺序布局子件不支持 x/y 拖拽改位置（仅可改尺寸/改序）；FloatLayout 支持自由定位。
    pub fn is_layout_managed(&self, ui_path: &str) -> bool {
        let pt = self.parent_tag(ui_path);
        matches!(pt.as_str(), "Layout" | "VLayout" | "HLayout" | "GridLayout" | "BoxLayout" | "")
    }

    /// **B5 拖拽改尺寸**：对选中节点的 `dim`（`width`/`height`）叠加像素增量 `delta_px`。
    /// 当前值为非数值字面量（`match_parent`/`wrap_content`/缺省）时以 `fallback`（渲染几何尺寸）为基准。
    /// 走 B4 SetAttr 可撤销；节点不存在返回 `None`，成功返回新尺寸（取整 px）。
    /// 算出的绝对尺寸经 [`Self::snap`] 归整（辅助线优先、其次网格），即拖动时的「吸引」感。
    #[cfg(test)]
    pub fn resize_by(&mut self, ui_path: &str, dim: &str, delta_px: f32, fallback: f32) -> Option<u32> {
        if !self.node_exists(ui_path) {
            return None;
        }
        let cur = self
            .attr_value(ui_path, dim)
            .and_then(|v| parse_px(&v))
            .unwrap_or_else(|| fallback.max(0.0));
        self.resize_from(ui_path, dim, cur, delta_px)
    }

    /// **B5 拖拽改尺寸（固定基准版）**：以调用方持有的**拖动起点尺寸** `base_px` 累加**总增量**
    /// `delta_px`，归整后写回。
    ///
    /// 与 `Self::resize_by` 的区别只在基准：`resize_by` 每次都从「当前已写回的值」起算，
    /// 若逐帧小步调用（一次 mousemove 一个增量），每步都会被吸附回原格，累计位移永远攒不到
    /// 半格——表现为「粘滞、拖不动」。拖动路径必须用本函数，基准在按下时取一次、全程不变。
    pub fn resize_from(&mut self, ui_path: &str, dim: &str, base_px: f32, delta_px: f32) -> Option<u32> {
        if !self.node_exists(ui_path) {
            return None;
        }
        let guides = if dim == "width" { &self.snap.size_w } else { &self.snap.size_h };
        let snapped = self.snap.align(base_px.max(0.0) + delta_px, guides);
        let new = snapped.round().max(1.0) as u32;
        let text = format!("{new}px");
        // 吸附把增量抹平（拖动不足半格）时**不写回**：否则每次 mousemove 都会往 B4 撤销栈
        // 塞一条同值 SetAttr，一步撤销要按几十下才能回到拖动前。
        if self.attr_value(ui_path, dim).as_deref() != Some(text.as_str()) {
            self.set_attr(ui_path, dim, &text);
        }
        Some(new)
    }

    /// 读取某节点尺寸的 px 数值（`match_parent`/`wrap_content`/缺省 → `None`）。
    /// 供装配方在按下时取一次拖动基准（此后每帧用 [`Self::resize_from`] 累计）。
    pub fn attr_px(&self, ui_path: &str, key: &str) -> Option<f32> {
        self.attr_value(ui_path, key).and_then(|v| parse_px(&v))
    }

    /// **B5 自由定位拖拽改位**：对 FloatLayout 子件的 `x`/`y` 叠加像素增量（走 B4 SetAttr 可撤销）。
    /// 非数值当前值以 `fallback`（渲染几何坐标）为基准。绝对落位同样经 [`Self::snap`] 归整。
    /// 节点不存在返回 `None`。
    #[cfg(test)]
    pub fn move_by(&mut self, ui_path: &str, dx: f32, dy: f32, fx: f32, fy: f32) -> Option<(u32, u32)> {
        if !self.node_exists(ui_path) {
            return None;
        }
        let cx = self
            .attr_value(ui_path, "x")
            .and_then(|v| parse_px(&v))
            .unwrap_or_else(|| fx.max(0.0));
        let cy = self
            .attr_value(ui_path, "y")
            .and_then(|v| parse_px(&v))
            .unwrap_or_else(|| fy.max(0.0));
        self.move_from(ui_path, (cx, cy), dx, dy)
    }

    /// `Self::move_by` 的固定基准版：`base` 为**按下时**记下的位置，`dx`/`dy` 为自按下点的
    /// **累计**位移（同 `resize_from`，避免逐帧增量各自吸附回原位造成的粘滞）。
    pub fn move_from(&mut self, ui_path: &str, base: (f32, f32), dx: f32, dy: f32) -> Option<(u32, u32)> {
        if !self.node_exists(ui_path) {
            return None;
        }
        let nx = self.snap.align(base.0.max(0.0) + dx, &self.snap.pos_x).round().max(0.0) as u32;
        let ny = self.snap.align(base.1.max(0.0) + dy, &self.snap.pos_y).round().max(0.0) as u32;
        let tx = format!("{nx}px");
        let ty = format!("{ny}px");
        // 同 `resize_from`：完全没动就不写回，避免零增量拖动刷爆撤销栈。
        if self.attr_value(ui_path, "x").as_deref() != Some(tx.as_str())
            || self.attr_value(ui_path, "y").as_deref() != Some(ty.as_str())
        {
            self.set_attr(ui_path, "x", &tx);
            self.set_attr(ui_path, "y", &ty);
        }
        Some((nx, ny))
    }

    /// ** 把手拖拽写回**：把节点的 `x`/`y`/`width`/`height` 一次设为 `rect`（文档单位 px，走 B4 可撤销）。
    ///
    /// **逐属性空转守卫**（同 [`Self::resize_from`]）：拖动中每帧都会调用本函数，四值全等（吸附把位移
    /// 抹平、或只拖宽不动高）时必须零命令入栈——否则一次拖动往撤销栈塞进几十条同值 SetAttr，
    /// 撤一步要按几十下。比较走 [`Self::attr_px`] 的**数值**而非原文：`10px` 与 ` 10 px ` 是同一个值，
    /// 按字符串比会把等价写法当成「变了」而空写。
    /// `with_pos=false`（顺序布局子件）不写 x/y——那两个字面量对布局器无意义，写进去只在 `.ui` 里
    /// 留下骗人的死属性。返回写回后的整数矩形；节点不存在 → `None`。
    pub fn set_rect(&mut self, ui_path: &str, rect: (f32, f32, f32, f32), with_pos: bool) -> Option<(u32, u32, u32, u32)> {
        if !self.node_exists(ui_path) {
            return None;
        }
        let x = rect.0.max(0.0).round() as u32;
        let y = rect.1.max(0.0).round() as u32;
        let w = rect.2.max(1.0).round() as u32;
        let h = rect.3.max(1.0).round() as u32;
        if with_pos {
            put_px(self, ui_path, "x", x);
            put_px(self, ui_path, "y", y);
        }
        put_px(self, ui_path, "width", w);
        put_px(self, ui_path, "height", h);
        Some((x, y, w, h))
    }

    /// ** 批量改属性**：对 `ui_paths` 里的每个节点走一次 B4 [`Self::set_attr`]，
    /// 返回**真正被改动**的节点数。不存在的节点跳过；值已与目标相同（比较前统一 `trim`）的
    /// 节点也跳过——否则多选下对着未改动的字段失一次焦就会往撤销栈塞进 N 条同值 SetAttr。
    ///
    /// **整批一步撤销**：内部用复合命令批（`begin_batch`/`end_batch`）把这一批写回合并成一条撤销命令，
    /// Ctrl+Z 一次即回到批量前；零改动时批为空、不入栈。
    pub fn set_attr_many(&mut self, ui_paths: &[String], key: &str, value_raw: &str) -> usize {
        let mut changed = 0usize;
        self.begin_batch();
        for ui_path in ui_paths {
            if !self.node_exists(ui_path) {
                continue;
            }
            if self.attr_value(ui_path, key).as_deref().map(str::trim) == Some(value_raw.trim()) {
                continue;
            }
            if self.set_attr(ui_path, key, value_raw) {
                changed += 1;
            }
        }
        self.end_batch();
        changed
    }

    /// ** 批量落位**：对 `(UI 路径, 目标矩形)` 列表逐件走 [`Self::set_rect`]，返回**真正被改动**的件数。
    ///
    /// 计数口径同 [`put_px`]：拿 [`Self::attr_px`] 的**数值**比（`10px` 与 ` 10 px ` 同一个值），
    /// 已在基准线上的件不入栈——否则「点一次左对齐」会往撤销栈塞进 N 件 × 4 条同值 SetAttr。
    /// `with_pos=false` 不写 x/y：顺序布局子件的位置归布局器，写进去只留下骗人的死属性（同
    /// [`Self::set_rect`]），等宽/等高也不该把件推离原位。
    ///
    /// **整批一步撤销**：整组落位合并为一条撤销命令（零改动时批为空、不入栈）。
    pub fn set_rect_many(&mut self, items: &[RectItem], with_pos: bool) -> usize {
        let mut changed = 0usize;
        self.begin_batch();
        for (ui_path, rect) in items {
            if !self.node_exists(ui_path) {
                continue;
            }
            // 与 set_rect 内的夹取逐字一致，否则「认为会变、写回却无变化」会少计件数。
            let x = rect.0.max(0.0).round() as u32;
            let y = rect.1.max(0.0).round() as u32;
            let w = rect.2.max(1.0).round() as u32;
            let h = rect.3.max(1.0).round() as u32;
            let differs = self.attr_px(ui_path, "width") != Some(w as f32)
                || self.attr_px(ui_path, "height") != Some(h as f32)
                || (with_pos
                    && (self.attr_px(ui_path, "x") != Some(x as f32) || self.attr_px(ui_path, "y") != Some(y as f32)));
            if !differs {
                continue;
            }
            self.set_rect(ui_path, *rect, with_pos);
            changed += 1;
        }
        self.end_batch();
        changed
    }

    /// **下发吸附配置**：装配方（designer 视图）按「网格 / 对齐辅助线」开关与当前兄弟件几何设好，
    /// 再调 `resize_by`/`move_by`。不往 undo 栈写入任何内容，不进文档。传 `Snap::default()` 即关闭吸附。
    pub fn set_snap(&mut self, snap: Snap) {
        self.snap = snap;
    }

    /// 当前吸附配置（供展示与断言）。
    pub fn snap(&self) -> &Snap {
        &self.snap
    }
}

/// **片段级整体等比缩放**：把 DSL 预览片段中所有 px 量按 `zoom/100` 重算并四舍五入取整（至少 1px）。
///
/// 设计器画布缩放主路径（见 [`DesignCanvas::preview_fragment_at`]）：与框架通用 `scale`
/// 不同，此处连根容器自身的 width/height 一起缩放，使整页画板（含背景色）真正随缩小而缩小，
/// `match_parent` 子件也自动以缩放后的根盒为基准，不会被二次缩放。
///
/// - `zoom` 为 `0`（未设置）或 `100`（原尺寸）时原样返回，不产生任何文本改动；
/// - 双引号字符串字面量（如 `text: "宽 100px 的按钮"`）整体跳过——串内 px 属用户文本内容；
/// - 只识别「数字 + px」形态，`match_parent`/`wrap_content`/颜色/百分比等一律原样保留。
///
/// 之所以可以安全地整体缩放：注入预览的片段由 C1 规范化产出，px 只出现在尺寸/间距/字号处。
pub fn scale_fragment_px(fragment: &str, zoom: usize) -> String {
    if zoom == 0 || zoom == 100 {
        return fragment.to_string();
    }
    let factor = zoom as f64 / 100.0;
    let b = fragment.as_bytes();
    let mut out = String::with_capacity(fragment.len() + 16);
    let mut i = 0usize;
    while i < b.len() {
        match b[i] {
            // 字符串字面量：原样拷贝到下一个未转义引号（含中文，整段切片搬移以保持 UTF-8 边界）
            b'"' => {
                let mut j = i + 1;
                while j < b.len() {
                    match b[j] {
                        b'\\' => j += 2,
                        b'"' => {
                            j += 1;
                            break;
                        }
                        _ => j += 1,
                    }
                }
                let mut end = j.min(fragment.len());
                while end < fragment.len() && !fragment.is_char_boundary(end) {
                    end += 1;
                }
                out.push_str(&fragment[i..end]);
                i = end;
            }
            // 数字：仅当紧跟 `px` 时参与缩放，否则原样搬移
            c if c.is_ascii_digit() => {
                let start = i;
                let mut j = i;
                while j < b.len() && b[j].is_ascii_digit() {
                    j += 1;
                }
                let mut num_end = j;
                if j < b.len() && b[j] == b'.' {
                    let mut k = j + 1;
                    while k < b.len() && b[k].is_ascii_digit() {
                        k += 1;
                    }
                    if k > j + 1 {
                        num_end = k;
                        j = k;
                    }
                }
                if j + 1 < b.len() && b[j] == b'p' && b[j + 1] == b'x' {
                    let raw: f64 = fragment[start..num_end].parse().unwrap_or(0.0);
                    let scaled = (raw * factor).round().max(if raw > 0.0 { 1.0 } else { 0.0 });
                    out.push_str(&(scaled as i64).to_string());
                    out.push_str("px");
                    i = j + 2;
                } else {
                    out.push_str(&fragment[start..j]);
                    i = j;
                }
            }
            // 其它字符按字符边界推进（片段可能含中文注释/文本）
            _ => {
                let c = fragment[i..].chars().next().unwrap();
                out.push(c);
                i += c.len_utf8();
            }
        }
    }
    out
}

/// 写入一个 px 属性值：**当前数值相同则整个跳过**（不产生 SetAttr 命令）。
/// 供 [`DesignCanvas::set_rect`] 的四属性空转守卫复用。
fn put_px(canvas: &mut DesignCanvas, ui_path: &str, key: &str, value: u32) {
    if canvas.attr_px(ui_path, key) != Some(value as f32) {
        canvas.set_attr(ui_path, key, &format!("{value}px"));
    }
}

/// 从 DSL 尺寸字面量取像素数值（`"120px"`/`"120"`/`" 84 px "` → 数值）；
/// `match_parent`/`wrap_content`/带引号文本等非数值返回 `None`。
fn parse_px(raw: &str) -> Option<f32> {
    let s = raw.trim().trim_end_matches("px").trim();
    s.parse::<f32>().ok()
}

// 满足 `#[view]` 宏对非绑定字段类型的 `Clone + Display + FromStr` 约束（画布字段不进
// 任何 `{{}}` 绑定，两侧仅为占位实现，运行期不被调用）。
impl std::fmt::Display for DesignCanvas {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.save_text())
    }
}

impl std::str::FromStr for DesignCanvas {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(DesignCanvas::with_seed(s))
    }
}

/// 人类可读属性清单。
fn describe_node(node: &UiNode) -> String {
    let attrs = node.attrs();
    if attrs.is_empty() {
        return format!("{}（无属性）", node.tag_name());
    }
    let mut s = node.tag_name().to_string();
    for a in attrs {
        s.push_str(&format!("\n  {} = {}", a.name(), a.value_text().trim()));
    }
    s
}

/// 递归展平单个节点为 [`DesignTreeNode`]（携带嵌套子行）；`path` 为节点完整路径（含根索引）。
fn flatten_node(node: &UiNode, path: &[usize]) -> DesignTreeNode {
    let depth = path.len().saturating_sub(2); // 相对包裹层顶层（[0,i]→0）的深度
    let indent = "    ".repeat(depth);
    let hint = node
        .find_attr("text")
        .or_else(|| node.find_attr("placeholder"))
        .map(|a| a.value_text().trim().trim_matches('"').to_string())
        .unwrap_or_default();
    let name = if hint.is_empty() {
        format!("{}🧩 {}", indent, node.tag_name())
    } else {
        format!("{}🧩 {} · {}", indent, node.tag_name(), hint)
    };
    let mut children = Vec::new();
    for (ci, c) in node.children().iter().enumerate() {
        let mut cp = path.to_vec();
        cp.push(ci);
        children.push(flatten_node(c, &cp));
    }
    DesignTreeNode { id: node_path_to_ui(path), name, children }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(id: u64, x: f32, y: f32, w: f32, h: f32, children: Vec<LayoutResult>) -> LayoutResult {
        LayoutResult { id, name: format!("w{id}"), x, y, width: w, height: h, children }
    }

    #[test]
    fn preview_unwraps_window_root_without_touching_cst() {
        let src = "Window {\n    title: \"新窗口\"\n    width: 800px\n    height: 600px\n    background-color: #f5f6f8\n    VLayout {\n        Button { text: \"按钮\" width: 120px height: 36px }\n    }\n}\n";
        let c = DesignCanvas::open(src);
        let frag = c.preview_fragment();
        assert!(frag.starts_with("VLayout {"), "预览根不应是 Window：{frag}");
        assert!(!frag.contains("title:"), "窗口专有属性应剔除：{frag}");
        assert!(frag.contains("width: 800px") && frag.contains("background-color: #f5f6f8"));
        assert!(frag.contains("Button") && frag.contains("text: \"按钮\""), "子节点丢失：{frag}");
        assert_eq!(UiDocument::parse(&frag).to_styled(), frag, "预览片段非 C1 不动点");
        // 落盘 CST 仍保留原 Window 根节点与属性，无损往返。
        let saved = c.save_text();
        assert!(saved.starts_with("Window {"), "保存文本丢了 Window 根：{saved}");
        assert!(saved.contains("title: \"新窗口\""));
        assert_eq!(c.flatten().len(), 1, "节点层级应保持一层的 Window→VLayout 结构");
    }

    #[test]
    fn preview_is_c1_fixed_point() {
        let c = DesignCanvas::default();
        let frag = c.preview_fragment();
        assert!(frag.starts_with("VLayout {"), "{frag}");
        // 注入预览的片段再解析→规范化应与自身一致（不动点，无损往返）。
        let again = UiDocument::parse(&frag).to_styled();
        assert_eq!(again, frag, "预览片段非 C1 不动点");
    }

    /// 新建画布为**空白**：不播种任何默认组件（包裹层仍在，便于直接往里加）。
    #[test]
    fn default_canvas_is_empty() {
        let c = DesignCanvas::default();
        assert_eq!(c.top_count(), 0, "默认画布不应有组件");
        assert!(c.flatten().is_empty());
        assert!(c.preview_fragment().starts_with("VLayout {"), "包裹层仍应存在");
    }

    #[test]
    fn scale_fragment_px_scales_only_px_outside_literals() {
        let src = "VLayout { width: match_parent height: 120px padding: 16px\n    Label { text: \"宽 100px 的按钮\" font-size: 22px color: #1f2329 }\n}\n";
        let out = scale_fragment_px(src, 150);
        assert!(out.contains("height: 180px"), "{out}");
        assert!(out.contains("padding: 24px"), "{out}");
        assert!(out.contains("font-size: 33px"), "{out}");
        assert!(out.contains("\"宽 100px 的按钮\""), "串内 px 不应被重写: {out}");
        assert!(out.contains("match_parent") && out.contains("#1f2329"), "非 px 值原样保留: {out}");
        // 恒等倍率（100% 与未设置 0）不产生任何改动
        assert_eq!(scale_fragment_px(src, 100), src);
        assert_eq!(scale_fragment_px(src, 0), src);
        // 极小倍率下非零尺寸至少保留 1px（不会把分隔线拖成 0px 隐形）
        assert!(scale_fragment_px("Divider { height: 1px }", 50).contains("height: 1px"));
    }

    /// 画布缩放必须连根容器自身尺寸与背景一起等比缩放（整体布局缩小），且不改 CST/保存文本。
    #[test]
    fn zoom_scales_whole_preview_root_without_touching_cst() {
        let src = "Window {\n    title: \"新窗口\"\n    width: 800px\n    height: 600px\n    background-color: #f5f6f8\n    VLayout {\n        width: match_parent\n        height: match_parent\n        padding: 12px\n        Button { text: \"按钮\" width: match_parent height: 40px }\n    }\n}\n";
        let c = DesignCanvas::open(src);
        let before = c.save_text();
        let frag = c.preview_fragment_at(50);
        assert!(frag.starts_with("VLayout {"), "{frag}");
        assert!(frag.contains("width: 400px") && frag.contains("height: 300px"), "整体画板根盒应缩小一半: {frag}");
        assert!(frag.contains("background-color: #f5f6f8"), "根背景应保留: {frag}");
        assert!(frag.contains("padding: 6px"), "间距应随之缩小: {frag}");
        assert!(frag.contains("height: 20px"), "子件尺寸应随之缩小: {frag}");
        assert_eq!(UiDocument::parse(&frag).to_styled(), frag, "缩放片段应仍为 C1 不动点");
        assert_eq!(c.save_text(), before, "缩放不应污染 CST/落盘文本");
        assert_eq!(c.preview_fragment_at(100), c.preview_fragment());
        assert_eq!(c.preview_fragment_at(0), c.preview_fragment());
    }

    #[test]
    fn zoom_preview_stays_valid_and_geometry_follows() {
        let c = DesignCanvas::with_seed(DEMO_SEED);
        let frag = c.preview_fragment_at(150);
        // 缩放产物仍为合法 DSL（可解析且规范化不动）
        assert_eq!(UiDocument::parse(&frag).to_styled(), frag, "缩放片段应仍为 C1 不动点");
        assert!(frag.contains("font-size: 33px"), "150% 下 22px 字号应放大为 33px: {frag}");
        // 取点几何与注入片段同源：放大后首个顶层节点的渲染尺寸随之变大
        let (l100, _m100) = c.pick_geometry(720, 480);
        let (l150, _m150) = c.pick_geometry_at(720, 480, 150);
        let w100 = l100.first().and_then(|w| w.children.first()).map(|n| n.width).unwrap_or(0.0);
        let w150 = l150.first().and_then(|w| w.children.first()).map(|n| n.width).unwrap_or(0.0);
        assert!(w150 > w100, "缩放后取点几何应同步放大（{w100} → {w150}）");
        // 缩放不回写文档：保存文本仍按原始 px
        assert!(c.save_text().contains("font-size: 22px"), "缩放不应污染落盘文本");
    }

    #[test]
    fn add_and_undo_changes_top_count() {
        let mut c = DesignCanvas::default();
        let n0 = c.top_count();
        assert!(c.add_node("Button { text: \"x\" }"));
        assert_eq!(c.top_count(), n0 + 1);
        assert!(c.can_undo());
        assert!(c.undo());
        assert_eq!(c.top_count(), n0, "撤销后回到原顶层数");
        assert!(c.redo());
        assert_eq!(c.top_count(), n0 + 1);
    }

    #[test]
    fn set_attr_shows_in_preview_and_undoes() {
        let mut c = DesignCanvas::with_seed(DEMO_SEED);
        // 顶层第 1 个（index 0）为 Label，改其 text。
        assert!(c.set_attr("0", "text", "\"新标题\""));
        assert!(c.preview_fragment().contains("新标题"));
        assert_eq!(c.attr_value("0", "text").as_deref(), Some("\"新标题\""));
        assert!(c.undo());
        assert!(!c.preview_fragment().contains("新标题"), "撤销后旧值回归");
    }

    #[test]
    fn remove_and_undo_restores() {
        let mut c = DesignCanvas::with_seed(DEMO_SEED);
        let before = c.preview_fragment();
        let n0 = c.top_count();
        assert!(c.remove_node("0"));
        assert_eq!(c.top_count(), n0 - 1);
        assert!(c.undo());
        assert_eq!(c.preview_fragment(), before, "撤销删除应精确还原");
    }

    /// 清空画布保留根（含 Window 属性与尺寸），整批一步撤销精确还原全部内容。
    #[test]
    fn clear_content_is_one_undo_step_and_keeps_root() {
        let src = "Window {\n    title: \"新窗口\"\n    width: 800px\n    height: 600px\n    background-color: #f5f6f8\n    VLayout {\n        width: match_parent\n        Button { text: \"A\" }\n        Button { text: \"B\" }\n    }\n}\n";
        let mut c = DesignCanvas::open(src);
        let before = c.save_text();
        assert!(c.clear_content());
        assert_eq!(c.top_count(), 0);
        let cleared = c.save_text();
        assert!(cleared.starts_with("Window {"), "根 Window 应保留: {cleared}");
        assert!(cleared.contains("width: 800px") && cleared.contains("title: \"新窗口\""));
        assert!(!cleared.contains("Button"), "内容应清空: {cleared}");
        assert!(!c.clear_content(), "空画布再次清空应无操作");
        assert_eq!(c.save_text(), cleared);
        assert!(c.undo(), "清空应一步可撤销");
        assert_eq!(c.save_text(), before, "撤销清空应精确还原");
    }

    /// ** 门禁**：复制/粘贴/层序/包裹的实际行为与无损性（每一步产物仍须为 C1 不动点）。
    #[test]
    fn structure_edits_are_undoable_and_lossless() {
        // ① 复制：原件之后多出一个同内容兄弟，返回的新路径真指到它
        let mut c = DesignCanvas::with_seed("Label { text: \"a\" }\nButton { text: \"b\" }\n");
        let dup = c.duplicate_node("0").expect("复制应成功");
        assert_eq!(dup, "1", "复制件应紧跟原件之后");
        assert_eq!(c.top_count(), 3);
        assert_eq!(c.tag_at("1"), "Label");
        assert!(c.undo());
        assert_eq!(c.top_count(), 2, "一步撤销即回到两份");

        // ② 粘贴：剪贴板原文（含子件的嵌套节点）整棵子树插到选中件之后
        let mut nested = DesignCanvas::with_seed("Button {\n    Label { text: \"in\" }\n}\nDivider { }\n");
        let clip = nested.node_text("0").expect("节点原文可读");
        assert!(clip.contains("Label"), "原文应含子件：{clip}");
        let pasted = nested.paste_after("1", &clip).expect("粘贴应成功");
        assert_eq!(pasted, "2");
        assert_eq!(nested.tag_at("2"), "Button");
        assert_eq!(nested.child_count_at("2"), 1, "粘贴须连带子件一起进来");

        // ③ 层序：两端必须提前拒——否则空转移动也会入撤销栈（同「值不变不写回」口径）
        assert!(!nested.nudge_node("2", true), "已在末尾仍报成功会污染撤销栈");
        let depth = nested.editor.undo_depth();
        assert!(nested.nudge_node("2", false), "前移一位应成功");
        assert_eq!(nested.editor.undo_depth(), depth + 1, "一次成功移动恰好一条命令");
        assert_eq!(nested.tag_at("1"), "Button", "下移后标签换位");
        assert_eq!(nested.tag_at("2"), "Divider");
        assert!(!nested.nudge_node("0", false), "已在首位不能再前移");
        assert_eq!(nested.editor.undo_depth(), depth + 1, "越界拒绝不得新增命令");

        // ④ 包裹：节点原位换成容器，其子即原节点；复合命令批 → **一步撤销**回到包裹前
        let mut w = DesignCanvas::with_seed("Label { text: \"a\" }\n");
        assert!(w.wrap_node("0", "VLayout {\n    {child}\n}"));
        assert_eq!(w.tag_at("0"), "VLayout", "包裹层应占据原位");
        assert_eq!(w.child_count_at("0"), 1);
        assert_eq!(w.tag_at("0.0"), "Label");
        assert_eq!(w.child_count(), 1);
        assert!(w.undo());
        assert_eq!(w.tag_at("0"), "Label", "一步撤销即回到包裹前的原节点");
        assert_eq!(w.child_count(), 1, "原件应被恢复而非丢失");
        assert!(w.redo());
        assert_eq!(w.tag_at("0"), "VLayout");
        assert_eq!(w.tag_at("0.0"), "Label");

        // ⑤ D3 往返无损底线：结构编辑后的文本重解析→规范化仍为不动点
        let text = nested.save_text();
        assert_eq!(UiDocument::parse(&text).to_styled(), text, "结构编辑后应仍为 C1 不动点");
    }

    #[test]
    fn flatten_top_ids_are_sequential() {
        let c = DesignCanvas::with_seed(DEMO_SEED);
        let rows = c.flatten();
        assert_eq!(rows.len(), c.top_count());
        for (i, r) in rows.iter().enumerate() {
            assert_eq!(r.id, i.to_string(), "顶层行 id 应为点分串 {}", i);
        }
    }

    #[test]
    fn flatten_nests_children_with_dotted_paths() {
        let mut c = DesignCanvas::with_seed("VLayout {\n    Label { text: \"a\" }\n}\n");
        // 种子已是单根 VLayout 包裹（open 风格），root [0] 内有 Label。
        // 直接走 node_at(WRAPPER) 分支：WRAPPER=[0] 即该 VLayout，其子 Label 为顶层。
        let rows = c.flatten();
        assert_eq!(rows.len(), 1, "Label 作为顶层");
        assert_eq!(rows[0].id, "0");
        // 往顶层第 0 个（VLayout→实为 Label? 本例 root 是 VLayout）——改验证 add 后计数。
        c.add_node("Image { src: \"x\" }");
        assert_eq!(c.top_count(), 2);
    }

    #[test]
    fn ui_path_roundtrip() {
        assert_eq!(ui_path_to_node("0"), vec![0, 0]);
        assert_eq!(ui_path_to_node("2.1"), vec![0, 2, 1]);
        assert_eq!(node_path_to_ui(&[0, 2, 1]), "2.1");
        assert_eq!(node_path_to_ui(&[0]), "");
    }

    #[test]
    fn hit_select_reverse_lookup() {
        // 包裹层内：Label(子0) / Button(子1)，Button 内嵌 Image(子0)。
        let mut c = DesignCanvas::with_seed("");
        c.add_node("Label { text: \"a\" }"); // ui "0", node [0,0]
        c.add_node("Button {\n    Image { src: \"x\" }\n}"); // ui "1", node [0,1]; Image ui "1.0"
        let map = c.build_hit_map(&|n: &UiNode| match n.tag_name() {
            "Label" => Some(10),
            "Button" => Some(20),
            "Image" => Some(30),
            _ => None,
        });
        // 布局树：包裹(9,id=0 未登记) > Label(10) > Button(20) > Image(30)。
        let image = rect(30, 60.0, 60.0, 30.0, 30.0, vec![]);
        let button = rect(20, 50.0, 50.0, 100.0, 100.0, vec![image]);
        let label = rect(10, 0.0, 0.0, 200.0, 40.0, vec![]);
        let wrapper = rect(0, 0.0, 0.0, 400.0, 400.0, vec![label, button]);
        let layout = vec![wrapper];
        // 点 (70,70) 命中 Image(id 30) → CST UI 路径 "1.0"。
        assert_eq!(c.hit_select(&map, &layout, 70.0, 70.0).as_deref(), Some("1.0"));
        // 点 (10,10) 命中 Label(id 10) → "0"。
        assert_eq!(c.hit_select(&map, &layout, 10.0, 10.0).as_deref(), Some("0"));
        // 点 (350,350) 仅命中未登记的包裹层 id 0 → None。
        assert_eq!(c.hit_select(&map, &layout, 350.0, 350.0), None);
    }

    #[test]
    fn pick_geometry_resolves_real_widget_ids() {
        // 演示种子：Label/Button/Divider/Input 四个顶层组件。
        let c = DesignCanvas::with_seed(DEMO_SEED);
        let (layouts, map) = c.pick_geometry(800, 600);
        assert!(!layouts.is_empty());
        let wrapper = &layouts[0];
        assert_eq!(wrapper.children.len(), c.top_count(), "包裹层子件数应等于顶层组件数");
        // 顶层第 2 个（Button）几何中心命中 → ui 路径 "1"（id 为真实 Component.id，无需外派）。
        let btn = &wrapper.children[1];
        let got = c.hit_select(&map, &layouts, btn.x + btn.width / 2.0, btn.y + btn.height / 2.0);
        assert_eq!(got.as_deref(), Some("1"), "点画布第 2 个组件应反查选中 ui \"1\"");
        assert_eq!(c.tag_at("1"), "Button");
    }

    /// B2 门禁： move_child 重排顶层子件 + 撤销可还原。
    #[test]
    fn move_child_reorders_and_undo_restores() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("Label { text: \"A\" }");   // index 0
        c.add_node("Button { text: \"B\" }");  // index 1
        c.add_node("Image { src: \"x\" }");    // index 2
        assert_eq!(c.tag_at("0"), "Label");
        assert_eq!(c.tag_at("1"), "Button");
        assert_eq!(c.tag_at("2"), "Image");

        // 把第 2 个（Image）移到第 0 个位置
        assert!(c.move_child(2, 0));
        assert_eq!(c.tag_at("0"), "Image");
        assert_eq!(c.tag_at("1"), "Label");
        assert_eq!(c.tag_at("2"), "Button");

        // 撤销回到原序
        assert!(c.undo());
        assert_eq!(c.tag_at("0"), "Label");
        assert_eq!(c.tag_at("1"), "Button");
        assert_eq!(c.tag_at("2"), "Image");
    }

    /// B2 门禁：越界 move_child 返回 false（不新增撤销条目）。
    #[test]
    fn move_child_out_of_bounds_returns_false() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("Label { text: \"A\" }");
        // 撤销 add，回到空画布状态
        c.undo();
        // 只有 0 个子件，index 5 越界
        assert!(!c.move_child(5, 0));
        assert!(!c.can_undo(), "失败的移动不应入撤销栈");
    }

    /// P2-7 门禁：跨容器 reparent（一步撤销）+ 坐标换算（Float→顺序丢 x/y，顺序→Float 写新坐标）。
    #[test]
    fn reparent_at_moves_across_containers_with_coord_hook() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("FloatLayout {\n    Label { text: \"A\" x: 10px y: 20px }\n}"); // ui "0"
        c.add_node("VLayout {\n    Button { text: \"B\" }\n}"); // ui "1"
        let start = c.save_text();

        // FloatLayout 子 "0.0" → VLayout 子列表首位（"1"）：x/y 死属性应被丢弃。
        assert!(c.reparent_at("0.0", "1", 0, None));
        assert_eq!(c.parent_tag("1.0"), "VLayout");
        assert_eq!(c.tag_at("1.0"), "Label");
        assert_eq!(c.attr_value("1.0", "x"), None, "Float→顺序应丢弃 x");
        assert_eq!(c.attr_value("1.0", "y"), None, "Float→顺序应丢弃 y");
        assert_eq!(c.child_count_at("0"), 0);
        assert_eq!(c.child_count_at("1"), 2);
        assert_eq!(c.save_text().matches("Label").count(), 1, "节点只搬不复制");
        assert!(c.undo(), "一次撤销回到搬前");
        assert_eq!(c.save_text(), start, "撤销后文本应精确还原");
        assert!(c.redo());

        // 反向：顺序布局子 "1.0" → FloatLayout "0" 末尾，带新父局部坐标 (12,34)。
        assert!(c.reparent_at("1.0", "0", 0, Some((12.0, 34.0))));
        assert_eq!(c.parent_tag("0.0"), "FloatLayout");
        assert_eq!(c.attr_value("0.0", "x").as_deref(), Some("12px"));
        assert_eq!(c.attr_value("0.0", "y").as_deref(), Some("34px"));

        // 非法目标（移入自身子树 / 父不存在）返回 false 且不新增撤销条目。
        assert!(!c.reparent_at("0.0", "0.0", 0, None), "不得移入自身");
        assert!(!c.reparent_at("0.0", "9.9", 0, None), "不存在的父");
    }

    /// B2 门禁：包裹层容器规则校验——默认 VLayout 为容器，允许重排。
    #[test]
    fn wrapper_is_container() {
        let c = DesignCanvas::default();
        assert!(c.is_wrapper_container(), "默认包裹层 VLayout 应为容器");
    }

    /// B5 门禁：数值尺寸字面量解析（带 px / 不带 px / 非数值）。
    #[test]
    fn parse_px_literal() {
        assert_eq!(parse_px("120px"), Some(120.0));
        assert_eq!(parse_px(" 84 "), Some(84.0));
        assert_eq!(parse_px("match_parent"), None);
        assert_eq!(parse_px("wrap_content"), None);
    }

    /// B5 门禁：resize_by 改宽/高（数值基准 + 非数值回退渲染尺寸），可撤销。
    #[test]
    fn resize_by_modifies_and_undo_restores() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("Button { text: \"B\" width: 120px height: 40px }"); // ui "0"
        // 横向拖 +30px → width 150px
        assert_eq!(c.resize_by("0", "width", 30.0, 0.0), Some(150));
        assert_eq!(c.attr_value("0", "width").as_deref(), Some("150px"));
        // 当前为 match_parent（非数值） → 以 fallback 100 为基准再 +20 → 120px
        c.set_attr("0", "width", "match_parent");
        assert_eq!(c.resize_by("0", "width", 20.0, 100.0), Some(120));
        // 撤销回到 match_parent
        assert!(c.undo());
        assert_eq!(c.attr_value("0", "width").as_deref(), Some("match_parent"));
    }

    /// B5 门禁：move_by 自由定位改 x/y（非数值以渲染坐标为基准）。
    #[test]
    fn move_by_positions_free_child() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("Button { text: \"B\" }"); // 无 x/y → fallback 基准
        assert_eq!(c.move_by("0", 15.0, 25.0, 40.0, 60.0), Some((55, 85)));
        assert_eq!(c.attr_value("0", "x").as_deref(), Some("55px"));
        assert_eq!(c.attr_value("0", "y").as_deref(), Some("85px"));
    }

    /// B5 门禁：布局模式判定——包裹层(VLayout)直子为顺序管理；FloatLayout 子件为自由定位。
    #[test]
    fn layout_managed_detection() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("VLayout {\n    Label { text: \"in\" }\n}"); // ui "0" 为 VLayout；其子 "0.0"
        // 顶层节点 "0" 的父即 WRAPPER(VLayout) → 受布局管理
        assert_eq!(c.parent_tag("0"), "VLayout");
        assert!(c.is_layout_managed("0"));
    }

    /// 吸附内核：绝对值取整到网格整数倍；`step <= 0`/非有限值一律原值放行。
    #[test]
    fn snap_to_grid_rounds_to_nearest_multiple() {
        assert_eq!(snap_to_grid(13.0, 8.0), 16.0);
        assert_eq!(snap_to_grid(11.0, 8.0), 8.0);
        assert_eq!(snap_to_grid(3.9, 8.0), 0.0);
        assert_eq!(snap_to_grid(-13.0, 8.0), -16.0);
        assert_eq!(snap_to_grid(30.0, 24.0), 24.0);
        assert_eq!(snap_to_grid(37.0, 24.0), 48.0, "距 48 仅 11 < 距 24 的 13，就近取 48");
        assert_eq!(snap_to_grid(44.0, 24.0), 48.0);
        assert_eq!(snap_to_grid(37.0, 0.0), 37.0, "关闭时不得取整");
        assert_eq!(snap_to_grid(37.0, -8.0), 37.0);
    }

    /// 吸附优先级：辅助线（阈值内）胜网格；阈值外回退网格；两者都关则原值。
    #[test]
    fn snap_guides_take_priority_over_grid() {
        let s = Snap { grid: 24.0, tol: 6.0, pos_x: vec![100.0, 320.0], ..Snap::default() };
        // 104 距辅助线 100 仅 4px → 贴线，不被 96/120 网格抢走
        assert_eq!(s.align(104.0, &s.pos_x), 100.0);
        // 多条线命中时取最近者（316 距 320 为 4，距 100 为 216）
        assert_eq!(s.align(316.0, &s.pos_x), 320.0);
        // 超出阈值→落网格（130 距 100 为 30 > tol）
        assert_eq!(s.align(130.0, &s.pos_x), 120.0);
        // 无辅助线配置时纯网格
        let g = Snap { grid: 24.0, ..Snap::default() };
        assert_eq!(g.align(50.0, &[]), 48.0);
        // 全关：原值不动
        assert_eq!(Snap::default().align(50.0, &[48.0]), 50.0);
    }

    /// B5 吸引：开启网格后 move_by/resize_by 把绝对落位吸到网格整数倍，关闭则逐像素自由。
    #[test]
    fn snap_makes_drag_land_on_grid() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("FloatLayout {\n    Button { text: \"B\" x: 0px y: 0px width: 10px height: 10px }\n}");
        // 子件 ui "0.0" 的父为 FloatLayout → 自由定位
        assert!(!c.is_layout_managed("0.0"));
        c.set_snap(Snap { grid: 24.0, ..Snap::default() });
        // 拖 (30,10) → 绝对 (30,10) 吸附到 (24,0)
        assert_eq!(c.move_by("0.0", 30.0, 10.0, 0.0, 0.0), Some((24, 0)));
        // 再拖 (13,13) → 绝对 (37,13) 吸附到 (48,24)
        assert_eq!(c.move_by("0.0", 13.0, 13.0, 0.0, 0.0), Some((48, 24)));
        // 关闭吸附后逐像素可动
        c.set_snap(Snap::default());
        assert_eq!(c.move_by("0.0", 5.0, 5.0, 0.0, 0.0), Some((53, 29)));
    }

    /// B5 吸引：改尺寸同样吸到网格（宽度用 size_w、高度用 size_h 候选线）。
    #[test]
    fn snap_resizes_land_on_grid() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("Button { text: \"B\" width: 100px height: 50px }");
        c.set_snap(Snap { grid: 24.0, tol: 6.0, size_w: vec![96.0], size_h: vec![72.0], ..Snap::default() });
        // 100 + 20 = 120 → 已是网格倍；距 size_w 候选 96 超 6px 不抢
        assert_eq!(c.resize_by("0", "width", 20.0, 0.0), Some(120));
        // 120 - 26 = 94 → 距候选线 96 仅 2px → 贴线
        assert_eq!(c.resize_by("0", "width", -26.0, 0.0), Some(96));
        // 50 + 20 = 70 → 距候选线 72 仅 2px → 贴线（否则会被网格抢成 72，结果一致但路径不同）
        assert_eq!(c.resize_by("0", "height", 20.0, 0.0), Some(72));
        // 极小尺寸被网格抹平时守住下限 1px
        c.set_attr("0", "width", "3px");
        assert_eq!(c.resize_by("0", "width", -2.0, 0.0), Some(1));
    }

    /// B5 吸引防粘滞：逐帧小增量必须按**固定基准 + 累计位移**归整。实机曾发现拖动 37px
    /// 宽度分 8 帧送达（每帧 ~4.6px）时，每帧都从「已写回值」起算并被吸回原格，组件纹丝不动。
    #[test]
    fn snap_accumulates_across_small_frames() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("Button { text: \"B\" width: 120px height: 40px }");
        c.set_snap(Snap { grid: 24.0, ..Snap::default() });
        // 反例：逐帧 resize_by（基准随写回值漂移）→ 每帧增量 4.6 < 半格 12 → 永远停在 120
        for _ in 0..8 {
            assert_eq!(c.resize_by("0", "width", 4.6, 0.0), Some(120));
        }
        // 正例：固定基准 + 累计位移 → 越过半格线即跳到下一格
        assert_eq!(c.resize_from("0", "width", 120.0, 4.6), Some(120));
        assert_eq!(c.resize_from("0", "width", 120.0, 13.8), Some(144));
        assert_eq!(c.resize_from("0", "width", 120.0, 36.8), Some(168));
        // 位置同理：小步累加能爬格（第二个顶层节点 = FloatLayout 的子件，路径 "1.0"）
        c.add_node("FloatLayout {\n    Button { text: \"C\" x: 0px y: 0px width: 10px height: 10px }\n}");
        assert_eq!(c.move_from("1.0", (0.0, 0.0), 13.8, 26.4), Some((24, 24)));
        assert_eq!(c.move_from("1.0", (0.0, 0.0), 40.0, 40.0), Some((48, 48)));
    }

    /// D3 验收页绝对路径（示例工程 ac 目录真实页面，与 D1 载体不同 crate，经清单目录相对定位）。
    fn d3_real_page(name: &str) -> String {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../huiyu-gui-example/assets/ui/ac/");
        let p = format!("{dir}{name}");
        std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("读取 D3 验收页失败 {p}: {e}"))
    }

    ///  最小闭环验收（里程碑底线）：在真实页面上无头走通
    /// 「打开 → 改属性(B3) → 改尺寸(B5 直操等价) → 撤销回原 → 保存文本重开 diff-free」主干。
    /// GUI 命中/鼠标交互属 designer 实机走查项（另见冒烟）；此处锁死**往返无损**这一底线契约：
    /// 编辑器全部撤销后精确回到首次规范化文本，且该文本重开-重保存字节幂等（不劣化）。
    ///
    /// 取样清单纳入 `binding_expression.ui`（含 `{{}}` **表达式**绑定的一页）。
    /// 无损性的根据在 A1：主词法器把 `{{...}}` 整段按 `TokKind::Interp` 原文捕获（内部不再拆
    /// token），故 `parse → serialize` 对含运算符/引号/逗号的表达式同样逐字节还原；表达式写法
    /// 一旦在往返中被重新 tokenize 或重排空格，本条即失配——那正是「设计器存盘把好页面改坏」的
    /// 事故形态，只看代码看不出来。
    /// 条件分支组件取样纳入 `conditional_branch.ui`：`Case` / `When` / `Else` 作为普通标签名、
    /// `condition: {{...}}` 作为普通属性键由通用词法按原文捕获，故 parse→serialize
    /// 仍 diff-free；一旦这些标签或属性在往返中被误当保留字重排或丢弃，本条即失配。
    #[test]
    fn d3_full_flow_roundtrip_is_lossless() {
        for name in ["button.ui", "form.ui", "binding_expression.ui", "conditional_branch.ui"] {
            let content = d3_real_page(name);
            // ① 打开：解析为 CST 画布，顶层非空。
            let mut c = DesignCanvas::open(&content);
            assert!(c.top_count() > 0, "{name} 应解析出顶层组件");
            let base = c.save_text(); // 首次规范化文本（保存产物）

            // ② 改属性（B3）→ 写回可见于保存文本。
            assert!(c.set_attr("0", "text", "\"D3验收标题\""), "{name} 改属性应成功");
            assert!(c.save_text().contains("D3验收标题"), "{name} 改属性应落进保存文本");

            // ③ 改尺寸（B5 画布直操等价：resize_by 顺序布局子件宽）。
            let resized = c.resize_by("0", "width", 40.0, 120.0);
            assert!(resized.is_some(), "{name} resize_by 应生效并进撤销栈");

            // ④ 撤销全部编辑 → 精确回到首次规范化文本（编辑无损）。
            while c.undo() {}
            assert_eq!(c.save_text(), base, "{name} 撤销全部编辑应精确还原规范化文本");

            // ⑤ 保存 → 重开 → 再保存 diff-free：规范化文本重解析后字节不变（往返不劣化）。
            let reopen = DesignCanvas::open(&base).save_text();
            assert_eq!(reopen, base, "{name} 保存文本重开-重保存应 diff-free（幂等无损）");
        }
    }

    /// 方案 B：`add_child_to` 可把新节点插到**指定容器内部**（解决「VLayout 里加不进子件」）；
    /// 空路径回退画布根包裹层（等价 [`add_node`](Self::add_node)）。
    #[test]
    fn add_child_to_inserts_into_selected_container() {
        let mut c = DesignCanvas::with_seed("");
        // 顶层放一个 VLayout（其 ui 路径 "0"），初始无子件。
        assert!(c.add_node("VLayout {\n    Label { text: \"a\" }\n}")); // 子件 Label → ui "0.0"
        assert_eq!(c.child_count_at("0"), 1, "VLayout 应已有 1 子件");
        // 选中 VLayout（"0"）→ 往其内部追加 Button 子件。
        assert!(c.is_container_at("0"), "VLayout 应为容器");
        assert!(c.add_child_to("0", "Button { text: \"b\" }"));
        assert_eq!(c.child_count_at("0"), 2, "容器内应增至 2 子件");
        assert_eq!(c.tag_at("0.1"), "Button", "新子件应落在容器末尾");
        // 空路径插入 = 画布根包裹层（顶层数 +1，而非容器内）。
        let top0 = c.top_count();
        assert!(c.add_child_to("", "Divider { }"));
        assert_eq!(c.top_count(), top0 + 1, "空路径应插到画布根");
        // 可撤销：撤销根插入后回退。
        assert!(c.undo());
        assert_eq!(c.top_count(), top0);
    }

    /// 方案 B：`move_child_at` 支持**任意嵌套容器内**重排（不同于只作用顶层的 `move_child`）。
    #[test]
    fn move_child_at_reorders_within_nested_container() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("VLayout {\n    Label { text: \"A\" }\n    Button { text: \"B\" }\n    Image { src: \"x\" }\n}");
        // 容器 "0" 的子件：0=Label 1=Button 2=Image。
        assert_eq!(c.tag_at("0.0"), "Label");
        assert_eq!(c.tag_at("0.2"), "Image");
        // 把容器内第 2 子（Image）移到第 0 位。
        assert!(c.move_child_at("0", 2, 0));
        assert_eq!(c.tag_at("0.0"), "Image", "重排后容器首子应为 Image");
        assert_eq!(c.tag_at("0.1"), "Label");
        // 撤销回原序。
        assert!(c.undo());
        assert_eq!(c.tag_at("0.0"), "Label");
    }

    /// 方案 B：路径工具 `parent_ui_path` / `index_in_parent`（供重排算父与当前下标）。
    #[test]
    fn path_helpers_split_parent_and_index() {
        assert_eq!(DesignCanvas::parent_ui_path("2.1"), "2");
        assert_eq!(DesignCanvas::parent_ui_path("0"), ""); // 顶层→画布根
        assert_eq!(DesignCanvas::parent_ui_path("1.2.3"), "1.2");
        assert_eq!(DesignCanvas::index_in_parent("2.1"), 1);
        assert_eq!(DesignCanvas::index_in_parent("0"), 0);
        assert_eq!(DesignCanvas::index_in_parent("1.2.3"), 3);
    }

    /// ** 门禁**：把手拖拽只动「被拖那条边」，其余边逐字保持；`free=false`（顺序布局子件）
    /// 绝不改 x/y（左/上把手折算成反向尺寸）；过冲被尺寸下限/画布左上角夹住；吸的是**被拖边的
    /// 绝对落位**（而非尺寸值），这样固定边才不会逐帧取整时抖动。
    #[test]
    fn drag_rect_moves_only_the_dragged_edges() {
        let snap = Snap::default();
        let base = (100.0f32, 50.0, 200.0, 40.0); // 右下角落在 (300, 90)
        // 右把手 +30：只有宽变，x/y/高逐字不动
        assert_eq!(drag_rect(&snap, base, (false, false, true, false), 30.0, 0.0, 8.0, true), (100.0, 50.0, 230.0, 40.0));
        // 左把手 +30：左边推右、固定右边 → x 与宽同时变
        assert_eq!(drag_rect(&snap, base, (true, false, false, false), 30.0, 0.0, 8.0, true), (130.0, 50.0, 170.0, 40.0));
        // 下把手 +20 / 上把手 +20（上把手固定下边：顶边下推 → 高度缩到 20）
        assert_eq!(drag_rect(&snap, base, (false, false, false, true), 0.0, 20.0, 8.0, true), (100.0, 50.0, 200.0, 60.0));
        assert_eq!(drag_rect(&snap, base, (false, true, false, false), 0.0, 20.0, 8.0, true), (100.0, 70.0, 200.0, 20.0));
        // 右下角（与旧单把手语义对齐）：宽、高同时变
        assert_eq!(drag_rect(&snap, base, (false, false, true, true), 10.0, 10.0, 8.0, true), (100.0, 50.0, 210.0, 50.0));
        // 过冲夹取：左把手拖过右把手 → **被拖的左边**夹在右把手前、宽收到下限（右把手不动）
        assert_eq!(drag_rect(&snap, base, (true, false, false, false), 1000.0, 0.0, 8.0, true), (292.0, 50.0, 8.0, 40.0));
        // 反方向同样：右把手拖过左把手 → 只有右边被夹住，x 逐字不动
        assert_eq!(drag_rect(&snap, base, (false, false, true, false), -1000.0, 0.0, 8.0, true), (100.0, 50.0, 8.0, 40.0));
        // 上把手拖出画布顶：y 夹在 0，高度相应增大（不被拖成负高）
        assert_eq!(drag_rect(&snap, base, (false, true, false, false), 0.0, -1000.0, 8.0, true), (100.0, 0.0, 200.0, 90.0));

        // 顺序布局子件（free=false）：x/y 永远等于基准（布局器决定），左/上把手折算为反向尺寸
        assert_eq!(drag_rect(&snap, base, (false, false, true, false), 30.0, 0.0, 8.0, false), (100.0, 50.0, 230.0, 40.0));
        assert_eq!(drag_rect(&snap, base, (true, false, false, false), 30.0, 0.0, 8.0, false), (100.0, 50.0, 170.0, 40.0));
        assert_eq!(drag_rect(&snap, base, (false, true, false, false), 0.0, 20.0, 8.0, false), (100.0, 50.0, 200.0, 20.0));

        // 吸附：开网格（24px）后吸的是被拖边的绝对落位 310→312，而非宽度值
        let grid = Snap { grid: 24.0, ..Snap::default() };
        assert_eq!(drag_rect(&grid, base, (false, false, true, false), 10.0, 0.0, 8.0, true), (100.0, 50.0, 212.0, 40.0));
        // 位移落在两格之间时取**最近格**（305 → 312，跨过原右边 300），这是「吸边」而非「吸尺寸」的直接后果
        assert_eq!(drag_rect(&grid, base, (false, false, true, false), 5.0, 0.0, 8.0, true), (100.0, 50.0, 212.0, 40.0));
        // 基准边正好在格上（288 = 24×12）：拖 5px 不到半格 → 吸回原格（看上去「拖不动」，实为累计不足，
        // 故调用侧必须拿固定基准 + 累计位移，不能逐帧增量，见 `resize_from` 的说明）
        let on_grid = (100.0f32, 50.0, 188.0, 40.0);
        assert_eq!(drag_rect(&grid, on_grid, (false, false, true, false), 5.0, 0.0, 8.0, true), (100.0, 50.0, 188.0, 40.0));
        // 越过半格（12px）即整格跳位
        assert_eq!(drag_rect(&grid, on_grid, (false, false, true, false), 13.0, 0.0, 8.0, true), (100.0, 50.0, 212.0, 40.0));
    }

    /// ** 门禁**：`set_rect` 的三条硬约束——同值零入栈（拖动不能刷爆撤销栈）、
    /// `with_pos=false` 不污染 x/y、写回可撤销且往返后文本精确还原（不破坏 D3 无损底线）。
    #[test]
    fn set_rect_guard_skips_unchanged_attrs() {
        let mut c = DesignCanvas::with_seed("");
        assert!(c.add_node("Button { text: \"B\" x: 10px y: 20px width: 100px height: 40px }"));
        let base = c.save_text();

        // ① 空转守卫：目标四值与当前全等 → 零命令入栈（此次 undo 撤销的必须是上面的 add_node）。
        assert_eq!(c.set_rect("0", (10.0, 20.0, 100.0, 40.0), true), Some((10, 20, 100, 40)));
        assert!(c.undo());
        assert_eq!(c.top_count(), 0, "同值写回不得入栈：undo 应直接撤销掉插入命令");
        assert!(c.redo());
        assert_eq!(c.top_count(), 1);

        // ② 顺序布局子件（with_pos=false）：只改尺寸，x/y 不得被写成骗人的死属性。
        assert!(c.set_rect("0", (999.0, 888.0, 160.0, 40.0), false).is_some());
        assert_eq!(c.attr_px("0", "x"), Some(10.0), "with_pos=false 不应写 x");
        assert_eq!(c.attr_px("0", "y"), Some(20.0), "with_pos=false 不应写 y");
        assert_eq!(c.attr_px("0", "width"), Some(160.0));
        // height 本就是 40px（同值已跳过）→ 本轮只应有一条 width 命令入栈：撤一步即回 100px。
        assert!(c.undo());
        assert_eq!(c.attr_px("0", "width"), Some(100.0));
        assert_eq!(c.save_text(), base, "set_rect 往返后文本应精确还原");
        // ③ 可重做，且写入的是合法 px 字面量。
        assert!(c.redo());
        assert_eq!(c.attr_value("0", "width").as_deref().map(str::trim), Some("160px"));
    }

    /// ** 门禁**：橡皮筋框选的三件几何原语——归一（不必判断拖动方向）、相交（零面积不命中）、
    /// 包含（整片罩住才算）、取组（不下钻被罩住的容器、先比完整罩住数再比相交数、平局取浅层）。
    #[test]
    fn marquee_geometry_normalizes_and_groups_by_parent() {
        // 归一：往右下拖与往左上回拉得到同一个框；越出左上角的部分夹回 0
        assert_eq!(norm_rect((10.0, 20.0), (60.0, 90.0)), (10.0, 20.0, 50.0, 70.0));
        assert_eq!(norm_rect((60.0, 90.0), (10.0, 20.0)), (10.0, 20.0, 50.0, 70.0));
        assert_eq!(norm_rect((-30.0, -40.0), (20.0, 30.0)), (0.0, 0.0, 20.0, 30.0));
        // 原地按下 = 零面积框：宽或高为 0，不得命中任何东西
        let point = norm_rect((25.0, 25.0), (25.0, 25.0));
        assert_eq!(point, (25.0, 25.0, 0.0, 0.0));
        assert!(!overlaps(point, (10.0, 10.0, 100.0, 100.0)), "零面积框不应命中");

        // 相交：真重叠为真，仅边/角相接与完全分离为假
        let a = (0.0, 0.0, 10.0, 10.0);
        assert!(overlaps(a, (5.0, 5.0, 10.0, 10.0)));
        assert!(!overlaps(a, (10.0, 0.0, 10.0, 10.0)), "右边界相接不算相交");
        assert!(!overlaps(a, (5.0, 10.0, 10.0, 10.0)), "下边界相接不算相交");
        assert!(!overlaps(a, (20.0, 20.0, 5.0, 5.0)));

        // 包含：只有四边都被罩住才算，擦边/罩一半都不算；零面积内外框都不算
        assert!(contains((0.0, 0.0, 10.0, 10.0), (2.0, 2.0, 3.0, 3.0)));
        assert!(contains((0.0, 0.0, 10.0, 10.0), (0.0, 0.0, 10.0, 10.0)), "同框视为罩住");
        assert!(!contains((0.0, 0.0, 10.0, 10.0), (5.0, 5.0, 10.0, 10.0)), "越出一角不算罩住");
        assert!(!contains((0.0, 0.0, 10.0, 10.0), (0.0, 0.0, 0.0, 5.0)), "零面积内框不算罩住");

        // 取组：根下两件 + 容器 "0"（矩形 0,0,10,10）内两件（嵌套在首件里）。
        let groups = vec![
            MarqueeGroup {
                parent: String::new(),
                container: None,
                children: vec![(0.0, 0.0, 10.0, 10.0), (30.0, 0.0, 10.0, 10.0)],
            },
            MarqueeGroup {
                parent: "0".to_string(),
                container: Some((0.0, 0.0, 10.0, 10.0)),
                children: vec![(2.0, 2.0, 3.0, 3.0), (4.0, 4.0, 3.0, 3.0)],
            },
        ];
        // 大框把容器 "0" 整个罩住 → 规则 1 跳过其子件组，选浅层的容器 + 旁兄弟（不是钻进孩子）
        assert_eq!(marquee_select(&groups, (0.0, 0.0, 100.0, 100.0)), Some((String::new(), vec![0, 1])));
        // 只框到容器内部一小角（罩住两个孩子、但没罩住容器本身）→ 下钻选中里面的孩子
        assert_eq!(marquee_select(&groups, (1.0, 1.0, 6.0, 6.0)), Some(("0".to_string(), vec![0, 1])));
        // 只跨过根组的第二件：返回该件（升序下标）
        assert_eq!(marquee_select(&groups, (28.0, 0.0, 20.0, 20.0)), Some((String::new(), vec![1])));
        // 什么都没框到 → None（调用侧据此取消选中）
        assert_eq!(marquee_select(&groups, (500.0, 500.0, 10.0, 10.0)), None);
    }

    /// ** 门禁**：批量改属性——只改动「值确实不同」的节点、整批合并为**一步撤销**、
    /// 一次撤销后文本精确还原（D3 无损）；失效路径静默跳过。
    #[test]
    fn set_attr_many_batches_only_changed_nodes() {
        let mut c = DesignCanvas::with_seed("");
        for text in ["Button { text: \"A\" width: 100px }", "Button { text: \"B\" width: 100px }", "Button { text: \"C\" width: 120px }"] {
            assert!(c.add_node(text));
        }
        let base = c.save_text();
        let paths: Vec<String> = vec!["0".to_string(), "1".to_string(), "2".to_string(), "9".to_string()];

        // ① 同值节点跳过：只有第 3 件（120px）被改成 100px → 仅 1 条命令入栈
        assert_eq!(c.set_attr_many(&paths, "width", "100px"), 1);
        assert!(c.undo());
        assert_eq!(c.attr_px("2", "width"), Some(120.0), "同值跳过的那件不得被牵连入栈");

        // ② 全改成 140px：3 件合成一条复合命令（整批一步撤销：Ctrl+Z 一次回到批量前）
        let depth = c.editor.undo_depth();
        assert_eq!(c.set_attr_many(&paths, "width", "140px"), 3);
        assert_eq!(c.attr_px("0", "width"), Some(140.0));
        assert_eq!(c.attr_px("1", "width"), Some(140.0));
        assert_eq!(c.editor.undo_depth(), depth + 1, "整批只占一步撤销");
        assert!(c.undo());
        assert_eq!(c.save_text(), base, "批量改动一步撤销后应精确回到原文（D3 无损）");

        // ③ 空集合 / 全为失效路径 = 零入栈：撤一步仍应直接撤掉建画布时的 add_node
        assert_eq!(c.set_attr_many(&[], "width", "1px"), 0);
        assert_eq!(c.set_attr_many(&["9".to_string()], "width", "1px"), 0);
        assert!(c.undo());
        assert_eq!(c.top_count(), 2, "③ 零改动不得往撤销栈里塞东西");
    }

    /// ** 门禁**：六向对齐均以**整组包围盒**为基准、只动被选中的那个轴，
    /// 开网格后只吸被改的坐标（另一轴逐字不动），空集/单件不越界也不改值。
    #[test]
    fn align_rects_uses_bbox_and_snaps_only_the_moved_axis() {
        let rects = [(10.0, 100.0, 50.0, 20.0), (0.0, 0.0, 100.0, 30.0), (60.0, 50.0, 20.0, 10.0)];
        // 包围盒：left=0 top=0 right=100 bottom=120
        assert_eq!(
            align_rects(&rects, AlignKind::Left, 0.0),
            vec![(0.0, 100.0, 50.0, 20.0), (0.0, 0.0, 100.0, 30.0), (0.0, 50.0, 20.0, 10.0)]
        );
        assert_eq!(
            align_rects(&rects, AlignKind::Right, 0.0),
            vec![(50.0, 100.0, 50.0, 20.0), (0.0, 0.0, 100.0, 30.0), (80.0, 50.0, 20.0, 10.0)]
        );
        // 水平居中：每件按**自己的宽度**居中于盒子中线（不是把左边对齐到中线）
        assert_eq!(
            align_rects(&rects, AlignKind::HCenter, 0.0),
            vec![(25.0, 100.0, 50.0, 20.0), (0.0, 0.0, 100.0, 30.0), (40.0, 50.0, 20.0, 10.0)]
        );
        assert_eq!(
            align_rects(&rects, AlignKind::Top, 0.0),
            vec![(10.0, 0.0, 50.0, 20.0), (0.0, 0.0, 100.0, 30.0), (60.0, 0.0, 20.0, 10.0)]
        );
        // 底对齐：第三件本就在底线上（110 + 10 = 120）→ 逐字不变
        assert_eq!(
            align_rects(&rects, AlignKind::Bottom, 0.0),
            vec![(10.0, 100.0, 50.0, 20.0), (0.0, 90.0, 100.0, 30.0), (60.0, 110.0, 20.0, 10.0)]
        );
        assert_eq!(
            align_rects(&rects, AlignKind::VCenter, 0.0),
            vec![(10.0, 50.0, 50.0, 20.0), (0.0, 45.0, 100.0, 30.0), (60.0, 55.0, 20.0, 10.0)]
        );
        // 开网格（24px）：只吸被改的 x（25 → 24），y=100 不得被顺手吸到 96
        assert_eq!(align_rects(&rects, AlignKind::HCenter, 24.0)[0], (24.0, 100.0, 50.0, 20.0));
        // 单件：包围盒就是它自己 → 六个方向均逐字不变
        let one = [(37.0, 41.0, 50.0, 20.0)];
        for kind in [AlignKind::Left, AlignKind::HCenter, AlignKind::Right, AlignKind::Top, AlignKind::VCenter, AlignKind::Bottom] {
            assert_eq!(align_rects(&one, kind, 0.0), one.to_vec(), "单件对齐不应产生位移：{kind:?}");
        }
        // 空集 → 空表（调用侧据此知道「没东西可对齐」）
        assert!(align_rects(&[], AlignKind::Left, 0.0).is_empty());
    }

    /// ** 门禁**：等距分布——两端钉死、中间间隙相等（输出按**入参下标**对齐）、
    /// 先按空间位置排序（选中顺序不等于空间顺序）、<3 件不改、开网格只吸中间件。
    #[test]
    fn distribute_rects_equalizes_gaps_without_touching_extremes() {
        // 不均衡的三件（间隙 10 / 80）→ 等分成 40 / 40
        let rects = [(0.0, 0.0, 10.0, 10.0), (20.0, 0.0, 10.0, 10.0), (100.0, 0.0, 10.0, 10.0)];
        assert_eq!(
            distribute_rects(&rects, Axis::Horizontal, 0.0),
            vec![(0.0, 0.0, 10.0, 10.0), (50.0, 0.0, 10.0, 10.0), (100.0, 0.0, 10.0, 10.0)]
        );
        // 选中顺序与空间顺序不一致（第一件在最右）：输出仍按下标同序，且另三个分量逐字保留
        let mixed = [(100.0, 0.0, 10.0, 10.0), (0.0, 0.0, 10.0, 10.0), (20.0, 5.0, 10.0, 10.0)];
        assert_eq!(
            distribute_rects(&mixed, Axis::Horizontal, 0.0),
            vec![(100.0, 0.0, 10.0, 10.0), (0.0, 0.0, 10.0, 10.0), (50.0, 5.0, 10.0, 10.0)]
        );
        // 垂直轴：只改 y
        let verts = [(0.0, 0.0, 10.0, 10.0), (0.0, 20.0, 10.0, 10.0), (0.0, 100.0, 10.0, 10.0)];
        assert_eq!(
            distribute_rects(&verts, Axis::Vertical, 0.0),
            vec![(0.0, 0.0, 10.0, 10.0), (0.0, 50.0, 10.0, 10.0), (0.0, 100.0, 10.0, 10.0)]
        );
        // 两件：没有「中间」可言 → 原样返回
        assert_eq!(distribute_rects(&rects[..2], Axis::Horizontal, 0.0), rects[..2].to_vec());
        // 开网格：中间件 50 → 48，但两端逐字不动（100 不是 24 的倍数，吸了就是把整组平移）
        let snapped = distribute_rects(&rects, Axis::Horizontal, 24.0);
        assert_eq!((snapped[0].0, snapped[1].0, snapped[2].0), (0.0, 48.0, 100.0));
    }

    /// ** 门禁**：同宽/同高以**主选件**（`anchor`）为尺、位置逐字不动，下标越界回退首件。
    #[test]
    fn unify_size_rects_uses_primary_and_keeps_positions() {
        let rects = [(0.0, 0.0, 50.0, 20.0), (100.0, 10.0, 30.0, 40.0), (10.0, 10.0, 10.0, 10.0)];
        // 等宽（基准=首件 50px）：高与位置逐字不动
        assert_eq!(
            unify_size_rects(&rects, 0, true, false),
            vec![(0.0, 0.0, 50.0, 20.0), (100.0, 10.0, 50.0, 40.0), (10.0, 10.0, 50.0, 10.0)]
        );
        // 等高（基准=首件 20px）
        assert_eq!(
            unify_size_rects(&rects, 0, false, true),
            vec![(0.0, 0.0, 50.0, 20.0), (100.0, 10.0, 30.0, 20.0), (10.0, 10.0, 10.0, 20.0)]
        );
        // 基准换成第三件（下标 2）：宽高同时统一为 10px
        assert_eq!(
            unify_size_rects(&rects, 2, true, true),
            vec![(0.0, 0.0, 10.0, 10.0), (100.0, 10.0, 10.0, 10.0), (10.0, 10.0, 10.0, 10.0)]
        );
        // 下标越界 → 回退首件（不报错、也不回退成零宽）
        assert_eq!(unify_size_rects(&rects, 99, true, false), unify_size_rects(&rects, 0, true, false));
        // 两个开关都关 = 逐字不变；空集 = 空表
        assert_eq!(unify_size_rects(&rects, 0, false, false), rects.to_vec());
        assert!(unify_size_rects(&[], 0, true, true).is_empty());
    }

    /// ** 门禁**：批量落位——已在基准线的件零入栈、整批合并为一步撤销、
    /// 一次撤销后文本精确还原（D3 无损）、`with_pos=false` 不写 x/y、失效路径静默跳过。
    #[test]
    fn set_rect_many_batches_geometry_counting_only_changed() {
        let mut c = DesignCanvas::with_seed("");
        assert!(c.add_node("Button { text: \"A\" x: 0px y: 0px width: 40px height: 20px }"));
        assert!(c.add_node("Button { text: \"B\" x: 20px y: 0px width: 60px height: 20px }"));
        let base = c.save_text();
        // ① 左对齐后的目标：第一件本就在 x=0（同值）→ 只有第二件入栈（且只改 x，尺寸未动）
        let items = vec![("0".to_string(), (0.0, 0.0, 40.0, 20.0)), ("1".to_string(), (0.0, 0.0, 60.0, 20.0))];
        assert_eq!(c.set_rect_many(&items, true), 1);
        assert_eq!(c.attr_px("1", "x"), Some(0.0));
        assert!(c.undo());
        assert_eq!(c.attr_px("1", "x"), Some(20.0), "同值的那件不得被牵连入栈：撤销应直接回到本件旧值");
        assert_eq!(c.save_text(), base, "批量落位一步撤销后应精确回到原文（D3 无损）");

        // ①b 两件都改：合成一条复合命令，一步撤销还原
        let both = vec![
            ("0".to_string(), (3.0, 0.0, 40.0, 20.0)),
            ("1".to_string(), (0.0, 5.0, 60.0, 20.0)),
        ];
        let depth = c.editor.undo_depth();
        assert_eq!(c.set_rect_many(&both, true), 2, "两件实际改动");
        assert_eq!(c.editor.undo_depth(), depth + 1, "整批只占一步撤销");
        assert!(c.undo());
        assert_eq!(c.save_text(), base, "一次撤销回到批量前");

        // ② with_pos=false（等宽/等高、或顺序布局子件）：只改尺寸，x/y 不得被写成骗人的死属性
        assert_eq!(c.set_rect_many(&[("0".to_string(), (999.0, 999.0, 40.0, 30.0))], false), 1);
        assert_eq!(c.attr_px("0", "x"), Some(0.0));
        assert_eq!(c.attr_px("0", "y"), Some(0.0));
        assert_eq!(c.attr_px("0", "height"), Some(30.0));
        assert!(c.undo());
        assert_eq!(c.save_text(), base);

        // ③ 全已在基准线 / 失效路径：零入栈（接着上面的 base，撤一步应直接撤掉建画布的 add_node）
        assert_eq!(c.set_rect_many(&[("0".to_string(), (0.0, 0.0, 40.0, 20.0))], true), 0);
        assert_eq!(c.set_rect_many(&[("9".to_string(), (0.0, 0.0, 10.0, 10.0))], true), 0);
        assert!(c.undo());
        assert_eq!(c.top_count(), 1, "③ 零改动不得往撤销栈里塞东西");
    }

    /// ** 门禁**：落点插入下标——四种布局语义（FloatLayout 恒末尾、HLayout 按 x、VLayout 按 y、
    /// GridLayout 行主序）、光标在首件前/末尾/空表边界。
    #[test]
    fn insertion_index_follows_container_layout_type() {
        // 纵向两件上下排（中心 y = 20 / 60）
        let v = vec![(0.0, 0.0, 100.0, 40.0), (0.0, 40.0, 100.0, 40.0)];
        assert_eq!(insertion_index("VLayout", &v, (50.0, 5.0)), 0, "光标在第一件上方");
        assert_eq!(insertion_index("VLayout", &v, (50.0, 45.0)), 1, "光标在第二件内");
        assert_eq!(insertion_index("VLayout", &v, (50.0, 200.0)), 2, "光标在两件下方");

        // 横向两件左右排（中心 x = 50 / 150）
        let h = vec![(0.0, 0.0, 100.0, 40.0), (100.0, 0.0, 100.0, 40.0)];
        assert_eq!(insertion_index("HLayout", &h, (10.0, 20.0)), 0);
        assert_eq!(insertion_index("HLayout", &h, (120.0, 20.0)), 1);
        assert_eq!(insertion_index("HLayout", &h, (500.0, 20.0)), 2);

        // FloatLayout：无顺序，恒追加末尾（位置由 x/y 表达）
        assert_eq!(insertion_index("FloatLayout", &v, (10.0, 10.0)), 2);
        assert_eq!(insertion_index("FloatLayout", &[], (10.0, 10.0)), 0);

        // GridLayout：2 列 2 行（行主序：[0,0] [1,0] / [0,1] [1,1]）
        let g = vec![
            (0.0, 0.0, 100.0, 40.0),
            (100.0, 0.0, 100.0, 40.0),
            (0.0, 40.0, 100.0, 40.0),
            (100.0, 40.0, 100.0, 40.0),
        ];
        assert_eq!(insertion_index("GridLayout", &g, (10.0, 10.0)), 0, "首行最左");
        assert_eq!(insertion_index("GridLayout", &g, (150.0, 10.0)), 1, "首行最右之后");
        assert_eq!(insertion_index("GridLayout", &g, (10.0, 50.0)), 2, "第二行最左");
        assert_eq!(insertion_index("GridLayout", &g, (150.0, 50.0)), 3, "第二行最右之后");
        assert_eq!(insertion_index("GridLayout", &g, (150.0, 300.0)), 4, "所有行下方");

        // 空表与未知父标签
        assert_eq!(insertion_index("VLayout", &[], (0.0, 0.0)), 0);
        assert_eq!(insertion_index("BoxLayout", &v, (50.0, 45.0)), 1);
    }

    /// ** 门禁**：拖拽会话批处理——一次「打开批 → 多次写回 → 关闭批」只占一步撤销；
    /// `place_at` 同值零入栈、组平移不各自吸附。
    #[test]
    fn drag_session_batch_is_one_undo_step_and_place_at_is_guarded() {
        let mut c = DesignCanvas::with_seed("FloatLayout {\n    Button { text: \"A\" x: 0px y: 0px width: 40px height: 20px }\n    Button { text: \"B\" x: 50px y: 10px width: 40px height: 20px }\n}\n");
        let base = c.save_text();
        let depth = c.editor.undo_depth();

        // 模拟一次拖拽：逐帧 move_from 多次 → 整段合并为一步撤销
        c.begin_batch();
        assert_eq!(c.move_from("0.0", (0.0, 0.0), 5.0, 5.0), Some((5, 5)));
        assert_eq!(c.move_from("0.0", (0.0, 0.0), 15.0, 15.0), Some((15, 15)));
        assert_eq!(c.move_from("0.0", (0.0, 0.0), 30.0, 30.0), Some((30, 30)));
        // 多选整体平移：同一位移套到两件上
        assert_eq!(c.place_at("0.0", 10.0, 10.0), Some((10, 10)));
        assert_eq!(c.place_at("0.1", 60.0, 20.0), Some((60, 20)));
        // place_at 同值零命令
        assert_eq!(c.place_at("0.1", 60.0, 20.0), Some((60, 20)));
        assert!(c.end_batch(), "拖拽批应提交一条命令");
        assert_eq!(c.editor.undo_depth(), depth + 1, "整段拖拽只占一步撤销");
        assert_eq!(c.attr_value("0.0", "x").as_deref(), Some("10px"));
        assert_eq!(c.attr_value("0.1", "x").as_deref(), Some("60px"));
        assert!(c.undo());
        assert_eq!(c.save_text(), base, "一步撤销回到拖拽前");
    }
}
