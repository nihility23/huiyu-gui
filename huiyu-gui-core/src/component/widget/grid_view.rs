//! GridView 网格视图
//!
//! 与 [List](super::list) 的分工：List 是「一维行流」，GridView 是「二维单元流」——
//! 单元按 `columns` 折行、整行推进。二者共用同一套数据接口
//! （[`ListItemData`]，故 `data:` / `model:` 绑定与行模板插值语法一字不改）与同一个
//! **虚拟化基座**（[`visible_cell_range`]）。
//!
//! 为什么必须走基座而不是自己算行列：全仓「滚动偏移 → 该渲染哪几行」只允许一处算式
//! （Roadmap 硬约束）。网格若自写 `for row in start_row..end_row`，就等于第四份会分叉的实现
//! ——`visible_cell_range` 内部把「单元数 / 列数」折成逻辑行后转交 `visible_range`，
//! 并把区间边界**钳到整行**（半行露头时整行都画，否则网格里会缺一列）。
//!
//! 与  的 `GridLayout` 的分别：那是**静态容器**（子件写死在 DSL 里、无模型、无虚拟化），
//! 本件是**模型驱动 + 虚拟化**（一万张卡片只遍历屏幕上那两三行）。

/// `render_cell_image` 的参数包，避免长参数列表。
/// `render_cell_label` 的参数包，避免长参数列表。
/// `render_fallback_text` 的参数包，避免长参数列表。
/// `render_delegate` 的参数包，避免长参数列表。
struct RenderDelegateArgs<'a> {
    render: &'a mut dyn Render,
    node: &'a Component,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    index: usize,
}

pub struct RenderFallbackTextArgs<'a> {
    pub render: &'a mut dyn Render,
    pub cx: f32,
    pub cy: f32,
    pub cw: f32,
    pub ch: f32,
    pub index: usize,
}

pub struct RenderCellLabelArgs<'a> {
    pub render: &'a mut dyn Render,
    pub node: &'a Component,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub index: usize,
}

pub struct RenderCellImageArgs<'a> {
    pub render: &'a mut dyn Render,
    pub node: &'a Component,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub index: usize,
}

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};
use std::cell::{Cell, RefCell};
use super::scrollview::ScrollAnimator;
use std::collections::HashMap;
use std::sync::Arc;

use crate::component::virtual_view::{
    content_extent, row_index_at_var, visible_cell_range, visible_row_range_var, CellWindow, VarRowWindow,
    VirtualStats, VisibleRange,
};
use crate::component::widget::layout_util;
use crate::component::widget::list::{ListItemData, List};
use crate::component::widget::widget_trait::{Clickable, Widget, ClickCallback};
use crate::operation::hoverable::Hoverable;

/// 单元默认尺寸（DSL 未写 `cell-width` / `cell-height` 时）。
const DEFAULT_CELL_HEIGHT: f32 = 90.0;

/// 真实件档的**注入缓冲行数**：可视区上下各多烘这么多行。
///
/// 注入件的成本在「整树重建」而不是在件数（见 [`GridView::bake_window`]）：按可视区间精确烘，
/// 滚轮每跨一行就重建一次（实测 1.6–2ms）；多烘 2 行后跨行滚动落在缓冲里只做平移（几十微秒），
/// 代价是常驻件数多 4 行。取 2 是「重建频率降到 1/3」与「多常驻 ~40% 件」的折中。
const BAKE_BUFFER_ROWS: usize = 2;

// 注入单元的标记契约（属性名 + 编解码）与 `Component` 同放在 `huiyu-gui-ui::tree::tokenizer`：
// 烘的一侧在 core、读的一侧在 locate（布局层不能反向依赖 core），故真源只能落在共同的下游 crate，
// 这里 `pub use` 出来供本模块与工厂侧按 `grid_view::GRID_CELL_MARKER` 一条路径取用。
pub use huiyu_gui_ui::tree::tokenizer::{
    bake_cell_marker, cell_marker_of, parse_cell_marker, GRID_CELL_MARKER, GRID_ITEM_INDEX_ATTR,
};

/// 委托单元的渲染档位（DSL `delegate-mode`）。
///
/// - [`DelegateMode::Draw`]（缺省）：单元由宿主**自绘**——`GridView::render_delegate` 按 tag 白名单
///   画 Label / Image / 一层容器。一万个单元也只有一份 `Component` 树，快且省内存；代价是白名单外
///   的标签不会落屏（会提示一次），且单元内不能有交互件与伪类。
/// - [`DelegateMode::Widgets`]：单元是**真实件**——工厂按 [`GridView::visible_cells`] 的窗口把委托模板
///   克隆注入组件树（复用 Repeater 的注入内核），走标准 `build_widgets_recursive` /
///   `render_widgets_recursive` 链路，滑出窗口即随下一次整树重建回收。模板内任意 tag 均可用、可绑
///   事件；代价是跨行边界一次整树重建，且本件必须是**主注册表件**（不能嵌在 ScrollView / Tab /
///   Dialog / Badge / Splitter 等「宿主自持子件」的容器里，否则注入件既不进主表也不走主递归）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DelegateMode {
    Draw,
    Widgets,
}

/// [`GridView::sync_action`] 的三档结论：这一帧的注入窗口该怎么动。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GridSyncAction {
    /// 区间边界与落位都没动 ⇒ 什么都不做（停在同一行内，或页面压根没滚）。
    Idle,
    /// 区间边界不变、只有亚行位移 ⇒ 把已注入件整体平移给定增量，**不**做整树重建。
    Translate(f32),
    /// 可视区间跨了行边界（或这份实例还没烘过）⇒ 请工厂重注注入窗口。
    Rebake,
}



/// 网格视图组件。
///
/// 状态口径与 List 的  保持一致：**选中按源数据下标存**（本件暂无排序/过滤代理，
/// 源下标 == 视图单元号），**悬停按视图单元号存**（鼠标位置的投影），@click 回调报源下标。
/// 行顶坐标缓存：`(列数, 行高, 行数, 行顶列表)`。
type RowTopsCache = (usize, f32, usize, Arc<Vec<f32>>);
pub struct GridView {
    /// DSL 字符串 id（供命令式定位）。
    pub id: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    /// 显式列数（DSL `columns`）。`0` = 由 `min-cell-width` 与组件宽度反推。
    pub columns: usize,
    /// 单元最小宽度（DSL `min-cell-width`）：列数自动档下「窄到挤不动」的阈值。
    pub min_cell_width: f32,
    /// 单元宽度（DSL `cell-width`）。`0` = 由列数均分可用宽度（**不会**超出组件宽度）。
    pub cell_width: f32,
    /// 单元高度（DSL `cell-height`）。
    pub cell_height: f32,
    /// 单元间距（DSL `cell-gap`，横纵同值）：相邻单元之间额外留出的空白，
    /// 行末与列末不再补 gap（口径与 List 的 `row-gap` 一致）。
    pub cell_gap: f32,

    /// 单元总数（与 `data.len()` 同步；未绑定数据时可由 `item-count` 直接指定）。
    pub item_count: usize,
    /// 绑定的数据项（与 List 同一 trait，`data:` / `model:` 通道共用）。
    data: Vec<Box<dyn ListItemData>>,
    /// 单元委托模板（DSL 子节点 `GridItemLayout`）。
    delegate: Option<Component>,

    /// 垂直滚动偏移。
    pub scroll_offset: f32,
    pub smooth_enabled: bool,
    pub inertia_enabled: bool,
    y_anim: Cell<ScrollAnimator>,
    /// 当前悬停单元（**视图单元号**）。
    hovered_index: Option<usize>,
    /// 当前选中单元（**源数据下标**）。
    selected_index: Option<usize>,
    /// 按下待提交：`(视图单元号, mx, my)`。选中与 @click 延迟到抬起后的 MouseClickEvent 提交
    /// （与 List 同口径：按下拖动滚动不应产生条目点击）。
    pending_press: Option<(usize, f32, f32)>,

    /// 是否正在拖自身滚动条滑块（1:1 落位期间吞掉合成滚轮增量）。
    is_dragging_scrollbar: bool,
    scrollbar_drag_start_y: f32,
    scrollbar_drag_start_offset: f32,

    // —— 外观（与 List 同一族属性名与回落链）——
    pub background_color: Option<ColorStyle>,
    pub border_width: Option<f32>,
    pub border_color: Option<String>,
    pub border_radius: f32,
    /// 外框总开关：`None` = 沿用默认（恒画主题边框），`Some(false)` = 只关四周一圈。
    pub show_border: Option<bool>,
    /// 单元底纹（未写时回退主题 `list_item_bg_normal`）。
    pub cell_bg_color: Option<String>,

    /// 委托模板内 `Image` 的位图缓存（路径 → 解码结果），避免每帧每格重复解码。
    /// 单元渲染档位（DSL `delegate-mode`，缺省 [`DelegateMode::Draw`]）。
    /// 建件 / 渲染 / 同步三侧共用这一个判据，不再各自解析属性字符串。
    delegate_mode: DelegateMode,
    /// widgets 档：上一次烘注入件时所用的 `scroll_offset`。它与当下值的差就是「已注入件还差多少
    /// 位移」——平移快路径的唯一尺（不记它则每次重烘后都按 offset=0 落位，表现为整屏跳回顶部）。
    baked_offset: f32,
    /// widgets 档：当前组件树里**实际存在**的注入单元区间 `[start, end)`。
    /// `None` = 这份实例还没烘过（首帧、或整树重建换了新实例）⇒ 下一次判据必为 `Rebake`。
    injected_window: Option<(usize, usize)>,

    /// 委托模板内 `Image` 的位图缓存（路径 → 解码结果），避免每帧每格重复解码。
    icon_cache: RefCell<HashMap<String, Arc<crate::common::asset_image::DecodedRgba>>>,

    /// 变高行顶缘缓存（§25 建议 4「单元高度按数据插值」）：`Some` = 模板高度是数据插值
    /// （如 `height: {{text_h}}`），行步进逐行可变，顶缘前缀表按 (列数, 宽度, 单元数) 记账，
    /// 数据 / 模板 / 几何任一变化即失效重建；`None` = 等距档（走基座原式，零回归）。
    row_tops_cache: RefCell<Option<RowTopsCache>>,
}

impl GridView {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        GridView {
            id: String::new(),
            x,
            y,
            width,
            height,
            columns: 0,
            min_cell_width: 0.0,
            cell_width: 0.0,
            cell_height: DEFAULT_CELL_HEIGHT,
            cell_gap: 0.0,
            item_count: 0,
            data: Vec::new(),
            delegate: None,
            scroll_offset: 0.0,
            smooth_enabled: true,
            inertia_enabled: true,
            y_anim: Cell::new(ScrollAnimator::new()),
            hovered_index: None,
            selected_index: None,
            pending_press: None,
            is_dragging_scrollbar: false,
            scrollbar_drag_start_y: 0.0,
            scrollbar_drag_start_offset: 0.0,
            background_color: None,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
            show_border: None,
            cell_bg_color: None,
            delegate_mode: DelegateMode::Draw,
            baked_offset: 0.0,
            injected_window: None,
            icon_cache: RefCell::new(HashMap::new()),
            row_tops_cache: RefCell::new(None),
        }
    }

    // ============================ 数据 ============================

    /// 绑定数据（`data:` / `model:` 通道最终落在这里）。
    pub fn set_data_boxed(&mut self, items: Vec<Box<dyn ListItemData>>) {
        let pressed_before = self.pending_press.map(|(i, _, _)| self.get_item_display_value(i));
        let changed_count = self.item_count != items.len();
        self.item_count = items.len();
        self.data = items;
        if changed_count || self.pending_press.is_some_and(|(i, _, _)| Some(self.get_item_display_value(i)) != pressed_before) { self.pending_press = None; }
        if changed_count { self.hovered_index = None; }
        self.invalidate_row_tops();
        self.clamp_after_row_change();
    }

    pub fn set_data<T: ListItemData + 'static>(&mut self, items: Vec<T>) {
        self.set_data_boxed(items.into_iter().map(|i| Box::new(i) as Box<dyn ListItemData>).collect());
    }

    pub fn clear_data(&mut self) {
        self.set_data_boxed(Vec::new());
    }

    /// 未绑定数据的静态档位：只给单元数，单元画 `display_value` 缺省文本（与 List 的 `item-count` 同用法）。
    pub fn set_item_count(&mut self, count: usize) {
        if count == self.item_count {
            return;
        }
        self.item_count = count;
        self.invalidate_row_tops();
        self.clamp_after_row_change();
    }

    /// 行数口径变化后的善后：越界的选中/悬停/待提交一律作废，滚动偏移钳回新上限。
    /// 漏掉这一步会表现为「筛完还剩一段拖得动的空白」「点亮一条不存在的数据」。
    fn clamp_after_row_change(&mut self) {
        let cells = self.effective_cell_count();
        if self.selected_index.is_some_and(|i| i >= self.item_count) {
            self.selected_index = None;
        }
        if self.hovered_index.is_some_and(|i| i >= cells) {
            self.hovered_index = None;
        }
        if self.pending_press.is_some_and(|(i, _, _)| i >= cells) {
            self.pending_press = None;
        }
        let max = self.get_max_scroll_offset();
        if self.scroll_offset > max {
            self.scroll_offset = max;
        }
    }

    pub fn set_delegate_template(&mut self, template: Component) {
        self.delegate = Some(template);
        self.invalidate_row_tops();
    }

    // ============================ 真实件委托档（delegate-mode: widgets） ============================

    /// 设定渲染档位（`create_widget` 读完 DSL `delegate-mode` 后调用）。
    pub fn set_delegate_mode(&mut self, mode: DelegateMode) {
        self.delegate_mode = mode;
    }

    /// 当前档位。
    pub fn delegate_mode(&self) -> DelegateMode {
        self.delegate_mode
    }

    /// 本网格是否走「真实件」档（见 [`DelegateMode`]）。建件 / 渲染 / 同步三侧的唯一判据出口。
    pub fn is_widget_delegate(&self) -> bool {
        self.delegate_mode == DelegateMode::Widgets
    }

    /// 当前已注入的单元窗口 `[start, end)`，`None` = 尚无注入件。
    pub fn injected_window(&self) -> Option<(usize, usize)> {
        self.injected_window
    }

    /// 本次该注入的单元窗口 = 可视区间**上下各多烘 `BAKE_BUFFER_ROWS` 行**。
    ///
    /// 为什么不是“可视区间要多少烘多少”：注入件的代价不在数量，而在**整树重建**（一次 `locate` +
    /// 全量 `build_widgets_for_view_sync`，实测约 1.6–2ms）。按可视区间精确烘，滚轮每跨一行就重建
    /// 一次；多烘几行后，跨行滚动落在缓冲里，只需把已有件整体平移（`sync_action` 的 `Translate`，
    /// 几十微秒），只有滚到缓冲边缘才付一次重建。注入件本来就被网格矩形裁掉（`render_widgets_recursive`
    /// 的 GridView 分支自己 `push_clip`），多烘的行不会画到框外。
    pub fn bake_window(&self) -> VisibleRange {
        let vis = self.visible_cells();
        if vis.is_empty() {
            return vis;
        }
        let cols = self.column_count();
        if cols == 0 {
            return vis;
        }
        let cells = self.effective_cell_count();
        let rows = cells.div_ceil(cols);
        // `vis.end` 是「末个应绘下标的后一位」，换成行要**向上取整**；两端都钳到 [0, rows]。
        let first_row = vis.start / cols;
        let last_row = vis.end.div_ceil(cols);
        let s = first_row.saturating_sub(BAKE_BUFFER_ROWS);
        let e = (last_row + BAKE_BUFFER_ROWS).min(rows);
        VisibleRange {
            start: (s * cols).min(cells),
            end: (e * cols).min(cells),
        }
    }

    /// 这一帧注入窗口该动什么。**只管滚动**这一件事：数据 / 模板内容变化引发的重烘走
    /// [`crate::ui::WidgetFactory`] 的 sync 腿（那里才有项数据可比），两条腿各自收敛、互不重复计数。
    ///
    /// 判据只有两条：**可视区间是否仍被已烘窗口包住**、**亚行位移**够不够半像素。分开记账的理由——
    /// 滚轮一格通常不足一行（`row_pitch` 普遍大于增量），若每格都重烘就把一次 ≥5ms 的整树重建摊进
    /// 每一帧滚动，比自绘档还卡；而可视区间没越出已烘窗口时，已注入的件只需整体平移
    /// `baked_offset - scroll_offset`，成本是线性几次 `set_position`。
    pub fn sync_action(&self) -> GridSyncAction {
        if !self.is_widget_delegate() {
            return GridSyncAction::Idle;
        }
        let cur = self.visible_cells();
        match self.injected_window {
            None => GridSyncAction::Rebake,
            Some((start, end)) => {
                // 越出已烘窗口（含列表变短、可视区间整体挪出）⇒ 只能重烘。
                // 判「包含」而不是「相等」：`bake_window` 会多烘缓冲行，跨行滚动仍落在缓冲内。
                if cur.start < start || cur.end > end {
                    return GridSyncAction::Rebake;
                }
                // 位置一致 ⇒ 只剩亚行位移。不足半像素按「没动」处理：浮点抖动不该触发整树重排。
                let delta = self.baked_offset - self.scroll_offset;
                if delta.abs() < 0.5 {
                    GridSyncAction::Idle
                } else {
                    GridSyncAction::Translate(delta)
                }
            }
        }
    }

    /// 平移落地后回写落位尺（registry 挪完注入件后代时调用）。
    pub fn commit_translate(&mut self) {
        self.baked_offset = self.scroll_offset;
    }

    /// 工厂重注一个窗口后回写账。区间与落位**一起写**：分开写就会出现「窗口已更新、落位还是旧的」
    /// 这种半更新态，下一帧判据会把它当成位移再平移一次，表现为卡片整体偏移一格。
    pub fn set_baked_window(&mut self, start: usize, end: usize) {
        self.injected_window = Some((start, end));
        self.baked_offset = self.scroll_offset;
    }

    /// 真实件档：单元不由本件自绘，故 `GridView::render` 只铺底；外框与滚动条挪到注入件**之上**
    /// 由 [`GridView::draw_top_chrome`] 画。自绘档不存在这个问题（它本来就是先铺底再逐格画）。
    pub fn draw_delegate_backdrop(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();
        let base = self
            .background_color
            .clone()
            .unwrap_or_else(|| ColorStyle::Color(theme.list_item_bg_normal));
        render.push_clip(self.x as i32, self.y as i32, self.width as u32, self.height as u32);
        Self::fill(render, self.x, self.y, self.width, self.height, base);
        render.pop_clip();
    }

    /// 真实件档的顶层装饰（外框 + 滚动条），由主渲染递归在裁剪过的注入子树之后调用。
    pub fn draw_top_chrome(&self, render: &mut dyn Render) {
        self.draw_border(render);
        self.draw_scrollbar(render);
    }

    pub fn get_selected_index(&self) -> Option<usize> {
        self.selected_index
    }

    /// 命令式设置选中（按**源数据下标**，与 [`GridView::get_selected_index`] 对称）。
    pub fn set_selected_index(&mut self, index: usize) {
        if index < self.item_count {
            self.selected_index = Some(index);
        }
    }

    /// 取值口：视图单元号 → 数据 `display_value`。越界返 `None`（不留幽灵单元）。
    pub fn get_item_display_value(&self, index: usize) -> Option<String> {
        self.data.get(index).map(|item| item.display_value())
    }

    pub fn get_item_cloned_any(&self, index: usize) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        self.data.get(index).map(|item| item.clone_any())
    }

    // ============================ 几何（唯一算式） ============================

    /// 单元总数（绘制 / 命中 / 内容高同一条尺）。
    pub fn effective_cell_count(&self) -> usize {
        self.item_count
    }

    /// 列数：`columns` 显式优先；否则由 `min-cell-width` 反推「放得下几列」；
    /// 两者都没写（或宽度还没算出来）⇒ **1 列**，绝不返 0（0 列会让基座直接给空区间，
    /// 表现为「一行都不画」，比退化成单列更难排查）。
    pub fn column_count(&self) -> usize {
        if self.columns > 0 {
            return self.columns;
        }
        let min_w = self.min_cell_width;
        let gap = self.cell_gap.max(0.0);
        if min_w <= 0.0 || !min_w.is_finite() || self.width <= 0.0 {
            return 1;
        }
        // n 列占 `n*min_w + (n-1)*gap` ⇒ n = floor((可用宽 + gap) / (min_w + gap))
        let n = ((self.width + gap) / (min_w + gap)).floor();
        if n.is_finite() {
            (n as usize).max(1)
        } else {
            1
        }
    }

    /// 单元实际宽度：显式 `cell-width` 优先；否则把可用宽度按列数均分（列间距先扣掉）。
    ///
    /// 这一步刻意**不做**「均分后仍小于 min-cell-width 就减列」的二次收敛：那会让列数与宽度
    /// 互相回推（改一处动两处），观感上表现为「窗口动一像素、列数抖一下」。列数说了算，
    /// 宽度只是把剩余空间摊平，写死单向依赖更好解释。
    pub fn cell_w(&self) -> f32 {
        if self.cell_width > 0.0 && self.cell_width.is_finite() {
            return self.cell_width;
        }
        let cols = self.column_count() as f32;
        let gap = self.cell_gap.max(0.0);
        ((self.width - gap * (cols - 1.0)) / cols).max(1.0)
    }

    /// 单元行步进 = 单元高 + 间距（渲染、命中、滚动统一按它推进）。
    pub fn row_pitch(&self) -> f32 {
        let h = if self.delegate.is_some() {
            self.delegate_height().unwrap_or(self.cell_height)
        } else {
            self.cell_height
        };
        h.max(0.0) + self.cell_gap.max(0.0)
    }

    /// 委托模板自报高度（`GridItemLayout` 自身或其第一个子节点的 `height`），与 List 的
    /// `set_item_layout_template` 同一口径：模板写了高度就以它为准，否则回退 `cell-height`。
    fn delegate_height(&self) -> Option<f32> {
        let t = self.delegate.as_ref()?;
        layout_util::attr_px(t, "height").or_else(|| t.children.first().and_then(|c| layout_util::attr_px(c, "height")))
    }

    // ============================ 变高行（§25 建议 4：单元高度按数据插值） ============================

    /// 模板高度是否为**数据插值**（`height: {{text_h}}` / `height: $text_h`）。
    /// 是 ⇒ 行步进逐行可变，走基座 [`visible_row_range_var`]；否则等距档走 [`visible_cell_range`]。
    /// 注意 tokenizer 把 `{{h}}` 存成**无花括号**的 `Interpolation("h")`（纯字段名档），
    /// 故此处把字段名补回花括号形态，交给 [`Self::resolve_cell_text`] 统一解析。
    fn var_height_text(&self) -> Option<String> {
        let t = self.delegate.as_ref()?;
        for node in std::iter::once(t).chain(t.children.first()) {
            match node.attributes.get("height") {
                Some(AttrValue::Interpolation(s)) => {
                    // 无花括号字段名补回 `{{…}}` 形态（显式拼接，format! 的花括号转义太易错）
                    let mut out = String::with_capacity(s.len() + 4);
                    out.push_str("{{");
                    out.push_str(s.trim());
                    out.push_str("}}");
                    return Some(out);
                }
                Some(AttrValue::String(s)) if s.contains("{{") || s.contains('$') => return Some(s.clone()),
                _ => {}
            }
        }
        None
    }

    /// 是否处于变高档。
    pub(crate) fn var_height_enabled(&self) -> bool {
        self.var_height_text().is_some()
    }

    /// 等距档的行高基线（模板静态高度 > `cell-height`），变高档里作为插值失败与取整的兜底。
    fn base_cell_height(&self) -> f32 {
        if self.delegate.is_some() {
            self.delegate_height().unwrap_or(self.cell_height)
        } else {
            self.cell_height
        }
    }

    /// 第 `row` 行的行高：取**该行各单元**插值结果的最大值（同行的矮卡不裁、高卡不叠）。
    /// 插值权威：只要行内有任一单元解析出正有限值就以它为准（缺省 `cell-height` 不设下限，
    /// 否则 `{{h}}` 的 20/40 小档会被缺省大高顶掉）；全部解析失败 / 非有限 / 非正才落回基线。
    fn row_height_of(&self, row: usize, cols: usize, base: f32) -> f32 {
        let text = match self.var_height_text() {
            Some(t) => t,
            None => return base,
        };
        let mut best: Option<f32> = None;
        for c in 0..cols {
            let idx = row * cols + c;
            if idx >= self.effective_cell_count() {
                break;
            }
            let resolved = self.resolve_cell_text(&text, idx);
            if let Ok(v) = resolved.trim().trim_end_matches("px").trim().parse::<f32>()
                && v.is_finite() && v > 0.0 {
                    best = Some(best.map_or(v, |b: f32| b.max(v)));
                }
        }
        best.unwrap_or(base).max(0.0)
    }

    /// 顶缘前缀表缓存键：列数 / 宽度 / 单元数任一变化都重建（列数随宽度反推，宽度由布局写入）。
    fn row_tops_arc(&self) -> Arc<Vec<f32>> {
        let cols = self.column_count();
        let cells = self.effective_cell_count();
        if let Some((c, w, n, tops)) = self.row_tops_cache.borrow().as_ref()
            && *c == cols && *w == self.width && *n == cells {
                return Arc::clone(tops);
            }
        let rows = cells.div_ceil(cols);
        let gap = self.cell_gap.max(0.0);
        let base = self.base_cell_height().max(0.0);
        let mut tops = Vec::with_capacity(rows + 1);
        tops.push(0.0);
        let mut acc = 0.0f32;
        for r in 0..rows {
            acc += self.row_height_of(r, cols, base) + gap;
            tops.push(acc);
        }
        let arc = Arc::new(tops);
        *self.row_tops_cache.borrow_mut() = Some((cols, self.width, cells, Arc::clone(&arc)));
        arc
    }

    /// 顶缘缓存失效（数据 / 模板变化时调用；宽度变化由缓存键兜住，不必挂进 set_size）。
    fn invalidate_row_tops(&mut self) {
        self.row_tops_cache.borrow_mut().take();
    }

    /// 第 `row` 行的顶缘（内容系）与行高（不含 gap）；等距档返回 `None` 走原算式。
    fn var_row_band(&self, row: usize) -> Option<(f32, f32)> {
        if !self.var_height_enabled() {
            return None;
        }
        let tops = self.row_tops_arc();
        let top = *tops.get(row)?;
        let next = *tops.get(row + 1)?;
        Some((top, (next - top - self.cell_gap.max(0.0)).max(0.0)))
    }

    /// 逻辑行数（基座按行做区间裁剪，网格的行 = `columns` 个单元）。
    pub fn row_count(&self) -> usize {
        self.effective_cell_count().div_ceil(self.column_count())
    }

    /// 内容总高 = 行数 × 行步进 - 间距（末行之后不留 gap）。走基座 [`content_extent`]，
    /// 与滚动条滑块长度、可滚上限、绘制区间共用一条算式 ⇒ 三者不会分叉。
    /// 变高档走顶缘前缀表（同一尾 gap 口径：总高减末行之后的那个间距）。
    pub fn content_height(&self) -> f32 {
        if self.var_height_enabled() {
            let tops = self.row_tops_arc();
            let gap = self.cell_gap.max(0.0);
            return tops.last().map(|t| (t - gap).max(0.0)).unwrap_or(0.0);
        }
        content_extent(self.row_count(), self.row_pitch(), self.cell_gap)
    }

    pub fn get_max_scroll_offset(&self) -> f32 {
        let total = self.content_height();
        if total > self.height {
            total - self.height
        } else {
            0.0
        }
    }

    /// 本帧**真正要遍历的单元下标区间**（判据 1 的可测形态）。缓冲 1 行，与 List 同档。
    /// 变高档走基座 [`visible_row_range_var`]（同一模块的唯一算式出口），区间同样钳到整行。
    pub fn visible_cells(&self) -> VisibleRange {
        if self.var_height_enabled() {
            let tops = self.row_tops_arc();
            let cols = self.column_count();
            let cells = self.effective_cell_count();
            let r = visible_row_range_var(&VarRowWindow {
                row_tops: &tops,
                extent: self.height,
                offset: self.scroll_offset,
                overscan: 1,
            });
            return VisibleRange {
                start: (r.start.saturating_mul(cols)).min(cells),
                end: (r.end.saturating_mul(cols)).min(cells),
            };
        }
        visible_cell_range(&CellWindow {
            cells: self.effective_cell_count(),
            columns: self.column_count(),
            row_pitch: self.row_pitch(),
            extent: self.height,
            offset: self.scroll_offset,
            overscan_rows: 1,
        })
    }

    /// 虚拟化**结构读数**：与 List / Tree 同一个出口形状，
    /// `total` 报的是**单元数**（不是逻辑行数，网格的行 = `columns` 个单元），
    /// `walked` 报的是本帧真正遍历的**单元数**（= 可视行数 × 列数，末行不满时更少）。
    /// 存在理由与口径约束见 [`VirtualStats`]；只组装、不算，只读不改状态。
    pub fn virtual_stats(&self) -> VirtualStats {
        let range = self.visible_cells();
        VirtualStats::new(self.effective_cell_count(), &range, self.scroll_offset, self.get_max_scroll_offset(), self.content_height())
    }

    /// 第 `index` 个单元的屏幕矩形 `(x, y, w, h)`（绘制与命中共用，杜绝各算各的）。
    /// 变高档：行顶缘与行高都取自前缀表，同行的矮卡不裁、高卡不叠。
    pub fn cell_rect(&self, index: usize) -> (f32, f32, f32, f32) {
        let cols = self.column_count();
        let gap = self.cell_gap.max(0.0);
        let cw = self.cell_w();
        let row = index / cols;
        let col = index % cols;
        let cx = self.x + col as f32 * (cw + gap);
        if let Some((top, h)) = self.var_row_band(row) {
            let cy = self.y + top - self.scroll_offset;
            return (cx, cy, cw, h);
        }
        let pitch = self.row_pitch();
        let cell_h = pitch - gap;
        let cy = self.y + row as f32 * pitch - self.scroll_offset;
        (cx, cy, cw, cell_h)
    }

    /// 命中：屏幕坐标 → 视图单元号。间距算作「上一单元的外延」（点在缝隙里不会点不动），
    /// 越过列数或单元总数则不命中。
    pub fn cell_index_at(&self, mx: f32, my: f32) -> Option<usize> {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            return None;
        }
        let cols = self.column_count();
        let cw = self.cell_w();
        let gap = self.cell_gap.max(0.0);
        if cw <= 0.0 {
            return None;
        }
        let row = if self.var_height_enabled() {
            let tops = self.row_tops_arc();
            let rows = tops.len().saturating_sub(1);
            let rel = my - self.y + self.scroll_offset;
            {
                let r = row_index_at_var(&tops, rel, rows)?;
                r as f32
            }
        } else {
            let pitch = self.row_pitch();
            if pitch <= 0.0 {
                return None;
            }
            ((my - self.y + self.scroll_offset) / pitch).floor()
        };
        let col = ((mx - self.x) / (cw + gap)).floor();
        if row < 0.0 || col < 0.0 {
            return None;
        }
        let (row, col) = (row as usize, col as usize);
        if col >= cols {
            return None;
        }
        let index = row.checked_mul(cols)?.checked_add(col)?;
        if index < self.effective_cell_count() {
            Some(index)
        } else {
            None
        }
    }

    // ============================ 滚动与交互 ============================

    /// 滚轮推进与其他数据视图共用渐进/惯性状态机；拖动滑块时保持 1:1。
    pub fn scroll_by(&mut self, delta: f32) {
        if self.is_dragging_scrollbar { return; }
        let mut a = self.y_anim.get();
        if a.feed(self.scroll_offset, self.get_max_scroll_offset(), -delta, self.smooth_enabled, self.inertia_enabled) {
            self.scroll_offset = a.target;
        }
        self.y_anim.set(a);
    }

    pub fn advance_scroll_anim(&mut self) -> bool {
        let mut a = self.y_anim.get();
        if let Some(offset) = a.step(self.scroll_offset, self.get_max_scroll_offset(), self.smooth_enabled, self.inertia_enabled) {
            self.scroll_offset = offset;
            self.y_anim.set(a);
            return true;
        }
        self.y_anim.set(a);
        false
    }

    pub fn scroll_anim_active(&self) -> bool { self.y_anim.get().is_active() }

    pub fn restore_scroll_offset(&mut self, offset: f32) {
        self.y_anim.get_mut().cancel();
        self.scroll_offset = offset.clamp(0.0, self.get_max_scroll_offset());
    }

    pub fn is_scrolling(&self) -> bool {
        self.is_dragging_scrollbar
    }

    pub fn is_hovered(&self) -> bool {
        self.hovered_index.is_some()
    }

    pub fn get_hovered_index(&self) -> Option<usize> {
        self.hovered_index
    }

    /// 清除单元悬停态（宿主容器在光标离开内容区时调用，与 List 的 `clear_hover` 同名同语义）。
    pub fn clear_hover(&mut self) {
        self.hovered_index = None;
    }

    pub fn has_pending_press(&self) -> bool {
        self.pending_press.is_some()
    }

    pub fn cancel_pending_press(&mut self) {
        self.pending_press = None;
    }

    /// 滑块几何 `(x, y, h)`；内容未溢出 ⇒ `None`（不该出现滑块）。
    fn scrollbar_rect(&self) -> Option<(f32, f32, f32)> {
        let total = self.content_height();
        if total > self.height && total > 0.0 {
            let max_scroll = total - self.height;
            let thumb = (self.height * (self.height / total)).max(10.0);
            let y = self.y + (self.scroll_offset / max_scroll) * (self.height - thumb);
            Some((self.x + self.width - 8.0, y, thumb))
        } else {
            None
        }
    }

    fn is_point_on_scrollbar(&self, mx: f32, my: f32) -> bool {
        match self.scrollbar_rect() {
            Some((sx, sy, sh)) => mx >= sx && mx <= sx + 6.0 && my >= sy && my <= sy + sh,
            None => false,
        }
    }

    pub fn handle_mouse_pressed(&mut self, mx: f32, my: f32) {
        if self.is_point_on_scrollbar(mx, my) {
            self.y_anim.get_mut().cancel();
            self.is_dragging_scrollbar = true;
            self.scrollbar_drag_start_y = my;
            self.scrollbar_drag_start_offset = self.scroll_offset;
            self.pending_press = None;
            self.hovered_index = None;
            return;
        }
        let hit = self.cell_index_at(mx, my);
        self.pending_press = hit.map(|i| (i, mx, my));
        self.hovered_index = hit;
    }

    pub fn handle_mouse_drag(&mut self, my: f32) {
        if !self.is_dragging_scrollbar {
            return;
        }
        let total = self.content_height();
        if total > self.height && total > 0.0 {
            let thumb = (self.height * (self.height / total)).max(10.0);
            let track = self.height - thumb;
            if track > 0.0 {
                let max_offset = total - self.height;
                let delta = ((my - self.scrollbar_drag_start_y) / track) * max_offset;
                self.scroll_offset = (self.scrollbar_drag_start_offset + delta).clamp(0.0, max_offset);
            }
        }
    }

    pub fn handle_mouse_released(&mut self) {
        self.is_dragging_scrollbar = false;
    }

    /// 抬起提交：落定选中并生成单元级 @click。由 registry 在 `MouseClickEvent` 路径调用
    /// （与 List 的 `build_pending_click_events` 同一泵）。
    pub fn build_pending_click_events(&mut self, id: u64) -> Vec<crate::event::event::Event> {
        use crate::event::event::{Event, EventType};
        let Some((index, _, _)) = self.pending_press.take() else {
            return Vec::new();
        };
        if index >= self.item_count {
            return Vec::new();
        }
        self.selected_index = Some(index);
        self.hovered_index = Some(index);
        let data_str = self.get_item_display_value(index).unwrap_or_default();
        let mut event = Event::new(EventType::Click, id).with_item(index, data_str);
        if let Some(any) = self.get_item_cloned_any(index) {
            event = event.with_item_any(any);
        }
        vec![event]
    }

    // ============================ 绘制 ============================

    fn fill(render: &mut dyn Render, x: f32, y: f32, w: f32, h: f32, style: ColorStyle) {
        let rect = Rectangle::new(x as i32, y as i32, w as i32, h as i32);
        let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(style));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
    }

    fn fill_rounded(render: &mut dyn Render, x: f32, y: f32, w: f32, h: f32, radius: f32, style: ColorStyle) {
        let r = Radius::new_with_same(Unit::Px(radius.max(0.0) as i32));
        let rect = Rectangle::new_with_radius(x as i32, y as i32, w as i32, h as i32, r);
        let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(style));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
    }

    fn draw_border(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();
        if self.show_border == Some(false) {
            return;
        }
        let bw = self.border_width.unwrap_or(1.0).max(0.0);
        let style = match self.border_color.as_ref() {
            Some(color) => crate::ui::gradient_util::resolve_paint(Some(color), theme.border_color),
            None => ColorStyle::Color(theme.border_color),
        };
        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);
        if radius > 0.0 {
            let r = Radius::new_with_same(Unit::Px(radius as i32));
            let rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, r);
            let attr = DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(bw as u32).color_style(style));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
        } else {
            // 纯色四矩形（与 List 同一口径，规避 stroke 截断毛边）；渐变走一次描边。
            match style {
                ColorStyle::Color(c) => {
                    let s = ColorStyle::Color(c);
                    Self::fill(render, self.x, self.y, self.width, bw, s.clone());
                    Self::fill(render, self.x, self.y + self.height - bw, self.width, bw, s.clone());
                    Self::fill(render, self.x, self.y, bw, self.height, s.clone());
                    Self::fill(render, self.x + self.width - bw, self.y, bw, self.height, s);
                }
                ColorStyle::Gradient(_) => {
                    let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                    let attr = DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(bw as u32).color_style(style));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
                }
                ColorStyle::None => {}
            }
        }
    }

    fn draw_scrollbar(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();
        if let Some((sx, sy, sh)) = self.scrollbar_rect() {
            let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.list_scrollbar_color)));
            let rect = Rectangle::new(sx as i32, sy.round() as i32, 6, sh.round() as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
        }
    }

    /// 单元底纹：选中 > 悬停 > `cell-background-color` > 主题 `list_item_bg_normal`。
    fn cell_style(&self, is_hovered: bool, is_selected: bool) -> ColorStyle {
        let theme = crate::theme::get_theme();
        if is_selected {
            ColorStyle::Color(theme.list_item_bg_selected)
        } else if is_hovered {
            ColorStyle::Color(theme.list_item_bg_hover)
        } else if let Some(ref bg) = self.cell_bg_color {
            crate::ui::gradient_util::resolve_paint(Some(bg), theme.list_item_bg_normal)
        } else {
            ColorStyle::Color(theme.list_item_bg_normal)
        }
    }

    fn render(&self, render: &mut dyn Render) {
        // 真实件档：单元是主渲染递归接下来画进裁剪区的注入件（见 `WidgetFactory::render_widgets_recursive`
        // 的 GridView 分支），本件只铺底，外框/滚动条留到注入件之上再画。缺了这道早退，自绘循环会在
        // 真实卡片底下再画一层 `$name` 字面量格，滚动时叠成双层残影。
        // 追加 `injected_window.is_some()` 是给「本件压根没被工厂接管」留的活路：真实件档要求网格
        // 是主注册表件（注入件才进得了主表、走得了主递归）。若它嵌在 ScrollView / Dialog / Tab /
        // Splitter 等宿主自持容器里，工厂永远看不见它 ⇒ `injected_window` 恒为 `None` ⇒ 此刻退回
        // 自绘档，页面表现为「delegate-mode 没生效」而不是「整块网格一片空白」。降级发生在档位
        // 判定处而非别处，是因为别处（工厂 / registry）都得先拿到 widget 才有发言权，而空白已经
        // 是这一帧的事。
        if self.is_widget_delegate() && self.injected_window.is_some() {
            self.draw_delegate_backdrop(render);
            return;
        }

        let theme = crate::theme::get_theme();
        self.draw_border(render);

        // 先铺满底色再逐格绘制：选中/悬停底纹是半透明色，直接叠在增量渲染保留的上一帧像素上
        // 盖不住旧字形（滚动时透出重影）。与 List 的 render 同一处理。
        let base = self.background_color.clone().unwrap_or_else(|| ColorStyle::Color(theme.list_item_bg_normal));
        render.push_clip(self.x as i32, self.y as i32, self.width as u32, self.height as u32);
        Self::fill(render, self.x, self.y, self.width, self.height, base);

        // 判据 1：循环上界取自基座，区间外的单元一次都不访问。
        let cells = self.visible_cells();
        for index in &cells {
            let (cx, cy, cw, ch) = self.cell_rect(index);
            let is_hovered = self.hovered_index == Some(index);
            let is_selected = self.selected_index == Some(index);
            let radius = self.border_radius.min(cw.min(ch) / 2.0);
            let style = self.cell_style(is_hovered, is_selected);
            if radius > 0.0 {
                Self::fill_rounded(render, cx, cy, cw, ch, radius, style);
            } else {
                Self::fill(render, cx, cy, cw, ch, style);
            }

            match &self.delegate {
                Some(template) => self.render_delegate(RenderDelegateArgs { render, node: template, x: cx, y: cy, w: cw, h: ch, index }),
                None => self.render_fallback_text(RenderFallbackTextArgs { render, cx, cy, cw, ch, index }),
            }
        }

        self.draw_scrollbar(render);
        render.pop_clip();
    }

    /// 无委托模板时的兜底：把 `display_value` 居中画在单元里（空数据时退化为单元序号，
    /// 与 List 无模板时的既有口径一致）。
    fn render_fallback_text(&self, args: RenderFallbackTextArgs<'_>) {
    let RenderFallbackTextArgs { render, cx, cy, cw, ch, index } = args;
        let theme = crate::theme::get_theme();
        let text = self
            .get_item_display_value(index)
            .unwrap_or_else(|| index.to_string());
        let font_size = 14.0;
        let tw = widget_trait_row_text_width(render, &text, font_size);
        let tx = cx + ((cw - tw) / 2.0).max(0.0);
        let ty = cy + ((ch - font_size) / 2.0).max(0.0);
        let text_obj = Text::new(tx as i32, ty as i32, text).with_font(Font::new(theme.font_family.clone(), font_size));
        let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, attr)));
    }

    /// 委托模板落位：支持 `Label`/`Text`、`Image`，以及**一层** `VLayout`/`HLayout`/`BoxLayout`
    /// 组合（图上文下 / 图左文右是网格单元的两种主流形状）。
    ///
    /// 主轴分布复用 `layout_util`（`space` / `padding-*` / `justify-content` / 权重），
    /// 交叉轴复用 `layout_util::v_shift`/`h_shift` ⇒ 与 List 行模板同一套对齐口径，不再各写一份。
    fn render_delegate(&self, args: RenderDelegateArgs<'_>) {
    let RenderDelegateArgs { render, node, x, y, w, h, index } = args;
        match node.tag.as_str() {
            "Label" | "Text" => self.render_cell_label(RenderCellLabelArgs { render, node, x, y, w, h, index }),
            "Image" => self.render_cell_image(RenderCellImageArgs { render, node, x, y, w, h, index }),
            "Layout" | "VLayout" | "HLayout" | "BoxLayout" | "GridLayout" | "FrameLayout" => {
                // 容器自身底纹（如卡片色块）
                if let Some(bg) = node
                    .attributes
                    .get("background-color")
                    .or(node.attributes.get("background"))
                    .and_then(|v| match v {
                        AttrValue::String(s) | AttrValue::Color(s) => crate::ui::gradient_util::parse_color_style(s),
                        _ => None,
                    })
                {
                    Self::fill(render, x, y, w, h, bg);
                }
                // 容器描边：`border` / `border-color`+`border-width` / `border-radius`，
                // 与工厂 `WidgetFactory::parse_border` 同一解析口径——补齐自绘档
                // 此前「只铺底、直角、无描边」的缺角（词卡 `border: 1px solid #f1e3d2`
                // + `border-radius: 14px` 此前会被静默吃掉）。
                let radius = layout_util::attr_px(node, "border-radius")
                    .unwrap_or(0.0)
                    .min(w.min(h) / 2.0)
                    .max(0.0);
                if let Some((bw, bc)) = crate::ui::widget_factory::WidgetFactory::parse_border(node) {
                    let bw = bw.max(1.0);
                    let bstyle = ColorStyle::Color(bc);
                    if radius > 0.0 {
                        let r = Radius::new_with_same(Unit::Px(radius as i32));
                        let rect = Rectangle::new_with_radius(x as i32, y as i32, w as i32, h as i32, r);
                        let attr = DrawAttr::new()
                            .stroke_attr(StrokeAttr::new().line_width(bw as u32).color_style(bstyle));
                        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
                    } else {
                        // 纯色四矩形描边（与外框 `draw_border` 同一口径，规避 stroke 截断毛边）
                        Self::fill(render, x, y, w, bw, bstyle.clone());
                        Self::fill(render, x, y + h - bw, w, bw, bstyle.clone());
                        Self::fill(render, x, y, bw, h, bstyle.clone());
                        Self::fill(render, x + w - bw, y, bw, h, bstyle);
                    }
                }
                let kids = layout_util::visible_children(node);
                if kids.is_empty() {
                    return;
                }
                let horizontal = matches!(node.tag.as_str(), "HLayout" | "BoxLayout");
                let space = layout_util::attr_px(node, "space").unwrap_or(0.0);
                let (pl, pt, pr, pb) = layout_util::padding(node);
                let inner_x = x + pl;
                let inner_y = y + pt;
                let inner_w = (w - pl - pr).max(0.0);
                let inner_h = (h - pt - pb).max(0.0);
                let slack = if horizontal {
                    inner_w - layout_util::gap_total(space, kids.len())
                } else {
                    inner_h - layout_util::gap_total(space, kids.len())
                };
                let has_weight = kids.iter().any(|k| layout_util::attr_weight(k, "weight").is_some());
                let (lead, extra) = layout_util::justify(node, slack.max(0.0), kids.len(), has_weight);
                // 主轴总长（用于把剩余空间摊给无显式尺寸的子件）
                let fixed: f32 = kids
                    .iter()
                    .map(|k| {
                        if horizontal {
                            layout_util::attr_px(k, "width").unwrap_or(0.0)
                        } else {
                            layout_util::attr_px(k, "height").unwrap_or(0.0)
                        }
                    })
                    .sum();
                let shared = if has_weight {
                    (slack - fixed).max(0.0)
                } else {
                    0.0
                };
                let weight_total: f32 = kids.iter().filter_map(|k| layout_util::attr_weight(k, "weight")).sum();
                let mut cursor = if horizontal { inner_x + lead } else { inner_y + lead };
                for (i, kid) in kids.iter().enumerate() {
                    let kw = if horizontal {
                        match layout_util::attr_weight(kid, "weight") {
                            Some(wt) if weight_total > 0.0 => shared * (wt / weight_total),
                            _ => layout_util::attr_px(kid, "width").unwrap_or_else(|| {
                                if kids.len() == 1 {
                                    inner_w
                                } else {
                                    (slack / kids.len() as f32).max(1.0)
                                }
                            }),
                        }
                    } else if layout_util::is_match_parent(kid, "width") {
                        inner_w
                    } else {
                        layout_util::attr_px(kid, "width").unwrap_or(inner_w)
                    };
                    let kh = if horizontal {
                        if layout_util::is_match_parent(kid, "height") {
                            inner_h
                        } else {
                            layout_util::attr_px(kid, "height").unwrap_or(inner_h)
                        }
                    } else {
                        match layout_util::attr_weight(kid, "weight") {
                            Some(wt) if weight_total > 0.0 => shared * (wt / weight_total),
                            _ => layout_util::attr_px(kid, "height").unwrap_or_else(|| {
                                if kids.len() == 1 {
                                    inner_h
                                } else {
                                    (slack / kids.len() as f32).max(1.0)
                                }
                            }),
                        }
                    };
                    // 交叉轴对齐：子件 → 容器 → 默认（横排在先、纵排在次轴的贴合口径与 List 行内同源）
                    let (kx, ky) = if horizontal {
                        let shift = layout_util::v_shift(kid, node, "center", inner_h, kh);
                        (cursor, inner_y + shift)
                    } else {
                        let shift = layout_util::h_shift(kid, node, "center", inner_w, kw);
                        (inner_x + shift, cursor)
                    };
                    self.render_delegate(RenderDelegateArgs { render, node: kid, x: kx, y: ky, w: kw, h: kh, index });
                    cursor += if horizontal { kw } else { kh };
                    if i + 1 < kids.len() {
                        cursor += space + extra;
                    }
                }
            }
            other => {
                // 自绘档的 tag 白名单到此为止：模板里写 Button / Input / RichText 等既不报错也不落屏，
                // 这正是「静默丢弃」最难排查的形态（页面看上去只是少了一块内容）。真实件档
                // （`delegate-mode: widgets`）把模板交给标准建件链路，任意 tag 都能上屏并可绑事件，
                // 是这里的唯一出路。每进程提示一次，避免逐帧刷屏。
                static GRID_DRAW_WARNED: std::sync::Once = std::sync::Once::new();
                GRID_DRAW_WARNED.call_once(|| {
                    tracing::warn!(
                        "GridView 自绘档不支持 GridItemLayout 内的 <{}>（已跳过绘制）：\
                         需要任意标签 / 交互件请写 `delegate-mode: widgets`，详见 documents/zh/grid_view.md",
                        other
                    );
                });
            }
        }
    }

    /// 单元内 `Label`：文本走 List 的同一套插值（`$index` / `$name` / `$字段` / `{{字段}}`）。
    fn render_cell_label(&self, args: RenderCellLabelArgs<'_>) {
    let RenderCellLabelArgs { render, node, x, y, w, h, index } = args;
        let theme = crate::theme::get_theme();
        let raw = node
            .attributes
            .get("text")
            .and_then(|v| match v {
                AttrValue::String(s) | AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let text = self.resolve_cell_text(&raw, index);
        let font_size = layout_util::attr_px(node, "font-size").unwrap_or(14.0);
        let h_align = layout_util::self_h_align(node, "center");
        // 颜色走 `parse_color_style`（与工厂臂同一出口）：支持 `#rrggbb` 与 `linear-gradient(...)`，
        // 不必在此再写一份「先试十六进制、再试渐变」的分支。
        let color = node
            .attributes
            .get("color")
            .and_then(|v| match v {
                AttrValue::String(s) | AttrValue::Color(s) => crate::ui::gradient_util::parse_color_style(s),
                _ => None,
            })
            .unwrap_or_else(|| ColorStyle::Color(theme.on_surface_color));
        // `multiline: true`：按单元宽度软换行，可选 `max-lines` 截断 + `elide` 省略号，
        // 与 Label::render_multiline 同一套共享实现（`text_overflow::wrap_and_elide`）。
        // 此前自绘档只画一行 Shape::Text，`multiline` 的释义/标签行会被截成一行。
        if matches!(node.attributes.get("multiline"), Some(AttrValue::Bool(true))) {
            use crate::component::widget::text_overflow::{self, Elide};
            let max_lines = layout_util::attr_px(node, "max-lines")
                .map(|v| v as usize)
                .filter(|v| *v > 0);
            let mode = node
                .attributes
                .get("elide")
                .and_then(|v| match v {
                    AttrValue::String(s) | AttrValue::Interpolation(s) => Some(s.as_str()),
                    _ => None,
                })
                .map(Elide::from_dsl)
                .unwrap_or(Elide::None);
            let lines = text_overflow::wrap_and_elide(render, &text, font_size, w, max_lines, mode);
            // 行高与 Label::effective_line_height 同源：显式 `line-height` 优先，否则 font_size + 4。
            let line_height = layout_util::attr_px(node, "line-height").unwrap_or(font_size + 4.0);
            for (i, line) in lines.iter().enumerate() {
                let tw = widget_trait_row_text_width(render, line, font_size);
                let tx = widget_trait_row_label_text_x(tw, x, w, Some(h_align.as_str()));
                // 多行块贴顶起排（与 Label::render_multiline 同口径，段落自上而下生长）
                let ty = y + (i as f32) * line_height;
                let text_obj =
                    Text::new(tx as i32, ty as i32, line.clone()).with_font(Font::new(theme.font_family.clone(), font_size));
                let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(color.clone()));
                render.draw_shape(Shape::Text(ShapeAttr(text_obj, attr)));
            }
            return;
        }
        let tw = widget_trait_row_text_width(render, &text, font_size);
        let tx = widget_trait_row_label_text_x(tw, x, w, Some(h_align.as_str()));
        let ty = y + ((h - font_size) / 2.0).max(0.0);
        let text_obj = Text::new(tx as i32, ty as i32, text).with_font(Font::new(theme.font_family.clone(), font_size));
        let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(color));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, attr)));
    }

    /// 单元内 `Image`：`src` 支持 `$字段` 插值，Contain 等比缩放居中（与 List 行内图标同口径）。
    fn render_cell_image(&self, args: RenderCellImageArgs<'_>) {
    let RenderCellImageArgs { render, node, x, y, w, h, index } = args;
        let raw = node
            .attributes
            .get("src")
            .and_then(|v| match v {
                AttrValue::String(s) | AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let path = self.resolve_cell_text(&raw, index);
        if path.is_empty() {
            return;
        }
        let decoded = {
            let mut cache = self.icon_cache.borrow_mut();
            if let Some(d) = cache.get(&path) {
                Some(Arc::clone(d))
            } else {
                crate::common::asset_image::load_rgba(&path).map(|d| {
                    let arc = Arc::new(d);
                    cache.insert(path.clone(), Arc::clone(&arc));
                    arc
                })
            }
        };
        let decoded = match decoded {
            Some(d) => d,
            None => return,
        };
        let iw = decoded.width as f32;
        let ih = decoded.height as f32;
        if iw <= 0.0 || ih <= 0.0 {
            return;
        }
        let scale = (w / iw).min(h / ih);
        let dw = iw * scale;
        let dh = ih * scale;
        let dx = x + (w - dw) / 2.0;
        let dy = y + (h - dh) / 2.0;
        let img = ImageData::new(Arc::clone(&decoded.data), decoded.width, decoded.height, dx, dy, dw, dh);
        render.draw_shape(Shape::Image(img));
    }

    /// 单元文本插值。`$index` 报**视图单元号**、其余取值走数据表（本件尚无排序/过滤代理，
    /// 两者当前同源；口径与 List 的  写死一致，未来接代理时不必再改语义）。
    ///
    /// 字段查找复用 List 的实现（`resolve_field_vars` / `resolve_dollar_fields` 已提为
    /// `pub(crate)`）——两份 `$字段` 解析迟早分叉，是 ReadMe §11.3「同一出口」明确要避免的。
    fn resolve_cell_text(&self, text: &str, index: usize) -> String {
        // 单元模板里写 `{{...}}` 时告警一次（不改写文本，保持兼容），引导改用 `$field`/`$row.field`。
        super::list::warn_braces_in_row_template(&self.id, text);
        let mut result = text.replace("$index", &index.to_string()).replace("{{index}}", &index.to_string());
        if self.data.is_empty() {
            return result;
        }
        // 逐字段解析先行，`$name` / `{{name}}` 仅在数据项无 `name` 字段时兜底 `display_value()`
        // （advice §64：与 List 同口径，否则带 `name` 字段的行在网格里仍取不到自己）。
        result = List::resolve_field_vars(&result, index, &self.data);
        result = List::resolve_dollar_fields(&result, index, &self.data);
        if let Some(item) = self.data.get(index)
            && item.get_value("name").is_none() {
                let display = item.display_value();
                result = result.replace("$name", &display).replace("{{name}}", &display);
            }
        result
    }
}

/// 文本宽度（转调 widget_trait 里的行内公共口径，避免在此再写一份 `get_text_width * 系数`）。
#[inline]
fn widget_trait_row_text_width(render: &dyn Render, text: &str, font_size: f32) -> f32 {
    crate::component::widget::widget_trait::row_text_width(render, text, font_size)
}

/// 文本水平落位 x（同上，唯一出口在 `row_label_text_x`）。
#[inline]
fn widget_trait_row_label_text_x(text_width: f32, x: f32, width: f32, h_align: Option<&str>) -> f32 {
    crate::component::widget::widget_trait::row_label_text_x(text_width, x, width, h_align)
}

impl Widget for GridView {
    fn dsl_id(&self) -> &str {
        &self.id
    }
    fn set_dsl_id(&mut self, id: &str) {
        self.id = id.to_string();
    }

    fn render(&self, render: &mut dyn Render) {
        GridView::render(self, render);
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_attr(&mut self, name: &str, value: &str) {
        match name {
            "scroll-easing" => self.smooth_enabled = !matches!(value, "off" | "false" | "0" | "none" | "no"),
            "scroll-inertia" => self.inertia_enabled = !matches!(value, "off" | "false" | "0" | "none" | "no"),
            _ => { super::widget_trait::widget_common_attr(self, name, value); }
        }
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        Some(self)
    }
}

impl Clickable for GridView {
    fn on_click(&mut self) {}
    fn set_click_callback(&mut self, _callback: ClickCallback) {}
}

impl Hoverable for GridView {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        self.hovered_index = self.cell_index_at(mx, my);
    }

    /// 与 inherent [`GridView::is_hovered`] 同一条尺（trait 方法必须各自点名，否则默认为 `false`
    /// 会让悬停高亮在增量重绘判定里恒不触发）。
    fn is_hovered(&self) -> bool {
        self.hovered_index.is_some()
    }
}

// ============================= 门禁测试 =============================

#[cfg(test)]
mod tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    /// 渲染探针：只记录矩形与文本，用于断「本帧真的只遍历了可视区间」。
    struct CellProbe {
        rects: Vec<(i32, i32, i32, i32)>,
        texts: Vec<(i32, i32, String)>,
    }

    impl CellProbe {
        fn new() -> Self {
            Self { rects: Vec::new(), texts: Vec::new() }
        }

        fn has_rect(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
            self.rects.contains(&(x, y, w, h))
        }
    }

    impl huiyu_gui_graphics::render::Render for CellProbe {
        fn draw_shape(&mut self, shape: Shape) {
            match shape {
                Shape::Rectangle(ShapeAttr(rect, _)) => self.rects.push((rect.x, rect.y, rect.width, rect.height)),
                Shape::Text(ShapeAttr(text, _)) => self.texts.push((text.x, text.y, text.content)),
                _ => {}
            }
        }
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, _font_size: f32) -> f32 {
            text.chars().count() as f32 * 8.0
        }
        fn render_to_buffer(&mut self, _buffer: &mut [u32]) {}
        fn push_clip(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn pop_clip(&mut self) {}
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool {
            false
        }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) {
            (0.0, 0.0)
        }
    }

    /// 4 列 / 单元 100×50 / 无间距的 12 格样本。
    fn grid() -> GridView {
        let mut g = GridView::new(0.0, 0.0, 400.0, 100.0);
        g.columns = 4;
        g.cell_height = 50.0;
        g.set_data(vec!["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"].into_iter().map(String::from).collect());
        g
    }

    /// 列数：显式 `columns` 优先；自动档按 `min-cell-width` 反推；任何非法输入都退化成 1 列
    /// （返 0 会让基座给空区间 ⇒ 整块不画，是最难排查的形状）。
    #[test]
    fn column_count_never_zero_and_prefers_explicit() {
        let g = grid();
        assert_eq!(g.column_count(), 4, "显式 columns 说了算");
        assert_eq!(g.cell_w(), 100.0);

        let mut g = GridView::new(0.0, 0.0, 500.0, 200.0);
        g.min_cell_width = 120.0;
        g.cell_gap = 10.0;
        // n 列要占 `n*120 + (n-1)*10`：4 列 = 510 > 500 放不下 ⇒ 只认 3 列（3*120+2*10 = 380）
        assert_eq!(g.column_count(), 3, "n = floor((500+10)/(120+10)) = 3");
        assert!(g.cell_w() >= 1.0, "均分后不得出现零宽");

        for width in [0.0, -10.0, f32::NAN, f32::INFINITY] {
            let mut g = GridView::new(0.0, 0.0, width, 100.0);
            g.min_cell_width = 120.0;
            assert_eq!(g.column_count(), 1, "非法宽度必须退化成单列而不是 0 列");
        }
    }

    /// 判据 1：一万单元只遍历屏幕上那几行。断的是**遍历次数**（区间长度）与**落盘绘制数**，
    /// 而不是只断区间——区间对了但循环没用它，等于虚拟化没生效。
    #[test]
    fn ten_thousand_cells_only_walk_the_visible_range() {
        let mut g = GridView::new(0.0, 0.0, 400.0, 100.0);
        g.columns = 4;
        g.cell_height = 50.0;
        g.set_item_count(10_000);
        assert_eq!(g.row_count(), 2_500);
        assert_eq!(g.content_height(), 2_500.0 * 50.0);

        let rows = g.visible_cells();
        // 视口 100 / 行步进 50 ⇒ 可视 2 行 + 1 缓冲行上界，折算单元数远小于一万
        assert!(
            (rows.len() as f64) < 4.0 * 4.0,
            "可视区间应收窄到个位数行，实际单元数 {}",
            rows.len()
        );

        let mut probe = CellProbe::new();
        g.render(&mut probe);
        // 每个单元恰好一格底纹 ⇒ 矩形数（含铺底 + 外框 + 可能的滑块）必须是一百的量级，不可能是万级
        assert!(
            probe.rects.len() < 64,
            "一帧画出的矩形数 {} 说明区间没起作用",
            probe.rects.len()
        );
        assert_eq!(probe.texts.len(), rows.len(), "落屏文本数应等于遍历到的单元数");
    }

    ///  的**对外读数口**：`virtual_stats()` 与 [`GridView::visible_cells`] 逐字段同源，
    /// 且 `total` 报的是**单元数**（不是逻辑行数）——这两条口径写在这里，页面侧就不必再猜。
    #[test]
    fn virtual_stats_mirror_the_single_visible_range_formula() {
        let mut g = GridView::new(0.0, 0.0, 400.0, 100.0);
        g.columns = 4;
        g.cell_height = 50.0;
        g.set_item_count(2_000);

        let top = g.virtual_stats();
        let cells = g.visible_cells();
        assert_eq!((top.total, top.walked, top.first), (2_000, cells.len(), cells.start));
        assert_eq!(top.extent, g.content_height());
        assert_eq!(top.max_offset, g.get_max_scroll_offset());
        assert_eq!(top.offset, 0.0);
        // 2000 单元 / 4 列 = 500 逻辑行，视口只放得下 3 行（含缓冲）⇒ 比值应在 0.6% 量级。
        assert!(top.walk_ratio() < 0.01, "两千格只该走十几格，实得比值 {}", top.walk_ratio());
        assert!(top.walked <= g.column_count() * 4, "区间单元数失控：{}", top.walked);

        // 深滚一格又一格：起点平移、单元数仍是常数级。
        g.restore_scroll_offset(6_000.0);
        let deep = g.virtual_stats();
        assert!(deep.first > top.first, "深滚后区间起点应随 offset 平移");
        assert!(deep.walked <= g.column_count() * 4, "深滚后单元数失控：{}", deep.walked);
        assert_eq!(deep.offset, g.scroll_offset);

        // 空态：比值 0 而非 NaN。
        let mut empty = GridView::new(0.0, 0.0, 400.0, 100.0);
        empty.columns = 4;
        assert_eq!(empty.virtual_stats().walk_ratio(), 0.0);
    }

    /// 滚到底必须画得出最后一个单元：内容总高、滑块、区间三者同源的组件侧读数
    /// （基座侧由 `scrolled_to_bottom_the_last_row_is_always_in_range` 钉住数学面）。
    #[test]
    fn scrolled_to_bottom_paints_the_last_cell_row() {
        let mut g = grid();
        g.height = 60.0;
        // 12 单元 / 4 列 = 3 行 × 50 = 150，视口 60 ⇒ 可滚 90
        assert_eq!(g.content_height(), 150.0);
        assert_eq!(g.get_max_scroll_offset(), 90.0);

        g.scroll_offset = g.get_max_scroll_offset();
        let cells = g.visible_cells();
        assert_eq!(cells.end, 12, "滚到底必须覆盖最后一个单元");
        let mut probe = CellProbe::new();
        g.render(&mut probe);
        assert!(probe.texts.iter().any(|(_, _, t)| t == "l"), "末行单元文本没上屏");
        assert!(probe.has_rect(0, 0, 400, 60), "铺底矩形仍应铺满视口");
    }

    /// 命中：坐标 → 单元号要按「行 × 列 + 列」折回去，且越过内容边界不命中。
    #[test]
    fn hit_test_resolves_row_and_column() {
        let g = grid();
        assert_eq!(g.cell_index_at(10.0, 10.0), Some(0), "第 1 行第 1 列");
        assert_eq!(g.cell_index_at(350.0, 10.0), Some(3), "第 1 行末列");
        assert_eq!(g.cell_index_at(110.0, 60.0), Some(5), "第 2 行第 2 列");
        assert_eq!(g.cell_index_at(10.0, 200.0), None, "越过组件下缘");
        assert_eq!(g.cell_index_at(500.0, 10.0), None, "越过右缘");

        // 带间距：落在 gap 里算作上一单元的外延（与 List 的行间距口径一致）
        let mut g = grid();
        g.cell_gap = 10.0;
        g.columns = 4;
        // 单元宽 = (400 - 3*10)/4 = 92.5，步进 x = 102.5 ⇒ x=95 落进第一条缝隙，仍归第 0 列
        assert_eq!(g.cell_index_at(95.0, 5.0), Some(0), "缝隙算作左侧单元的外延");
        // 纵向：行步进 = 50 + 10 = 60 ⇒ y=55 落在第一行之后，仍归第 0 行
        assert_eq!(g.cell_index_at(10.0, 55.0), Some(0), "行缝隙不再误命中第二行");
        assert_eq!(g.cell_index_at(10.0, 60.0), Some(4), "第二行顶缘在 60");
    }

    /// 空态与非法几何：不该出现滑块，也不该出现任何单元底纹（只铺底 + 外框）。
    #[test]
    fn empty_or_degenerate_geometry_draws_no_cells_and_no_thumb() {
        let g = grid();
        assert!(g.scrollbar_rect().is_some(), "12 格 / 视口 100 溢出了 ⇒ 该有滑块");

        let mut empty = GridView::new(0.0, 0.0, 400.0, 100.0);
        empty.columns = 4;
        assert_eq!(empty.content_height(), 0.0);
        assert_eq!(empty.get_max_scroll_offset(), 0.0);
        assert!(empty.scrollbar_rect().is_none(), "没有内容就不该有滑块");
        assert!(empty.visible_cells().is_empty());
        assert_eq!(empty.cell_index_at(10.0, 10.0), None, "空网格不该答得出一行");

        // 零行步进（cell-height 与 gap 同为 0）⇒ 区间空，而不是把一万格叠画在同一像素上
        let mut flat = GridView::new(0.0, 0.0, 400.0, 100.0);
        flat.columns = 4;
        flat.cell_height = 0.0;
        flat.set_item_count(1000);
        assert_eq!(flat.row_pitch(), 0.0);
        assert!(flat.visible_cells().is_empty(), "非法几何一律算「没有内容」");
        assert_eq!(flat.content_height(), 0.0);
    }

    /// 点击提交的是**源数据下标**（与 List 的  口径同源），且按在滑块上不产生选中。
    #[test]
    fn click_commits_source_index_and_scrollbar_press_selects_nothing() {
        let mut g = grid();
        // 单元宽 100 / 列数 4 ⇒ x=210 落在第 1 行第 3 列 = 视图单元 2 = 源数据 "c"
        g.handle_mouse_pressed(210.0, 10.0);
        assert_eq!(g.get_hovered_index(), Some(2), "按下即把悬停钉到命中格");
        let events = g.build_pending_click_events(7);
        let ev = events.first().expect("应派发一条 @click");
        assert_eq!(ev.item_index, Some(2));
        assert_eq!(ev.item_data.as_deref(), Some("c"));
        assert_eq!(g.get_selected_index(), Some(2));

        // 滚到底后按在滑块上：进入 1:1 拖拽，不得提交任何点击
        let mut g = grid();
        g.height = 60.0;
        g.scroll_offset = g.get_max_scroll_offset();
        let (sx, sy, _) = g.scrollbar_rect().expect("溢出时应有滑块");
        g.handle_mouse_pressed(sx + 2.0, sy + 2.0);
        assert!(g.is_scrolling());
        assert!(!g.has_pending_press(), "按滑块不该顺带选中一格");
        assert!(g.build_pending_click_events(7).is_empty());
    }

    /// DSL 端到端：tag 与几何属性真的经工厂臂落到字段（② 工厂臂 + ③ catalog 的联动面）。
    #[test]
    fn dsl_grid_attrs_reach_fields() {
        let g = grid_from_dsl(
            r#"GridView { width: 400px height: 200px columns: 5 cell-height: 64px cell-gap: 8px
                           min-cell-width: 100px cell-background-color: #ffffff border: false }"#,
        );
        assert_eq!(g.columns, 5);
        assert_eq!(g.cell_height, 64.0);
        assert_eq!(g.cell_gap, 8.0);
        assert_eq!(g.min_cell_width, 100.0);
        assert_eq!(g.border_color.as_deref(), None);
        assert_eq!(g.show_border, Some(false), "`border: false` 应关掉外框");
        assert_eq!(g.cell_bg_color.as_deref(), Some("#ffffff"));
    }

    /// 委托模板：`GridItemLayout { VLayout { Image; Label } }` 的单元必须真的画出插值后的文本，
    /// 而不是模板字面量（漏了插值就会把 `$name` 画上屏， 同款事故）。
    #[test]
    fn delegate_cells_render_interpolated_text() {
        let mut label = Component::new("Label".to_string());
        label.attributes.insert("text".to_string(), AttrValue::String("$name".to_string()));
        let mut row = Component::new("VLayout".to_string());
        row.children.push(label);

        let mut g = grid();
        g.set_delegate_template(row);
        let mut probe = CellProbe::new();
        g.render(&mut probe);
        let painted: Vec<String> = probe.texts.iter().map(|(_, _, t)| t.clone()).collect();
        assert!(painted.contains(&"a".to_string()) && painted.contains(&"l".to_string()), "委托文本没上屏: {painted:?}");
        assert!(!painted.iter().any(|t| t.contains("$name")), "模板字面量泄漏到界面");
    }

    /// 自绘档容器描边（§25 建议 3）：`border` + `border-radius` 必须真的画出来，
    /// 而不是被「只铺底」的旧臂静默吃掉（词卡 `border: 1px solid #f1e3d2` 同款）。
    #[test]
    fn self_draw_container_paints_border_and_radius() {
        fn card(radius: Option<f32>) -> Component {
            let mut row = Component::new("VLayout".to_string());
            row.attributes
                .insert("background-color".to_string(), AttrValue::String("#faf3e6".to_string()));
            row.attributes
                .insert("border".to_string(), AttrValue::String("1px solid #f1e3d2".to_string()));
            if let Some(r) = radius {
                row.attributes.insert("border-radius".to_string(), AttrValue::Number(r, Some("px".to_string())));
            }
            row
        }

        // 直角：四条 1px 描边矩形（与外框 draw_border 同一口径）
        let mut g = grid();
        g.set_delegate_template(card(None));
        let mut probe = CellProbe::new();
        g.render(&mut probe);
        assert!(probe.has_rect(0, 0, 100, 1), "上边框缺失");
        assert!(probe.has_rect(0, 49, 100, 1), "下边框缺失");
        assert!(probe.has_rect(0, 0, 1, 50), "左边框缺失");
        assert!(probe.has_rect(99, 0, 1, 50), "右边框缺失");

        // 圆角：铺底 + 圆角描边各一笔，同一单元矩形至少出现两次
        let mut g = grid();
        g.set_delegate_template(card(Some(14.0)));
        let mut probe = CellProbe::new();
        g.render(&mut probe);
        let count = probe.rects.iter().filter(|r| **r == (0, 0, 100, 50)).count();
        assert!(count >= 2, "圆角描边未落屏（同格矩形仅 {count} 笔）");
    }

    /// 自绘档 Label 多行（§25 建议 3）：`multiline: true` 按单元宽软换行、`max-lines` 截断
    /// 且末行带省略号——此前只画一行 Shape::Text，释义行会被截成一行。
    #[test]
    fn self_draw_label_multiline_wraps_and_elides() {
        fn label(text: &str, max_lines: Option<usize>, elide: Option<&str>) -> Component {
            let mut c = Component::new("Label".to_string());
            c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
            c.attributes.insert("multiline".to_string(), AttrValue::Bool(true));
            c.attributes.insert("font-size".to_string(), AttrValue::Number(14.0, Some("px".to_string())));
            if let Some(n) = max_lines {
                c.attributes.insert("max-lines".to_string(), AttrValue::Number(n as f32, None));
            }
            if let Some(e) = elide {
                c.attributes.insert("elide".to_string(), AttrValue::String(e.to_string()));
            }
            c
        }

        // CellProbe.get_text_width = 8px/字 ⇒ 100px 单元每行 12 字；24 字文本折 2 行。
        // 12 个单元都在画同一模板 ⇒ 先按单元 0（x<100、y<40）过滤再断言。
        let text = "一二三四五六七八九十甲乙丙丁戊己庚辛壬癸";
        let mut g = grid();
        g.set_delegate_template(label(text, None, None));
        let mut probe = CellProbe::new();
        g.render(&mut probe);
        let cell0: Vec<(i32, i32, String)> = probe
            .texts
            .iter()
            .filter(|(x, y, _)| *x < 100 && *y < 40)
            .cloned()
            .collect();
        assert_eq!(cell0.len(), 2, "24 字应软换行成 2 行，实际 {}", cell0.len());
        // 贴顶起排：行高 = 14 + 4 = 18
        assert_eq!(cell0[0].1, 0, "首行贴单元顶");
        assert_eq!(cell0[1].1, 18, "第二行按行高推进");

        // max-lines: 1 ⇒ 截成 1 行且带省略号
        let mut g = grid();
        g.set_delegate_template(label(text, Some(1), Some("end")));
        let mut probe = CellProbe::new();
        g.render(&mut probe);
        let cell0: Vec<(i32, i32, String)> = probe
            .texts
            .iter()
            .filter(|(x, y, _)| *x < 100 && *y < 40)
            .cloned()
            .collect();
        assert_eq!(cell0.len(), 1, "max-lines=1 应只画一行");
        assert!(cell0[0].2.ends_with('…'), "截断行应带省略号: {}", cell0[0].2);
    }

    /// 变高档（§25 建议 4）：模板高度 `{{h}}` 按行插值——两档行高（20/40）时可视区间、
    /// 单元矩形、命中、内容总高全部跟着顶缘前缀表走；同行的矮卡不裁（矩形高取行高）。
    #[test]
    fn variable_row_heights_drive_range_rect_and_hit() {
        struct HItem {
            h: f32,
            name: String,
        }
        impl crate::component::widget::list::ListItemData for HItem {
            fn get_value(&self, field: &str) -> Option<String> {
                match field {
                    "h" => Some(self.h.to_string()),
                    "name" => Some(self.name.clone()),
                    _ => None,
                }
            }
            fn display_value(&self) -> String {
                self.name.clone()
            }
            fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> {
                Box::new(HItem { h: self.h, name: self.name.clone() })
            }
            fn clone_box(&self) -> Box<dyn crate::component::widget::list::ListItemData> {
                Box::new(HItem { h: self.h, name: self.name.clone() })
            }
        }

        fn make_label() -> Component {
            let mut label = Component::new("Label".to_string());
            label.attributes.insert("text".to_string(), AttrValue::String("$name".to_string()));
            label
        }

        let mut card = Component::new("VLayout".to_string());
        // 与真实 tokenizer 同形态：`{{h}}` 存成无花括号的 Interpolation("h")
        card.attributes.insert("height".to_string(), AttrValue::Interpolation("h".to_string()));
        card.children.push(make_label());

        // 3 列 × 4 行：行高 20/40 交替（同行三格同值），gap 4 ⇒ 行步进 24/44
        let mut g = GridView::new(0.0, 0.0, 300.0, 100.0);
        g.columns = 3;
        g.cell_gap = 4.0;
        let data: Vec<HItem> = (0..12)
            .map(|i| HItem {
                h: if (i / 3) % 2 == 0 { 20.0 } else { 40.0 },
                name: format!("it{i}"),
            })
            .collect();
        g.set_data(data);
        g.set_delegate_template(card);

        assert!(g.var_height_enabled(), "插值模板必须进变高档");
        // 内容总高 = (20+4) + (40+4) + (20+4) + (40+4) - 尾 gap 4 = 132
        assert!((g.content_height() - 132.0).abs() < 1e-4, "内容总高 {}", g.content_height());

        // 视口 100：顶缘 0/24/68/92，第 3 行顶 92 高 40 露头到 132 ⇒ 4 行全入区间（12 格）
        let cells = g.visible_cells();
        assert_eq!((cells.start, cells.end), (0, 12), "可视区间 {}", cells.len());

        // 单元矩形：第 1 行（顶 24，高 40）第 0 格 y = 24、高 = 40（矮卡不裁：行高取行内最大）
        let (x, y, w, h) = g.cell_rect(3);
        assert_eq!((x, y), (0.0, 24.0), "第一格 {:?}", (x, y, w, h));
        assert!((h - 40.0).abs() < 1e-4, "行高应取行内最大 40，实际 {h}");

        // 命中：内容系 y=70 落在第 2 行（顶缘 68，步进 24/44 交替）——屏幕 y = 70 - offset
        g.scroll_offset = 0.0;
        assert_eq!(g.cell_index_at(10.0, 70.0), Some(6), "y=70 应命中第 2 行第 0 格");
        // 深滚后命中随顶缘表平移：offset=68 ⇒ 屏幕 y=2 对应内容 70 ⇒ 仍是第 2 行
        g.scroll_offset = 68.0;
        assert_eq!(g.cell_index_at(10.0, 2.0), Some(6), "滚动后命中应随顶缘表平移");

        // 数据换掉 ⇒ 缓存失效重算（全 40 高）
        g.set_data((0..12).map(|i| HItem { h: 40.0, name: format!("n{i}") }).collect::<Vec<_>>());
        let total = g.content_height();
        assert!((total - (44.0 * 4.0 - 4.0)).abs() < 1e-4, "换数据后总高应重算，实际 {total}");

        // 等距档零回归：模板高度是字面量 ⇒ 走原算式
        let mut card2 = Component::new("VLayout".to_string());
        card2.attributes.insert("height".to_string(), AttrValue::Number(30.0, Some("px".to_string())));
        card2.children.push(make_label());
        let mut g2 = GridView::new(0.0, 0.0, 300.0, 100.0);
        g2.columns = 3;
        g2.cell_gap = 4.0;
        g2.set_item_count(12);
        g2.set_delegate_template(card2);
        assert!(!g2.var_height_enabled());
        assert!((g2.content_height() - content_extent(4, 34.0, 4.0)).abs() < 1e-4);
        // 视口 100 / 步进 34 ⇒ ceil(100/34)+1 = 4 行 × 3 列 = 12 格
        assert_eq!(g2.visible_cells().len(), 12);
    }

    /// 登记面守卫：本件的悬停与内嵌交互**全靠宿主按类型把它放进待处理集合**——
    /// registry 的 `mouse_handled_ids` 少这条腿，本文件的 hover 臂就永远走不到（该列表是
    /// `handle_mouse_move` 的唯一遍历入口，而 `is_interactive()` 默认 false 也接不住）；
    /// ScrollView 的 `is_interactive_tag` 少这条腿，嵌在页面滚动容器里的网格既点不动也不滚。
    /// 两处失效都是**静默**的（不报错、不白屏，只是没反应），故用源码字面量钉住。
    #[test]
    fn host_registers_grid_in_mouse_paths() {
        fn fn_body(src: &str, sig: &str) -> String {
            let start = src.find(sig).unwrap_or_else(|| panic!("源码里找不到 {sig}"));
            let rest = &src[start..];
            // 方法体以「行首 4 空格的 }」结束（本仓 widget impl 的统一缩进）
            let end = rest.find("\n    }").unwrap_or(rest.len());
            rest[..end].to_string()
        }
        let registry = include_str!("widget_trait.rs");
        let scrollview = include_str!("scrollview.rs");
        assert!(
            fn_body(registry, "fn mouse_handled_ids").contains("grid_view::GridView"),
            "mouse_handled_ids 未登记 GridView ⇒ 单元悬停高亮是死代码"
        );
        assert!(
            fn_body(scrollview, "fn is_interactive_tag").contains("\"GridView\""),
            "ScrollView::is_interactive_tag 未登记 GridView ⇒ 内嵌网格收不到按下/悬停/滚轮转发"
        );
    }

    /// 结构模板标签守卫：`GridItemLayout` 不是可创建组件（catalog 的 RESERVED_TAGS 已拦），
    /// 它只是被 `create_widget("GridView")` 取走的委托模板。因此它在 widget_factory 的
    /// **每一条**「模板标签跳过臂」里都必须与 `ListItemLayout` 并列——漏一处的后果是静默的：
    /// 构建侧会对它调 create_widget 落未知分支、并把模板里的 Label/Image 当真实件建进主表
    /// （画出一格 `$name` 字面量）；渲染侧则落 registry.get 空 → render_default 画出带标签名
    /// 的深灰幽灵块。两类失效都不 panic、不报错，只能按函数体逐个点名。
    #[test]
    fn factory_skips_delegate_template_tag() {
        let factory = include_str!("../../ui/widget_factory.rs");
        for sig in [
            "fn build_widgets_recursive",
            "fn register_scrollview_inner_bindings",
            "fn register_dialog_inner_bindings",
            "fn register_badge_inner_bindings",
            "fn render_widgets_recursive",
        ] {
            // 方法体以「行首 4 空格的 }」收尾（本仓 impl 块的统一缩进，嵌套块都更深不会误截）
            let start = factory.find(sig).unwrap_or_else(|| panic!("源码里找不到 {sig}"));
            let rest = &factory[start..];
            let body = &rest[..rest.find("\n    }").unwrap_or(rest.len())];
            assert!(
                body.contains("\"GridItemLayout\""),
                "{sig} 的模板跳过臂漏了 GridItemLayout ⇒ 单元模板会被建成真实件 / 画出幽灵块"
            );
        }
    }

    /// 真实件档的判据面：烘窗与可视窗重合时，跨出可视区才重烘、未跨出只做亚行平移、自绘档永远 Idle。
    /// 这三档是「滑出回收」的全部触发条件，写错一档就表现为「滚不动」或「每帧都在重建」。
    #[test]
    fn widget_delegate_rebakes_when_visible_leaves_baked_window() {
        // 400 格 / 100 行：视口 100 只放得下 2 行（+1 缓冲），才有「跨行」可言
        let mut g = GridView::new(0.0, 0.0, 400.0, 100.0);
        g.columns = 4;
        g.cell_height = 50.0;
        g.set_item_count(400);
        assert_eq!(g.sync_action(), GridSyncAction::Idle, "自绘档不参与注入判据");
        g.set_delegate_mode(DelegateMode::Widgets);
        assert_eq!(g.sync_action(), GridSyncAction::Rebake, "新实例没有注入件，必须重烘");

        let win = g.visible_cells();
        assert_eq!((win.start, win.end), (0, 12), "先钉住样本几何（3 行 12 格），再谈三档判据");
        g.set_baked_window(win.start, win.end);
        assert_eq!(g.sync_action(), GridSyncAction::Idle, "刚落位且窗口一致 ⇒ 无事可做");

        // 亚行位移：滚 20px（不足一行），窗口边界不变 ⇒ 只平移，绝不整树重建
        g.scroll_offset = 20.0;
        assert!(g.visible_cells().same_as(&win), "20px 不该把区间推出行边界");
        assert_eq!(g.sync_action(), GridSyncAction::Translate(-20.0), "增量 = 旧落位 - 新落位");
        g.commit_translate();
        assert_eq!(g.sync_action(), GridSyncAction::Idle, "平移记账后应回到静默");

        // 跨行：滚过一行，可视区间终点推进一格 ⇒ 重烘
        g.scroll_offset = 60.0;
        assert_ne!(g.visible_cells().end, win.end, "基座应已把区间推进一行");
        assert_eq!(g.sync_action(), GridSyncAction::Rebake);
    }

    /// 缓冲窗：可视区上下各多烘 2 行 ⇒ 跨行滚动只要还在缓冲里就只平移，越出才重烘。
    ///
    /// 这一条是「滚动不再每跨一行重建一次」的唯一判据来源：判据写成相等（而不是包含）就会
    /// 退化成每行一次整树重建，写成无边界又会永远平移、把新行画成空白。
    #[test]
    fn widget_delegate_translates_inside_bake_buffer() {
        let mut g = GridView::new(0.0, 0.0, 400.0, 100.0);
        g.columns = 4;
        g.cell_height = 50.0;
        g.set_item_count(400);
        g.set_delegate_mode(DelegateMode::Widgets);

        let vis = g.visible_cells();
        let bake = g.bake_window();
        assert!(bake.start <= vis.start && bake.end >= vis.end, "烘窗必须覆盖可视窗");
        assert!(
            bake.len() > vis.len(),
            "烘窗必须比可视窗宽（上下各 2 行）：{bake:?} vs {vis:?}"
        );
        g.set_baked_window(bake.start, bake.end);
        assert_eq!(g.sync_action(), GridSyncAction::Idle, "刚烘完、位置未动 ⇒ 静默");

        // 跨一行：可视区间已变，但仍在烘窗内 ⇒ 只平移
        g.scroll_offset = 60.0;
        // 起点带 1 行 overscan，跨一行后起点仍是 0 ⇒ 用**终点**判「区间确实动了」。
        assert_ne!(g.visible_cells().end, vis.end, "60px 应已跨过一行");
        assert!(
            matches!(g.sync_action(), GridSyncAction::Translate(_)),
            "缓冲内的跨行只该平移，不该整树重建"
        );
        g.commit_translate();

        // 滚出烘窗 ⇒ 必须重烘（否则可视区会漏格）
        g.scroll_offset = 900.0;
        assert_eq!(g.sync_action(), GridSyncAction::Rebake);

        // 末尾：烘窗被 item_count 钳住，不得给出越界单元
        g.set_baked_window(396, 400);
        g.scroll_offset = g.get_max_scroll_offset();
        let b = g.bake_window();
        assert!(b.start <= 400 && b.end <= 400, "烘窗越过 item_count: {b:?}");
    }

    /// 真实件档**被工厂接管之后**不画单元：一帧里既没有格底纹也没有单元文本，只有铺底一块。
    /// 漏了这道早退就表现为「卡片底下透出 `$name` 字面量」的双层叠画。
    ///
    /// 早退条件带 `injected_window.is_some()` 是刻意的：**没被接管就继续自绘**。嵌在 ScrollView /
    /// Dialog / Tab 等宿主自持容器里的网格永远拿不到注入（注入件进不了主注册表），只看档位的早退
    /// 会让它画成一片空白——比它本该暴露的「delegate-mode 没生效」难查得多。降级后功能完整，
    /// 只是丢掉「模板内任意 tag」这一项能力。
    #[test]
    fn widget_delegate_render_paints_no_cells() {
        let mut label = Component::new("Label".to_string());
        label.attributes.insert("text".to_string(), AttrValue::String("$name".to_string()));
        let mut g = grid();
        g.set_delegate_template(label);

        let mut draw = CellProbe::new();
        g.render(&mut draw);
        assert!(!draw.texts.is_empty(), "自绘档应把单元画上屏");

        g.set_delegate_mode(DelegateMode::Widgets);
        // 档位已切、还没人注入（首帧，或本件压根进不了主表）⇒ 退回自绘，绝不留白。
        let mut pending = CellProbe::new();
        g.render(&mut pending);
        assert!(
            !pending.texts.is_empty(),
            "尚未注入单元时必须退回自绘档，不能画成空白: {:?}",
            pending.texts
        );

        g.set_baked_window(0, 12);
        let mut widgets = CellProbe::new();
        g.render(&mut widgets);
        assert!(widgets.texts.is_empty(), "真实件档不该自绘单元文本: {:?}", widgets.texts);
        assert_eq!(widgets.rects.len(), 1, "真实件档只铺一块底，实得 {} 个矩形", widgets.rects.len());
        assert!(widgets.has_rect(0, 0, 400, 100), "铺底仍需铺满视口");
    }

    /// 注入标记往返：几何由 `cell_rect` 说了算，marker 只是它的字面量外壳（locate 不得重算）。
    #[test]
    fn cell_marker_round_trips_cell_rect() {
        let mut g = grid();
        g.cell_gap = 10.0;
        for index in [0usize, 1, 4, 7, 11] {
            let (x, y, w, h) = g.cell_rect(index);
            let raw = bake_cell_marker(x, y, w, h);
            assert_eq!(parse_cell_marker(&raw), Some((x, y, w, h)), "{index} 号单元标记没走回来");
        }
        // 缺字段 / 多字段 / 非数一律不认（宁可退回母版路径，也不猜半截几何）
        assert_eq!(parse_cell_marker("1,2,3"), None);
        assert_eq!(parse_cell_marker("1,2,3,4,5"), None);
        assert_eq!(parse_cell_marker("1,2,3,abc"), None);
    }

    /// DSL 端到端：`delegate-mode: widgets` 真经工厂臂落到档位字段（缺省仍是自绘档 ⇒ 零回归）。
    #[test]
    fn dsl_delegate_mode_reaches_field() {
        let g = grid_from_dsl("GridView { width: 400px height: 200px columns: 4 }");
        assert_eq!(g.delegate_mode(), DelegateMode::Draw, "缺省必须留在自绘档");
        let g = grid_from_dsl("GridView { width: 400px height: 200px columns: 4 delegate-mode: widgets }");
        assert_eq!(g.delegate_mode(), DelegateMode::Widgets);
        // 非法取值退回自绘档：不 panic，也不许反向理解成 widgets
        let g = grid_from_dsl("GridView { width: 400px height: 200px delegate-mode: whatever }");
        assert_eq!(g.delegate_mode(), DelegateMode::Draw);
    }

    /// 走完整链路（DSL → 工厂臂 → 实例），验证 `GridView` tag 可构造。
    fn grid_from_dsl(src: &str) -> GridView {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;
        let comps = parse_layout(src);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("GridView 应创建成功");
        let mut guard = ptr.lock().unwrap();
        let g = guard.as_any_mut().downcast_mut::<GridView>().expect("应为 GridView");
        std::mem::replace(g, GridView::new(0.0, 0.0, 0.0, 0.0))
    }
}
