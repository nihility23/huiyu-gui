//! 数据密集视图的**虚拟可视区间基座**（2026-11-20 立项）
//!
//! ## 本模块存在的唯一理由
//!
//! 全仓「按滚动偏移算该渲染哪几行」这件事只允许有**一处算式**。立项前的实况是：
//!
//! - [`Table`](crate::component::widget::table::Table) 早有裁剪（`table.rs` 的
//!   `start_row = (scroll_offset_y / row_pitch).floor()` + `visible_rows = ceil(available / pitch) + 1`），
//!   是当时唯一做了的；
//! - [`List`] 的 `render` 是 `for i in 0..effective_count` **全量遍历**，行内只靠一句
//!   `if item_y + h < top || item_y > bottom { continue; }` 跳过绘制 ⇒ 一万行仍要跑一万次循环；
//! - [`Tree`] 递归遍历全部可见节点，视口之上的行虽不绘制，**仍逐个下钻并计数** ⇒ 深滚时代价线性增长。
//!
//! ⇒ 三家（外加 D4 的 `GridView`）一律改为**先问本模块要区间，再只遍历区间**，
//! 禁止再各写一份 `continue` 式裁剪（Roadmap  的硬约束）。
//!
//! ## 「行委托回收」在本仓的实际形态（如实登记，勿照抄 QML 口径）
//!
//! 立项原文写的「行委托实例回收（按模板 id 分桶）」参照的是 QML `ListView + Delegate`——那里每个
//! delegate 是**真实 Item 实例**，虚拟化省的是实例与内存。本仓的 `List` / `Tree` / `Table` 是
//! **自绘模板**：行内容由 `Component` 模板现场算位、现场画进 [`Render`]，**根本不存在每行一个
//! widget 实例**（`List::get_clicked_child` / `Tree::get_clicked_child` 都是即时按模板反算几何，
//! 不查任何行实例表）。⇒ 「回收」在这里退化为**「行循环的区间裁剪」**，省的是每帧的循环与
//! 逐行文本测量/几何计算，而不是实例数。
//!
//! 这不是妥协出来的降级：判据 1「实例数 ≤ 可视行数 + 缓冲」在本仓的可测形态就是
//! 「**每帧真正绘制（并逐行算位）的行数 ≤ 可视行数 + 缓冲**」，本模块的 `VisibleRange::len()`
//! 即该读数的唯一出口，`list.rs` / `tree.rs` / `grid_view.rs` 三处的常驻金标都断言它。
//! 将来若真引入建行实例（`GridView` 的 delegate 建件化），回收桶挂在本模块的
//! [`VisibleRange`] 消费侧即可，接口形态不用变。

use std::cmp::Ordering;

/// 一段**左闭右开**的行（或单元）下标区间。
///
/// 不变式：`end >= start`，且 `start`/`end` 都 ≤ 调用方传入的总数 ⇒ `&data[r.start..r.end]`
/// 永远合法，不会像裸 `start..end` 那样在 `start > end` 时切片 panic。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VisibleRange {
    /// 首个应绘制的下标
    pub start: usize,
    /// 末个应绘制下标的后一位（不含）
    pub end: usize,
}

impl VisibleRange {
    /// 空区间（总数为 0、行高非法、视口非法时的统一回落值）。
    pub const EMPTY: VisibleRange = VisibleRange { start: 0, end: 0 };

    /// 本区间要绘制的行数——**判据 1 的读数口径**（不是「数据行数」，是「真干活的行数」）。
    #[inline]
    pub fn len(&self) -> usize {
        self.end.saturating_sub(self.start)
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.end <= self.start
    }

    /// 下标是否落在区间内（区间外的一律「不该绘制、也不该被命中」）。
    #[inline]
    pub fn contains(&self, index: usize) -> bool {
        index >= self.start && index < self.end
    }

    /// 区间起点作为 for 循环上界时的写法糖：`for i in range` 与 `range.start..range.end` 等价。
    #[inline]
    pub fn iter(&self) -> std::ops::Range<usize> {
        self.start..self.end
    }

    /// 与上一帧的区间是否相同（滚动节流用：相同 ⇒ 内容没变化，可省一次整树重绘判定）。
    ///
    /// 刻意只比 `start`/`end` 两个数：行数相同但平移了（滚动中）必须算「变了」，
    /// 否则会出现「滚动条动了、行内容不动」。
    #[inline]
    pub fn same_as(&self, previous: &VisibleRange) -> bool {
        self.start == previous.start && self.end == previous.end
    }
}

impl<'r> IntoIterator for &'r VisibleRange {
    type Item = usize;
    type IntoIter = std::ops::Range<usize>;

    fn into_iter(self) -> Self::IntoIter {
        self.start..self.end
    }
}

/// 一维行视口的**全部输入**（滚动位置 + 几何 + 缓冲）。
///
/// 字段口径与既有各家严格对齐，改任何一处都要同时复核 `Table` 的原始算式
/// （金标 `range_replicates_the_table_formula_bit_for_bit` 钉住逐位等价）：
///
/// - `count`：**可视行总数**。`List` 传 `effective_row_count()`（含 `demo-when-empty` 兜底行），
///   `Tree` 传展平后的可见行数（折叠与过滤掉的节点不入数），`Table` 传 `slot_count()`
///   （分组带槽已算进行数）；
/// - `pitch`：**行步进** = 行高 + 行间距（`row_gap` / `line-spacing` 之后），不是行高——
///   传行高会让配了行间距的列表在末行了望处缺一行（`List::row_pitch` 的同源注释）；
/// - `extent`：**视口高度**，必须是扣掉表头/工具条之后的内容区高度，传整件高度会让首行被裁一半；
/// - `offset`：**滚动偏移**（内容坐标系，非负）；
/// - `overscan`：**上下各多绘的缓冲行数**。缺省 0 ⇒ 与 `Table` 改造前逐位等价（零回归优先）；
///   列表侧~2，用于吸收惯性滚动的过冲与增量渲染的边界。
#[derive(Clone, Copy, Debug)]
pub struct RowWindow {
    pub count: usize,
    pub pitch: f32,
    pub extent: f32,
    pub offset: f32,
    pub overscan: usize,
}

impl RowWindow {
    /// 零缓冲构造（`Table` 用它保证改造前后逐位等价）。
    pub fn new(count: usize, pitch: f32, extent: f32, offset: f32) -> Self {
        RowWindow { count, pitch, extent, offset, overscan: 0 }
    }

    /// 加上下缓冲行数（列表 / 树 / 网格用，吸收惯性滚动过冲）。
    pub fn with_overscan(mut self, overscan: usize) -> Self {
        self.overscan = overscan;
        self
    }
}

/// **可视区间计算的唯一出口**。
///
/// 算式（与 `Table` 原式逐位相同，缓冲项另加）：
///
/// ```text
/// first = floor(offset / pitch)                     // 视口上缘所在的行（可能只露半行）
/// rows  = ceil(extent / pitch) + 1                  // +1 是给末行的半行露头，别省
/// start = min(count, first).saturating_sub(overscan)
/// end   = max(start, min(count, first + rows))
/// ```
///
/// 三条回落（都不 panic，理由见各分支）：
/// - `count == 0` ⇒ 空区间：空列表本就不该进循环；
/// - `pitch` 非正 / **非有限** ⇒ 空区间：行高 0 时除法会出 `inf`，`as usize` 饱和成 `usize::MAX`
///   会把整个区间炸开（这是虚拟化最典型的「一屏画满」事故形状）；`pitch = +inf` 是同一族的非法几何，
///   旧写法 `!(pitch > 0.0)` 拦不住它（`inf > 0.0` 为真）⇒ 会漏画「露头的那一行」而不是拒绝绘制，
///   故这里显式判 `is_finite()`；
/// - `extent` 非正 ⇒ 只剩 `+1` 那一行（与 `Table` 在 `header_height == height` 时的既有行为一致，
///   不改判据，如实保留）。
pub fn visible_range(w: &RowWindow) -> VisibleRange {
    if w.count == 0 || !w.pitch.is_finite() || w.pitch <= 0.0 {
        return VisibleRange::EMPTY;
    }
    let offset = if w.offset.is_finite() { w.offset.max(0.0) } else { 0.0 };
    let extent = if w.extent.is_finite() { w.extent.max(0.0) } else { 0.0 };

    let first = (offset / w.pitch).floor().max(0.0) as usize;
    // 视口内行数：向上取整再 +1（末行半截露头也必须画，否则滚动时底部出现「越滚越短」的空带）。
    let rows = (extent / w.pitch).ceil().max(0.0) as usize + 1;

    let start = first.min(w.count).saturating_sub(w.overscan);
    let end = first.saturating_add(rows).min(w.count).max(start);
    VisibleRange { start, end }
}

/// 第 `index` 行的**顶缘 y**（窗口坐标）。
///
/// 三家行 y 的唯一算式：`自绘顶 = 视口顶 + index × pitch − offset`。
/// 各家里头原来都手写过 `self.y + i * row_pitch - self.scroll_offset` 一模一样的三行，
/// 分叉的代价是「行背景与行内容错开一行」这类难以复现的错位 bug。
#[inline]
pub fn row_top(view_top: f32, offset: f32, pitch: f32, index: usize) -> f32 {
    view_top + index as f32 * pitch - offset
}

/// 内容总高（= 行数 × 行步进 − 末行之后的那个间距）。
///
/// 与 [`visible_range`] 的 `count`/`pitch` 同源 ⇒ 滚动条滑块长度、可滚上限、区间三者永远对得上；
/// 只要这里与绘制口径分叉，快滑时就会整体错峰（命中到相邻行）。
///
/// 非法几何的判定与 [`visible_range`] / [`row_index_at`] **同一条尺**（非正 / 非有限行高一律算
/// 「没有内容」）：漏掉 `is_finite()` 时，`pitch = +inf` 会算出 `inf` 总高 ⇒ 「一帧都不画、
/// 但滚动条能无限拖」，比少画一行更难排查（`gap` 侧无需这道判断，`inf`/`NaN` 相减后被末尾的
/// `.max(0.0)` 收敛为 0）。
#[inline]
pub fn content_extent(count: usize, pitch: f32, gap: f32) -> f32 {
    if count == 0 || !pitch.is_finite() || pitch <= 0.0 {
        return 0.0;
    }
    (count as f32 * pitch - gap.max(0.0)).max(0.0)
}

/// 把窗口 y 折算为**命中的行号**：落在行间距缝隙里算上一行（按 pitch 向下取整）。
///
/// 命中与绘制必须同一条 `pitch`，否则「点这行、亮的是上一行」。越界（区间外或负数）返 `None`。
///
/// 非法几何的判定与 [`visible_range`] **同一条尺**（非正 / 非有限行高都算「没有行」）：
/// 否则会出现「一帧没画任何行，但点击仍命中第 0 行」这种凭空选中。
pub fn row_index_at(view_top: f32, offset: f32, pitch: f32, y: f32, count: usize) -> Option<usize> {
    if count == 0 || !pitch.is_finite() || pitch <= 0.0 || !y.is_finite() {
        return None;
    }
    let rel = y - view_top + offset;
    if rel < 0.0 {
        return None;
    }
    let index = (rel / pitch).floor() as usize;
    if index < count {
        Some(index)
    } else {
        None
    }
}

/// 二维单元视口（`GridView`）：先按「行」算可视区间，再展开成单元下标区间。
///
/// 刻意复用 [`visible_range`]——网格不是第二套虚拟化算式，只是「每行有 `columns` 个单元」的
/// 一维列表（`count` 传**逻辑行数** = `ceil(cells / columns)`）。
#[derive(Clone, Copy, Debug)]
pub struct CellWindow {
    /// 单元总数（不是行数）
    pub cells: usize,
    /// 每行单元数（<= 0 视为未布局 ⇒ 空区间）
    pub columns: usize,
    /// 单元行步进（行高 + 行间距）
    pub row_pitch: f32,
    /// 视口高度
    pub extent: f32,
    /// 滚动偏移
    pub offset: f32,
    /// 上下缓冲**行**数（按行缓冲，不是按单元）
    pub overscan_rows: usize,
}

/// 由 [`CellWindow`] 算出**单元下标**的可视区间（左闭右开）。
///
/// 区间边界严格落在「整行」上：`start = 首行 × columns`、`end = min(cells, 末行后一行的起点)`。
/// ⇒ 半行露头时整行都画（网格的行内单元必须齐排，缺一个会画出错位的一列）。
pub fn visible_cell_range(w: &CellWindow) -> VisibleRange {
    if w.cells == 0 || w.columns == 0 {
        return VisibleRange::EMPTY;
    }
    let rows = w.cells.div_ceil(w.columns);
    let row_window = RowWindow {
        count: rows,
        pitch: w.row_pitch,
        extent: w.extent,
        offset: w.offset,
        overscan: w.overscan_rows,
    };
    let r = visible_range(&row_window);
    // 两端都钳到 cells：越过末尾时 start 会顶到 count ⇒ 空区间，而不是给出越界单元下标。
    VisibleRange {
        start: (r.start.saturating_mul(w.columns)).min(w.cells),
        end: (r.end.saturating_mul(w.columns)).min(w.cells),
    }
}

/// **变高行**视口的全部输入：逐行可变高时的唯一算式入口。
///
/// `row_tops[i]` = 第 `i` 行的**内容系顶缘**（严格升序，含行间距在步进里），
/// 长度恒为 `rows + 1`，`row_tops[rows]` = 内容总高（含末行后的间距，消费侧按
/// [`content_extent`] 同款口径再减一次尾 gap）。与 [`RowWindow`] 的等距算式**平行**而非
/// 替代：等距件（List / Tree / Table / 缺省 GridView）仍走 [`visible_range`]，只有显式
/// 开了「行高按数据插值」的调用方（当前仅 GridView 的插值模板档）走本式——两式都收在
/// 本模块，全仓「滚动偏移 → 该渲染哪几行」仍只有这一处出口。
pub struct VarRowWindow<'a> {
    pub row_tops: &'a [f32],
    pub extent: f32,
    pub offset: f32,
    pub overscan: usize,
}

/// 由 [`VarRowWindow`] 算出可视**行**区间（左闭右开）。
///
/// 用顶缘表上的两次二分代替等距式的除法：
/// - `first` = 包含 `offset` 的那一行（顶缘 ≤ offset 的最后一行；缝隙算上一行，与
///   [`row_index_at`] 的缝隙语义一致）；
/// - 末行 = 顶缘落在视口底 `[offset, offset+extent)` 之前的最后一行——顶缘 < 视口底的行
///   必与视口相交（行高 ≥ 0），不需要等距式的「ceil + 露头 +1」补偿。
///
/// 回落：空表 / 顶缘表不足两格 ⇒ 空区间；非有限 `offset`/`extent` 折 0（与 [`visible_range`]
/// 同一条尺）；`overscan` 与等距式同语义（上方向钳到 0，下方向钳到末行）。
pub fn visible_row_range_var(w: &VarRowWindow<'_>) -> VisibleRange {
    let rows = w.row_tops.len().saturating_sub(1);
    if rows == 0 {
        return VisibleRange::EMPTY;
    }
    let offset = if w.offset.is_finite() { w.offset.max(0.0) } else { 0.0 };
    let extent = if w.extent.is_finite() { w.extent.max(0.0) } else { 0.0 };

    let first = w.row_tops.partition_point(|&t| t <= offset).saturating_sub(1);
    let end_raw = w.row_tops.partition_point(|&t| t < offset + extent).max(first + 1);
    let start = first.min(rows).saturating_sub(w.overscan);
    let end = end_raw.min(rows).saturating_add(w.overscan).min(rows).max(start);
    VisibleRange { start, end }
}

/// 把内容系 y 折算为**命中的行号**（变高版，语义与 [`row_index_at`] 对齐：
/// 缝隙算上一行、越界返 `None`）。绘制与命中必须同用顶缘表，否则「点这行、亮的是上一行」。
pub fn row_index_at_var(row_tops: &[f32], rel: f32, count: usize) -> Option<usize> {
    if count == 0 || row_tops.len() < count + 1 || !rel.is_finite() || rel < 0.0 {
        return None;
    }
    let index = row_tops.partition_point(|&t| t <= rel).saturating_sub(1);
    if index < count {
        Some(index)
    } else {
        None
    }
}

/// 虚拟化**结构读数**：`List` / `Tree` / `GridView` 三家对外的同一个只读回显口，
/// 说的是「**本帧真正遍历了几行**」，不是「数据有几行」。
///
/// ## 为什么要有它（而不是让调用方自己算）
/// 判据 1 的读数是「区间行数 / 总行数」这一**比值**，而区间只能由 [`visible_range`] 给出。
/// 若演示页或业务侧按 `height / item-height` 自行估一个可视行数，就等于把裁剪算式抄了第二份 ——
/// 抄的那份不会跟着 `row-gap`（行步进 ≠ 行高）、上下缓冲（`overscan`）、D5 代理档（视图行数
/// ≠ 源条数）三者同步，迟早与真实绘制分叉，表现为「日志说走了 9 行、屏上是 10 行」这种查不动的错位。
/// ⇒  的硬约束（全仓只许一处「滚动偏移 → 该渲染哪几行」）在这里的**消费侧**同样生效。
///
/// 本结构因此**不含任何算式**：只由 [`VirtualStats::new`] 在各组件已有的私有出口上组装一次。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VirtualStats {
    /// 数据侧总行数：`List` / `Tree` 是**视图行数**（含 `demo-when-empty` 兜底行、过滤后已收窄），
    /// `GridView` 是**单元数**（不是逻辑行数）。
    pub total: usize,
    /// 本帧真正遍历的行数（= [`VisibleRange::len`]，判据 1 的那个数字）。
    pub walked: usize,
    /// 区间起点（= [`VisibleRange::start`]）：深滚时应随 `offset` 平移，行数却保持常数。
    pub first: usize,
    /// 当前滚动偏移（内容坐标系）。
    pub offset: f32,
    /// 可滚上限：与滚动条滑块长度、绘制区间同源（同一个 `content_extent`）。
    pub max_offset: f32,
    /// 内容总高（[`content_extent`]）。
    pub extent: f32,
}

impl VirtualStats {
    /// 唯一构造点：`range` 必须是该组件自己那一次 [`visible_range`] / [`visible_cell_range`] 的结果，
    /// 不要在调用方另算一份再填字段（口径会分叉，故本函数刻意收在 `pub(crate)`）。
    pub(crate) fn new(total: usize, range: &VisibleRange, offset: f32, max_offset: f32, extent: f32) -> VirtualStats {
        VirtualStats { total, walked: range.len(), first: range.start, offset, max_offset, extent }
    }

    /// 遍历率 `walked / total`：万行只走 9 行 ⇒ 约 `0.0009`。`total == 0` 时返 `0.0` 而不是 NaN
    /// （空表本就是「该走 0 行」，不是「比值无定义」）。
    pub fn walk_ratio(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            self.walked as f64 / self.total as f64
        }
    }
}

/// 排序 / 过滤代理的**行号映射表**。
///
/// 口径写死：`order[view] = source`。视图行号（用户看见、命中、回调拿到的 `index`）经本表
/// 折算成数据下标，**数据本身一律不重排**——这是  与 「整表 clone」的分工线：
/// 重排数据会让回灌再付一次 clone 代价，映射表只付一次 `Vec<usize>`。
///
/// 两档语义（判据 5）：
/// - **纯排序**：`order` 是 `0..count` 的一个排列 ⇒ 双射，`source_to_view` 恒有值；
///   排序用**稳定** `sort_by`，等键行保持原序，反复排序结果可复现。
/// - **带过滤**：`order` 是 `0..count` 的一个**严格递增子序列** ⇒ 单射，被滤掉的源行
///   `source_to_view` 返回 `None`（它没有视图行号，本就不该被绘制与命中）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowProxy {
    order: Vec<usize>,
    /// `true` = `order` 恰为 `0..len`（未排序未过滤）⇒ 消费侧可整段短路，零额外取值成本。
    identity: bool,
    /// **视图**行数：纯排序档等于源行数，带过滤档小于源行数（被滤掉的行没有视图行号）。
    view_len: usize,
    /// 源数据行数（`source_to_view` 的恒等档边界判定要用它）。
    source_len: usize,
}

impl Default for RowProxy {
    /// 缺省 = **恒等空代理**：组件没写 `sort-by` / `filter-*` 时就是这个态，`view == source`。
    fn default() -> Self {
        RowProxy { order: Vec::new(), identity: true, view_len: 0, source_len: 0 }
    }
}

impl RowProxy {
    /// 恒等代理（缺省态）：不分配 `order`，`view == source`。
    pub fn identity(count: usize) -> Self {
        RowProxy { order: Vec::new(), identity: true, view_len: count, source_len: count }
    }

    /// 由映射表构造。`order` 为空 ⇒ 回落恒等（等价于「代理没生效」，省一张表）。
    ///
    /// 长度口径：视图行数一律取 `order.len()`（过滤档的权威值），`count` 只作源行数记录用，
    /// 便于 `source_to_view` 在恒等档做 O(1) 边界判定。
    pub fn from_order(order: Vec<usize>, count: usize) -> Self {
        let identity = order.is_empty()
            || (order.len() == count && order.iter().enumerate().all(|(i, &s)| i == s));
        if identity {
            return RowProxy::identity(count);
        }
        let view_len = order.len();
        RowProxy { order, identity: false, view_len, source_len: count }
    }

    /// 显式过滤结果；空映射表示全部过滤掉，区别于兼容 from_order 的空表恒等语义。
    pub fn filtered(order: Vec<usize>, count: usize) -> Self {
        if order.is_empty() { return Self { order, identity: false, view_len: 0, source_len: count }; }
        Self::from_order(order, count)
    }

    /// 视图行数（带过滤时 **小于** 数据行数）。
    #[inline]
    pub fn view_count(&self) -> usize {
        self.view_len
    }

    /// 源数据行数（代理生效前后不变，回调侧「第 N 项」折回源下标后要拿它判越界）。
    #[inline]
    pub fn source_count(&self) -> usize {
        self.source_len
    }

    /// 是否恒等（未排序未过滤）⇒ 消费侧可跳过全部折算。
    #[inline]
    pub fn is_identity(&self) -> bool {
        self.identity
    }

    /// 视图行号 → 数据下标。越界（含被过滤后的旧行号）返 `None`，调用方按「无此行」处理。
    #[inline]
    pub fn view_to_source(&self, view: usize) -> Option<usize> {
        if self.identity {
            return if view < self.view_len { Some(view) } else { None };
        }
        self.order.get(view).copied()
    }

    /// 数据下标 → 视图行号（选中态、滚动定位、`scroll_into_view` 这类反查要用）。
    ///
    /// 恒等档 O(1)；映射档线性扫（视图行数在虚拟化后只有一屏，且本调用点在交互期才走到，
    /// 不建反向表是刻意的：反向表要在每次换模型时重建，代价落在滚动最频繁的时机上）。
    pub fn source_to_view(&self, source: usize) -> Option<usize> {
        if self.identity {
            return if source < self.source_len { Some(source) } else { None };
        }
        self.order.iter().position(|&s| s == source)
    }

    /// 当前映射表（只读，测试与调试对账用）。恒等档返回空切片。
    #[inline]
    pub fn order(&self) -> &[usize] {
        &self.order
    }
}

/// 排序方向的取值口径（DSL 文本 → 枚举）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortOrder {
    Ascending,
    Descending,
}

impl SortOrder {
    /// 认 `asc/desc`、`ascending/descending`、`+/-`；大小写与空格不敏感，其余一律升序（不猜）。
    pub fn from_text(text: &str) -> Self {
        let t: String = text.trim().to_ascii_lowercase();
        if matches!(t.as_str(), "desc" | "descending" | "descend" | "-" | "reverse") {
            SortOrder::Descending
        } else {
            SortOrder::Ascending
        }
    }
}

/// 排序键的**两档形态**（D5 的比较口径，先把键归一，再比较）。
///
/// 存在的原因是「混合类型怎么比」必须有唯一答案：若在同一把尺里既按数值比、又按文本比，
/// 比较器就不再是全序（`"9" > "10"` 与 `"abc"` 互相矛盾），`sort_by` 的结果不可预期、
/// 更不可能用金标钉住。⇒ 定死：**数值键整体排在文本键之前**，档内各自有序。
#[derive(Clone, Debug, PartialEq)]
enum SortKey {
    /// 可解析成有限浮点数（口径同 `{{}}` 表达式：`trim` 后 `parse::<f64>()`）
    Num(f64),
    /// 其余一律按文本（含 `"nan"` / `"inf"` 这类能解析成非有限值的串——它们不能参与数值序）
    Text(String),
}

impl SortKey {
    fn of(text: &str) -> Self {
        match text.trim().parse::<f64>() {
            Ok(v) if v.is_finite() => SortKey::Num(v),
            _ => SortKey::Text(text.to_string()),
        }
    }
}

/// `Eq` 是**手写而非 derive** 的：`Num(f64)` 本身不是 `Eq`（NaN 不自反），直接 derive 会被编译器拒绝。
/// 但本枚举的 `Num` 档只收 `is_finite()` 的值（见 [`SortKey::of`]，`"nan"` / `"inf"` 一律落 `Text`），
/// 于是 [`Ord`] 里那条 `partial_cmp().unwrap_or(Equal)` 永远走得到、且与 `PartialEq` 逐例一致
/// （`0.0 == -0.0` 两处都判等）⇒ 这是一个货真价实的全序，补 `Eq` 不是压制检查。
impl Eq for SortKey {}

impl Ord for SortKey {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (SortKey::Num(a), SortKey::Num(b)) => a.partial_cmp(b).unwrap_or(Ordering::Equal),
            (SortKey::Text(a), SortKey::Text(b)) => a.cmp(b),
            // 数值档恒排文本档之前：全序、可预期、与升/降档正交。
            (SortKey::Num(_), SortKey::Text(_)) => Ordering::Less,
            (SortKey::Text(_), SortKey::Num(_)) => Ordering::Greater,
        }
    }
}

impl PartialOrd for SortKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// 按**稳定全序**产出视图 → 源 的排列（排序腿的唯一实现）。
///
/// `key_of(i)` 取第 `i` 条源数据的排序键（已折成 `String`）。数值键按数值比、文本键按文本比，
/// 混合时数值整体在前（理由见 [`SortKey`]）；升/降只是整体翻转，等键行仍保持原序
/// （`sort_by` 稳定 ⇒ 反复点列头不会让同键行乱跳）。
pub fn sort_order_by_key(
    count: usize,
    desc: bool,
    mut key_of: impl FnMut(usize) -> String,
) -> Vec<usize> {
    let mut order: Vec<usize> = (0..count).collect();
    let keys: Vec<SortKey> = (0..count).map(|i| SortKey::of(&key_of(i))).collect();
    order.sort_by(|a, b| {
        let ord = keys[*a].cmp(&keys[*b]);
        if desc { ord.reverse() } else { ord }
    });
    order
}

/// 按谓词产出视图 → 源 的**递增子序列**（过滤腿）。`keep(i)` 为假的数据行没有视图行号。
///
/// 结果天然严格递增 ⇒ 过滤不改变相对顺序（与排序腿组合时由调用方决定先排后滤，本函数不做次序假设）。
pub fn filter_order_by_predicate(count: usize, mut keep: impl FnMut(usize) -> bool) -> Vec<usize> {
    (0..count).filter(|&i| keep(i)).collect()
}

/// 大小写不敏感的「包含」匹配（`filter-match` 的缺词法）。空关键词恒真——
/// 语义是「没写关键词 = 不过滤」，而不是「什么都匹配不上」，否则清空搜索框会瞬间白屏。
#[inline]
pub fn text_contains_ignore_case(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    let hay = haystack.to_lowercase();
    hay.contains(&needle.to_lowercase())
}

/// 视图行号 → 源行号（`order` 为空的恒等档直接透传）。供只关心单个折算的调用点使用。
#[inline]
pub fn map_view_to_source(order: &[usize], view: usize, count: usize) -> Option<usize> {
    if order.is_empty() {
        return if view < count { Some(view) } else { None };
    }
    order.get(view).copied()
}

/// 组合两档映射：`outer[inner[i]]`——用于「先排序再过滤」的叠加（D5 的唯一组合口）。
///
/// 任一层越界的项直接丢弃（过滤已收窄的定义域），绝不把越界下标喂给数据层。
pub fn compose_orders(outer: &[usize], inner: &[usize]) -> Vec<usize> {
    inner.iter().filter_map(|&i| outer.get(i).copied()).collect()
}

/// 恒等排列（长度 `count` 的 `0..count`），供「只要过滤、不要排序」的调用点复用同一表形态。
#[inline]
pub fn identity_order(count: usize) -> Vec<usize> {
    (0..count).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `Table` 改造前的原始算式（逐位对照的基准，独立实现一遍，不用被测代码自己验自己）。
    fn table_formula(count: usize, pitch: f32, extent: f32, offset: f32) -> (usize, usize) {
        if count == 0 || pitch <= 0.0 {
            return (0, 0);
        }
        let start_row = (offset / pitch).floor() as usize;
        let visible_rows = (extent / pitch).ceil() as usize + 1;
        let end = (start_row + visible_rows).min(count);
        (start_row, end)
    }

    #[test]
    fn range_replicates_the_table_formula_bit_for_bit() {
        // 判据 6 的第一半：把 Table 换成消费基座后，零缓冲下的区间必须与旧算式逐位相同。
        // 扫一大片输入面（含负偏移、超末尾偏移、非整行高、视口小于行高）。
        for pitch in [1.0f32, 12.5, 24.0, 40.0, 101.0] {
            for extent in [0.0f32, 1.0, 39.0, 40.0, 100.0, 233.0, 800.0] {
                for offset in [-8.0f32, 0.0, 1.0, 39.9, 40.0, 240.0, 241.0, 10_000.0] {
                    for count in [0usize, 1, 3, 10, 25] {
                        let base = visible_range(&RowWindow::new(count, pitch, extent, offset));
                        let (o_start, o_end) = table_formula(count, pitch, extent, offset);
                        // 旧算式 start 可越过 count（那段循环自然不执行）；基座钳到 count 并保证
                        // end>=start ⇒ 比的是**实际绘制到的行集合**，不是裸端点。
                        let mine: Vec<usize> = base.iter().collect();
                        let theirs: Vec<usize> = (o_start..o_end).collect();
                        assert_eq!(mine, theirs, "pitch={pitch} extent={extent} offset={offset} count={count}");
                    }
                }
            }
        }
    }

    #[test]
    fn range_never_exceeds_viewport_plus_overscan() {
        // 判据 1 的算式侧：一万行、视口 10 行、缓冲 2 ⇒ 绘制行数 ≤ 10 + 2×2（末半行 +1 已含在视口档里）。
        let pitch = 40.0;
        let extent = 400.0;
        for offset in [0.0, 40.0, 123.0, 4_000.0, 399_960.0] {
            let r = visible_range(&RowWindow::new(10_000, pitch, extent, offset).with_overscan(2));
            assert!(
                r.len() <= (extent / pitch).ceil() as usize + 1 + 2 * 2,
                "offset={offset} 绘了 {} 行",
                r.len()
            );
            assert!(r.len() < 10_000, "全量遍历没被消掉：{}", r.len());
        }
    }

    #[test]
    fn same_offset_always_yields_the_same_rows() {
        // 判据 2：同一滚动位置反复求解 ⇒ 区间逐次相同（虚拟化的「错位/重复行」事故都表现为此处不稳）。
        let w = RowWindow::new(5_000, 24.0, 260.0, 1_007.0).with_overscan(1);
        let first = visible_range(&w);
        for _ in 0..8 {
            assert_eq!(visible_range(&w), first);
        }
        // 平移一格后必须真的变了（只比行数的实现会在这里被抓住）。
        let moved = visible_range(&RowWindow { offset: 1_031.0, ..w });
        assert!(!moved.same_as(&first));
        assert_eq!(moved.start, first.start + 1);
    }

    #[test]
    fn illegal_geometry_degrades_to_empty_range() {
        // pitch<=0 / NaN / inf / count==0 都必须落空区间，而不是炸出一屏越界下标。
        for pitch in [0.0, -40.0, f32::NAN, f32::INFINITY] {
            assert_eq!(visible_range(&RowWindow::new(100, pitch, 400.0, 0.0)), VisibleRange::EMPTY);
            // 命中侧同一条尺：这类非法行高既画不出行，也不许「凭空命中第 0 行」。
            assert_eq!(row_index_at(100.0, 0.0, pitch, 120.0, 100), None, "pitch={pitch} 命中侧没对齐");
        }
        assert_eq!(visible_range(&RowWindow::new(0, 40.0, 400.0, 0.0)), VisibleRange::EMPTY);
        // 非有限的 offset/extent 折成 0，不污染区间：只剩「视口 0 高也要画露头的那一行」。
        let r = visible_range(&RowWindow::new(50, 40.0, f32::NAN, f32::INFINITY));
        assert_eq!((r.start, r.end), (0, 1));
    }

    #[test]
    fn overscan_extends_upward_but_never_past_content() {
        let base = visible_range(&RowWindow::new(100, 40.0, 400.0, 400.0));
        let wide = visible_range(&RowWindow::new(100, 40.0, 400.0, 400.0).with_overscan(3));
        assert_eq!(base.start - wide.start, 3);
        assert_eq!(wide.end, base.end);
        // 顶到第一行时不能再减：saturating_sub 兜住，且末行档不越 count。
        let top = visible_range(&RowWindow::new(100, 40.0, 400.0, 0.0).with_overscan(7));
        assert_eq!(top.start, 0);
        let bottom = visible_range(&RowWindow::new(8, 40.0, 400.0, 0.0).with_overscan(7));
        assert_eq!(bottom.end, 8);
    }

    #[test]
    fn row_top_and_hit_row_are_inverse_of_each_other() {
        // 绘制口径与命中口径互逆：行 i 的顶缘 + 半行高，命中必须回到 i。缝隙（行间距）算上一行。
        let (view_top, offset, pitch) = (100.0f32, 37.0f32, 40.0f32);
        for i in 0..25usize {
            let top = row_top(view_top, offset, pitch, i);
            let hit = row_index_at(view_top, offset, pitch, top + pitch * 0.5, 25).unwrap();
            assert_eq!(hit, i, "行 {i} 顶缘 {top} 反算成 {hit}");
        }
        // 首行的内容起点在 `view_top - offset` 处（滚动后已顶到视口上方）：其内 0.5px 命中第 0 行，
        // 再往上一分就越过首行 ⇒ None（越过末行同理，见下一组断言）。
        assert_eq!(row_index_at(view_top, offset, pitch, view_top - offset + 0.5, 25), Some(0));
        assert_eq!(row_index_at(view_top, offset, pitch, view_top - offset - 0.5, 25), None);
        // 末行之后（尾部空白区）不算命中：与 List/Tree 现有口径一致，点到空白不选最后一行。
        let past_last = view_top - offset + 25.0 * pitch + 0.5;
        assert_eq!(row_index_at(view_top, offset, pitch, past_last, 25), None);
        assert_eq!(row_index_at(view_top, offset, pitch, past_last - 1.0, 25), Some(24));
        assert_eq!(row_index_at(view_top, offset, 0.0, 200.0, 25), None);
        assert_eq!(row_index_at(view_top, offset, pitch, 200.0, 0), None);
    }

    #[test]
    fn content_extent_subtracts_only_the_trailing_gap() {
        assert_eq!(content_extent(0, 40.0, 8.0), 0.0);
        assert_eq!(content_extent(3, 48.0, 8.0), 3.0 * 48.0 - 8.0);
        // 负 gap 视作 0（行间距不可能为负，写了也不该把内容算短）。
        assert_eq!(content_extent(3, 40.0, -5.0), 120.0);
        // 非法几何与 visible_range / row_index_at 同一条尺：非正与非有限一律「没有内容」。
        // inf 这一档是本轮补的——旧写法返回 inf 总高，配合滚动侧的 `total > height` 判据
        // 会得到「可滚范围无穷 + 一帧不画」。
        assert_eq!(content_extent(3, 0.0, 0.0), 0.0);
        assert_eq!(content_extent(3, -20.0, 0.0), 0.0);
        assert_eq!(content_extent(3, f32::INFINITY, 0.0), 0.0);
        assert_eq!(content_extent(3, f32::NEG_INFINITY, 0.0), 0.0);
        assert!(content_extent(3, f32::NAN, 0.0).is_nan() || content_extent(3, f32::NAN, 0.0) == 0.0);
        assert_eq!(content_extent(3, 40.0, f32::INFINITY), 0.0, "gap 为 inf 时相减得 -inf，由末道钳回收敛为 0");
    }

    /// 内容总高与绘制区间的**自洽金标**（收口的真正目的）：把偏移钳到
    /// `content_extent − 视口`（即「滚到底」），末行必须落进区间（`end == count`）。
    ///
    /// 断的是两家共用同一份算式之后才成立的性质：总高写短 ⇒「滚到底仍看不到最后一行」，
    /// 写长 ⇒「末尾拖出一段永远空白的可滚区」。二者都是 List / Tree 的滚动条事故形状。
    ///
    /// 表里只取 `gap <= pitch` 的组合：`List::row_pitch` 定义为 `row_height + gap`
    /// ⇒ 真实配置下间距恒不超过行步进，`gap > pitch` 属畸形几何（区间算式对它本就不保证覆盖）。
    #[test]
    fn scrolled_to_bottom_the_last_row_is_always_in_range() {
        for &count in &[1usize, 3, 7, 40, 1000] {
            for &pitch in &[1.0f32, 16.0, 30.5, 44.0] {
                for &gap in &[0.0f32, 0.5, 8.0] {
                    if gap > pitch {
                        continue;
                    }
                    for &extent in &[20.0f32, 100.0, 301.0, 1000.0] {
                        let total = content_extent(count, pitch, gap);
                        let offset = (total - extent).max(0.0);
                        let r = visible_range(&RowWindow::new(count, pitch, extent, offset));
                        assert_eq!(
                            r.end, count,
                            "count={count} pitch={pitch} gap={gap} extent={extent} offset={offset}：\
                             滚到底却画不到末行（总高与区间分叉）"
                        );
                        assert!(!r.is_empty(), "count={count} pitch={pitch} gap={gap}：滚到底不该一行都不画");
                    }
                }
            }
        }
    }

    #[test]
    fn cell_range_boundaries_always_landing_on_whole_rows() {
        let w = CellWindow {
            cells: 100,
            columns: 5,
            row_pitch: 60.0,
            extent: 130.0,
            offset: 0.0,
            overscan_rows: 0,
        };
        let r = visible_cell_range(&w);
        // 视口 130 / 行步进 60 ⇒ 露出 2.17 行，ceil + 露头 +1 = 4 个整行 × 5 列 = 20 个单元。
        assert_eq!((r.start, r.end), (0, 20));
        assert_eq!(r.start % w.columns, 0);
        assert_eq!(r.end % w.columns, 0, "区间边界必须落在整行上");
        // 末行不满一格时按 cells 收尾，绝不给出越界单元。
        let tail = CellWindow { cells: 12, columns: 5, row_pitch: 60.0, extent: 600.0, offset: 120.0, overscan_rows: 0 };
        let t = visible_cell_range(&tail);
        assert_eq!((t.start, t.end), (10, 12));
        // 滚过全部内容 ⇒ 空区间（start 也被钳住，不会返出越界下标）。
        let over = CellWindow { cells: 12, columns: 5, row_pitch: 60.0, extent: 600.0, offset: 600.0, overscan_rows: 0 };
        assert!(visible_cell_range(&over).is_empty());
        assert_eq!(visible_cell_range(&over).start, 12);
        // columns 未布局（0）⇒ 空区间，不出现除零。
        let none = CellWindow { cells: 50, columns: 0, row_pitch: 60.0, extent: 300.0, offset: 0.0, overscan_rows: 0 };
        assert_eq!(visible_cell_range(&none), VisibleRange::EMPTY);
    }

    /// 变高算式与等距算式的**一致金标**：顶缘表按等距生成时，`visible_row_range_var` 必须
    /// 与 `visible_range` 同起点，且**不多画**——等距式的末行故意多补偿一行
    /// （`ceil(extent/pitch) + 1` 是「宁多勿缺」的粗补偿），变高式按顶缘精确取相交集，
    /// 所以正确关系是 `start 相同 && end ≤ uniform.end`（不是逐位相等）。
    #[test]
    fn var_range_matches_uniform_range_on_equal_pitch() {
        for pitch in [24.0f32, 40.0, 101.0] {
            for extent in [0.0f32, 100.0, 400.0] {
                for offset in [0.0f32, 37.0, 400.0, 4_000.0] {
                    for count in [1usize, 5, 40, 200] {
                        let tops: Vec<f32> = (0..=count).map(|i| i as f32 * pitch).collect();
                        let var = visible_row_range_var(&VarRowWindow { row_tops: &tops, extent, offset, overscan: 0 });
                        let uni = visible_range(&RowWindow::new(count, pitch, extent, offset));
                        assert_eq!(
                            var.start, uni.start,
                            "pitch={pitch} extent={extent} offset={offset} count={count}：起点分叉"
                        );
                        assert!(
                            var.end <= uni.end,
                            "pitch={pitch} extent={extent} offset={offset} count={count}：\
                             变高式比等距式多画（{var:?} vs {uni:?}）"
                        );
                    }
                }
            }
        }
    }

    /// 变高算式的独立判据：行高两档（20/40）交替时，视口只覆盖真正相交的行，
    /// 滚到底仍能看到末行（与等距式的「滚到底含末行」金标同一性质）。
    #[test]
    fn var_range_covers_intersecting_rows_only_and_reaches_last_row() {
        // 20 行，行高 20/40 交替，gap 计入步进（此处 gap=0，顶缘 = 前缀和）
        let heights: Vec<f32> = (0..20).map(|r| if r % 2 == 0 { 20.0 } else { 40.0 }).collect();
        let mut tops = vec![0.0f32];
        for h in &heights {
            tops.push(tops.last().unwrap() + h);
        }
        // offset=0：视口 100 应覆盖顶缘 < 100 的行 = 前 4 行（顶缘 0/20/60/80）
        let r = visible_row_range_var(&VarRowWindow { row_tops: &tops, extent: 100.0, offset: 0.0, overscan: 0 });
        assert_eq!((r.start, r.end), (0, 4), "顶缘 0/20/60/80 都 < 100 ⇒ 4 行");
        // 滚到底（total=600，视口 100 ⇒ offset=500）：末行（顶缘 560，高 40）必须入区间
        let r = visible_row_range_var(&VarRowWindow { row_tops: &tops, extent: 100.0, offset: 500.0, overscan: 0 });
        assert_eq!(r.end, 20, "滚到底必须能看到末行");
        assert!(r.start >= 15, "深滚时 start 应平移，而不是停在头部");
        // 缓冲：overscan=1 只向两侧各扩一行
        let r = visible_row_range_var(&VarRowWindow { row_tops: &tops, extent: 100.0, offset: 0.0, overscan: 1 });
        assert_eq!((r.start, r.end), (0, 5));
        // 非法输入回落：空表 / 单点表 / 非有限 offset 折 0
        assert_eq!(visible_row_range_var(&VarRowWindow { row_tops: &[0.0], extent: 100.0, offset: 0.0, overscan: 0 }), VisibleRange::EMPTY);
        assert_eq!(
            visible_row_range_var(&VarRowWindow { row_tops: &tops, extent: 100.0, offset: f32::NAN, overscan: 0 }),
            visible_row_range_var(&VarRowWindow { row_tops: &tops, extent: 100.0, offset: 0.0, overscan: 0 })
        );
    }

    /// 变高命中与变高绘制互逆：每行的顶缘 + 半高命中必须回到该行；缝隙归上一行、
    /// 越过末行返 None——与 [`row_index_at`] 的语义逐条对齐。
    #[test]
    fn var_hit_and_draw_are_inverse_of_each_other() {
        let heights: Vec<f32> = (0..10).map(|r| if r % 3 == 0 { 30.0 } else { 50.0 }).collect();
        let mut tops = vec![0.0f32];
        for h in &heights {
            tops.push(tops.last().unwrap() + h);
        }
        for r in 0..10usize {
            let mid = tops[r] + heights[r] * 0.5;
            assert_eq!(row_index_at_var(&tops, mid, 10), Some(r), "行 {r} 中点命中错位");
            // 行顶缘本身（含缝隙语义）也归该行
            assert_eq!(row_index_at_var(&tops, tops[r], 10), Some(r));
        }
        assert_eq!(row_index_at_var(&tops, -0.5, 10), None, "内容系负坐标不命中");
        let past = tops[10] + 1.0;
        assert_eq!(row_index_at_var(&tops, past, 10), None, "越过末行不命中");
    }

    #[test]
    fn sort_proxy_is_a_bijection_and_stable_on_equal_keys() {
        // 判据 5 前半：纯排序档必须是双射（`order` 为 0..count 的排列）且等键保序。
        let keys = ["b", "a", "b", "c", "a"];
        let order = sort_order_by_key(keys.len(), false, |i| keys[i].to_string());
        assert_eq!(order.len(), keys.len());
        let mut seen = vec![false; keys.len()];
        for &s in &order {
            assert!(!seen[s], "源行 {s} 出现两次");
            seen[s] = true;
        }
        assert!(seen.iter().all(|&v| v));
        // 等键的 "a"(1,4) 与 "b"(0,2) 各自保持原相对序。
        assert_eq!(order, vec![1, 4, 0, 2, 3]);
        let proxy = RowProxy::from_order(order.clone(), keys.len());
        assert!(!proxy.is_identity());
        for view in 0..order.len() {
            assert_eq!(proxy.source_to_view(proxy.view_to_source(view).unwrap()), Some(view));
        }
    }

    #[test]
    fn numeric_keys_sort_numerically_not_lexically() {
        // "9" 必须排在 "10" 前（按文本会反过来），与  表达式的「数值优先」同一条尺。
        let vals = ["9", "10", "100", "1.5", "abc", "2"];
        let order = sort_order_by_key(vals.len(), false, |i| vals[i].to_string());
        let sorted: Vec<&str> = order.iter().map(|&i| vals[i]).collect();
        assert_eq!(sorted, vec!["1.5", "2", "9", "10", "100", "abc"]);
        let desc = sort_order_by_key(vals.len(), true, |i| vals[i].to_string());
        let dsorted: Vec<&str> = desc.iter().map(|&i| vals[i]).collect();
        assert_eq!(dsorted, vec!["abc", "100", "10", "9", "2", "1.5"]);
    }

    #[test]
    fn filter_proxy_is_injective_and_drops_filtered_rows() {
        let keep = [true, false, true, true, false];
        let order = filter_order_by_predicate(keep.len(), |i| keep[i]);
        assert_eq!(order, vec![0, 2, 3]);
        let proxy = RowProxy::from_order(order, keep.len());
        assert_eq!(proxy.view_count(), 3, "视图行数 = 保留行数，不是源行数");
        assert_eq!(proxy.source_count(), 5);
        // 被滤掉的源行没有视图行号（判据 5 后半的单射侧）。
        assert_eq!(proxy.source_to_view(1), None);
        assert_eq!(proxy.source_to_view(4), None);
        assert_eq!(proxy.view_to_source(1), Some(2));
        assert_eq!(proxy.view_to_source(3), None);
    }

    #[test]
    fn identity_proxy_short_circuits_without_building_a_table() {
        let proxy = RowProxy::identity(10);
        assert!(proxy.is_identity());
        assert!(proxy.order().is_empty(), "恒等档不该分配映射表");
        assert_eq!(proxy.view_to_source(9), Some(9));
        assert_eq!(proxy.view_to_source(10), None);
        assert_eq!(proxy.source_to_view(3), Some(3));
        // 显式给出 0..count 的排列也判为恒等（组合口传回恒等序时不留冗余表）。
        let built = RowProxy::from_order(identity_order(10), 10);
        assert!(built.is_identity());
    }

    #[test]
    fn composed_order_is_sort_then_filter_in_one_table() {
        // 「先排序再过滤」叠加后仍是一张表：outer = 全排列（排序结果），inner = 子序列（过滤结果）。
        let outer = vec![3, 1, 4, 0, 2];
        let inner = vec![0, 2, 4]; // 过滤保留的是**排序后**视图位 0/2/4
        let composed = compose_orders(&outer, &inner);
        assert_eq!(composed, vec![3, 4, 2]);
        // 越界的排序位被丢弃，不会把非法下标喂给数据层。
        assert_eq!(compose_orders(&[0, 1], &[1, 5]), vec![1]);
        assert_eq!(map_view_to_source(&composed, 1, 5), Some(4));
        assert_eq!(map_view_to_source(&[], 1, 5), Some(1), "空表 = 恒等透传");
        assert_eq!(map_view_to_source(&[], 7, 5), None);
    }

    #[test]
    fn sort_order_text_and_case_matching_follow_the_dsl_conventions() {
        assert_eq!(SortOrder::from_text(" DESC "), SortOrder::Descending);
        assert_eq!(SortOrder::from_text("descending"), SortOrder::Descending);
        assert_eq!(SortOrder::from_text("-"), SortOrder::Descending);
        assert_eq!(SortOrder::from_text("asc"), SortOrder::Ascending);
        // 不可识别的词回落升序（与 gravity 词表「不可识别按未声明」同族口径：绝不猜反方向）。
        assert_eq!(SortOrder::from_text("whatever"), SortOrder::Ascending);
        assert!(text_contains_ignore_case("Hello 世界", "ll"));
        assert!(text_contains_ignore_case("Hello", "LO"));
        assert!(!text_contains_ignore_case("Hello", "xyz"));
        // 空关键词 = 不过滤（清空搜索框不能白屏）；空串配非空关键词仍是不匹配。
        assert!(text_contains_ignore_case("abc", ""));
        assert!(!text_contains_ignore_case("", "abc"));
    }
}
