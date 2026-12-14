//! 下拉选择框控件模块
//! 提供下拉式选择组件，支持单选、悬停效果和自定义样式

use crate::component::widget::widget_trait::Widget;
use crate::operation::clickable::Clickable;
use crate::operation::hoverable::Hoverable;

/// 选择选项结构体
/// 表示下拉列表中的一个可选项
#[derive(Clone, PartialEq)]
pub struct SelectOption {
    /// 选项显示的标签文本
    pub label: String,
    /// 选项对应的值
    pub value: String,
    /// 该选项是否不可用（`disabled`）：下拉里灰显、点不动、键盘跳过。
    /// 只影响交互与配色，不影响是否显示，也不影响已选中值的回显。
    pub disabled: bool,
}

/// 选择选项的实现方法
impl SelectOption {
    /// 创建一个新的选择选项（默认可用）
    pub fn new(label: &str, value: &str) -> Self {
        Self {
            label: label.to_string(),
            value: value.to_string(),
            disabled: false,
        }
    }

    /// 创建一个指定可用性的选项（`disabled=true` 即不可选）
    pub fn with_disabled(label: &str, value: &str, disabled: bool) -> Self {
        Self {
            label: label.to_string(),
            value: value.to_string(),
            disabled,
        }
    }
}

/// 选择选项集合结构体
#[derive(Clone)]
pub struct SelectOptions {
    /// 选项列表
    pub options: Vec<SelectOption>,
}

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;

/// 多选已选项 chip 的绘制/命中几何。
///
/// 由 `render_chips` 在绘制时回填，供 `handle_mouse_click` 复用——点击路径拿不到
/// `render` 引用，若改用字符数估算文本宽度，chip 与实际绘制位置就会错位。
#[derive(Clone, Copy)]
struct ChipGeom {
    /// chip 矩形（含标签与右侧 ×）
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    /// 该 chip 对应的原始选项索引（删除时定位）
    orig_idx: usize,
}

/// 浮层视口可用性判定：`(右缘, 下缘)`；任一 ≤0 视为「宿主还没告诉我尺寸」。
///
/// 窗口尚未收到 resize（`window_width/height` 还是 0）、或测试探针的 render 直接返回
/// `(0, 0)` 时，不能拿这个 0 去夹取面板——否则面板会被「夹」到坐标原点盖住整块控件。
/// 尺寸未知时退回旧口径（锚主体下沿、不翻转不夹取），保证存量场景零回归。
fn overlay_viewport(win_w: f32, win_h: f32) -> Option<(f32, f32)> {
    if win_w > 0.0 && win_h > 0.0 {
        Some((win_w, win_h))
    } else {
        None
    }
}

#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Select {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// `height` 是否来自**显式声明**（建件期见 DSL 写了 `height`，运行期见 `set_attr("height")`）。
    ///
    /// 本件只有 `f32` 的 height，分不出「DSL 写了 24px」与「没写、布局按内容量出来的值」，
    /// 故由这两处置旗标，主体高度在 [`Select::body_height`] 里据此二选一。
    /// 不参与绑定回填：`{{}}` 重放走 `set_attr("height")`，那时自行置位。
    #[bind(skip)]
    pub height_explicit: bool,

    pub options: Vec<SelectOption>,
    // 选中索引直写可能越界触发 options[..] 取用 panic，绑定层不自动写此字段（两
    // 选交互由组件内部维护），故跳过。
    #[bind(skip)]
    pub selected_index: usize,
    #[bind(skip)]
    pub is_expanded: bool,
    /// 所在 ScrollView 的滚动偏移（由 ScrollView 在点击时写入）。Overlay 层以屏幕坐标
    /// 渲染/命中，故下拉列表的 y 需减去该偏移换算回屏幕坐标。顶层 Select 该值为 0。
    #[bind(skip)]
    pub scroll_offset: f32,
    #[bind(skip)]
    pub is_focused: bool,
    #[bind(skip)]
    pub is_hovered: bool,
    #[bind(skip)]
    pub hovered_index: Option<usize>,
    /// 与 overlay render_fn 共享的 hovered_index（-1 表示 None）
    hovered_index_shared: Arc<AtomicI32>,
    #[bind(skip)]
    is_pressed: bool,
    pub background_color: Option<ColorStyle>,
    pub hover_bg_color: Option<String>,
    pub border_radius: f32,
    pub border_width: Option<f32>,
    pub border_color: Option<String>,
    pub font_size: f32,
    /// 占位符文本（无选项选中时显示）
    pub placeholder: String,
    /// 文本颜色（可选，支持颜色字符串解析）
    pub color: Option<String>,
    /// 是否可搜索/过滤（展开时显示搜索输入框；等价于 searchable）
    #[bind("filterable", "searchable")]
    pub is_filterable: bool,
    /// 是否多选（点击选项切换选中态、下拉保持展开，主体显示已选项拼接）
    /// 特殊：关闭多选时需连带清空 selected_set，故不参与字段宏，由 set_attr 手动处理。
    #[bind(skip)]
    pub is_multiple: bool,
    /// 多选模式下选中的原始索引集合（升序去重）
    pub selected_set: Vec<usize>,
    /// 待派发的 @change 值（多选切换后写入，由事件派发层取出）
    #[bind(skip)]
    pending_change: Option<String>,
    /// 过滤文本（搜索输入框中的文字）
    #[bind(skip)]
    pub filter_text: String,
    /// 过滤方法回调名（通过 @filter-method 设置，为 None 时使用默认过滤）
    pub filter_method: Option<String>,
    /// 过滤后的原始索引列表
    /// filtered_indices[display_index] 表示第 display_index 个显示选项在原始 options 中的索引
    pub filtered_indices: Vec<usize>,
    /// 过滤输入框中的光标位置（字符索引）
    #[bind(skip)]
    pub filter_cursor: usize,
    /// 下拉弹出面板的滚动偏移（逻辑像素）。选项数超过可见行数上限时，
    /// 列表被钳制到固定高度，超出部分通过此偏移滚动查看（滚轮/滚动条）。
    #[bind(skip)]
    pub dropdown_scroll: f32,
    /// 与 overlay render_fn 共享的滚动偏移（存储 偏移×100 的整数，保留亚像素）。
    /// 共享使滚动时无需重注册 overlay：render_fn 每帧读取最新值即可。
    dropdown_scroll_shared: Arc<AtomicI32>,
    /// 本次展开落定的下拉面板矩形（**屏幕坐标** `x, y, w, h`），`None` = 尚未定锚。
    ///
    /// Overlay 的绘制/命中闭包在**注册那一刻**捕获几何 ⇒ 上下翻转与视口夹取必须在那时
    /// 算定并钉住：事后再按「主体下沿」现算，面板就会有两份矩形，表现为「看得见却点不中」。
    /// 由 [`Select::create_overlay_entry`] 写入，收起时清空。
    #[bind(skip)]
    dropdown_placed: Option<(f32, f32, f32, f32)>,
    /// 是否可清除（`clearable`，仅多选生效）：主体右侧的整体清除按钮，
    /// 以及已选项 chip 上的单个 ×。默认关闭，需 DSL 显式声明。
    #[bind("clearable")]
    pub is_clearable: bool,
    /// 整个控件是否禁用（DSL `disabled`）：禁用后点不开下拉、不聚焦、不显示清除按钮，
    /// 主体按禁用配色灰显。已选中值仍照常回显（不清 selected）。
    #[bind("disabled")]
    pub is_disabled: bool,
    /// 已选项 chip 的文字字号（DSL `chip-font-size`，可带 px）。
    /// 缺省为 `font-size - 2`（比正文小一号，对齐 Element 的 tag 字号差），下限 10px。
    #[bind("chip-font-size")]
    pub chip_font_size: Option<f32>,
    /// 最近一次 render_body 算出的 chip 几何缓存。绘制时回填、点击时读取，
    /// 保证「看到的 ×」就是「点得中的 ×」。
    #[bind(skip)]
    chip_rects: std::cell::RefCell<Vec<ChipGeom>>,
}

impl Select {
    const FONT_SIZE: f32 = 12.0;
    const VERTICAL_PADDING: f32 = 10.0;
    /// 下拉弹出面板最多同时显示的选项行数，超出则钳制高度并启用内部滚动，
    /// 避免选项过多时弹出面板过长（溢出窗口/滚动产生残影黑条）。
    const MAX_DROPDOWN_ROWS: usize = 8;
    /// 已选项 chip：左右内边距、chip 间距、右侧删除 × 的占宽
    const CHIP_PAD_X: f32 = 8.0;
    const CHIP_GAP: f32 = 6.0;
    const CHIP_DEL_W: f32 = 16.0;
    /// 整体清除按钮直径
    const CLEAR_BTN_SIZE: f32 = 14.0;

    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            // 构造期无从得知 DSL 是否声明过 height（`new` 的调用方既有布局建件也有纯代码），
            // 一律按「未声明」起步，由 create_widget / set_attr 显式置位，保持 wrap 历史口径。
            height_explicit: false,
            options: Vec::new(),
            selected_index: 0,
            is_expanded: false,
            scroll_offset: 0.0,
            is_focused: false,
            is_hovered: false,
            hovered_index: None,
            hovered_index_shared: Arc::new(AtomicI32::new(-1)),
            is_pressed: false,
            background_color: None,
            hover_bg_color: None,
            border_radius: 0.0,
            border_width: None,
            border_color: None,
            font_size: Self::FONT_SIZE,
            placeholder: String::new(),
            color: None,
            is_filterable: false,
            is_multiple: false,
            selected_set: Vec::new(),
            pending_change: None,
            filter_text: String::new(),
            filter_method: None,
            filtered_indices: Vec::new(),
            filter_cursor: 0,
            dropdown_scroll: 0.0,
            dropdown_scroll_shared: Arc::new(AtomicI32::new(0)),
            dropdown_placed: None,
            is_clearable: false,
            is_disabled: false,
            chip_font_size: None,
            chip_rects: std::cell::RefCell::new(Vec::new()),
        }
    }

    /// 已选项 chip 的实际字号：显式 `chip-font-size` > `font-size - 2`（比正文小一号），
    /// 并保底 10px 避免过小不可读。chip 高度、标签宽度测量与 × 居中均以此为准。
    pub fn chip_font(&self) -> f32 {
        self.chip_font_size.unwrap_or((self.font_size - 2.0).max(10.0))
    }

    /// wrap_content模式：高度由字体大小+内边距决定
    pub fn wrap_content_height(&self) -> f32 {
        self.font_size + Self::VERTICAL_PADDING * 2.0
    }

    /// 主体的**实际**盒高：落笔矩形、鼠标命中、弹层锚点三处必须共用本口径。
    ///
    /// DSL 显式声明过 `height` 就以布局给的盒高为准——旧实现一律用推导值，写 `height: 24px`
    /// 与不写画出来都是 `font-size + 20`，比所在行还高一截，被 `v-align: center` 顶上半空。
    /// 未声明（或量为 0）时退回 [`Select::wrap_content_height`]，wrap 场景表现不变。
    pub fn body_height(&self) -> f32 {
        if self.height_explicit && self.height > 0.0 {
            self.height
        } else {
            self.wrap_content_height()
        }
    }

    /// 下拉选项高度：wrap 行高的 80%
    ///
    /// 刻意按 [`Select::wrap_content_height`] 而非 [`Select::body_height`] 推导：面板行高与主体
    /// 盒高无必然关系，主体被压到 24px 时也不该把选项行一起压扁（否则文字贴边、
    /// 可见行数与 `MAX_DROPDOWN_ROWS` 的钳制也会跟着漂）。
    pub fn dropdown_item_height(&self) -> f32 {
        self.wrap_content_height() * 0.8
    }

    /// 下拉列表全部选项展开后的完整高度（未钳制）。
    pub fn dropdown_full_height(&self) -> f32 {
        (self.visible_option_count() as f32) * self.dropdown_item_height()
    }

    /// 下拉列表实际可见高度：完整高度与行数上限钳制后的较小值（尚未考虑视口）。
    pub fn dropdown_visible_height(&self) -> f32 {
        let cap = (Self::MAX_DROPDOWN_ROWS as f32) * self.dropdown_item_height();
        self.dropdown_full_height().min(cap)
    }

    /// 面板的**生效**可见高度：展开且已定锚时取钉住的矩形高（可能为贴窗口上下缘而被收缩），
    /// 否则为 `dropdown_visible_height()`。
    ///
    /// 可滚上限与「滚动到选中项」必须走本口径：面板被视口压矮后若仍按 8 行算，
    /// 选中项会被滚到画不出来的位置（越滚越空）。
    fn effective_visible_height(&self) -> f32 {
        if self.is_expanded {
            if let Some((_, _, _, ph)) = self.dropdown_placed {
                return ph;
            }
        }
        self.dropdown_visible_height()
    }

    /// 下拉列表最大可滚动偏移（完整高度减去生效可见高度）。
    pub fn dropdown_scroll_max(&self) -> f32 {
        (self.dropdown_full_height() - self.effective_visible_height()).max(0.0)
    }

    /// 把当前 dropdown_scroll 夹到 [0, max] 并同步到共享原子（供 render_fn 读取）。
    pub fn clamp_dropdown_scroll(&mut self) {
        let max = self.dropdown_scroll_max();
        self.dropdown_scroll = self.dropdown_scroll.clamp(0.0, max);
        self.dropdown_scroll_shared.store(
            (self.dropdown_scroll * 100.0) as i32,
            Ordering::Relaxed,
        );
    }

    /// 滚动下拉列表：delta>0 向下（查看更靠后的选项）。返回是否发生位移。
    pub fn scroll_dropdown_by(&mut self, delta: f32) -> bool {
        let max = self.dropdown_scroll_max();
        if max <= 0.0 {
            if self.dropdown_scroll != 0.0 {
                self.dropdown_scroll = 0.0;
                self.dropdown_scroll_shared.store(0, Ordering::Relaxed);
            }
            return false;
        }
        let before = self.dropdown_scroll;
        self.dropdown_scroll = (self.dropdown_scroll + delta).clamp(0.0, max);
        self.dropdown_scroll_shared.store(
            (self.dropdown_scroll * 100.0) as i32,
            Ordering::Relaxed,
        );
        (self.dropdown_scroll - before).abs() > 0.01
    }

    /// 滚动使当前选中项进入可见区域（展开时调用）。
    pub fn scroll_dropdown_to_selected(&mut self) {
        let item_h = self.dropdown_item_height();
        let vis_h = self.effective_visible_height();
        // 选中项在 filtered_indices 中的显示序号
        let display_idx = self.filtered_indices.iter()
            .position(|&i| i == self.selected_index)
            .unwrap_or(0) as f32;
        let item_top = display_idx * item_h;
        let item_bottom = item_top + item_h;
        let mut scroll = self.dropdown_scroll;
        if item_top < scroll {
            scroll = item_top;
        } else if item_bottom > scroll + vis_h {
            scroll = item_bottom - vis_h;
        }
        self.dropdown_scroll = scroll;
        self.clamp_dropdown_scroll();
    }

    /// 按给定视口算定下拉面板几何（**屏幕坐标**）：`(x, y, w, h)`
    ///
    /// 旧实现恒挂在主体下沿（`list_y = y + display_h`）：控件一贴窗口底，整块面板就掉到
    /// 客户区外，点开只见面板内滚动条、选项一条也看不见。
    ///
    /// 现在的策略：下方放得下 → 向下；下方不足而上方更宽裕 → 翻到主体上沿之上；上下都不够
    /// （窗口被压得很矮）→ 留在更宽裕的一侧并把面板高度收进该侧空间（至少保住一行，余下
    /// 选项靠面板内滚动查看）。最后统一夹进视口上下缘，保证**面板整体可见**；横向同理按
    /// 右缘夹取，避免窄窗裁掉选项文字。
    ///
    /// `viewport` 为 `None`（宿主尚未告知尺寸）时退回旧口径：锚主体下沿、不翻转不夹取。
    fn dropdown_rect_in(&self, viewport: Option<(f32, f32)>) -> (f32, f32, f32, f32) {
        let body_h = self.body_height();
        let body_y = self.y - self.scroll_offset;
        let body_bottom = body_y + body_h;
        let item_h = self.dropdown_item_height();
        let full_h = self.dropdown_visible_height();
        let pw = self.width;
        let mut px = self.x;
        let mut py = body_bottom;
        let mut ph = full_h;

        if let Some((right, bottom)) = viewport {
            let below = (bottom - body_bottom).max(0.0);
            let above = body_y.max(0.0);
            // 至少保住一行：贴边时若只剩几像素高的缝，看着像没弹出来
            let min_h = item_h.min(full_h).min(bottom);
            if full_h <= below {
                // 下方放得下：维持向下，与旧口径逐位一致
                ph = full_h;
            } else if above > below {
                // 上方更宽裕：上翻，并收进上方可用空间
                ph = full_h.min(above).max(min_h);
                py = (body_y - ph).max(0.0);
            } else {
                // 上下都不够：留在下方，按可用空间收缩（余项靠面板内滚动）
                ph = full_h.min(below).max(min_h);
            }
            ph = ph.min(bottom);
            // 统一夹进视口：窗口矮到两侧都不够时，宁可盖住主体也别把面板画到屏外
            py = py.clamp(0.0, (bottom - ph).max(0.0));
            if px + pw > right {
                px = (right - pw).max(0.0);
            }
        }
        (px, py, pw, ph)
    }

    /// 下拉面板矩形（**屏幕坐标**）：展开且已定锚时返回注册时钉住的那份，否则按旧口径
    /// 锚在主体下沿。Overlay 绘制/命中、bounds 与滚轮命中共用本函数，保证「看到的」
    /// 就是「点得中的」。
    pub fn dropdown_panel_rect(&self) -> (f32, f32, f32, f32) {
        if self.is_expanded {
            if let Some(rect) = self.dropdown_placed {
                return rect;
            }
        }
        self.dropdown_rect_in(None)
    }

    /// 下拉面板矩形（**内容坐标**）：屏幕坐标加回父容器滚动偏移，供组件内部
    /// `handle_mouse_click` / `handle_mouse_move`（入参为内容坐标）命中。
    fn dropdown_panel_hit_rect(&self) -> (f32, f32, f32, f32) {
        let (px, py, pw, ph) = self.dropdown_panel_rect();
        (px, py + self.scroll_offset, pw, ph)
    }

    pub fn add_option(&mut self, label: &str, value: &str) {
        self.options.push(SelectOption::new(label, value));
    }

    pub fn add_options(&mut self, options: Vec<(String, String)>) {
        for (label, value) in options {
            self.options.push(SelectOption::new(&label, &value));
        }
    }

    pub fn get_selected(&self) -> Option<&SelectOption> {
        self.options.get(self.selected_index)
    }

    pub fn get_selected_value(&self) -> Option<&str> {
        self.options.get(self.selected_index).map(|opt| opt.value.as_str())
    }

    pub fn get_selected_label(&self) -> Option<&str> {
        self.options.get(self.selected_index).map(|opt| opt.label.as_str())
    }

    /// 判断某个原始索引选项当前是否处于选中态（统一处理单选/多选）
    pub fn is_option_selected(&self, orig_idx: usize) -> bool {
        if self.is_multiple {
            self.selected_set.contains(&orig_idx)
        } else {
            orig_idx == self.selected_index
        }
    }

    /// 判断某个原始索引选项当前是否可用（越界视为不可用）
    pub fn is_option_disabled(&self, orig_idx: usize) -> bool {
        self.options.get(orig_idx).map_or(true, |opt| opt.disabled)
    }

    /// 指定某个原始索引选项的可用性（越界忽略）。不影响已选中的值——
    /// 先选中再把该项置为禁用时，主体仍照常回显，只是下拉里点不动。
    pub fn set_option_disabled(&mut self, orig_idx: usize, disabled: bool) -> bool {
        let Some(opt) = self.options.get_mut(orig_idx) else {
            return false;
        };
        opt.disabled = disabled;
        true
    }

    /// 多选：切换某选项的选中状态，下拉保持展开，并记录待派发的 @change 值
    pub fn toggle_option(&mut self, orig_idx: usize) {
        // 禁用项不可切换（点击路径已拦一处，此处兜住命令式调用）
        if self.is_option_disabled(orig_idx) {
            return;
        }
        match self.selected_set.iter().position(|&i| i == orig_idx) {
            Some(pos) => { self.selected_set.remove(pos); }
            None => {
                self.selected_set.push(orig_idx);
                self.selected_set.sort();
            }
        }
        self.pending_change = Some(self.get_selected_value_string());
    }

    /// 取出并清空待派发的 @change 值（多选模式；单选模式返回 None）
    pub fn take_pending_change(&mut self) -> Option<String> {
        self.pending_change.take()
    }

    /// 整体清除多选已选项（主体右侧的清除按钮）：清空 selected_set 并登记待派发
    /// 的 @change（空串）。展开态保持不变——与点选项切换一致，不顺手收起下拉。
    pub fn clear_selection(&mut self) -> bool {
        if !self.is_multiple || self.selected_set.is_empty() {
            return false;
        }
        self.selected_set.clear();
        self.pending_change = Some(String::new());
        true
    }

    /// 移除单个已选项（chip 上的 ×）：同步登记待派发的 @change。
    pub fn remove_selected(&mut self, orig_idx: usize) -> bool {
        if !self.is_multiple {
            return false;
        }
        let Some(pos) = self.selected_set.iter().position(|&i| i == orig_idx) else {
            return false;
        };
        self.selected_set.remove(pos);
        self.pending_change = Some(self.get_selected_value_string());
        true
    }

    /// 整体清除按钮的位置（左上角）；不可清除/非多选/无选中值/未悬停未聚焦未展开
    /// 时返回 None。绘制与命中共用本几何，规避两处各算一套导致的点击错位。
    fn clear_button_rect(&self) -> Option<(f32, f32)> {
        if self.is_disabled || !self.is_clearable || !self.is_multiple || self.selected_set.is_empty() {
            return None;
        }
        if !(self.is_hovered || self.is_focused || self.is_expanded) {
            return None;
        }
        let size = Self::CLEAR_BTN_SIZE;
        // 让开右侧下拉箭头（箭头中心固定在 width-10）
        let x = self.x + self.width - 26.0 - size;
        let y = self.y + (self.body_height() - size) / 2.0;
        Some((x, y))
    }

    /// chip 行可用的右边界。只要开了清除能力且已有选中值就固定让出按钮宽度，
    /// 不以 hover 态参与——否则鼠标一移入，chip 行就会重排跳动。
    fn chip_limit_x(&self) -> f32 {
        if self.is_clearable && self.is_multiple && !self.selected_set.is_empty() {
            self.x + self.width - 26.0 - Self::CLEAR_BTN_SIZE - 4.0
        } else {
            self.x + self.width - 18.0
        }
    }

    /// chip 上 × 的命中：只认 chip 右侧 CHIP_DEL_W 宽的区域，点标签本身不删除。
    fn chip_delete_hit(&self, mx: f32, my: f32) -> Option<usize> {
        self.chip_rects.borrow().iter()
            .find(|c| mx >= c.x + c.w - Self::CHIP_DEL_W && mx <= c.x + c.w
                && my >= c.y && my <= c.y + c.h)
            .map(|c| c.orig_idx)
    }

    /// 多选：当前选中的值列表（单选时返回单元素列表）
    pub fn get_selected_values(&self) -> Vec<String> {
        if self.is_multiple {
            self.selected_set.iter()
                .filter_map(|&i| self.options.get(i).map(|o| o.value.clone()))
                .collect()
        } else {
            self.get_selected_value().map(|s| s.to_string()).map(|v| vec![v]).unwrap_or_default()
        }
    }

    /// 当前应作为 @change / 表单值提交字符串：多选为逗号拼接的值，单选为选中项值
    pub fn get_selected_value_string(&self) -> String {
        if self.is_multiple {
            self.selected_set.iter()
                .filter_map(|&i| self.options.get(i).map(|o| o.value.clone()))
                .collect::<Vec<_>>()
                .join(",")
        } else {
            self.get_selected_value().unwrap_or_default().to_string()
        }
    }

    /// 设置多选选中的原始索引集合（供外部/回显使用）
    pub fn set_selected_indices(&mut self, indices: Vec<usize>) {
        let mut set: Vec<usize> = indices.into_iter()
            .filter(|&i| i < self.options.len())
            .collect();
        set.sort();
        set.dedup();
        self.selected_set = set;
    }

    pub fn select_by_index(&mut self, index: usize) {
        if index < self.options.len() {
            self.selected_index = index;
        }
    }

    pub fn select_by_value(&mut self, value: &str) -> bool {
        if let Some(index) = self.options.iter().position(|opt| opt.value == value) {
            self.selected_index = index;
            true
        } else {
            false
        }
    }

    pub fn clear(&mut self) {
        self.options.clear();
        self.selected_index = 0;
        self.selected_set.clear();
        self.is_expanded = false;
    }

    /// 设置选项列表，返回选项是否真的发生了变化。
    ///
    /// 选项逐项相等的重灌（未 opt-in 脏集的视图每轮全量回灌）直接跳过，
    /// 既避免无谓重算 `filtered_indices`，也让下游能据此不标脏。
    pub fn set_options(&mut self, options: Vec<SelectOption>) -> bool {
        if self.options == options {
            return false;
        }
        self.options = options;
        if self.selected_index >= self.options.len() {
            self.selected_index = 0;
        }
        self.selected_set.retain(|&i| i < self.options.len());
        self.update_filtered_indices();
        true
    }

    pub fn set_options_from_pairs(&mut self, options: Vec<(String, String)>) {
        self.options = options.into_iter()
            .map(|(label, value)| SelectOption::new(&label, &value))
            .collect();
        self.update_filtered_indices();
    }

    pub fn get_hovered_index(&self) -> Option<usize> {
        self.hovered_index
    }

    /// 设置 hovered_index，同时更新共享的原子值供 overlay render_fn 读取
    pub fn set_hovered_index(&mut self, index: Option<usize>) {
        self.hovered_index = index;
        self.hovered_index_shared.store(
            index.map_or(-1, |i| i as i32),
            Ordering::Relaxed,
        );
    }

    /// 根据当前 filter_text 重新计算 filtered_indices
    /// 当 filter_method 为 None 时使用默认过滤（大小写不敏感的 label 包含匹配）
    /// 当 filter_method 为 Some 且 filter_text 不为空时，不做本地过滤（由 View 层通过 set_filtered_options 更新）
    /// 当 filter_text 为空时，无论是否有 filter_method，都显示全部选项
    pub fn update_filtered_indices(&mut self) {
        if self.filter_method.is_some() && !self.filter_text.is_empty() {
            // 有自定义过滤方法且过滤文本不为空时，不做本地过滤，等待外部通过 set_filtered_options 更新
            return;
        }
        if self.filter_text.is_empty() {
            self.filtered_indices = (0..self.options.len()).collect();
        } else {
            let query = self.filter_text.to_lowercase();
            self.filtered_indices = self.options.iter().enumerate()
                .filter(|(_, opt)| opt.label.to_lowercase().contains(&query))
                .map(|(i, _)| i)
                .collect();
        }
    }

    /// 设置过滤后的选项索引（由 View 层通过 filter-method 回调后调用）
    pub fn set_filtered_options(&mut self, indices: Vec<usize>) {
        self.filtered_indices = indices;
    }

    /// 获取当前应显示的选项数量
    pub fn visible_option_count(&self) -> usize {
        self.filtered_indices.len()
    }

    /// 重置过滤状态（展开/收起时调用）
    pub fn reset_filter_state(&mut self) {
        self.filter_text.clear();
        self.filter_cursor = 0;
        self.update_filtered_indices();
        self.dropdown_scroll = 0.0;
        self.dropdown_scroll_shared.store(0, Ordering::Relaxed);
    }

    /// Enter 键的落点：当前 hover（须仍在可见列表且可用），否则可见列表里第一个可用项。
    /// 全为禁用项（或列表为空）时返回 None，由调用方决定收起。
    pub fn enter_target(&self) -> Option<usize> {
        let hover_ok = self.hovered_index
            .filter(|&idx| self.filtered_indices.contains(&idx) && !self.is_option_disabled(idx));
        hover_ok.or_else(|| {
            self.filtered_indices.iter().copied()
                .find(|&idx| !self.is_option_disabled(idx))
        })
    }

    /// 键盘导航：在当前可见列表中相对 hover 移动一格，沿途跳过禁用项。
    /// - 无 hover 时：`delta>0` 从首项向后找、`delta<0` 从末项向前找；
    /// - 首/尾不循环（与旧行为一致），走到边界仍无可用项则保持原 hover。
    /// 返回 hover 是否发生位移。
    pub fn move_hover_by(&mut self, delta: i32) -> bool {
        let len = self.filtered_indices.len() as i32;
        if len == 0 {
            self.set_hovered_index(None);
            return false;
        }
        let step = if delta < 0 { -1 } else { 1 };
        let current = self.hovered_index
            .and_then(|idx| self.filtered_indices.iter().position(|&i| i == idx));
        let mut pos = match current {
            Some(p) => p as i32 + step,
            None => if step > 0 { 0 } else { len - 1 },
        };
        while (0..len).contains(&pos) {
            let orig_idx = self.filtered_indices[pos as usize];
            if !self.is_option_disabled(orig_idx) {
                self.set_hovered_index(Some(orig_idx));
                return true;
            }
            pos += step;
        }
        false
    }
}

impl Clickable for Select {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        // 控件级禁用：不展开、不聚焦、不响应清除。返回 false 让点击落到下层。
        if self.is_disabled {
            return false;
        }
        let display_h = self.body_height();
        let in_main = mx >= self.x && mx <= self.x + self.width
            && my >= self.y && my <= self.y + display_h;

        tracing::debug!("Select handle_mouse_click: mx={}, my={}, x={}, y={}, w={}, display_h={}, in_main={}", 
            mx, my, self.x, self.y, self.width, display_h, in_main);

        // 清除交互优先于主体 toggle：命中整体清除按钮或 chip 上的 × 时只改选中值，
        // 不翻转展开态（否则想删一个标签却把下拉开/关了）。
        if in_main && self.is_multiple && self.is_clearable {
            if let Some((bx, by)) = self.clear_button_rect() {
                let size = Self::CLEAR_BTN_SIZE;
                if mx >= bx && mx <= bx + size && my >= by && my <= by + size {
                    self.clear_selection();
                    self.is_pressed = true;
                    tracing::debug!("Select cleared all selections");
                    return true;
                }
            }
            if let Some(orig_idx) = self.chip_delete_hit(mx, my) {
                self.remove_selected(orig_idx);
                self.is_pressed = true;
                tracing::debug!("Select removed selected option: {}", orig_idx);
                return true;
            }
        }

        if in_main {
            self.is_focused = true;
            let was_expanded = self.is_expanded;
            self.is_expanded = !self.is_expanded;
            self.is_pressed = true;
            // 展开时初始化过滤状态（确保 filtered_indices 被填充）
            if !was_expanded && self.is_expanded {
                self.reset_filter_state();
                // 让当前选中项可见（选项过多时列表被钳制+滚动）
                self.scroll_dropdown_to_selected();
            } else if !self.is_expanded {
                // 收起：丢弃本次定锚，下次展开时按视口重新算上下翻转
                self.dropdown_placed = None;
            }
            tracing::debug!("Select toggled: is_expanded={}, options_count={}", self.is_expanded, self.options.len());
            return true;
        }

        if self.is_expanded {
            let item_h = self.dropdown_item_height();
            // 面板几何取钉住的那份（可能已翻到主体上方/被视口收缩），
            // 屏幕坐标加回滚动偏移换算成内容坐标
            let (px, py, pw, ph) = self.dropdown_panel_hit_rect();
            let visible_count = self.visible_option_count();
            let scroll = self.dropdown_scroll;

            // 命中判定不得超出面板范围，否则点击到窗口内面板外的空白会被误判为选项。
            if mx >= px && mx <= px + pw && my >= py && my <= py + ph {
                let clicked_display_index = ((my - py + scroll) / item_h) as usize;
                if clicked_display_index < visible_count {
                    // 通过 filtered_indices 映射回原始索引
                    let orig_idx = self.filtered_indices[clicked_display_index];
                    // 禁用项：吞掉该次点击（不选中也不收起），下拉保持展开供用户选其它项
                    if self.is_option_disabled(orig_idx) {
                        return true;
                    }
                    if self.is_multiple {
                        // 多选：切换选中态，下拉保持展开，不重置过滤
                        self.toggle_option(orig_idx);
                        self.is_pressed = true;
                        return true;
                    }
                    self.selected_index = orig_idx;
                    self.is_expanded = false;
                    self.dropdown_placed = None;
                    self.is_pressed = true;
                    self.reset_filter_state();
                    return true;
                }
            }
        }

        if self.is_expanded || self.is_focused {
            self.is_expanded = false;
            self.is_focused = false;
            self.dropdown_placed = None;
            self.reset_filter_state();
        }

        false
    }

    fn handle_mouse_release(&mut self) {
        self.is_pressed = false;
    }

    fn is_pressed(&self) -> bool {
        self.is_pressed
    }
}

impl Hoverable for Select {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        // 控件级禁用：不高亮主体、不展开下拉选项 hover
        if self.is_disabled {
            self.is_hovered = false;
            self.set_hovered_index(None);
            return;
        }
        let display_h = self.body_height();
        let in_main = mx >= self.x && mx <= self.x + self.width
            && my >= self.y && my <= self.y + display_h;

        let item_h = self.dropdown_item_height();
        // 面板可能已翻到主体上方，故 hover 命中必须走钉住的矩形，
        // 不能再用「主体下沿」现算（屏幕坐标 + scroll_offset = 内容坐标）
        let (px, py, pw, ph) = self.dropdown_panel_hit_rect();
        let visible_count = self.visible_option_count();
        let scroll = self.dropdown_scroll;
        let in_list = mx >= px && mx <= px + pw && my >= py && my <= py + ph;

        // 更新主体 hover 状态
        self.is_hovered = in_main || (self.is_expanded && in_list);

        if !self.is_expanded {
            self.set_hovered_index(None);
            return;
        }

        if in_list {
            let hovered_display_idx = ((my - py + scroll) / item_h) as usize;
            if hovered_display_idx < visible_count {
                // 通过 filtered_indices 映射回原始索引；禁用项不登记 hover（不画高亮底）
                let orig_idx = self.filtered_indices[hovered_display_idx];
                if self.is_option_disabled(orig_idx) {
                    self.set_hovered_index(None);
                } else {
                    self.set_hovered_index(Some(orig_idx));
                }
            } else {
                self.set_hovered_index(None);
            }
        } else {
            self.set_hovered_index(None);
        }
    }

    fn is_hovered(&self) -> bool {
        self.is_hovered
    }
}

impl Widget for Select {
    fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        self.render_internal(render);
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.body_height())
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn as_clickable(&mut self) -> Option<&mut dyn crate::component::widget::widget_trait::Clickable> {
        Some(self)
    }

    fn is_interactive(&self) -> bool {
        true
    }

    // ===== 浮层宿主统一钩子 =====
    //
    // 展开态（is_expanded + 钉住的面板矩形 dropdown_placed）是纯运行期态。整树重建
    // （resize / 布局绑定 / 热重载）会走 WidgetRegistry::clear() 抹掉 overlay_entries，
    // 新实例若不认领展开态，表现为「下拉被其他组件刷新后自动收回」（10.7 关联疑点）。
    // 与 Dropdown 同款四钩子：快照 → 回注 → Overlay 重注册，交给
    // WidgetRegistry::apply_runtime_states 统一调度；回注不走 handle_click，
    // 不向业务派发幽灵事件。

    fn overlay_host_state(&self) -> Option<crate::component::widget::widget_trait::OverlayHostState> {
        Some(crate::component::widget::widget_trait::OverlayHostState {
            kind: "Select",
            is_visible: self.is_expanded,
            // 坐标只供重建诊断日志阅读；本件作为布局驱动宿主**不回注**它们（见下方
            // `apply_overlay_host_state`），否则弹层会锚到上一帧的窗外位置。
            x: self.x,
            y: self.y,
        })
    }

    fn apply_overlay_host_state(&mut self, state: &crate::component::widget::widget_trait::OverlayHostState) {
        // 只回注展开态，**不回注 x/y**：本件位置由布局解算给出，而回注时机排在 layout
        // 与 `{{}}` 绑定重放之后（见 `WidgetRegistry::apply_runtime_states` 注释），写回
        // 旧坐标会让整树重建后位置永久冻结（缩窗时组件整件掉出窗外、压住右邻）。
        // 弹层锚点由紧随其后的 `show_host_create_overlay` 按当期 rect 现算，
        // 无需快照坐标来维持（§10.11 锚点与命中同源）。
        self.is_expanded = state.is_visible;
        if !self.is_expanded {
            self.dropdown_placed = None;
        }
    }

    fn show_host_create_overlay(
        &mut self,
        id: u64,
        win_w: f32,
        win_h: f32,
    ) -> Option<crate::component::widget::widget_trait::OverlayEntry> {
        if !self.is_expanded {
            self.is_expanded = true;
            self.reset_filter_state();
            self.scroll_dropdown_to_selected();
        }
        Some(self.create_overlay_entry(id, win_w, win_h))
    }

    fn hide_host(&mut self) -> bool {
        self.is_expanded = false;
        self.dropdown_placed = None;
        true
    }

    fn runtime_state_snapshot(
        &self,
        bound_attrs: &[String],
    ) -> Option<crate::component::widget::widget_trait::RuntimeState> {
        // `visible` 已声明 `{{}}` 绑定的不认领（同 Dropdown / Dialog 判据）
        if bound_attrs.iter().any(|a| a == "visible") {
            return None;
        }
        self.overlay_host_state()
            .map(|s| Box::new(s) as crate::component::widget::widget_trait::RuntimeState)
    }

    fn restore_runtime_state(&mut self, state: crate::component::widget::widget_trait::RuntimeState) {
        if let Some(h) = state.downcast_ref::<crate::component::widget::widget_trait::OverlayHostState>() {
            self.apply_overlay_host_state(h);
        }
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // multiple 需附带副作用：关闭多选时清空 selected_set，不走字段宏。
        if attr_name == "multiple" {
            self.is_multiple = crate::ui::attr_parse::parse_bool(value);
            if !self.is_multiple {
                self.selected_set.clear();
            }
            return;
        }
        // 声明式 value 回显：DSL 写 `value: {{field}}` 时，绑定重放把字段值打到此处。
        // 单选按选项值定位；多选按逗号拆成多个值（与 get_selected_value_string 的拼接口径互逆）。
        // 与 Input 的 `value`（内容键）同语义；反向 widget→model 回写由
        // WidgetRegistry::get_input_bindings 把 Select 纳入白名单完成。
        if attr_name == "value" {
            if self.is_multiple {
                let indices: Vec<usize> = value
                    .split(',')
                    .filter_map(|v| {
                        let v = v.trim();
                        if v.is_empty() {
                            None
                        } else {
                            self.options.iter().position(|o| o.value == v)
                        }
                    })
                    .collect();
                self.set_selected_indices(indices);
            } else {
                self.select_by_value(value);
            }
            return;
        }
        // 显式 height：置旗标让主体按声明值落笔（而不是继续用字号推导值）。
        // 公共兜底 `widget_common_attr` 只会 `set_size`、带不出「这是声明值」的语义，
        // 故必须在此拦下；width 没有两种口径之争，照旧走兜底。
        if attr_name == "height" {
            if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                self.height = v;
                self.height_explicit = true;
            }
            return;
        }
        // 其余可解析字段（placeholder/color/border-color/filterable/searchable/filter-method 等）
        // 交由派生宏统一绑定。
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        // 未识别的属性回落到公共 width/height 兜底。
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

impl crate::component::widget::widget_trait::Clickable for Select {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

impl Select {
    /// 渲染主体部分（不含下拉弹出内容）
    fn render_body(&self, render: &mut dyn Render) {
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;
        use crate::component::widget::widget_trait::parse_color;

        let theme = crate::theme::get_theme();
        let display_h = self.body_height();
        // 禁用态：正文降到禁用前景色（否则灰底上黑字看着仍可点）
        let fg_color = if self.is_disabled { theme.input_fg_disabled } else { theme.select_option_text_color };

        // 主体背景色（纯色或渐变；hover 对纯色作增亮，渐变原样透传）
        let bg_style: ColorStyle = if self.is_disabled {
            ColorStyle::Color(theme.input_bg_disabled)
        } else if self.is_hovered {
            if let Some(ref hover_bg) = self.hover_bg_color {
                crate::ui::gradient_util::resolve_paint(Some(hover_bg), theme.select_option_bg_hover)
            } else if let Some(bg) = &self.background_color {
                match bg {
                    ColorStyle::Color(c) => ColorStyle::Color(Color::rgba(
                        (c.red as f32 * 1.1).min(255.0) as u8,
                        (c.green as f32 * 1.1).min(255.0) as u8,
                        (c.blue as f32 * 1.1).min(255.0) as u8,
                        255,
                    )),
                    other => other.clone(),
                }
            } else {
                ColorStyle::Color(theme.select_option_bg_normal)
            }
        } else if let Some(bg) = &self.background_color {
            bg.clone()
        } else if self.is_focused {
            ColorStyle::Color(theme.select_option_bg_normal)
        } else {
            ColorStyle::Color(theme.surface_color)
        };

        let radius = self.border_radius.min(self.width.min(display_h) / 2.0);

        // 边框
        let border_color = if let Some(ref color) = self.border_color {
            parse_color(color).unwrap_or(theme.border_color)
        } else if self.is_focused {
            theme.border_focused_color
        } else if self.is_hovered {
            theme.border_color
        } else {
            theme.border_color
        };

        let actual_border_width = self.border_width.unwrap_or(1.0);

        if radius > 0.0 {
            // 有圆角：外层圆角矩形（边框色）+ 内层圆角矩形（背景色）
            let outer_radius = Radius::new_with_same(Unit::Px(radius as i32));
            let outer_rect = Rectangle::new_with_radius(
                self.x as i32, self.y as i32,
                self.width as i32, display_h as i32,
                outer_radius,
            );
            let outer_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(outer_rect, outer_draw_attr)));

            let inner_x = self.x + actual_border_width;
            let inner_y = self.y + actual_border_width;
            let inner_w = self.width - 2.0 * actual_border_width;
            let inner_h = display_h - 2.0 * actual_border_width;
            if inner_w > 0.0 && inner_h > 0.0 {
                let inner_radius_val = (radius - actual_border_width).max(0.0);
                let inner_radius = Radius::new_with_same(Unit::Px(inner_radius_val as i32));
                let inner_rect = Rectangle::new_with_radius(
                    inner_x as i32, inner_y as i32,
                    inner_w as i32, inner_h as i32,
                    inner_radius,
                );
                let inner_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(bg_style.clone()));
                render.draw_shape(Shape::Rectangle(ShapeAttr(inner_rect, inner_draw_attr)));
            }
        } else {
            // 无圆角：外层矩形（边框色）+ 内层矩形（背景色）
            let outer_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, display_h as i32);
            let outer_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(outer_rect, outer_draw_attr)));

            let inner_x = self.x + actual_border_width;
            let inner_y = self.y + actual_border_width;
            let inner_w = self.width - 2.0 * actual_border_width;
            let inner_h = display_h - 2.0 * actual_border_width;
            if inner_w > 0.0 && inner_h > 0.0 {
                let inner_rect = Rectangle::new(inner_x as i32, inner_y as i32, inner_w as i32, inner_h as i32);
                let inner_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(bg_style.clone()));
                render.draw_shape(Shape::Rectangle(ShapeAttr(inner_rect, inner_draw_attr)));
            }
        }

        // 主体文本区域
        let text_x = self.x + 8.0;
        let text_y = self.y + (display_h - self.font_size) / 2.0;

        if self.is_multiple {
            // 多选：已选项渲染为 chip（删除 × 需 clearable），
            // 展开且可搜索时输入区接在 chip 行之后（与截图一致：chips + 光标 + 下拉）。
            let mut input_x = text_x;
            let has_chips = !self.selected_set.is_empty();
            if has_chips {
                input_x = self.render_chips(render, display_h) + 2.0;
            }
            if self.is_expanded && self.is_filterable {
                // 已有 chip 时不再画占位符：它会和右侧清除按钮/箭头挤在一行。
                self.render_filter_input(render, input_x, text_y, !has_chips);
            } else if !has_chips {
                // 空态：显示占位符
                let ph_text = if self.placeholder.is_empty() { "请选择" } else { &self.placeholder };
                let text = Text::new(input_x as i32, text_y as i32, ph_text.to_string())
                    .with_font(Font::new(theme.font_family.clone(), self.font_size));
                let ph_color = if self.is_disabled { theme.input_fg_disabled } else { theme.input_placeholder_color };
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(ph_color)));
                render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
            }
        } else if self.is_expanded && self.is_filterable {
            // 展开且可过滤时，主体变为搜索输入框（展开即聚焦：空文本也画光标）
            self.render_filter_input(render, text_x, text_y, true);
        } else if !self.options.is_empty() {
            // 非过滤模式：显示选中项文本
            let text = Text::new(
                text_x as i32,
                text_y as i32,
                self.options[self.selected_index].label.clone(),
            ).with_font(Font::new(theme.font_family.clone(), self.font_size));
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(fg_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        }

        // 多选整体清除按钮（悬停/聚焦/展开时出现在箭头左侧）
        self.render_clear_button(render);

        // 下拉箭头（V/Λ 形）
        let arrow_cx = self.x + self.width - 10.0;
        let arrow_cy = self.y + display_h / 2.0;
        let arrow_color = if self.is_disabled { theme.input_fg_disabled } else { theme.select_arrow_color };
        let arrow_size = 3.5_f32;
        let line_width = 1.5;

        use huiyu_gui_graphics::basic_shape::line::Line;
        use huiyu_gui_graphics::basic_shape::point::Point;
        use huiyu_gui_graphics::attr::StrokeAttr;
        let line_draw_attr = DrawAttr::new()
            .stroke_attr(StrokeAttr::new().line_width(2).color_style(ColorStyle::Color(arrow_color)));
        if !self.is_expanded {
            // V 形向下箭头
            let left_line = Line {
                p1: Point::new((arrow_cx - arrow_size) as i32, (arrow_cy - arrow_size / 2.0) as i32),
                p2: Point::new(arrow_cx as i32, (arrow_cy + arrow_size / 2.0) as i32),
                width: line_width,
                color: arrow_color,
            };
            let right_line = Line {
                p1: Point::new(arrow_cx as i32, (arrow_cy + arrow_size / 2.0) as i32),
                p2: Point::new((arrow_cx + arrow_size) as i32, (arrow_cy - arrow_size / 2.0) as i32),
                width: line_width,
                color: arrow_color,
            };
            render.draw_shape(Shape::Line(ShapeAttr(left_line, line_draw_attr.clone())));
            render.draw_shape(Shape::Line(ShapeAttr(right_line, line_draw_attr)));
        } else {
            // Λ 形向上箭头
            let left_line = Line {
                p1: Point::new((arrow_cx - arrow_size) as i32, (arrow_cy + arrow_size / 2.0) as i32),
                p2: Point::new(arrow_cx as i32, (arrow_cy - arrow_size / 2.0) as i32),
                width: line_width,
                color: arrow_color,
            };
            let right_line = Line {
                p1: Point::new(arrow_cx as i32, (arrow_cy - arrow_size / 2.0) as i32),
                p2: Point::new((arrow_cx + arrow_size) as i32, (arrow_cy + arrow_size / 2.0) as i32),
                width: line_width,
                color: arrow_color,
            };
            render.draw_shape(Shape::Line(ShapeAttr(left_line, line_draw_attr.clone())));
            render.draw_shape(Shape::Line(ShapeAttr(right_line, line_draw_attr)));
        }
    }

    /// 展开态搜索输入区：文本/占位符 + 光标线。
    ///
    /// 展开即聚焦，所以光标无条件绘制（空文本时落在输入区起点）；多选时输入区
    /// 紧跟在 chip 行之后。文本与光标都裁剪到输入区右界，超长文本不会压到
    /// 清除按钮/下拉箭头上；多选已有 chip 时由 `show_placeholder=false` 不再画占位符。
    fn render_filter_input(
        &self,
        render: &mut dyn Render,
        start_x: f32,
        text_y: f32,
        show_placeholder: bool,
    ) {
        use huiyu_gui_graphics::attr::StrokeAttr;
        use huiyu_gui_graphics::basic_shape::line::Line;
        use huiyu_gui_graphics::basic_shape::point::Point;

        let theme = crate::theme::get_theme();
        let display_h = self.body_height();

        let (disp, color) = if self.filter_text.is_empty() {
            (
                if self.placeholder.is_empty() { "搜索...".to_string() } else { self.placeholder.clone() },
                theme.input_placeholder_color,
            )
        } else {
            (self.filter_text.clone(), theme.select_option_text_color)
        };
        let show_text = !self.filter_text.is_empty() || show_placeholder;

        // 输入区右界：多选要让出清除按钮，其余让出下拉箭头
        let clip_w = (self.chip_limit_x() - start_x).max(0.0);
        render.push_clip(start_x as i32, self.y as i32, clip_w as u32, display_h as u32);

        if show_text {
            let text = Text::new(start_x as i32, text_y as i32, disp)
                .with_font(Font::new(theme.font_family.clone(), self.font_size));
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        }

        // 光标线：filter_cursor 处的字符宽度；空文本落在输入区起点
        let text_before_cursor: String = self.filter_text.chars().take(self.filter_cursor).collect();
        let cursor_x = start_x + if text_before_cursor.is_empty() {
            0.0
        } else {
            render.get_text_width(&text_before_cursor, self.font_size)
        };
        let cursor_line = Line {
            p1: Point::new(cursor_x as i32, (self.y + 4.0) as i32),
            p2: Point::new(cursor_x as i32, (self.y + display_h - 4.0) as i32),
            width: 1.0,
            color: theme.input_cursor_color,
        };
        let cursor_draw_attr = DrawAttr::new()
            .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(theme.input_cursor_color)));
        render.draw_shape(Shape::Line(ShapeAttr(cursor_line, cursor_draw_attr)));

        render.pop_clip();
    }

    /// 多选已选项 chip 行：灰底圆角标签 + 右侧 ×，返回 chip 行末尾 x。
    ///
    /// 同时回填 `chip_rects`：点击路径拿不到 render，命中必须用这份与绘制同源的几何。
    /// 超出 `chip_limit_x` 的 chip 直接不画，避免与清除按钮/下拉箭头重叠。
    /// 删除 × 仅在 `clearable` 为真时才绘制与计入宽度——未开清除能力时必须
    /// 「看不到」，否则是点了没反应的假按钮。
    fn render_chips(&self, render: &mut dyn Render, display_h: f32) -> f32 {
        use huiyu_gui_graphics::attr::StrokeAttr;
        use huiyu_gui_graphics::basic_shape::line::Line;
        use huiyu_gui_graphics::basic_shape::point::Point;
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;

        let theme = crate::theme::get_theme();
        let mut rects = self.chip_rects.borrow_mut();
        rects.clear();

        let chip_font = self.chip_font();
        let chip_h = (chip_font + 8.0).min(display_h).max(16.0);
        let chip_y = self.y + (display_h - chip_h) / 2.0;
        let limit_x = self.chip_limit_x();
        let mut cursor_x = self.x + 8.0;

        let with_del = self.is_clearable;

        for &orig_idx in &self.selected_set {
            let Some(opt) = self.options.get(orig_idx) else { continue };
            // 宽度测量与绘制必须同一字号，否则 chip 宽度与实际字形不匹配（标点/汉字尤明显）。
            let label_w = render.get_text_width(&opt.label, chip_font);
            let w = Self::CHIP_PAD_X * 2.0 + label_w
                + if with_del { Self::CHIP_DEL_W } else { 0.0 };
            if cursor_x + w > limit_x {
                break;
            }

            // chip 底色（圆角矩形）
            let radius = Radius::new_with_same(Unit::Px(3));
            let bg = Rectangle::new_with_radius(
                cursor_x as i32, chip_y as i32, w as i32, chip_h as i32, radius,
            );
            let bg_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_bg_hover)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bg, bg_attr)));

            // 标签文本：行盒垂直居中于 chip（chip 矮于字形时以 chip 顶为界，不出框）
            let text_top = (chip_y + (chip_h - chip_font) / 2.0).max(chip_y);
            let text = Text::new(
                (cursor_x + Self::CHIP_PAD_X) as i32,
                text_top as i32,
                opt.label.clone(),
            ).with_font(Font::new(theme.font_family.clone(), chip_font));
            let text_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_attr)));

            // 右侧 ×：中心对准文字行盒中心，并先取整再画——直接 `as i32` 会把两条
            // 对角线的端点分别截断，左右/上下不对称；另向下补 1px 抵消汉字墨迹在行盒
            // 内偏下的光学偏差（否则 × 看着浮在文字上方）。
            if with_del {
                let cx = (cursor_x + w - Self::CHIP_DEL_W / 2.0).round() as i32;
                let cy = (text_top + chip_font / 2.0).round() as i32 + 1;
                let r = 3;
                let x_color = theme.input_placeholder_color;
                let x_attr = DrawAttr::new()
                    .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(x_color)));
                let d1 = Line {
                    p1: Point::new(cx - r, cy - r),
                    p2: Point::new(cx + r, cy + r),
                    width: 1.0,
                    color: x_color,
                };
                let d2 = Line {
                    p1: Point::new(cx + r, cy - r),
                    p2: Point::new(cx - r, cy + r),
                    width: 1.0,
                    color: x_color,
                };
                render.draw_shape(Shape::Line(ShapeAttr(d1, x_attr.clone())));
                render.draw_shape(Shape::Line(ShapeAttr(d2, x_attr)));
            }

            rects.push(ChipGeom { x: cursor_x, y: chip_y, w, h: chip_h, orig_idx });
            cursor_x += w + Self::CHIP_GAP;
        }

        cursor_x
    }

    /// 多选整体清除按钮：灰底圆 + ×（与 Input 的清除按钮同范）。
    /// 几何统一走 `clear_button_rect`，与命中判定同源。
    fn render_clear_button(&self, render: &mut dyn Render) {
        use huiyu_gui_graphics::attr::StrokeAttr;
        use huiyu_gui_graphics::basic_shape::circle::Circle;
        use huiyu_gui_graphics::basic_shape::line::Line;
        use huiyu_gui_graphics::basic_shape::point::Point;

        let Some((bx, by)) = self.clear_button_rect() else { return };
        let theme = crate::theme::get_theme();
        let size = Self::CLEAR_BTN_SIZE;

        let circle = Circle::new(bx + size / 2.0, by + size / 2.0, size / 2.0);
        let bg_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.input_clear_button_bg)));
        render.draw_shape(Shape::Circle(ShapeAttr(circle, bg_attr)));

        let x_color = theme.input_clear_x_color;
        let pad = 4.0;
        let x_attr = DrawAttr::new()
            .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(x_color)));
        let d1 = Line {
            p1: Point::new((bx + pad) as i32, (by + pad) as i32),
            p2: Point::new((bx + size - pad) as i32, (by + size - pad) as i32),
            width: 1.0,
            color: x_color,
        };
        let d2 = Line {
            p1: Point::new((bx + size - pad) as i32, (by + pad) as i32),
            p2: Point::new((bx + pad) as i32, (by + size - pad) as i32),
            width: 1.0,
            color: x_color,
        };
        render.draw_shape(Shape::Line(ShapeAttr(d1, x_attr.clone())));
        render.draw_shape(Shape::Line(ShapeAttr(d2, x_attr)));
    }

    /// 渲染下拉弹出内容（在 Overlay 层调用）
    pub fn render_dropdown(&self, render: &mut dyn Render) {
        if !self.is_expanded {
            return;
        }

        let theme = crate::theme::get_theme();
        let item_h = self.dropdown_item_height();
        // 与 Overlay 同源：展开且已定锚时取钉住的面板矩形（内容坐标），可能已上翻
        let (list_x, list_y, list_w, list_height) = self.dropdown_panel_hit_rect();

        // 下拉列表边框：外层矩形（边框色）+ 内层矩形（背景色）
        let border_color = theme.border_color;
        let border_width = 1.0;
        let outer_rect = Rectangle::new(list_x as i32, list_y as i32, list_w as i32, list_height as i32);
        let outer_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(outer_rect, outer_draw_attr)));

        let inner_x = list_x + border_width;
        let inner_y = list_y + border_width;
        let inner_w = list_w - 2.0 * border_width;
        let inner_h = list_height - 2.0 * border_width;
        if inner_w > 0.0 && inner_h > 0.0 {
            let inner_rect = Rectangle::new(inner_x as i32, inner_y as i32, inner_w as i32, inner_h as i32);
            let inner_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_dropdown_bg)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(inner_rect, inner_draw_attr)));
        }

        // 选项列表 - 使用 filtered_indices 映射
        for (display_idx, &orig_idx) in self.filtered_indices.iter().enumerate() {
            let option_y = list_y + (display_idx as f32) * item_h;
            let option = &self.options[orig_idx];
            // 禁用项：文字降到禁用前景色（hover 高亮已由交互层拦住，不会落到此项）
            let label_color = if option.disabled { theme.input_fg_disabled } else { theme.select_option_text_color };

            if Some(orig_idx) == self.hovered_index || self.is_option_selected(orig_idx) {
                let option_rect = Rectangle::new(list_x as i32, option_y as i32, list_w as i32, item_h as i32);
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_bg_hover)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(option_rect, draw_attr)));
            }

            // 多选：为已选项绘制勾选标记
            if self.is_multiple && self.is_option_selected(orig_idx) {
                let check = Text::new(
                    (list_x + 8.0) as i32,
                    (option_y + (item_h - self.font_size) / 2.0) as i32,
                    "✓".to_string(),
                ).with_font(Font::new(theme.font_family.clone(), self.font_size));
                let check_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(label_color)));
                render.draw_shape(Shape::Text(ShapeAttr(check, check_attr)));
            }

            let text = Text::new(
                (list_x + if self.is_multiple { 26.0 } else { 8.0}) as i32,
                (option_y + (item_h - self.font_size) / 2.0) as i32,
                option.label.clone(),
            ).with_font(Font::new(theme.font_family.clone(), self.font_size));
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(label_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        }
    }

    /// 创建 Overlay 条目（展开时调用）
    ///
    /// 将下拉弹出内容注册到 Overlay 层，使其能覆盖兄弟节点；hovered_index / dropdown_scroll
    /// 通过 Arc<AtomicI32> 共享，hover / 面板内滚动变化时无需重新注册 overlay。
    ///
    /// `win_w`/`win_h` 是浮层所在视口的逻辑宽高（传 0 = 未知）。据此判断窗口底部是否放得下：
    /// 放不下就翻到主体上方，上下都不够时把面板收进可用空间（余下选项靠面板内滚动查看），
    /// 保证下拉**整体可见**；算定的矩形钉进 [`Select::dropdown_placed`]，使绘制、命中与
    /// bounds 三处沿用同一份几何。视口未知时退回旧口径（锚主体下沿），存量场景零回归。
    pub fn create_overlay_entry(
        &mut self,
        source_id: u64,
        win_w: f32,
        win_h: f32,
    ) -> crate::component::widget::widget_trait::OverlayEntry {
        // 注册那一刻算定面板几何并钉住：Overlay 的绘制/命中闭包捕获的就是这份矩形
        let (px, py, pw, ph) = self.dropdown_rect_in(overlay_viewport(win_w, win_h));
        self.dropdown_placed = Some((px, py, pw, ph));
        // 面板高度可能已被视口收缩 ⇒ 可滚区间变了，重跑一次「让选中项可见」，
        // 否则选中项仍停在旧偏移上、被滚出可见区
        self.scroll_dropdown_to_selected();

        let body_h = self.body_height();
        // 屏幕坐标：overlay 由 registry 以屏幕坐标渲染/命中，故 y 需减去滚动偏移。
        let body_y = self.y - self.scroll_offset;
        // bounds 取「主体 ∪ 面板」：上翻时面板整块在主体上方，按下沿叠加会漏掉面板脏区；
        // 点击主体时也需被 overlay 检测到
        let top = body_y.min(py);
        let bottom = (body_y + body_h).max(py + ph);
        let bounds = (self.x.min(px), top, self.width.max(pw), bottom - top);
        let item_h = self.dropdown_item_height();
        let full_h = self.dropdown_full_height();

        // 渲染回调：克隆 Select 的渲染所需数据（hovered_index / dropdown_scroll 通过共享原子读取，无需重新注册）
        let options = self.options.clone();
        let selected_index = self.selected_index;
        let hovered_index_shared = Arc::clone(&self.hovered_index_shared);
        let dropdown_scroll_shared = Arc::clone(&self.dropdown_scroll_shared);
        let font_size = self.font_size;
        let is_expanded = self.is_expanded;
        let filtered_indices = self.filtered_indices.clone();
        let is_multiple = self.is_multiple;
        let selected_set = self.selected_set.clone();

        let render_fn: crate::component::widget::widget_trait::OverlayRenderFn =
            Box::new(move |render: &mut dyn Render| {
                if !is_expanded || ph <= 0.0 {
                    return;
                }

                let theme = crate::theme::get_theme();
                // 面板高度/位置已在注册时按视口算定（可能已上翻或被收缩）：
                // 绘制、裁剪与可滚区间全部以这份钉住的几何为准
                let scroll_max = (full_h - ph).max(0.0);
                // 从共享原子读取当前下拉滚动偏移（存储值 = 偏移×100）
                let scroll = (dropdown_scroll_shared.load(Ordering::Relaxed) as f32 / 100.0)
                    .clamp(0.0, scroll_max);

                // 从共享原子读取当前 hovered_index
                let hovered_index = {
                    let val = hovered_index_shared.load(Ordering::Relaxed);
                    if val >= 0 { Some(val as usize) } else { None }
                };

                // 下拉列表边框：外层矩形（边框色）+ 内层矩形（背景色）
                let border_color = theme.border_color;
                let border_width = 1.0;
                let outer_rect = Rectangle::new(px as i32, py as i32, pw as i32, ph as i32);
                let outer_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(outer_rect, outer_draw_attr)));

                let inner_x = px + border_width;
                let inner_y = py + border_width;
                let inner_w = pw - 2.0 * border_width;
                let inner_h = ph - 2.0 * border_width;
                if inner_w > 0.0 && inner_h > 0.0 {
                    let inner_rect = Rectangle::new(inner_x as i32, inner_y as i32, inner_w as i32, inner_h as i32);
                    let inner_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_dropdown_bg)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(inner_rect, inner_draw_attr)));
                }

                // 选项列表 - 裁剪到可见高度，超出部分随 scroll 位移，仅绘制可见范围内的项
                render.push_clip(px as i32, py as i32, pw as u32, ph as u32);
                for (display_idx, &orig_idx) in filtered_indices.iter().enumerate() {
                    let option_y = py + (display_idx as f32) * item_h - scroll;
                    // 跳过完全不在可见窗口内的项（上下各留一行余量）
                    if option_y + item_h < py || option_y > py + ph {
                        continue;
                    }
                    let option = &options[orig_idx];
                    // 禁用项：文字灰显（与 render_dropdown 同口径；hover 底色由交互层拦住）
                    let label_color = if option.disabled { theme.input_fg_disabled } else { theme.select_option_text_color };

                    let is_selected = if is_multiple {
                        selected_set.contains(&orig_idx)
                    } else {
                        orig_idx == selected_index
                    };
                    if Some(orig_idx) == hovered_index || is_selected {
                        let option_rect = Rectangle::new(px as i32, option_y as i32, pw as i32, item_h as i32);
                        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_bg_hover)));
                        render.draw_shape(Shape::Rectangle(ShapeAttr(option_rect, draw_attr)));
                    }

                    // 多选：为已选项绘制勾选标记
                    if is_multiple && is_selected {
                        let check = Text::new(
                            (px + 10.0) as i32,
                            (option_y + (item_h - font_size) / 2.0) as i32,
                            "✓".to_string(),
                        ).with_font(Font::new(theme.font_family.clone(), font_size));
                        let check_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(label_color)));
                        render.draw_shape(Shape::Text(ShapeAttr(check, check_attr)));
                    }

                    let text = Text::new(
                        (px + if is_multiple { 28.0 } else { 10.0 }) as i32,
                        (option_y + (item_h - font_size) / 2.0) as i32,
                        option.label.clone(),
                    ).with_font(Font::new(theme.font_family.clone(), font_size));
                    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(label_color)));
                    render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
                }
                render.pop_clip();

                // 滚动条：仅当内容超过可见高度时绘制（提示可滚动，与主题浅色滚动条一致）
                if scroll_max > 0.0 {
                    let sb_w = 6.0;
                    let sb_x = px + pw - sb_w - 2.0;
                    let track_h = ph;
                    let thumb_h = (track_h * (ph / full_h)).max(16.0).min(track_h);
                    let thumb_y = py + (scroll / scroll_max) * (track_h - thumb_h);
                    let thumb = Rectangle::new(sb_x as i32, thumb_y as i32, sb_w as i32, thumb_h as i32);
                    let thumb_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.list_scrollbar_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(thumb, thumb_attr)));
                }
            });

        // 点击检测回调：主体矩形 ∪ 钉住的面板矩形（上翻时两者不相连）
        let body_x = self.x;
        let body_w = self.width;

        let click_fn: crate::component::widget::widget_trait::OverlayClickFn =
            Box::new(move |mx: f32, my: f32| -> bool {
                let in_body = mx >= body_x && mx <= body_x + body_w
                    && my >= body_y && my <= body_y + body_h;
                let in_panel = mx >= px && mx <= px + pw && my >= py && my <= py + ph;
                in_body || in_panel
            });

        crate::component::widget::widget_trait::OverlayEntry {
            source_id,
            render_fn,
            click_fn,
            bounds,
        }
    }

    fn render_internal(&self, render: &mut dyn Render) {
        // 只渲染主体部分，下拉弹出内容由 Overlay 层渲染
        self.render_body(render);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---- 浮层宿主快照 / 回注：整树重建后下拉仍展开（10.7 关联疑点） ----

    #[test]
    fn select_expanded_state_survives_runtime_snapshot_roundtrip() {
        use crate::component::widget::widget_trait::{OverlayHostState, RuntimeState, Widget};

        let mut s = Select::new(10.0, 20.0, 100.0, 30.0);
        s.set_options(vec![SelectOption::new("A", "a"), SelectOption::new("B", "b")]);
        s.is_expanded = true;
        // 模拟注册时钉住的面板矩形（上翻场景）
        s.dropdown_placed = Some((10.0, -150.0, 100.0, 170.0));

        let snap: RuntimeState = s
            .runtime_state_snapshot(&[])
            .expect("Select 作为浮层宿主必须认领运行期态");
        assert_eq!(snap.downcast_ref::<OverlayHostState>().unwrap().kind, "Select");

        // 新实例 = 整树重建后按**当期布局**重新摆好位置的实例（未展开）
        let mut fresh = Select::new(640.0, 480.0, 100.0, 30.0);
        fresh.set_options(vec![SelectOption::new("A", "a"), SelectOption::new("B", "b")]);
        assert!(!fresh.is_expanded, "新实例默认收起");
        fresh.restore_runtime_state(snap);
        assert!(fresh.is_expanded, "回注后必须保持展开，否则表现为「刷新后自动收回」");
        // 护栏：Select 是布局驱动宿主，回注**不得**把上一帧快照的旧坐标盖回去——
        // 否则每 1s 一次的整树重建会让位置永久冻结（缩窗后组件掉出窗外、压住右邻）。
        assert_eq!(
            (fresh.x, fresh.y),
            (640.0, 480.0),
            "回注只能拾回展开态，位置必须沿用当期布局算出的新坐标"
        );
        assert_eq!(fresh.overlay_host_state().unwrap().y, 480.0);
    }

    #[test]
    fn select_snapshot_yields_to_visible_binding() {
        // `visible` 已声明 {{}} 绑定时，显隐归模型所有，控件不认领（同 Dropdown 判据）
        let s = Select::new(0.0, 0.0, 100.0, 30.0);
        assert!(s.runtime_state_snapshot(&["visible".to_string()]).is_none());
    }

    // ---- 声明式 value 回显（§28 双向绑定的模型→控件腿） ----

    #[test]
    fn set_attr_value_selects_single_by_value() {
        let mut s = Select::new(0.0, 0.0, 100.0, 30.0);
        s.set_options(vec![
            SelectOption::new("语文", "chinese"),
            SelectOption::new("数学", "math"),
        ]);
        s.set_attr("value", "math");
        assert_eq!(s.selected_index, 1, "value 应按选项值定位到第二项");
        assert_eq!(s.get_selected_value_string(), "math");
        // 不存在的 value 不改变既有选中态（回灌空值不得把已选项清成未知）
        s.set_attr("value", "not-exist");
        assert_eq!(s.get_selected_value_string(), "math");
    }

    #[test]
    fn set_attr_value_selects_multiple_by_comma_values() {
        let mut s = Select::new(0.0, 0.0, 100.0, 30.0);
        s.set_options(vec![
            SelectOption::new("A", "a"),
            SelectOption::new("B", "b"),
            SelectOption::new("C", "c"),
        ]);
        s.set_attr("multiple", "true");
        s.set_attr("value", "a,c");
        assert_eq!(s.get_selected_value_string(), "a,c", "多选 value 按逗号拆分，与回写互逆");
        // 空串清空（编辑态重置场景）
        s.set_attr("value", "");
        assert_eq!(s.get_selected_value_string(), "");
    }

    /// 空操作渲染器：只关心 chip 几何与线条数量。
    /// `get_text_width` 按每字符 8px 返回，使 chip 宽度可预期。
    struct NoopRender {
        shapes: usize,
        lines: usize,
    }
    impl NoopRender {
        fn new() -> Self {
            Self { shapes: 0, lines: 0 }
        }
    }
    impl Render for NoopRender {
        fn draw_shape(&mut self, shape: Shape) {
            self.shapes += 1;
            if let Shape::Line(_) = shape {
                self.lines += 1;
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

    /// 多选 + 可清除：240×32 @ (0,0)，选项 opt0..opt3（正文 12 → 行高 32；chip 字号缺省 10 → chip 高 18）。
    fn multi_select() -> Select {
        let mut s = Select::new(0.0, 0.0, 240.0, 32.0);
        s.is_multiple = true;
        s.is_clearable = true;
        s.options = (0..4)
            .map(|i| SelectOption::new(&format!("opt{}", i), &format!("v{}", i)))
            .collect();
        s.update_filtered_indices();
        s
    }

    /// chip 几何与绘制同源：自 x+8 起、宽 = 内边距 16 + 标签宽(4×8) + 删除区 16；
    /// chip 高由 chip 字号（缺省比正文小一号）决定。
    #[test]
    fn chips_geometry_matches_render_layout() {
        let mut s = multi_select();
        s.set_selected_indices(vec![0, 1]);
        let mut r = NoopRender::new();
        s.render(&mut r);
        let rects = s.chip_rects.borrow().clone();
        assert_eq!(rects.len(), 2);
        assert_eq!(rects[0].orig_idx, 0);
        assert_eq!((rects[0].x, rects[0].y), (8.0, 7.0)); // 行高 32、chip 高 18 → 垂直居中
        assert_eq!((rects[0].w, rects[0].h), (64.0, 18.0));
        assert_eq!(rects[1].x, 8.0 + 64.0 + Select::CHIP_GAP);
    }

    /// chip 字号：缺省比正文小一号（`font-size - 2`，保底 10px），`chip-font-size` 可覆盖；
    /// 尺寸变化只影响 chip 自身高度，命中几何仍与绘制同源。
    #[test]
    fn chip_font_defaults_smaller_and_is_configurable() {
        let mut s = multi_select(); // font_size = 12
        assert_eq!(s.chip_font(), 10.0, "缺省比正文小一号");
        s.font_size = 8.0;
        assert_eq!(s.chip_font(), 10.0, "过小时保底 10px");
        s.font_size = 18.0;
        assert_eq!(s.chip_font(), 16.0);

        // DSL 属性经派生宏回填（可带 px）。
        assert!(s.set_bound_attr("chip-font-size", "13px"));
        assert_eq!(s.chip_font_size, Some(13.0));
        assert_eq!(s.chip_font(), 13.0, "显式值优先于推导");

        s.set_selected_indices(vec![0]);
        let mut r = NoopRender::new();
        s.render(&mut r);
        let c = s.chip_rects.borrow()[0];
        assert_eq!(c.h, 21.0, "chip 高 = chip 字号 + 8");
        assert_eq!(c.y, (s.wrap_content_height() - 21.0) / 2.0, "chip 仍在行内垂直居中");
    }

    /// `create_widget` 应消费 `chip-font-size`；未声明时由 `font-size - 2` 推导（字段保持 None）。
    #[test]
    fn dsl_chip_font_size_is_consumed_by_factory() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let build = |src: &str| {
            let comps = parse_layout(src);
            let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
            crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
                .expect("Select 应创建成功")
        };

        let ptr = build(
            r#"Select { multiple: true clearable: true font-size: 16px chip-font-size: 13px width: 240px height: 32px }"#,
        );
        {
            let mut guard = ptr.lock().unwrap();
            let s = guard.as_any_mut().downcast_mut::<Select>().expect("应为 Select");
            assert!(s.is_multiple && s.is_clearable);
            assert_eq!(s.chip_font_size, Some(13.0), "DSL `chip-font-size` 应落到字段");
            assert_eq!(s.chip_font(), 13.0);
        }

        // 未声明 chip-font-size：按正文小一号推导。
        let ptr = build(r#"Select { multiple: true font-size: 16px width: 240px height: 32px }"#);
        let mut guard = ptr.lock().unwrap();
        let s = guard.as_any_mut().downcast_mut::<Select>().expect("应为 Select");
        assert_eq!(s.chip_font_size, None);
        assert_eq!(s.chip_font(), 14.0, "16 - 2");
    }

    /// 缺陷 A 护栏：显式声明的 `height` 必须成为主体盒高，未声明时才按字号推导。
    /// 落笔矩形、鼠标命中、清除按钮、chip 居中、弹层锚点共用同一口径（量到 = 画到 = 点中）。
    #[test]
    fn explicit_height_drives_body_geometry() {
        let mut s = Select::new(0.0, 0.0, 240.0, 24.0);
        s.options = vec![SelectOption::new("a", "a"), SelectOption::new("b", "b")];
        s.update_filtered_indices();
        assert!(!s.height_explicit, "裸构造不算显式声明");
        assert_eq!(s.body_height(), 32.0, "未声明 height 时保持 wrap 口径（12 + 10*2）");

        s.height_explicit = true;
        assert_eq!(s.body_height(), 24.0);
        assert_eq!(s.get_size(), (240.0, 24.0), "get_size 得回吐声明高，否则外层仍按推导值排布");
        // 面板锚在主体下沿 ⇒ 锚点随声明盒一起上移（旧实现恒按 32 算，面板与主体之间空一截）
        let (_px, py, _pw, _ph) = s.dropdown_rect_in(None);
        assert_eq!(py, 24.0);

        // chip 与整体清除按钮的行内居中同样改用声明高
        s.is_multiple = true;
        s.is_clearable = true;
        s.set_selected_indices(vec![0]);
        let mut r = NoopRender::new();
        s.render(&mut r);
        assert_eq!(s.chip_rects.borrow()[0].y, (24.0 - 18.0) / 2.0, "chip 按声明盒高居中");
        s.is_hovered = true;
        assert_eq!(
            s.clear_button_rect().map(|(_, by)| by),
            Some((24.0 - Select::CLEAR_BTN_SIZE) / 2.0),
            "清除按钮居中基准也得跟着盒高，否则压出框外"
        );
    }

    /// 建件期口径：DSL 写了 `height` ⇒ 主体采信布局盒高；写 `wrap_content` 或未写才按字号推导。
    #[test]
    fn dsl_height_declaration_is_consumed_by_factory() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let probe = |src: &str| -> (bool, f32) {
            let comps = parse_layout(src);
            let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
            let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
                .expect("Select 应创建成功");
            let mut guard = ptr.lock().unwrap();
            let s = guard.as_any_mut().downcast_mut::<Select>().expect("应为 Select");
            (s.height_explicit, s.body_height())
        };

        // 实测场景：`font-size: 11px` + `height: 24px`，旧实现画成 11 + 20 = 31，把 24 的行顶穿
        let (explicit, h) = probe(r#"Select { font-size: 11px width: 120px height: 24px }"#);
        assert!(explicit, "DSL 写了 height 应被承认为显式声明");
        assert_eq!(h, 24.0, "主体应按声明的 24px 落笔");

        // 显式 wrap_content：高度交回组件推导
        let (explicit, h) = probe(r#"Select { font-size: 11px width: 120px height: wrap_content }"#);
        assert!(!explicit, "wrap_content 不是显式盒高");
        assert_eq!(h, 31.0, "11 + 10*2");

        // 干脆没写 height：同样按推导（布局那侧给的是另一套估算值，不可采信）
        let (explicit, _) = probe(r#"Select { font-size: 11px width: 120px }"#);
        assert!(!explicit);
    }

    /// 溢出裁剪：放不下的 chip 不画，避免压到右侧清除按钮/下拉箭头。
    #[test]
    fn chips_beyond_limit_are_skipped() {
        let mut s = multi_select();
        s.width = 120.0; // 右界 = 120 - 26 - 14 - 4 = 76，第二个 chip 起点 78 已越界
        s.set_selected_indices(vec![0, 1, 2]);
        let mut r = NoopRender::new();
        s.render(&mut r);
        assert_eq!(s.chip_rects.borrow().len(), 1, "仅第一个 chip 放得下");
    }

    /// 整体清除：清空 selected_set 并登记空串 @change（只登记一次）。
    #[test]
    fn clear_selection_empties_set_and_queues_empty_change() {
        let mut s = multi_select();
        s.set_selected_indices(vec![0, 2]);
        assert!(s.clear_selection());
        assert!(s.selected_set.is_empty());
        assert_eq!(s.take_pending_change().as_deref(), Some(""));
        assert!(s.take_pending_change().is_none(), "@change 只登记一次");
        assert!(!s.clear_selection(), "已空再清为 no-op");
    }

    /// 单选/无选中值时整体清除不生效（防误清单选的 selected_index）。
    #[test]
    fn clear_selection_noop_for_single_or_empty() {
        let mut single = Select::new(0.0, 0.0, 240.0, 32.0);
        single.options = vec![SelectOption::new("a", "a")];
        single.set_selected_indices(vec![0]);
        assert!(!single.clear_selection(), "单选不支持清除");
        assert_eq!(single.selected_index, 0);

        let mut empty = multi_select();
        assert!(!empty.clear_selection());
        assert!(empty.take_pending_change().is_none(), "无选中不派发 @change");
    }

    /// 删单个 chip：@change 为剩余项逗号拼接；未选中的索引不移除。
    #[test]
    fn remove_selected_drops_one_and_queues_remaining() {
        let mut s = multi_select();
        s.set_selected_indices(vec![0, 2]);
        assert!(s.remove_selected(0));
        assert_eq!(s.selected_set, vec![2]);
        assert_eq!(s.take_pending_change().as_deref(), Some("v2"));
        assert!(!s.remove_selected(1), "未选中的索引不移除");
        assert!(s.take_pending_change().is_none());
    }

    /// chip 上的 × 只认右侧 CHIP_DEL_W 区，点标签本身不删。
    #[test]
    fn chip_delete_hit_only_covers_x_zone() {
        let mut s = multi_select();
        s.set_selected_indices(vec![0, 1]);
        let mut r = NoopRender::new();
        s.render(&mut r);
        let c = s.chip_rects.borrow()[1];
        let y = c.y + c.h / 2.0;
        assert_eq!(s.chip_delete_hit(c.x + c.w - Select::CHIP_DEL_W / 2.0, y), Some(1));
        assert_eq!(s.chip_delete_hit(c.x + c.w - Select::CHIP_DEL_W - 1.0, y), None, "标签区不删");
        assert_eq!(s.chip_delete_hit(c.x + c.w + 1.0, y), None, "chip 外不删");
        assert_eq!(s.chip_delete_hit(c.x + c.w - 2.0, c.y - 1.0), None, "行外不删");
    }

    /// 点 chip × → 删该项、不翻转展开态，并派发剩余项 @change。
    #[test]
    fn chip_delete_click_removes_without_toggling_expanded() {
        let mut s = multi_select();
        s.set_selected_indices(vec![0, 1]);
        let mut r = NoopRender::new();
        s.render(&mut r);
        let c = s.chip_rects.borrow()[1];
        let (mx, my) = (c.x + c.w - Select::CHIP_DEL_W / 2.0, c.y + c.h / 2.0);
        let expanded_before = s.is_expanded;
        assert!(s.handle_mouse_click(mx, my));
        assert_eq!(s.selected_set, vec![0]);
        assert_eq!(s.is_expanded, expanded_before, "删 chip 不翻转下拉展开态");
        assert_eq!(s.take_pending_change().as_deref(), Some("v0"));
    }

    /// 整体清除按钮：悬停/聚焦/展开时才出现；点击清空且不展开下拉。
    #[test]
    fn clear_button_click_clears_all() {
        let mut s = multi_select();
        s.set_selected_indices(vec![0, 1]);
        assert!(s.clear_button_rect().is_none(), "静默态不显示清除按钮");

        s.is_hovered = true;
        let (bx, by) = s.clear_button_rect().expect("悬停时应出现清除按钮");
        let (mx, my) = (bx + Select::CLEAR_BTN_SIZE / 2.0, by + Select::CLEAR_BTN_SIZE / 2.0);
        assert!(s.handle_mouse_click(mx, my));
        assert!(s.selected_set.is_empty());
        assert!(!s.is_expanded, "点整体清除不应展开下拉");
        assert_eq!(s.take_pending_change().as_deref(), Some(""));
    }

    /// 未开 clearable：chip 不画 ×（宽度也不算删除区），清除点击不生效，落在主体仍只切展开态。
    #[test]
    fn clearable_off_disables_clear_ui_and_hits() {
        let mut s = multi_select();
        s.is_clearable = false;
        s.is_hovered = true;
        s.set_selected_indices(vec![0, 1]);
        let mut r = NoopRender::new();
        s.render(&mut r);
        let c = s.chip_rects.borrow()[0];
        assert_eq!(c.w, 48.0, "无 × 时 chip 宽 = 内边距 16 + 标签 32");
        assert!(s.clear_button_rect().is_none(), "未开 clearable 不画整体清除按钮");

        let (mx, my) = (c.x + c.w - 4.0, c.y + c.h / 2.0);
        assert!(s.handle_mouse_click(mx, my));
        assert_eq!(s.selected_set, vec![0, 1], "无 clearable 不删项");
        assert!(s.is_expanded, "点击落入主体 toggle");
        assert!(s.take_pending_change().is_none());
    }

    /// 展开即聚焦：可搜索 Select 展开后即使文本为空也绘制光标线（不靠先点输入区）。
    /// 折叠态只有下拉箭头的 2 条线，展开态多出光标 1 条。
    #[test]
    fn expanded_filterable_draws_caret() {
        let mut s = Select::new(0.0, 0.0, 240.0, 32.0);
        s.is_filterable = true;
        s.options = vec![SelectOption::new("a", "a")];
        let mut collapsed = NoopRender::new();
        s.render(&mut collapsed);

        s.is_expanded = true;
        s.reset_filter_state();
        let mut expanded = NoopRender::new();
        s.render(&mut expanded);
        assert_eq!(collapsed.lines, 2, "折叠态仅箭头");
        assert_eq!(expanded.lines, 3, "展开态 = 箭头 + 光标");
        assert!(expanded.shapes > collapsed.shapes);
    }

    // ---------- 选项级可用/不可用 ----------

    /// 单选 + 4 个选项（索引 1、3 置为禁用）：240×32 @ (0,0)
    fn select_with_disabled() -> Select {
        let mut s = Select::new(0.0, 0.0, 240.0, 32.0);
        s.options = (0..4)
            .map(|i| SelectOption::with_disabled(
                &format!("opt{}", i),
                &format!("v{}", i),
                i == 1 || i == 3,
            ))
            .collect();
        s.update_filtered_indices();
        s
    }

    /// 下拉列表第 `display_idx` 行的命中 y（未滚动、主体顶在 y=0）
    fn option_hit_y(s: &Select, display_idx: usize) -> f32 {
        let item_h = s.dropdown_item_height();
        s.wrap_content_height() + (display_idx as f32) * item_h + item_h / 2.0
    }

    /// 单选：点禁用项吞掉点击（不选中也不收起），点可用项照旧选中并收起。
    #[test]
    fn click_on_disabled_option_is_swallowed() {
        let mut s = select_with_disabled();
        s.is_expanded = true;

        assert!(s.handle_mouse_click(100.0, option_hit_y(&s, 1)), "禁用项仍应吃掉该次点击");
        assert_eq!(s.selected_index, 0, "禁用项不应被选中");
        assert!(s.is_expanded, "点禁用项不应收起下拉");

        assert!(s.handle_mouse_click(100.0, option_hit_y(&s, 2)));
        assert_eq!(s.selected_index, 2);
        assert!(!s.is_expanded, "点可用项应选中并收起");
    }

    /// 多选：禁用项既切不动也不派发 @change；可用项正常切换。命令式 `toggle_option` 一并拦住。
    #[test]
    fn disabled_option_cannot_be_toggled_in_multiple() {
        let mut s = multi_select();
        s.options[1].disabled = true;
        s.is_expanded = true;

        assert!(s.handle_mouse_click(100.0, option_hit_y(&s, 1)));
        assert!(s.selected_set.is_empty(), "禁用项不应进入 selected_set");
        assert!(s.take_pending_change().is_none(), "不应登记 @change");
        assert!(s.is_expanded, "多选切项不收起，点禁用项也不应收起");

        assert!(s.handle_mouse_click(100.0, option_hit_y(&s, 0)));
        assert_eq!(s.selected_set, vec![0]);
        assert!(s.take_pending_change().is_some());

        s.toggle_option(1);
        assert_eq!(s.selected_set, vec![0], "命令式切换也不应落到禁用项");
        assert!(s.take_pending_change().is_none());
    }

    /// hover：禁用项不登记（不画高亮底），可用项照旧。
    #[test]
    fn hover_skips_disabled_option() {
        let mut s = select_with_disabled();
        s.is_expanded = true;

        s.handle_mouse_move(100.0, option_hit_y(&s, 1));
        assert_eq!(s.get_hovered_index(), None, "禁用项不应登记 hover");
        assert!(s.is_hovered, "仍在下拉范围内，主体应算 hover");

        s.handle_mouse_move(100.0, option_hit_y(&s, 2));
        assert_eq!(s.get_hovered_index(), Some(2));
    }

    /// 键盘导航：方向键跳过禁用项、首尾不循环；Enter 取当前 hover，无 hover 则取第一个可用项。
    #[test]
    fn keyboard_navigation_skips_disabled_options() {
        let mut s = select_with_disabled(); // 1、3 禁用
        s.is_expanded = true;

        assert!(s.move_hover_by(1), "无 hover 向下→第一个可用项");
        assert_eq!(s.get_hovered_index(), Some(0));
        assert_eq!(s.enter_target(), Some(0));

        assert!(s.move_hover_by(1), "向后一格跳过禁用的 1");
        assert_eq!(s.get_hovered_index(), Some(2));

        assert!(!s.move_hover_by(1), "末尾 3 禁用且再往后越界→保持不动");
        assert_eq!(s.get_hovered_index(), Some(2));

        assert!(s.move_hover_by(-1), "向前一格跳过禁用的 1 → 0");
        assert_eq!(s.get_hovered_index(), Some(0));
        assert!(!s.move_hover_by(-1), "首项不循环");

        s.set_hovered_index(Some(1));
        assert_eq!(s.enter_target(), Some(0), "hover 落在禁用项时退到第一个可用项");
        s.set_hovered_index(None);
        assert_eq!(s.enter_target(), Some(0));

        // 全部禁用：无落点、不位移（由调用方 Enter 分支决定收起）
        for opt in s.options.iter_mut() {
            opt.disabled = true;
        }
        assert_eq!(s.enter_target(), None);
        assert!(!s.move_hover_by(-1));
        assert_eq!(s.get_hovered_index(), None);
    }

    /// `is_option_disabled`/`set_option_disabled` 语义：越界视为不可用、置禁用不清已选。
    #[test]
    fn option_disabled_accessors_are_bounded() {
        let mut s = select_with_disabled();
        assert!(s.is_option_disabled(1) && s.is_option_disabled(3));
        assert!(!s.is_option_disabled(0));
        assert!(s.is_option_disabled(99), "越界视为不可用");

        assert!(s.set_option_disabled(1, false));
        assert!(!s.is_option_disabled(1));
        assert!(!s.set_option_disabled(99, true), "越界忽略");

        // 回显不受禁用影响：先选中再把该项置为禁用，值仍在
        s.select_by_index(0);
        s.set_option_disabled(0, true);
        assert_eq!(s.get_selected_value(), Some("v0"));
    }

    /// 控件级 `disabled`：点不开下拉、不聚焦、不 hover，也不画/不响应整体清除按钮。
    #[test]
    fn disabled_control_ignores_click_and_hover() {
        let mut s = select_with_disabled();
        s.set_attr("disabled", "true");
        assert!(s.is_disabled, "运行期 set_attr 应能写入 disabled");

        assert!(!s.handle_mouse_click(100.0, 10.0), "禁用后主体点击不消费");
        assert!(!s.is_expanded);
        assert!(!s.is_focused);
        s.handle_mouse_move(100.0, 10.0);
        assert!(!s.is_hovered, "禁用不应亮 hover 底色");

        let mut m = multi_select();
        m.set_attr("disabled", "true");
        m.is_hovered = true;
        m.set_selected_indices(vec![0]);
        assert!(m.clear_button_rect().is_none(), "禁用不应出现整体清除按钮");
        assert!(!m.handle_mouse_click(m.width - 40.0, 16.0));
        assert_eq!(m.selected_set, vec![0], "禁用不应清空已选");
    }

    /// `create_widget` 应消费 `Option` 子节点的 `disabled` 与控件级 `disabled`。
    #[test]
    fn dsl_option_disabled_is_consumed_by_factory() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let src = r#"Select { width: 240px height: 32px multiple: true disabled: true
            Option { label: "一线" value: "1" }
            Option { label: "二线" value: "2" disabled: true }
            Option { label: "三线" value: "3" }
        }"#;
        let comps = parse_layout(src);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Select 应创建成功");
        let mut guard = ptr.lock().unwrap();
        let s = guard.as_any_mut().downcast_mut::<Select>().expect("应为 Select");

        assert!(s.is_disabled, "控件级 disabled 应落到字段");
        assert!(s.is_multiple);
        assert_eq!(s.options.len(), 3);
        assert!(!s.options[0].disabled, "未声明即可用");
        assert!(s.options[1].disabled, "Option 的 disabled: true 应生效");
        assert!(!s.options[2].disabled);
        // 禁用项仍在可见列表里（只是点不动），不过滤掉
        assert_eq!(s.filtered_indices, vec![0, 1, 2]);
    }

    // ---- Overlay 下拉的视口翻转（贴窗口底不再掉出客户区） ----

    /// 造一个 `n` 项单选下拉：主体左上 `(20, y)`、宽 160，已置为展开
    fn select_with_n_options(y: f32, n: usize) -> Select {
        let mut s = Select::new(20.0, y, 160.0, 32.0);
        s.set_options((0..n)
            .map(|i| SelectOption::new(&format!("opt{}", i), &format!("v{}", i)))
            .collect());
        s.is_expanded = true;
        s
    }

    /// 下方放得下时维持向下展开（存量行为不得改变）
    #[test]
    fn dropdown_keeps_downward_when_room_below() {
        let mut s = select_with_n_options(100.0, 4);
        let entry = s.create_overlay_entry(1, 800.0, 600.0);
        let body_bottom = s.y + s.wrap_content_height();
        let (px, py, _, ph) = s.dropdown_panel_rect();

        assert_eq!((px, py), (20.0, body_bottom), "空间充足时应仍挂在主体下沿");
        assert_eq!(ph, s.dropdown_full_height(), "不触发收缩");
        // bounds 从主体顶起、cover 到面板下缘（点击主体也要被 overlay 拦到）
        assert_eq!(entry.bounds.1, s.y);
        assert_eq!(entry.bounds.1 + entry.bounds.3, py + ph);
    }

    /// 控件贴在窗口底部：整块面板翻到主体上方，且不越出窗口上下缘
    #[test]
    fn dropdown_flips_above_when_no_room_below() {
        let mut s = select_with_n_options(540.0, 5);
        let body_top = s.y;
        let body_bottom = s.y + s.wrap_content_height();
        let full_h = s.dropdown_visible_height();

        // 旧口径（恒挂下沿）在本场景把面板推到窗口外 —— 这才是翻转的前提
        assert!(body_bottom + full_h > 600.0, "本场景下方确实放不下");

        let entry = s.create_overlay_entry(1, 800.0, 600.0);
        let (_, py, _, ph) = s.dropdown_panel_rect();
        assert_eq!(py + ph, body_top, "上翻后面板下缘应贴主体上沿");
        assert!(py >= 0.0, "上翻不得顶出窗口上缘");
        assert_eq!(ph, full_h, "上方空间足够，高度不收缩");
        // 命中/bounds 与绘制同源：面板整块落在 bounds 内
        assert!(entry.bounds.1 <= py && entry.bounds.1 + entry.bounds.3 >= py + ph);
    }

    /// 上下都不够（窗口被压得很矮）：面板收进更宽裕的一侧，余下选项靠内滚
    #[test]
    fn dropdown_shrinks_into_viewport_when_both_sides_tight() {
        let mut s = select_with_n_options(60.0, 8);
        let full_h = s.dropdown_visible_height();
        let item_h = s.dropdown_item_height();
        assert!(full_h > 60.0, "本场景下方确实放不下");

        let entry = s.create_overlay_entry(1, 800.0, 100.0);
        let (_, py, _, ph) = s.dropdown_panel_rect();
        assert!(ph < full_h, "上下都不够时必须收缩面板高度");
        assert!(py >= 0.0 && py + ph <= 100.0, "收缩后面板整体落在视口内");
        assert!(ph >= item_h - 0.01, "至少保住一行，不能缩成一条缝");
        assert!(s.dropdown_scroll_max() > 0.0, "收缩后的余项应可内滚查看");
        assert!(entry.bounds.1 >= 0.0);
    }

    /// 视口未知（0）：退回旧口径，不翻转也不夹取
    #[test]
    fn dropdown_keeps_legacy_anchor_when_viewport_unknown() {
        let mut s = select_with_n_options(540.0, 5);
        let body_bottom = s.y + s.wrap_content_height();
        let entry = s.create_overlay_entry(1, 0.0, 0.0);
        let (_, py, _, ph) = s.dropdown_panel_rect();

        assert_eq!(py, body_bottom, "尺寸未知时锚主体下沿");
        assert_eq!(ph, s.dropdown_visible_height());
        assert_eq!(entry.bounds.1, 540.0);
    }

    /// 翻转后的几何钉住后，命中（内容坐标）必须落在同一块面板上：
    /// 点上翻面板的行应命中对应选项，而不是被当作「点外部收起」。
    #[test]
    fn flipped_panel_option_still_hittable() {
        let mut s = select_with_n_options(540.0, 5);
        s.create_overlay_entry(1, 800.0, 600.0);
        let (px, py, _, _) = s.dropdown_panel_hit_rect();
        let item_h = s.dropdown_item_height();

        s.handle_mouse_move(px + 10.0, py + item_h * 2.5);
        assert_eq!(s.get_hovered_index(), Some(2), "上翻后 hover 仍按面板内行号命中");

        assert!(s.handle_mouse_click(px + 10.0, py + item_h * 3.5));
        assert_eq!(s.selected_index, 3, "上翻后点第四行应选中第 3 项");
        assert!(!s.is_expanded);
        assert!(s.dropdown_placed.is_none(), "收起应清掉定锚，下次展开重算");
    }
}
