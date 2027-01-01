//! 富文本编辑器控件模块
//!
//! 在 TextArea 的「扁平 text + 字符索引光标/选区」引擎之上叠加样式层：
//! - 内联样式（加粗/斜体/下划线/删除线/链接/字色/底色/字号/字体族）以 [`Span`] 区间表达；
//! - 段落样式（左/中/右/两端对齐 · 有序/无序列表 · 标题级别）以 [`ParaMeta`] 按逻辑行表达；
//! - 内联图片以 [`ImageBlock`] 表达，渲染为整行块；内联表格以 [`TableBlock`] 表达，单元格可独立编辑；
//! - 内容/样式变更支持撤销/重做（快照历史栈 + Ctrl+Z / Ctrl+Y）。
//!
//! 工具栏在组件内自绘为**多行分组**布局（仿 wangEditor）：
//! 正文(标题)/字号/字体下拉 · B I U S · 字色/底色 · 无序/有序 · 对齐 · 链接/图片/表格/代码/引用 · 撤销/重做；
//! 图标以矩形/线/文字等绘图原语**手绘矢量图形**，不依赖字体 emoji。
//! 正文/字号/字体下拉真实生效（标题为段落级字号倍率+加粗，字号/字体为 run 级样式）；表格下拉插入可编辑网格；
//! 其中代码/引用为外观占位（可点击但暂不落地功能）。
/// `glyph` 的参数包，避免长参数列表。
struct GlyphArgs<'a> {
    render: &'a mut dyn Render,
    fam: &'a str,
    x: f32,
    y: f32,
    s: &'a str,
    size: f32,
    c: Color,
    bold: bool,
    italic: bool,
}

pub struct CenteredArgs<'a> {
    pub render: &'a mut dyn Render,
    pub fam: &'a str,
    pub cx: f32,
    pub cy: f32,
    pub s: &'a str,
    pub size: f32,
    pub c: Color,
    pub bold: bool,
    pub italic: bool,
}

use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::{Font, FontWeight, FontStyle};
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::basic_shape::line::Line;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_graphics::basic_shape::triangle::Triangle;
use huiyu_gui_graphics::basic_shape::circle::Circle;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::rect::Rect;
use huiyu_gui_graphics::render::Render;
use crate::component::widget::widget_trait::{Widget, DndAuto};
use crate::component::widget::scrollview::ScrollAnimator;
use crate::event::KeyMods;
use std::cell::{Cell, RefCell};
use std::sync::Arc;

/// 内联图片占位字符（OBJECT REPLACEMENT CHARACTER）。图片独占一行时该行内容即此单字符。
pub const IMG_MARK: char = '\u{FFFC}';

/// 内联表格占位字符（独占一行，类比 [`IMG_MARK`]）。该行内容即此单字符。
pub const TABLE_MARK: char = '\u{E000}';

/// 段落对齐方式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ParaAlign {
    #[default]
    Left,
    Center,
    Right,
    /// 两端对齐（当前渲染按左对齐近似呈现，作为段落属性保留）
    Justify,
}

/// 列表类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ListKind {
    #[default]
    None,
    Bullet,
    Ordered,
}

/// 段落标题级别（正文之下按字号倍率放大并加粗）。None 语义由 ParaMeta.heading 是否为 Some 表达。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heading {
    H1,
    H2,
    H3,
    H4,
}

impl Heading {
    /// 相对正文字号的放大倍率
    pub fn scale(&self) -> f32 {
        match self {
            Heading::H1 => 1.6,
            Heading::H2 => 1.4,
            Heading::H3 => 1.25,
            Heading::H4 => 1.1,
        }
    }
}

/// 颜色选择面板类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorPickerKind {
    /// 文字颜色
    Text,
    /// 背景高亮色
    Back,
}

/// 段落级元数据（与 text 内按 '\n' 划分的逻辑行一一对应）
#[derive(Debug, Clone, Copy, Default)]
pub struct ParaMeta {
    pub align: ParaAlign,
    pub list: ListKind,
    /// 标题级别（None 为正文）；影响该段基础字号倍率与加粗
    pub heading: Option<Heading>,
}

/// 内联样式（可比较，用于 run 归并）
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpanStyle {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub link: Option<String>,
    /// 文字颜色（None 表示跟随正文前景色）
    pub color: Option<Color>,
    /// 背景高亮色（None 表示无底色）
    pub bg_color: Option<Color>,
    /// 字号（None 表示跟随段落基础字号）
    pub font_size: Option<f32>,
    /// 字体族（None 表示跟随编辑器默认字体族）
    pub font_family: Option<String>,
}

impl SpanStyle {
    fn is_default(&self) -> bool {
        !self.bold
            && !self.italic
            && !self.underline
            && !self.strike
            && self.link.is_none()
            && self.color.is_none()
            && self.bg_color.is_none()
            && self.font_size.is_none()
            && self.font_family.is_none()
    }
}

/// 一段字符区间上的样式（半开区间 [start, end)，字符索引）
#[derive(Debug, Clone)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub style: SpanStyle,
}

/// 内联图片块
#[derive(Clone)]
pub struct ImageBlock {
    /// 图片占位符（IMG_MARK）在 text 中的字符索引
    pub anchor: usize,
    pub path: String,
    /// 显示宽高（逻辑像素）
    pub w: f32,
    pub h: f32,
    /// 解码后的 RGBA 像素
    pub data: Option<Arc<Vec<u8>>>,
    pub nat_w: u32,
    pub nat_h: u32,
}

/// 合并单元格区域：左上角 (row,col) 起，跨 rowspan 行、colspan 列。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableMerge {
    pub row: usize,
    pub col: usize,
    pub rowspan: usize,
    pub colspan: usize,
}

impl TableMerge {
    fn covers(self, r: usize, c: usize) -> bool {
        r >= self.row && r < self.row + self.rowspan
            && c >= self.col && c < self.col + self.colspan
    }
}

/// 内联表格块：占一个 TABLE_MARK 行，独立于主文本光标流，单元格各自可编辑。
#[derive(Clone)]
pub struct TableBlock {
    /// 表格占位符（TABLE_MARK）在 text 中的字符索引
    pub anchor: usize,
    pub nrows: usize,
    pub ncols: usize,
    /// 单元格文本，长度 = nrows * ncols，行主序
    pub cells: Vec<String>,
    /// 单行像素高
    pub row_h: f32,
    /// 列宽权重（长度 = ncols，渲染时按比例折算总宽），可拖拽调整
    pub col_widths: Vec<f32>,
    /// 合并区域列表（被覆盖格不可单独编辑，焦点回落到左上角锚点）
    pub merges: Vec<TableMerge>,
}

impl TableBlock {
    /// 新建 nrows×ncols 空表
    pub fn new(anchor: usize, nrows: usize, ncols: usize, row_h: f32) -> Self {
        Self {
            anchor, nrows, ncols,
            cells: vec![String::new(); nrows * ncols], row_h,
            col_widths: vec![1.0; ncols],
            merges: Vec::new(),
        }
    }
    fn cell(&self, r: usize, c: usize) -> &str {
        self.cells.get(r * self.ncols + c).map(|s| s.as_str()).unwrap_or("")
    }
    fn cell_mut(&mut self, r: usize, c: usize) -> Option<&mut String> {
        let i = r * self.ncols + c;
        self.cells.get_mut(i)
    }
    /// 合并区域是否合法（越界 / 与既有合并区重叠均拒绝）。
    pub fn can_merge_cells(&self, r: usize, c: usize, rowspan: usize, colspan: usize) -> bool {
        if rowspan == 0 || colspan == 0 || r + rowspan > self.nrows || c + colspan > self.ncols {
            return false;
        }
        let m = TableMerge { row: r, col: c, rowspan, colspan };
        !self.merges.iter().any(|o| o.covers(r, c) || m.covers(o.row, o.col))
    }

    /// 合并 (r,c) 起 rowspan×colspan 区域；越界或与其他合并区重叠时拒绝。
    pub fn merge_cells(&mut self, r: usize, c: usize, rowspan: usize, colspan: usize) -> bool {
        if !self.can_merge_cells(r, c, rowspan, colspan) { return false; }
        // 锚点保留自身文本，被吞并格的非空文本以换行追加（与单元格内换行同口径）。
        let extra: String = (r..r + rowspan).flat_map(|rr| (c..c + colspan).map(move |cc| (rr, cc)))
            .filter(|(rr, cc)| *rr != r || *cc != c)
            .map(|(rr, cc)| self.cell(rr, cc))
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>().join("\n");
        if !extra.is_empty()
            && let Some(anchor) = self.cell_mut(r, c) {
                if !anchor.is_empty() { anchor.push('\n'); }
                anchor.push_str(&extra);
            }
        self.merges.push(TableMerge { row: r, col: c, rowspan, colspan });
        true
    }
    /// 给定格若被合并覆盖，返回其合并锚点；否则返回自身。
    pub fn resolve_cell(&self, r: usize, c: usize) -> (usize, usize) {
        self.merges.iter().find(|m| m.covers(r, c)).map(|m| (m.row, m.col)).unwrap_or((r, c))
    }
    /// 列边界 idx（1..ncols-1）的权重调整；保持正数并归一化到当前总宽不变。
    pub fn set_col_boundary(&mut self, idx: usize, left: f32, right: f32) -> bool {
        if idx == 0 || idx >= self.ncols || self.col_widths.len() != self.ncols { return false; }
        let (l, r) = (left.max(8.0), right.max(8.0));
        self.col_widths[idx - 1] = l;
        self.col_widths[idx] = r;
        true
    }
    /// 按权重折算每列实际像素宽度。
    pub fn col_pixel_widths(&self, full_w: f32) -> Vec<f32> {
        let total: f32 = self.col_widths.iter().copied().fold(0.0, |a, b| a + b.max(0.001));
        if total <= 0.0 { return vec![full_w / self.ncols as f32; self.ncols]; }
        self.col_widths.iter().map(|w| full_w * w.max(0.001) / total).collect()
    }
}

/// 撤销/重做历史快照（捕获一次内容变更前的可编辑状态）
#[derive(Clone)]
struct EditorSnapshot {
    text: String,
    spans: Vec<Span>,
    paras: Vec<ParaMeta>,
    images: Vec<ImageBlock>,
    tables: Vec<TableBlock>,
    cursor: usize,
    selection_start: Option<usize>,
    selection_end: Option<usize>,
}

/// 软换行后的一个样式 run（含其在 text 中的起始字符索引与相对行内的 x）
struct Seg {
    text: String,
    style: SpanStyle,
    start_char: usize,
    x: f32,
    width: f32,
    /// 该 run 生效字号（含段落标题倍率），供绘制与测量复用
    size: f32,
    /// 该 run 生效字体族
    family: String,
}

/// 软换行/块布局后的一行
enum LineKind {
    Text { segs: Vec<Seg>, prefix: String, prefix_w: f32 },
    Image(usize),
    Table(usize),
}

struct WrappedLine {
    para_idx: usize,
    height: f32,
    x_offset: f32,
    kind: LineKind,
}

/// 富文本编辑器结构体
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct RichEditor {
    #[bind(skip)]
    pub id: i64,
    /// 供 DSL / WidgetFactory 按名命中（name: 或 id: 设置）
    #[bind(skip)]
    pub pub_name: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub opacity: u8,
    pub visible: bool,
    pub padding_left: f32,
    pub padding_right: f32,
    pub padding_top: f32,
    pub padding_bottom: f32,
    #[bind(skip)]
    pub text: String,
    #[bind(skip)]
    pub cursor: usize,
    #[bind(skip)]
    pub selection_start: Option<usize>,
    #[bind(skip)]
    pub selection_end: Option<usize>,
    #[bind(skip)]
    pub is_dragging: bool,
    #[bind(skip)]
    pub drag_start_cursor: usize,
    #[bind(skip)]
    pub is_scrollbar_dragging: bool,
    #[bind(skip)]
    pub scrollbar_drag_offset: f32,
    pub font_size: f32,
    pub font_family: String,
    pub line_height: f32,
    #[bind(skip)]
    pub is_focused: bool,
    #[bind(skip)]
    pub is_hovered: bool,
    #[bind("readonly")]
    pub is_readonly: bool,
    pub background_color: Option<ColorStyle>,
    #[bind("color")]
    pub foreground_color: Color,
    pub cursor_color: Color,
    pub selection_color: Color,
    pub placeholder: String,
    pub placeholder_color: Color,
    pub border_width: Option<f32>,
    pub border_color: Option<String>,
    pub border_radius: f32,
    #[bind(skip)]
    pub scroll_y: f32,
    /// 最近一次渲染算出的最大纵向滚动范围（content_h - visible_h，已 clamp ≥0）。
    /// 事件/帧路径无 render 上下文，滚轮喂入与动画推进均以此作上界（同 TextArea）。
    #[bind(skip)]
    pub max_scroll_cache: Cell<f32>,
    /// 滚动动画状态机（渐进曲线 + 惯性）。由帧驱动 `advance_scroll_anim` 逐帧推进，
    /// `Cell` 承载以兼容 `&self` 探测。
    #[bind(skip)]
    y_anim: Cell<ScrollAnimator>,
    /// 是否启用滚动渐进曲线（DSL `scroll-easing="off"` 可关）
    #[bind(skip)]
    pub smooth_enabled: bool,
    /// 是否启用滚动惯性（DSL `scroll-inertia="off"` 可关）
    #[bind(skip)]
    pub inertia_enabled: bool,
    pub rows: u32,
    #[bind(skip)]
    pub text_on_focus: String,
    // ===== 富文本层 =====
    pub spans: Vec<Span>,
    pub paras: Vec<ParaMeta>,
    pub images: Vec<ImageBlock>,
    /// 待输入样式（无选区时切换样式 → 后续键入继承）
    pub typing_style: SpanStyle,
    /// 链接输入态
    #[bind(skip)]
    pub link_mode: bool,
    #[bind(skip)]
    pub link_draft: String,
    /// IME 预编辑文本
    #[bind(skip)]
    pub ime_preedit: Option<String>,
    /// 工具栏带高度
    #[bind(skip)]
    pub toolbar_height: f32,
    /// hover 的工具栏按钮索引
    #[bind(skip)]
    pub toolbar_hot: Option<usize>,
    /// 打开的颜色选择面板（None 表示关闭）
    pub color_picker: Option<ColorPickerKind>,
    /// 打开的工具栏下拉菜单所属按钮索引（字号/字体/正文/表格；None 表示关闭）
    #[bind(skip)]
    pub open_menu: Option<usize>,
    /// 内联表格块（各占一个 TABLE_MARK 行）
    pub tables: Vec<TableBlock>,
    /// 当前聚焦的表格单元格 (anchor, row, col)；Some 时键盘输入路由到该单元格
    pub table_focus: Option<(usize, usize, usize)>,
    /// 表格下拉网格悬停位置 (rows, cols)，仅 open_menu==Some(TB_TABLE) 时有意义
    pub table_grid_hot: Option<(usize, usize)>,
    /// 正在拖拽的列边界 (anchor, boundary index)，供 registry 拖拽链续传
    pub table_col_drag: Option<(usize, usize)>,
    /// 撤销历史栈（每次内容/样式变更前压入变更前快照）
    undo_stack: Vec<EditorSnapshot>,
    /// 重做历史栈
    redo_stack: Vec<EditorSnapshot>,
    cursor_visible: Cell<bool>,
    cursor_blink_counter: Cell<u32>,
    #[bind(skip)]
    cursor_blink_interval: u32,
    /// render 时捕获的逐字符边界屏幕坐标 `(x_abs, y_top_abs, line_h)`（索引 = char 边界 0..=len）。
    /// 供 DnD 总线在无 `render` 时反算光标与选区包围盒（RichEditor 样式/列表/图片/表格布局无法用统一行高反算，
    /// 故直接捕获 `build_layout` 的结果，避免拖拽链重复依赖 `render`）。
    #[bind(skip)]
    dnd_positions: RefCell<Vec<(f32, f32, f32)>>,
}

impl std::fmt::Debug for RichEditor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RichEditor").field("text", &self.text).finish()
    }
}

/// 工具栏按钮索引常量（多行分组布局，见 `TB_SPECS`）
pub const TB_H1: usize = 0;
pub const TB_FONTSIZE: usize = 1;
pub const TB_FONTFAM: usize = 2;
pub const TB_BOLD: usize = 3;
pub const TB_ITALIC: usize = 4;
pub const TB_UNDERLINE: usize = 5;
pub const TB_STRIKE: usize = 6;
pub const TB_COLOR: usize = 7;
pub const TB_HILITE: usize = 8;
pub const TB_LIST_BULLET: usize = 9;
pub const TB_LIST_ORDERED: usize = 10;
pub const TB_ALIGN_LEFT: usize = 12;
pub const TB_ALIGN_CENTER: usize = 13;
pub const TB_ALIGN_RIGHT: usize = 14;
pub const TB_ALIGN_JUSTIFY: usize = 15;
pub const TB_LINK: usize = 16;
pub const TB_IMAGE: usize = 17;
pub const TB_TABLE: usize = 18;
pub const TB_CODE: usize = 19;
pub const TB_QUOTE: usize = 20;
pub const TB_UNDO: usize = 21;
pub const TB_REDO: usize = 22;

/// 工具栏行数（用于把 toolbar_height 均分成行带）
const TB_ROWS: usize = 2;

/// 工具栏布局项：所属行、按钮索引、宽度、是否在前方绘制组间隔。
struct TbSpec {
    row: usize,
    idx: usize,
    w: f32,
    sep: bool,
}

/// 多行分组工具栏布局表（按行主序）。
const TB_SPECS: &[TbSpec] = &[
    // —— 第 1 行 ——
    TbSpec { row: 0, idx: TB_H1, w: 60.0, sep: false },
    TbSpec { row: 0, idx: TB_FONTSIZE, w: 54.0, sep: false },
    TbSpec { row: 0, idx: TB_FONTFAM, w: 54.0, sep: false },
    TbSpec { row: 0, idx: TB_BOLD, w: 26.0, sep: true },
    TbSpec { row: 0, idx: TB_ITALIC, w: 26.0, sep: false },
    TbSpec { row: 0, idx: TB_UNDERLINE, w: 26.0, sep: false },
    TbSpec { row: 0, idx: TB_STRIKE, w: 26.0, sep: false },
    TbSpec { row: 0, idx: TB_COLOR, w: 30.0, sep: true },
    TbSpec { row: 0, idx: TB_HILITE, w: 30.0, sep: false },
    TbSpec { row: 0, idx: TB_LIST_BULLET, w: 26.0, sep: true },
    TbSpec { row: 0, idx: TB_LIST_ORDERED, w: 26.0, sep: false },
    // —— 第 2 行 ——
    TbSpec { row: 1, idx: TB_ALIGN_LEFT, w: 26.0, sep: false },
    TbSpec { row: 1, idx: TB_ALIGN_CENTER, w: 26.0, sep: false },
    TbSpec { row: 1, idx: TB_ALIGN_RIGHT, w: 26.0, sep: false },
    TbSpec { row: 1, idx: TB_ALIGN_JUSTIFY, w: 26.0, sep: false },
    TbSpec { row: 1, idx: TB_LINK, w: 26.0, sep: true },
    TbSpec { row: 1, idx: TB_IMAGE, w: 26.0, sep: false },
    TbSpec { row: 1, idx: TB_TABLE, w: 44.0, sep: false },
    TbSpec { row: 1, idx: TB_CODE, w: 30.0, sep: false },
    TbSpec { row: 1, idx: TB_QUOTE, w: 30.0, sep: false },
    TbSpec { row: 1, idx: TB_UNDO, w: 26.0, sep: true },
    TbSpec { row: 1, idx: TB_REDO, w: 26.0, sep: false },
];

/// 颜色面板调色板（r,g,b）
const PALETTE_RGB: &[(u8, u8, u8)] = &[
    (31, 35, 41), (144, 147, 153), (192, 196, 204), (220, 223, 230), (64, 158, 255),
    (56, 122, 231), (102, 45, 145), (231, 76, 60), (243, 156, 18), (26, 188, 156),
    (39, 174, 96), (245, 108, 108), (250, 173, 20), (255, 212, 59), (255, 159, 64),
    (34, 203, 149), (41, 128, 185), (142, 68, 173), (236, 240, 241), (255, 255, 255),
];
const PALETTE_COLS: usize = 5;
/// 调色板单元边长与内边距
const SWATCH: f32 = 18.0;
const SWATCH_PAD: f32 = 3.0;

/// 字号下拉选项
const FONT_SIZES: &[f32] = &[12., 14., 16., 18., 24., 32.];
/// 字体族下拉选项
const FONT_FAMILIES: &[&str] = &["微软雅黑", "宋体", "黑体", "楷体", "Arial", "Times New Roman", "Courier New"];
/// 正文（标题）下拉选项：索引 0=正文，1..4=标题1..4
const HEADING_LABELS: &[&str] = &["正文", "标题1", "标题2", "标题3", "标题4"];
/// 表格下拉网格上限 (rows, cols)
const TABLE_MAX: (usize, usize) = (8, 8);
/// 下拉列表项行高
const MENU_ITEM_H: f32 = 26.0;
/// 表格网格单元格边长
const MENU_GRID_CELL: f32 = 18.0;


impl Default for RichEditor {
    fn default() -> Self {
        let theme = crate::theme::get_theme();
        Self {
            id: 0,
            pub_name: String::new(),
            x: 0.0, y: 0.0,
            width: 360.0, height: 240.0,
            opacity: 255,
            visible: true,
            padding_left: 8.0,
            padding_right: 8.0,
            padding_top: 6.0,
            padding_bottom: 8.0,
            text: String::new(),
            cursor: 0,
            selection_start: None,
            selection_end: None,
            is_dragging: false,
            drag_start_cursor: 0,
            is_scrollbar_dragging: false,
            scrollbar_drag_offset: 0.0,
            font_size: 14.0,
            font_family: theme.font_family.clone(),
            line_height: 1.5,
            is_focused: false,
            is_hovered: false,
            is_readonly: false,
            background_color: Some(ColorStyle::Color(theme.input_bg_normal)),
            foreground_color: theme.input_fg_color,
            cursor_color: theme.input_cursor_color,
            selection_color: theme.input_selection_color,
            placeholder: "开始输入，选中文字后点上方按钮设置样式…".to_string(),
            placeholder_color: theme.input_placeholder_color,
            border_width: Some(1.0),
            border_color: None,
            border_radius: 4.0,
            scroll_y: 0.0,
            max_scroll_cache: Cell::new(0.0),
            y_anim: Cell::new(ScrollAnimator::new()),
            smooth_enabled: true,
            inertia_enabled: true,
            rows: 0,
            text_on_focus: String::new(),
            spans: Vec::new(),
            paras: Vec::new(),
            images: Vec::new(),
            typing_style: SpanStyle::default(),
            link_mode: false,
            link_draft: String::new(),
            ime_preedit: None,
            toolbar_height: 68.0,
            toolbar_hot: None,
            color_picker: None,
            open_menu: None,
            tables: Vec::new(),
            table_focus: None,
            table_grid_hot: None,
            table_col_drag: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            cursor_visible: Cell::new(true),
            cursor_blink_counter: Cell::new(0),
            cursor_blink_interval: 10,
            dnd_positions: RefCell::new(Vec::new()),
        }
    }
}

impl RichEditor {
    pub fn new() -> Self { Self::default() }

    // =================== 基础文本编辑 ===================

    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        self.cursor = text.chars().count();
        self.selection_start = None;
        self.selection_end = None;
        self.spans.clear();
        self.rebuild_paras();
        self.scroll_y = 0.0;
        // 重设文本为瞬时复位：取消滚动动画避免旧 target 继续追及
        self.y_anim.get_mut().cancel();
    }

    pub fn plain_text(&self) -> String {
        // 导出纯文本：图片/表格占位符以空串处理（不参与），其余原样
        self.text.chars().filter(|&c| c != IMG_MARK && c != TABLE_MARK).collect()
    }

    fn char_index_to_byte(&self, char_idx: usize) -> usize {
        self.text.char_indices().nth(char_idx).map(|(i, _)| i).unwrap_or(self.text.len())
    }

    fn delete_selection(&mut self) {
        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end) {
            let (min, max) = if start <= end { (start, end) } else { (end, start) };
            self.remove_range(min, max);
        }
        self.selection_start = None;
        self.selection_end = None;
    }

    /// 删除 [a,b) 字符区间，同步维护 spans/images/paras
    fn remove_range(&mut self, a: usize, b: usize) {
        if a >= b { return; }
        let d = b - a;
        let a_byte = self.char_index_to_byte(a);
        let b_byte = self.char_index_to_byte(b);
        self.text.drain(a_byte..b_byte);
        // spans：裁掉删除区间内部分，右移其后
        let mut new_spans: Vec<Span> = Vec::new();
        for sp in self.spans.drain(..) {
            let s = map_idx(sp.start, a, b, d);
            let e = map_idx(sp.end, a, b, d);
            if e > s { new_spans.push(Span { start: s, end: e, style: sp.style }); }
        }
        self.spans = new_spans;
        // images：位于删除区间之后者左移；被删除的图片移除
        let mut kept: Vec<ImageBlock> = Vec::new();
        for mut img in self.images.drain(..) {
            if img.anchor >= b {
                img.anchor -= d;
                kept.push(img);
            } else if img.anchor >= a {
                // 该图片被删除
            } else {
                kept.push(img);
            }
        }
        self.images = kept;
        // tables：同 images，删除区间之后左移；命中删除区间的表移除
        let mut kept_tb: Vec<TableBlock> = Vec::new();
        for mut tb in self.tables.drain(..) {
            if tb.anchor >= b {
                tb.anchor -= d;
                kept_tb.push(tb);
            } else if tb.anchor >= a {
                // 该表格被删除
            } else {
                kept_tb.push(tb);
            }
        }
        self.tables = kept_tb;
        self.cursor = a;
        self.rebuild_paras();
    }

    /// 在光标处插入若干字符，返回插入区间 [start,end)。新字符继承 typing_style。
    fn insert_at_cursor(&mut self, s: &str) -> (usize, usize) {
        if self.selection_start.is_some() && self.selection_end.is_some() {
            self.delete_selection();
        }
        let start = self.cursor;
        let byte_idx = self.char_index_to_byte(start);
        self.text.insert_str(byte_idx, s);
        let n = s.chars().count();
        self.cursor = start + n;
        // 右移 start >= insertion point 的 spans / images
        for sp in &mut self.spans {
            if sp.start >= start { sp.start += n; }
            if sp.end >= start { sp.end += n; }
        }
        for img in &mut self.images {
            if img.anchor >= start { img.anchor += n; }
        }
        for tb in &mut self.tables {
            if tb.anchor >= start { tb.anchor += n; }
        }
        self.rebuild_paras();
        (start, self.cursor)
    }

    pub fn insert_char(&mut self, c: char) {
        if self.is_readonly { return; }
        self.push_history();
        let (s, e) = self.insert_at_cursor(&c.to_string());
        if !self.typing_style.is_default() {
            let ts = self.typing_style.clone();
            self.apply_style(s, e, move |st| merge_style(st, &ts));
        }
    }

    pub fn insert_newline(&mut self) {
        if self.is_readonly { return; }
        self.push_history();
        // 列表段回车继承段落类型
        let cur_para = self.para_at(self.cursor_line().0);
        let list = cur_para.list;
        let align = cur_para.align;
        let heading = cur_para.heading;
        self.insert_at_cursor("\n");
        let li = self.cursor_line().0;
        self.ensure_para(li);
        self.paras[li] = ParaMeta { align, list, heading };
    }

    pub fn backspace(&mut self) {
        if self.is_readonly { return; }
        if self.selection_start.is_some() && self.selection_end.is_some() {
            self.push_history();
            self.delete_selection();
            return;
        }
        if self.cursor == 0 { return; }
        self.push_history();
        self.remove_range(self.cursor - 1, self.cursor);
    }

    pub fn delete(&mut self) {
        if self.is_readonly { return; }
        if self.selection_start.is_some() && self.selection_end.is_some() {
            self.push_history();
            self.delete_selection();
            return;
        }
        let len = self.text.chars().count();
        if self.cursor >= len { return; }
        self.push_history();
        self.remove_range(self.cursor, self.cursor + 1);
    }

    pub fn insert_str(&mut self, s: &str) {
        if self.is_readonly { return; }
        self.push_history();
        let (a, b) = self.insert_at_cursor(s);
        if !self.typing_style.is_default() {
            let ts = self.typing_style.clone();
            self.apply_style(a, b, move |st| merge_style(st, &ts));
        }
    }

    pub fn paste(&mut self, s: &str) {
        let s = s.replace("\r\n", "\n").replace('\r', "\n");
        self.insert_str(&s);
    }

    // =================== 段落 (paras) ===================

    /// 逻辑行索引 + 行内列（字符偏移）
    fn cursor_line(&self) -> (usize, usize) {
        let chars: Vec<char> = self.text.chars().take(self.cursor).collect();
        let line = chars.iter().filter(|&&c| c == '\n').count();
        let col = match chars.iter().rposition(|&c| c == '\n') {
            Some(idx) => chars.len() - idx - 1,
            None => chars.len(),
        };
        (line, col)
    }

    fn logical_line_count(&self) -> usize {
        self.text.matches('\n').count() + 1
    }

    fn rebuild_paras(&mut self) {
        let n = self.logical_line_count();
        self.paras.resize(n, ParaMeta::default());
        self.paras.truncate(n);
    }

    fn ensure_para(&mut self, idx: usize) {
        let n = self.logical_line_count();
        if self.paras.len() < n { self.paras.resize(n, ParaMeta::default()); }
        if idx >= self.paras.len() { self.paras.resize(idx + 1, ParaMeta::default()); }
    }

    fn para_at(&self, idx: usize) -> ParaMeta {
        self.paras.get(idx).copied().unwrap_or_default()
    }

    // =================== 内联样式 (spans) ===================

    fn style_at(&self, char_idx: usize) -> SpanStyle {
        for sp in &self.spans {
            if char_idx >= sp.start && char_idx < sp.end {
                return sp.style.clone();
            }
        }
        SpanStyle::default()
    }

    /// 在字符边界 idx 处拆分跨越它的 span，使其起讫对齐到 idx
    fn split_at(&mut self, idx: usize) {
        let mut i = 0;
        while i < self.spans.len() {
            let (s, e) = (self.spans[i].start, self.spans[i].end);
            if s < idx && idx < e {
                let style = self.spans[i].style.clone();
                self.spans[i].end = idx;
                self.spans.insert(i + 1, Span { start: idx, end: e, style });
                return;
            } else if s >= idx {
                break;
            }
            i += 1;
        }
    }

    /// 返回覆盖 [a,b) 的连续 (start,end,style) 序列（gap 填默认样式）。调用前需先 split_at。
    fn intervals_in(&self, a: usize, b: usize) -> Vec<(usize, usize, SpanStyle)> {
        let mut out = Vec::new();
        let mut pos = a;
        for sp in &self.spans {
            if sp.end <= a { continue; }
            if sp.start >= b { break; }
            if sp.start > pos {
                out.push((pos, sp.start, SpanStyle::default()));
            }
            let s = sp.start.max(a);
            let e = sp.end.min(b);
            if e > s { out.push((s, e, sp.style.clone())); }
            pos = e.max(pos);
        }
        if pos < b { out.push((pos, b, SpanStyle::default())); }
        out
    }

    /// 对 [a,b) 逐点应用 transform 生成新样式，并重排 spans（相邻同样式合并，默认样式丢弃）
    fn apply_style(&mut self, a: usize, b: usize, transform: impl Fn(&SpanStyle) -> SpanStyle) {
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        if lo >= hi { return; }
        self.split_at(lo);
        self.split_at(hi);
        let cov = self.intervals_in(lo, hi);
        // 生成新样式段
        let mut pieces: Vec<(usize, usize, SpanStyle)> = Vec::new();
        for (s, e, st) in cov {
            let ns = transform(&st);
            if let Some(last) = pieces.last_mut()
                && last.1 == s && last.2 == ns { last.1 = e; continue; }
            pieces.push((s, e, ns));
        }
        // 移除 [lo,hi) 内的旧 span
        self.spans.retain(|sp| !(sp.start >= lo && sp.start < hi));
        // 插入非默认的新段
        for (s, e, st) in pieces {
            if !st.is_default() && e > s {
                self.spans.push(Span { start: s, end: e, style: st });
            }
        }
        self.spans.sort_by_key(|sp| sp.start);
    }

    /// 切换某样式标志（作用于选区；无选区则切换 typing_style）
    fn toggle_flag(&mut self, getter: fn(&SpanStyle) -> bool, setter: fn(&mut SpanStyle, bool), field: fn(&mut SpanStyle) -> &mut bool) {
        if let (Some(s), Some(e)) = (self.selection_start, self.selection_end) {
            if s == e { return; }
            let (lo, hi) = if s <= e { (s, e) } else { (e, s) };
            // 判断区间内是否已全部开启
            let mut all_on = true;
            let mut any = false;
            for i in lo..hi {
                if self.text.chars().nth(i) == Some('\n') { continue; }
                any = true;
                if !getter(&self.style_at(i)) { all_on = false; break; }
            }
            let target = !(any && all_on);
            self.push_history();
            self.apply_style(lo, hi, |st| {
                let mut n = st.clone();
                *field(&mut n) = target;
                n
            });
        } else {
            let cur = getter(&self.typing_style);
            setter(&mut self.typing_style, !cur);
        }
    }

    pub fn toggle_bold(&mut self) {
        self.toggle_flag(|s| s.bold, |s, v| s.bold = v, |s| &mut s.bold);
    }
    pub fn toggle_italic(&mut self) {
        self.toggle_flag(|s| s.italic, |s, v| s.italic = v, |s| &mut s.italic);
    }
    pub fn toggle_underline(&mut self) {
        self.toggle_flag(|s| s.underline, |s, v| s.underline = v, |s| &mut s.underline);
    }
    pub fn toggle_strike(&mut self) {
        self.toggle_flag(|s| s.strike, |s, v| s.strike = v, |s| &mut s.strike);
    }

    pub fn set_align(&mut self, align: ParaAlign) {
        let li = self.cursor_line().0;
        self.ensure_para(li);
        if self.paras[li].align != align {
            self.push_history();
            self.paras[li].align = align;
        }
    }

    pub fn toggle_list(&mut self, kind: ListKind) {
        let li = self.cursor_line().0;
        self.ensure_para(li);
        let new = if self.paras[li].list == kind { ListKind::None } else { kind };
        if self.paras[li].list != new {
            self.push_history();
            self.paras[li].list = new;
        }
    }

    /// 当前选区/光标对应的样式状态（工具栏高亮用）
    pub fn style_state(&self) -> (bool, bool, bool, bool) {
        if let (Some(s), Some(e)) = (self.selection_start, self.selection_end)
            && s != e {
                let (lo, hi) = if s <= e { (s, e) } else { (e, s) };
                let (mut b, mut i, mut u, mut k) = (true, true, true, true);
                let mut any = false;
                for x in lo..hi {
                    if self.text.chars().nth(x) == Some('\n') { continue; }
                    any = true;
                    let st = self.style_at(x);
                    b &= st.bold; i &= st.italic; u &= st.underline; k &= st.strike;
                }
                if any { return (b, i, u, k); }
            }
        let st = &self.typing_style;
        (st.bold, st.italic, st.underline, st.strike)
    }

    pub fn current_align(&self) -> ParaAlign { self.para_at(self.cursor_line().0).align }
    pub fn current_list(&self) -> ListKind { self.para_at(self.cursor_line().0).list }

    // =================== 链接 ===================

    pub fn enter_link_mode(&mut self) {
        self.link_mode = true;
        self.link_draft = self.get_selected_text().unwrap_or_default();
    }

    pub fn cancel_link(&mut self) {
        self.link_mode = false;
        self.link_draft.clear();
    }

    pub fn commit_link(&mut self) {
        let url = self.link_draft.trim().to_string();
        self.link_mode = false;
        self.link_draft.clear();
        if url.is_empty() { return; }
        self.push_history();
        // 有选区：给选区加链接；无选区：插入 url 文本并加链接
        if let (Some(s), Some(e)) = (self.selection_start, self.selection_end)
            && s != e {
                let (lo, hi) = if s <= e { (s, e) } else { (e, s) };
                self.apply_style(lo, hi, |st| { let mut n = st.clone(); n.link = Some(url.clone()); n });
                return;
            }
        let (a, b) = self.insert_at_cursor(&url);
        self.apply_style(a, b, |st| { let mut n = st.clone(); n.link = Some(url.clone()); n });
    }

    // =================== 图片 ===================

    pub fn insert_image(&mut self, path: &str) {
        if self.is_readonly { return; }
        self.push_history();
        // 解码图片（照抄 image.rs 的 exe_dir 回退）
        let decoded = load_image_rgba(path);
        let (nat_w, nat_h) = decoded.as_ref().map(|(_, w, h)| (*w, *h)).unwrap_or((0, 0));
        // 等比缩放到可用宽度
        let avail = (self.width - self.padding_left - self.padding_right - 2.0 * self.border_width.unwrap_or(1.0)).max(40.0);
        let (dw, dh) = if nat_w > 0 && nat_h > 0 {
            let scale = (avail / nat_w as f32).min(1.0);
            ((nat_w as f32 * scale), (nat_h as f32 * scale))
        } else {
            (avail.min(200.0), 120.0)
        };
        // 保证图片独占一行：必要时在光标处补换行
        let (line, col) = self.cursor_line();
        let _ = line;
        let mut prefix = String::new();
        if self.cursor > 0 && col != 0 { prefix.push('\n'); }
        let mut suffix = String::new();
        let rest_is_line_end = {
            let chars: Vec<char> = self.text.chars().collect();
            self.cursor >= chars.len() || chars[self.cursor] == '\n'
        };
        if !rest_is_line_end { suffix.push('\n'); }
        let insert = format!("{}{}{}", prefix, IMG_MARK, suffix);
        let mark_pos = self.cursor + prefix.chars().count();
        self.insert_at_cursor(&insert);
        self.images.push(ImageBlock {
            anchor: mark_pos,
            path: path.to_string(),
            w: dw,
            h: dh,
            data: decoded.map(|(d, _, _)| d),
            nat_w,
            nat_h,
        });
        self.images.sort_by_key(|i| i.anchor);
    }

    fn image_at(&self, anchor: usize) -> Option<&ImageBlock> {
        self.images.iter().find(|i| i.anchor == anchor)
    }

    fn table_at(&self, anchor: usize) -> Option<&TableBlock> {
        self.tables.iter().find(|t| t.anchor == anchor)
    }

    fn table_at_mut(&mut self, anchor: usize) -> Option<&mut TableBlock> {
        self.tables.iter_mut().find(|t| t.anchor == anchor)
    }

    /// 段落基础字号（正文字号 × 标题倍率）
    fn base_size_for(&self, para: ParaMeta) -> f32 {
        match para.heading {
            Some(h) => self.font_size * h.scale(),
            None => self.font_size,
        }
    }

    // =================== 撤销 / 重做 ===================

    fn snapshot(&self) -> EditorSnapshot {
        EditorSnapshot {
            text: self.text.clone(),
            spans: self.spans.clone(),
            paras: self.paras.clone(),
            images: self.images.clone(),
            tables: self.tables.clone(),
            cursor: self.cursor,
            selection_start: self.selection_start,
            selection_end: self.selection_end,
        }
    }

    fn restore(&mut self, s: EditorSnapshot) {
        self.text = s.text;
        self.spans = s.spans;
        self.paras = s.paras;
        self.images = s.images;
        self.tables = s.tables;
        self.open_menu = None;
        self.table_focus = None;
        self.cursor = s.cursor.min(self.text.chars().count());
        self.selection_start = s.selection_start;
        self.selection_end = s.selection_end;
    }

    /// 在内容/样式变更前调用：压入变更前快照，清空重做栈。
    fn push_history(&mut self) {
        self.undo_stack.push(self.snapshot());
        self.redo_stack.clear();
        if self.undo_stack.len() > 256 {
            self.undo_stack.remove(0);
        }
    }

    pub fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            let cur = self.snapshot();
            self.redo_stack.push(cur);
            self.restore(prev);
        }
    }

    pub fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            let cur = self.snapshot();
            self.undo_stack.push(cur);
            self.restore(next);
        }
    }

    pub fn can_undo(&self) -> bool { !self.undo_stack.is_empty() }
    pub fn can_redo(&self) -> bool { !self.redo_stack.is_empty() }

    // =================== 颜色选择面板 ===================

    pub fn picker_open(&self) -> bool { self.color_picker.is_some() }

    pub fn close_color_picker(&mut self) { self.color_picker = None; }

    pub fn toggle_color_picker(&mut self, kind: ColorPickerKind) {
        if self.color_picker == Some(kind) {
            self.color_picker = None;
        } else {
            self.link_mode = false;
            self.open_menu = None;
            self.table_grid_hot = None;
            self.color_picker = Some(kind);
        }
    }

    /// 颜色面板整体矩形 (x, y, w, h)：锚定在对应按钮正下方、工具栏底边之下。
    fn picker_rect(&self) -> (f32, f32, f32, f32) {
        let idx = match self.color_picker {
            Some(ColorPickerKind::Back) => TB_HILITE,
            _ => TB_COLOR,
        };
        let (bx, _, _, _) = self.toolbar_btn_rect(idx);
        let cols = PALETTE_COLS as f32;
        let cells = (PALETTE_RGB.len() + 1) as f32; // 含首格"清除"
        let rows = (cells / cols).ceil();
        let w = cols * SWATCH + (cols + 1.0) * SWATCH_PAD;
        let h = rows * SWATCH + (rows + 1.0) * SWATCH_PAD;
        let max_px = (self.x + self.width - w - 4.0).max(self.x + 4.0);
        let px = bx.min(max_px);
        let raw_py = self.y + self.toolbar_height + 2.0;
        let max_py = (self.y + self.height - h - 2.0).max(raw_py);
        let py = raw_py.min(max_py);
        (px, py, w, h)
    }

    /// 命中颜色格：`Some(Some(c))` 选中颜色；`Some(None)` 选择"清除"；`None` 未命中格。
    pub fn picker_swatch_at(&self, x: f32, y: f32) -> Option<Option<Color>> {
        self.color_picker?;
        let (px, py, _w, _h) = self.picker_rect();
        let cw = SWATCH + SWATCH_PAD;
        let c = ((x - px - SWATCH_PAD) / cw).floor();
        let r = ((y - py - SWATCH_PAD) / cw).floor();
        if c < 0.0 || c >= PALETTE_COLS as f32 || r < 0.0 { return None; }
        let (c, r) = (c as usize, r as usize);
        let i = r * PALETTE_COLS + c;
        // 精确落在色块内（排除格间距）
        let sx = px + SWATCH_PAD + c as f32 * cw;
        let sy = py + SWATCH_PAD + r as f32 * cw;
        if !(x >= sx && x <= sx + SWATCH && y >= sy && y <= sy + SWATCH) { return None; }
        if i == 0 { return Some(None); } // 清除格
        let pi = i - 1;
        if pi < PALETTE_RGB.len() {
            let (rr, gg, bb) = PALETTE_RGB[pi];
            return Some(Some(Color::rgb(rr, gg, bb)));
        }
        None
    }

    pub fn picker_contains(&self, x: f32, y: f32) -> bool {
        if self.color_picker.is_none() { return false; }
        let (px, py, w, h) = self.picker_rect();
        x >= px && x <= px + w && y >= py && y <= py + h
    }

    /// 应用选中颜色（`None` = 清除）到选区或待输入样式，并关闭面板。
    pub fn apply_picker_color(&mut self, c: Option<Color>) {
        let Some(kind) = self.color_picker else { return };
        if let (Some(s), Some(e)) = (self.selection_start, self.selection_end) {
            if s != e {
                let (lo, hi) = if s <= e { (s, e) } else { (e, s) };
                self.push_history();
                self.apply_style(lo, hi, |st| {
                    let mut n = st.clone();
                    match kind {
                        ColorPickerKind::Text => n.color = c,
                        ColorPickerKind::Back => n.bg_color = c,
                    }
                    n
                });
            }
        } else {
            match kind {
                ColorPickerKind::Text => self.typing_style.color = c,
                ColorPickerKind::Back => self.typing_style.bg_color = c,
            }
        }
        self.color_picker = None;
    }

    /// 指示当前生效的字色/底色（选区首字符优先，否则待输入样式）。
    fn eff_indicator_style(&self) -> SpanStyle {
        if let (Some(s), Some(e)) = (self.selection_start, self.selection_end)
            && s != e { return self.style_at(s.min(e)); }
        self.typing_style.clone()
    }
    pub fn current_color(&self) -> Option<Color> { self.eff_indicator_style().color }
    pub fn current_hilite(&self) -> Option<Color> { self.eff_indicator_style().bg_color }

    // =================== 工具栏下拉菜单 ===================

    pub fn menu_open(&self) -> bool { self.open_menu.is_some() }
    pub fn close_menu(&mut self) { self.open_menu = None; self.table_grid_hot = None; }

    /// 切换某按钮的下拉菜单；与颜色面板互斥，打开时收起链接输入态。
    pub fn toggle_menu(&mut self, idx: usize) {
        self.link_mode = false;
        match self.open_menu {
            Some(i) if i == idx => self.close_menu(),
            _ => {
                self.color_picker = None;
                self.table_grid_hot = None;
                self.open_menu = Some(idx);
            }
        }
    }

    /// 下拉面板矩形 (x, y, w, h)：锚定按钮下方并钳在组件内。
    fn menu_rect(&self) -> (f32, f32, f32, f32) {
        let idx = match self.open_menu { Some(i) => i, None => return (0.0, 0.0, 0.0, 0.0) };
        let (bx, _, _, _) = self.toolbar_btn_rect(idx);
        let (w, h) = match idx {
            TB_FONTSIZE => (110.0, FONT_SIZES.len() as f32 * MENU_ITEM_H + 8.0),
            TB_FONTFAM => (150.0, FONT_FAMILIES.len() as f32 * MENU_ITEM_H + 8.0),
            TB_H1 => (120.0, HEADING_LABELS.len() as f32 * MENU_ITEM_H + 8.0),
            TB_TABLE => (
                TABLE_MAX.1 as f32 * MENU_GRID_CELL + 16.0,
                TABLE_MAX.0 as f32 * MENU_GRID_CELL + 16.0,
            ),
            _ => (100.0, 40.0),
        };
        let max_px = (self.x + self.width - w - 4.0).max(self.x + 4.0);
        let px = bx.min(max_px);
        let raw_py = self.y + self.toolbar_height + 2.0;
        let max_py = (self.y + self.height - h - 2.0).max(raw_py);
        let py = raw_py.min(max_py);
        (px, py, w, h)
    }

    /// 命中下拉项：List 返回项索引；TableGrid 返回 `rows*100+cols`（1 基）。
    pub fn menu_item_at(&self, x: f32, y: f32) -> Option<isize> {
        let idx = self.open_menu?;
        let (px, py, w, h) = self.menu_rect();
        if x < px || x > px + w || y < py || y > py + h { return None; }
        if idx == TB_TABLE {
            let cell = MENU_GRID_CELL;
            let ox = x - px - 8.0;
            let oy = y - py - 8.0;
            if ox < 0.0 || oy < 0.0 { return None; }
            let c = (ox / cell).floor();
            let r = (oy / cell).floor();
            if r >= 0.0 && (r as usize) < TABLE_MAX.0 && c >= 0.0 && (c as usize) < TABLE_MAX.1 {
                Some((r as usize + 1) as isize * 100 + (c as usize + 1) as isize)
            } else {
                None
            }
        } else {
            let n = match idx {
                TB_FONTSIZE => FONT_SIZES.len(),
                TB_FONTFAM => FONT_FAMILIES.len(),
                TB_H1 => HEADING_LABELS.len(),
                _ => return None,
            };
            let i = ((y - py - 4.0) / MENU_ITEM_H).floor();
            if i >= 0.0 && (i as usize) < n { Some(i as isize) } else { None }
        }
    }

    pub fn menu_contains(&self, x: f32, y: f32) -> bool {
        if self.open_menu.is_none() { return false; }
        let (px, py, w, h) = self.menu_rect();
        x >= px && x <= px + w && y >= py && y <= py + h
    }

    /// 表格下拉悬停：更新预览高亮 (rows, cols)。
    pub fn update_menu_hot(&mut self, x: f32, y: f32) {
        if self.open_menu != Some(TB_TABLE) { return; }
        match self.menu_item_at(x, y) {
            Some(choice) => self.table_grid_hot = Some(((choice / 100) as usize, (choice % 100) as usize)),
            None => self.table_grid_hot = None,
        }
    }

    /// 应用下拉选择，随后关闭菜单。
    pub fn apply_menu_choice(&mut self, choice: isize) {
        let idx = match self.open_menu { Some(i) => i, None => return };
        match idx {
            TB_FONTSIZE => {
                if let Some(&v) = FONT_SIZES.get(choice as usize) { self.set_font_size_target(v); }
            }
            TB_FONTFAM => {
                if let Some(&v) = FONT_FAMILIES.get(choice as usize) { self.set_font_family_target(v); }
            }
            TB_H1 => {
                let h = match choice {
                    0 => None,
                    1 => Some(Heading::H1),
                    2 => Some(Heading::H2),
                    3 => Some(Heading::H3),
                    4 => Some(Heading::H4),
                    _ => None,
                };
                self.set_heading_target(h);
            }
            TB_TABLE => {
                let rows = (choice / 100) as usize;
                let cols = (choice % 100) as usize;
                self.insert_table(rows, cols);
            }
            _ => {}
        }
        self.close_menu();
    }

    fn set_font_size_target(&mut self, v: f32) {
        if let (Some(s), Some(e)) = (self.selection_start, self.selection_end)
            && s != e {
                let (lo, hi) = if s <= e { (s, e) } else { (e, s) };
                self.push_history();
                self.apply_style(lo, hi, |st| { let mut n = st.clone(); n.font_size = Some(v); n });
                return;
            }
        self.typing_style.font_size = Some(v);
    }

    fn set_font_family_target(&mut self, v: &str) {
        let v = v.to_string();
        if let (Some(s), Some(e)) = (self.selection_start, self.selection_end)
            && s != e {
                let (lo, hi) = if s <= e { (s, e) } else { (e, s) };
                self.push_history();
                self.apply_style(lo, hi, move |st| { let mut n = st.clone(); n.font_family = Some(v.clone()); n });
                return;
            }
        self.typing_style.font_family = Some(v);
    }

    /// 对光标/选区覆盖的段落设置标题级别。
    fn set_heading_target(&mut self, h: Option<Heading>) {
        let (lo, hi) = match (self.selection_start, self.selection_end) {
            (Some(s), Some(e)) if s != e => (s.min(e), s.max(e)),
            _ => (self.cursor, self.cursor),
        };
        let first = self.line_index_of(lo);
        let last = self.line_index_of(hi);
        self.push_history();
        for li in first..=last {
            self.ensure_para(li);
            self.paras[li].heading = h;
        }
    }

    fn line_index_of(&self, char_idx: usize) -> usize {
        self.text.chars().take(char_idx).filter(|&c| c == '\n').count()
    }

    /// 当前段落标题对应的下拉项索引（0=正文）。
    fn cur_heading_choice(&self) -> usize {
        match self.para_at(self.cursor_line().0).heading {
            None => 0,
            Some(Heading::H1) => 1,
            Some(Heading::H2) => 2,
            Some(Heading::H3) => 3,
            Some(Heading::H4) => 4,
        }
    }

    // =================== 内联表格 ===================

    /// 在光标处插入 rows×cols 表格（占独立一行），并聚焦首格。
    pub fn insert_table(&mut self, rows: usize, cols: usize) {
        if self.is_readonly || rows == 0 || cols == 0 { return; }
        self.push_history();
        let (_line, col) = self.cursor_line();
        let mut prefix = String::new();
        if self.cursor > 0 && col != 0 { prefix.push('\n'); }
        let mut suffix = String::new();
        let rest_is_line_end = {
            let chars: Vec<char> = self.text.chars().collect();
            self.cursor >= chars.len() || chars[self.cursor] == '\n'
        };
        if !rest_is_line_end { suffix.push('\n'); }
        let insert = format!("{}{}{}", prefix, TABLE_MARK, suffix);
        let mark_pos = self.cursor + prefix.chars().count();
        self.insert_at_cursor(&insert);
        let row_h = self.font_size * 1.8;
        self.tables.push(TableBlock::new(mark_pos, rows, cols, row_h));
        self.tables.sort_by_key(|t| t.anchor);
        self.table_focus = Some((mark_pos, 0, 0));
    }

    /// 合并指定表格的单元格区域（宿主/视图可通过表格块的 anchor 调用）。
    pub fn merge_table_cells(&mut self, anchor: usize, r: usize, c: usize, rowspan: usize, colspan: usize) -> bool {
        if !self.table_at(anchor).map(|tb| tb.can_merge_cells(r, c, rowspan, colspan)).unwrap_or(false) {
            return false;
        }
        self.push_history();
        self.table_at_mut(anchor).unwrap().merge_cells(r, c, rowspan, colspan)
    }

    /// 命中表格单元格 → (anchor, row, col)。
    pub fn table_cell_at(&self, x: f32, y: f32, render: &dyn Render) -> Option<(usize, usize, usize)> {
        let layout = self.build_layout(render);
        let text_x = self.content_text_x();
        let base_y = self.content_top() + self.padding_top - self.scroll_y;
        let mut acc = base_y;
        for l in &layout {
            if let LineKind::Table(anchor) = &l.kind {
                let top = acc + 4.0;
                if y >= acc && y < acc + l.height
                    && let Some(tb) = self.table_at(*anchor) {
                        let widths = tb.col_pixel_widths(self.content_width());
                        let rel_x = x - text_x;
                        if rel_x >= 0.0 {
                            let mut acc_x = 0.0;
                            let mut c = tb.ncols - 1;
                            for (i, w) in widths.iter().enumerate() {
                                if rel_x < acc_x + *w { c = i; break; }
                                acc_x += *w;
                            }
                            if y >= top {
                                let r = ((y - top) / tb.row_h).floor() as usize;
                                if r < tb.nrows {
                                    let (ar, ac) = tb.resolve_cell(r, c);
                                    return Some((*anchor, ar, ac));
                                }
                            }
                        }
                    }
            }
            acc += l.height;
        }
        None
    }

    /// 命中表格列边界（±4px），返回 (anchor, 边界序号 1..ncols-1)。
    pub fn table_col_border_at(&self, x: f32, y: f32, render: &dyn Render) -> Option<(usize, usize)> {
        let layout = self.build_layout(render);
        let text_x = self.content_text_x();
        let base_y = self.content_top() + self.padding_top - self.scroll_y;
        let mut acc = base_y;
        for l in &layout {
            if let LineKind::Table(anchor) = &l.kind {
                let top = acc + 4.0;
                if y >= acc && y < acc + l.height
                    && let Some(tb) = self.table_at(*anchor)
                        && y <= top + tb.nrows as f32 * tb.row_h {
                            let widths = tb.col_pixel_widths(self.content_width());
                            let mut bx = text_x;
                            for b in 1..tb.ncols {
                                bx += widths[b - 1];
                                if (x - bx).abs() <= 4.0 { return Some((*anchor, b)); }
                            }
                        }
            }
            acc += l.height;
        }
        None
    }

    pub fn begin_col_drag(&mut self, anchor: usize, boundary: usize) {
        self.table_col_drag = Some((anchor, boundary));
        self.table_focus = None;
    }

    /// 拖拽续传：按鼠标 x 重算相邻两列权重（相邻两列总宽不变，各列最小 8px）。
    pub fn update_col_drag(&mut self, x: f32, render: &dyn Render) -> bool {
        let Some((anchor, b)) = self.table_col_drag else { return false };
        let (pair, table_x) = {
            let layout = self.build_layout(render);
            let text_x = self.content_text_x();
            let mut found = None;
            for l in &layout {
                if let LineKind::Table(a) = &l.kind
                    && *a == anchor {
                        let tb = self.table_at(anchor);
                        let widths = tb.map(|t| t.col_pixel_widths(self.content_width())).unwrap_or_default();
                        if b < widths.len() {
                            let pair = widths[b - 1] + widths[b];
                            let prefix: f32 = widths[..b - 1].iter().sum();
                            found = Some((pair, text_x + prefix));
                        }
                        break;
                    }
            }
            match found { Some(v) => v, None => return false }
        };
        let new_left = (x - table_x).clamp(8.0, pair - 8.0);
        self.table_at_mut(anchor).map(|tb| tb.set_col_boundary(b, new_left, pair - new_left)).unwrap_or(false)
    }

    pub fn end_col_drag(&mut self) -> bool {
        self.table_col_drag.take().is_some()
    }

    fn table_move_focus(&mut self, dr: isize, dc: isize) {
        let Some((anchor, r, c)) = self.table_focus else { return };
        let (nrows, ncols) = if let Some(t) = self.table_at(anchor) { (t.nrows, t.ncols) } else { self.table_focus = None; return };
        let nr = (r as isize + dr).clamp(0, nrows as isize - 1) as usize;
        let nc = (c as isize + dc).clamp(0, ncols as isize - 1) as usize;
        let resolved = self.table_at(anchor).map(|t| t.resolve_cell(nr, nc)).unwrap_or((nr, nc));
        self.table_focus = Some((anchor, resolved.0, resolved.1));
    }

    /// Tab 循环到下一/上一可编辑格（被合并覆盖的格跳过；末尾回到首格）。
    fn table_cycle_focus(&mut self, forward: bool) {
        let Some((anchor, r, c)) = self.table_focus else { return };
        let Some(tb) = self.table_at(anchor) else { self.table_focus = None; return };
        let total = tb.nrows * tb.ncols;
        let cur = r * tb.ncols + c;
        for step in 1..=total {
            let idx = if forward { (cur + step) % total } else { (cur + total - step % total) % total };
            let (rr, cc) = (idx / tb.ncols, idx % tb.ncols);
            let (ar, ac) = tb.resolve_cell(rr, cc);
            if ar == rr && ac == cc {
                self.table_focus = Some((anchor, rr, cc));
                return;
            }
        }
    }

    fn table_insert_char(&mut self, c: char) {
        let Some((anchor, r, col)) = self.table_focus else { return };
        if self.is_readonly { return; }
        self.push_history();
        if let Some(tb) = self.table_at_mut(anchor)
            && let Some(cell) = tb.cell_mut(r, col) { cell.push(c); }
    }

    fn table_backspace(&mut self) -> bool {
        let Some((anchor, r, c)) = self.table_focus else { return false };
        if self.is_readonly { return true; }
        self.push_history();
        if let Some(tb) = self.table_at_mut(anchor)
            && let Some(cell) = tb.cell_mut(r, c) { cell.pop(); }
        true
    }

    /// 表格聚焦时的按键路由；返回 true 表示已消费。
    fn table_edit_key(&mut self, key: &str, mods: KeyMods) -> bool {
        if self.table_focus.is_none() { return false; }
        match key {
            "Tab" => { self.table_cycle_focus(!mods.shift); true }
            "Escape" => { self.table_focus = None; true }
            "ArrowLeft" => { self.table_move_focus(0, -1); true }
            "ArrowRight" => { self.table_move_focus(0, 1); true }
            "ArrowUp" => { self.table_move_focus(-1, 0); true }
            "ArrowDown" => { self.table_move_focus(1, 0); true }
            "Backspace" => self.table_backspace(),
            // 单元格内换行（§84）：Enter 写 \n 到当前格，不再移动文档光标。
            "Enter" => { self.table_insert_char('\n'); true }
            // 表格聚焦时屏蔽会移动文档光标的键
            "Home" | "End" => true,
            _ => false,
        }
    }

    /// 绘制一个表格块：外框 + 网格线 + 单元格文本 + 焦点格高亮/光标。
    /// 绘制一个表格块：列宽权重 + 合并区 + 单元格内换行 + 焦点格高亮/光标。
    fn render_table(&self, render: &mut dyn Render, tb: &TableBlock, gx0: f32, top: f32, clip: Rect) {
        let full_w = self.content_width();
        let widths = tb.col_pixel_widths(full_w);
        let mut xs = Vec::with_capacity(tb.ncols + 1);
        xs.push(gx0);
        for w in &widths { xs.push(xs.last().copied().unwrap_or(gx0) + *w); }
        let total_h = tb.nrows as f32 * tb.row_h;
        let border = Color::rgb(200, 204, 210);
        let outer = Rectangle::new(gx0 as i32, top as i32, full_w as i32, total_h as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(outer,
            DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))))
                .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(border)))
                .clip_mask(clip.clone()))));
        // 竖线：按实际列宽累计位置。
        for x in xs.iter().skip(1).take(tb.ncols.saturating_sub(1)) {
            let r = Rectangle::new(*x as i32, top as i32, 1, total_h as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(r,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border))).clip_mask(clip.clone()))));
        }
        // 横线：合并区内部不画（跨行合并的两格之间属于同一逻辑格）。
        for ri in 1..tb.nrows {
            let y = top + ri as f32 * tb.row_h;
            for c in 0..tb.ncols {
                let inside_merge = tb.merges.iter().any(|m| m.covers(ri - 1, c) && m.covers(ri, c));
                if inside_merge { continue; }
                let r = Rectangle::new(xs[c] as i32, y as i32, widths[c] as i32, 1);
                render.draw_shape(Shape::Rectangle(ShapeAttr(r,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border))).clip_mask(clip.clone()))));
            }
        }
        let line_h = (self.font_size * 1.3).max(8.0);
        for ri in 0..tb.nrows {
            for ci in 0..tb.ncols {
                let (ar, ac) = tb.resolve_cell(ri, ci);
                if ar != ri || ac != ci { continue; } // 被合并覆盖的格由锚点统一绘制
                let merge = tb.merges.iter().find(|m| m.row == ri && m.col == ci);
                let (rows, cols) = merge.map(|m| (m.rowspan, m.colspan)).unwrap_or((1, 1));
                let cx0 = xs[ci];
                let cy0 = top + ri as f32 * tb.row_h;
                let cw: f32 = widths[ci..ci + cols].iter().sum();
                let ch = rows as f32 * tb.row_h;
                let focused = self.table_focus == Some((tb.anchor, ri, ci));
                if focused {
                    let hr = Rectangle::new(cx0 as i32, cy0 as i32, cw as i32, ch as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(hr,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(66, 133, 244, 30))))
                            .clip_mask(clip.clone()))));
                }
                let txt = tb.cell(ri, ci);
                for (li, line) in txt.lines().enumerate() {
                    let ly = cy0 + 4.0 + li as f32 * line_h;
                    if ly + line_h > cy0 + ch { break; }
                    if line.is_empty() { continue; }
                    let mut t = Text::new((cx0 + 4.0) as i32, ly as i32, line.to_string());
                    t.font = Font::new(self.font_family.clone(), self.font_size);
                    render.draw_shape(Shape::Text(ShapeAttr(t,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.foreground_color)))
                            .clip_mask(clip.clone()))));
                }
                if focused && self.cursor_visible.get() {
                    let last = txt.lines().last().unwrap_or("");
                    let tw = if last.is_empty() { 0.0 } else { render.get_text_width(last, self.font_size) };
                    let ly = cy0 + 4.0 + txt.lines().count().saturating_sub(1) as f32 * line_h;
                    let caret_x = cx0 + 4.0 + tw;
                    let cr = Rectangle::new(caret_x as i32, ly as i32, 2, (line_h - 1.0).max(1.0) as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(cr,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.cursor_color)))
                            .clip_mask(clip.clone()))));
                }
            }
        }
    }

    /// 绘制展开的下拉面板（字号/字体/正文为列表，表格为 8×8 网格）。置于渲染末尾以覆盖内容。
    fn render_open_menu(&self, render: &mut dyn Render) {
        let idx = match self.open_menu { Some(i) => i, None => return };
        let theme = crate::theme::get_theme();
        let (px, py, w, h) = self.menu_rect();
        let panel = Rectangle::new(px as i32, py as i32, w as i32, h as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(panel,
            DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))))
                .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(theme.border_color))))));
        if idx == TB_TABLE {
            let cell = MENU_GRID_CELL;
            let ox0 = px + 8.0;
            let oy0 = py + 8.0;
            let hot = self.table_grid_hot.unwrap_or((0, 0));
            for r in 0..TABLE_MAX.0 {
                for c in 0..TABLE_MAX.1 {
                    let x = ox0 + c as f32 * cell;
                    let y = oy0 + r as f32 * cell;
                    let active = r < hot.0 && c < hot.1;
                    let fill = if active { Color::rgba(66, 133, 244, 90) } else { Color::rgb(245, 245, 245) };
                    let cr = Rectangle::new(x as i32, y as i32, (cell - 2.0) as i32, (cell - 2.0) as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(cr,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill)))
                            .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(Color::rgba(180, 180, 180, 120)))))));
                }
            }
            return;
        }
        let (items, cur): (Vec<String>, Option<usize>) = match idx {
            TB_FONTSIZE => {
                let cur = self.eff_indicator_style().font_size.and_then(|v| FONT_SIZES.iter().position(|s| (*s - v).abs() < 0.1));
                (FONT_SIZES.iter().map(|s| format!("{}", *s as i32)).collect(), cur)
            }
            TB_FONTFAM => {
                let cur = self.eff_indicator_style().font_family.as_ref().and_then(|f| FONT_FAMILIES.iter().position(|s| *s == f.as_str()));
                (FONT_FAMILIES.iter().map(|s| s.to_string()).collect(), cur)
            }
            _ => (HEADING_LABELS.iter().map(|s| s.to_string()).collect(), Some(self.cur_heading_choice())),
        };
        for (i, label) in items.iter().enumerate() {
            let iy = py + 4.0 + i as f32 * MENU_ITEM_H;
            if cur == Some(i) {
                let hr = Rectangle::new((px + 1.0) as i32, iy as i32, (w - 2.0) as i32, MENU_ITEM_H as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(hr,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(66, 133, 244, 45)))))));
            }
            let size = if idx == TB_H1 && i > 0 { 11.0 + i as f32 } else { 13.0 };
            let mut t = Text::new((px + 10.0) as i32, (iy + MENU_ITEM_H / 2.0 - size * 0.7) as i32, label.clone());
            t.font = Font::new(self.font_family.clone(), size);
            render.draw_shape(Shape::Text(ShapeAttr(t,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color))))));
        }
    }

    // =================== 光标 / 选区 ===================

    pub fn set_focused(&mut self, focused: bool) {
        if focused && !self.is_focused {
            self.text_on_focus = self.text.clone();
        }
        self.is_focused = focused;
        if focused {
            self.cursor_visible.set(true);
            self.cursor_blink_counter.set(0);
        } else {
            // 失焦先上屏 IME 合成串，避免「灰字幽灵 + 模型为空」（与 Input 同口径）。
            self.finalize_ime_preedit(true);
            self.cursor_visible.set(false);
        }
    }

    pub fn tick_cursor(&self) -> bool {
        if !self.is_focused { return false; }
        let count = self.cursor_blink_counter.get() + 1;
        if count >= self.cursor_blink_interval {
            self.cursor_blink_counter.set(0);
            self.cursor_visible.set(!self.cursor_visible.get());
            return true;
        }
        self.cursor_blink_counter.set(count);
        false
    }

    pub fn select_all(&mut self) {
        let len = self.text.chars().count();
        self.cursor = len;
        self.selection_start = Some(0);
        self.selection_end = Some(len);
    }

    pub fn get_selected_text(&self) -> Option<String> {
        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end) {
            if start == end { return None; }
            let (min, max) = if start < end { (start, end) } else { (end, start) };
            let selected: String = self.text.chars().skip(min).take(max - min)
                .filter(|&c| c != IMG_MARK).collect();
            if selected.is_empty() { None } else { Some(selected) }
        } else { None }
    }

    pub fn clear_selection(&mut self) {
        self.selection_start = None;
        self.selection_end = None;
    }

    fn set_cursor_pos(&mut self, new_cursor: usize, shift: bool) {
        let len = self.text.chars().count();
        let new_cursor = new_cursor.min(len);
        if shift {
            let anchor = self.selection_start.unwrap_or(self.cursor);
            self.cursor = new_cursor;
            self.selection_start = Some(anchor);
            self.selection_end = Some(new_cursor);
        } else {
            self.cursor = new_cursor;
            self.selection_start = None;
            self.selection_end = None;
        }
    }

    pub fn move_cursor_left(&mut self, shift: bool) { self.set_cursor_pos(self.cursor.saturating_sub(1), shift); }
    pub fn move_cursor_right(&mut self, shift: bool) { self.set_cursor_pos(self.cursor + 1, shift); }

    pub fn move_cursor_up(&mut self, render: &dyn Render, shift: bool) {
        if let Some(p) = self.char_point(self.cursor, render) {
            let target_y = p.1 - self.line_step(render);
            self.cursor = self.char_at_point(p.0, target_y, render);
            self.commit_cursor(shift);
        }
    }

    pub fn move_cursor_down(&mut self, render: &dyn Render, shift: bool) {
        if let Some(p) = self.char_point(self.cursor, render) {
            let target_y = p.1 + self.line_step(render);
            self.cursor = self.char_at_point(p.0, target_y, render);
            self.commit_cursor(shift);
        }
    }

    fn commit_cursor(&mut self, shift: bool) {
        let c = self.cursor;
        self.set_cursor_pos(c, shift);
    }

    pub fn move_cursor_home(&mut self, shift: bool) {
        let (line, _) = self.cursor_line();
        let idx = self.line_start_char(line);
        self.set_cursor_pos(idx, shift);
    }

    pub fn move_cursor_end(&mut self, shift: bool) {
        let (line, _) = self.cursor_line();
        let lines: Vec<&str> = self.text.split('\n').collect();
        let start = self.line_start_char(line);
        let len = lines.get(line).map(|l| l.chars().count()).unwrap_or(0);
        self.set_cursor_pos(start + len, shift);
    }

    fn line_start_char(&self, line: usize) -> usize {
        let chars: Vec<char> = self.text.chars().collect();
        let mut idx = 0;
        let mut cur_line = 0;
        while cur_line < line && idx < chars.len() {
            if chars[idx] == '\n' { cur_line += 1; }
            idx += 1;
        }
        idx
    }

    pub fn start_drag_selection(&mut self, x: f32, y: f32, render: &dyn Render) {
        self.is_dragging = true;
        self.cursor = self.char_at_point(x, y, render);
        self.drag_start_cursor = self.cursor;
        self.selection_start = Some(self.cursor);
        self.selection_end = Some(self.cursor);
    }

    pub fn update_drag_selection(&mut self, x: f32, y: f32, render: &dyn Render) -> bool {
        if !self.is_dragging { return false; }
        let old = self.selection_end;
        self.cursor = self.char_at_point(x, y, render);
        if old != Some(self.cursor) {
            self.selection_start = Some(self.drag_start_cursor);
            self.selection_end = Some(self.cursor);
            return true;
        }
        false
    }

    pub fn end_drag_selection(&mut self) -> Option<String> {
        if !self.is_dragging { return None; }
        self.is_dragging = false;
        let selected = self.get_selected_text();
        if let (Some(s), Some(e)) = (self.selection_start, self.selection_end)
            && s == e { self.selection_start = None; self.selection_end = None; return None; }
        selected
    }

    // =====  文字选区拖拽：渲染期捕获逐边界像素坐标，交互期无 render 反算 =====

    /// 是否存在「非空」选区（起终点均 Some 且不相等）。
    fn has_nonempty_selection(&self) -> bool {
        match (self.selection_start, self.selection_end) {
            (Some(s), Some(e)) => s != e,
            _ => false,
        }
    }

    /// 在渲染期把 `build_layout` 的结果捕获为逐 char 边界的屏幕坐标表（长度 = 字符数 + 1）。
    /// 复用 `line_char_x`/`line_top_for` 同一口径，保证与原生选区高亮/光标定位一致；图片/表格行以其锚点宽度填充。
    fn capture_positions(&self, render: &dyn Render, layout: &[WrappedLine]) -> Vec<(f32, f32, f32)> {
        let total = self.text.chars().count();
        let text_x = self.content_text_x();
        let base_y = self.content_top() + self.padding_top - self.scroll_y;
        let mut pos: Vec<(f32, f32, f32)> = vec![(text_x, base_y, self.line_h()); total + 1];
        let mut y = base_y;
        for l in layout {
            let h = l.height;
            match &l.kind {
                LineKind::Image(anchor) | LineKind::Table(anchor) => {
                    for k in [*anchor, anchor + 1] {
                        if k <= total {
                            pos[k] = (text_x, y, h);
                        }
                    }
                }
                LineKind::Text { .. } => {
                    let s = l.line_start(&self.text);
                    let e = line_end(l, &self.text);
                    for (k, slot) in pos.iter_mut().enumerate().take(e.min(total).saturating_add(1)).skip(s) {
                        let x = self.line_char_x(l, k, render).unwrap_or(text_x);
                        *slot = (x, y, h);
                    }
                }
            }
            y += h;
        }
        pos
    }

    /// 由屏幕坐标 `(click_x, click_y)` 反算光标 char 索引（用 `dnd_positions`，无需 render）；缓存未就绪返回 `None`。
    /// 先按 y 带就近选行（同一行各边界 y/h 相同），再在该行内按 x 就近取边界。
    fn caret_at_cached(&self, click_x: f32, click_y: f32) -> Option<usize> {
        let pos = self.dnd_positions.borrow();
        if pos.is_empty() {
            return None;
        }
        let ldist = |p: &(f32, f32, f32)| -> f32 {
            let (_, py, ph) = *p;
            if click_y < py {
                py - click_y
            } else if click_y > py + ph {
                click_y - (py + ph)
            } else {
                0.0
            }
        };
        let mut best_ld = f32::MAX;
        for p in pos.iter() {
            let d = ldist(p);
            if d < best_ld {
                best_ld = d;
            }
        }
        let mut best_idx = 0usize;
        let mut best_x = f32::MAX;
        for (i, p) in pos.iter().enumerate() {
            if (ldist(p) - best_ld).abs() < 1.0 {
                let dx = (click_x - p.0).abs();
                if dx < best_x {
                    best_x = dx;
                    best_idx = i;
                }
            }
        }
        Some(best_idx)
    }

    /// 给定 char 索引求其插入位的屏幕坐标 `(x_abs, y_top_abs, line_h)`；缓存未就绪返回 `None`。
    fn caret_screen(&self, global_idx: usize) -> Option<(f32, f32, f32)> {
        let pos = self.dnd_positions.borrow();
        if pos.is_empty() {
            return None;
        }
        let i = global_idx.min(pos.len() - 1);
        Some(pos[i])
    }

    /// 当前非空选区的屏幕包围盒 `(x, y, w, h)`；无选区或缓存未就绪返回 `None`。
    fn selection_screen_rect(&self) -> Option<(f32, f32, f32, f32)> {
        let (s, e) = (self.selection_start?, self.selection_end?);
        if s == e {
            return None;
        }
        let (mn, mx) = if s < e { (s, e) } else { (e, s) };
        let pos = self.dnd_positions.borrow();
        if pos.is_empty() {
            return None;
        }
        let mn = mn.min(pos.len() - 1);
        let mx = mx.min(pos.len() - 1);
        let (mut left, mut right) = (f32::MAX, f32::MIN);
        let (mut top, mut bottom) = (f32::MAX, f32::MIN);
        for i in mn..=mx {
            let (x, y, h) = pos[i];
            if x < left {
                left = x;
            }
            if x > right {
                right = x;
            }
            if y < top {
                top = y;
            }
            if y + h > bottom {
                bottom = y + h;
            }
        }
        if right <= left {
            right = left + 1.0;
        }
        Some((left, top, (right - left).max(1.0), (bottom - top).max(1.0)))
    }

    /// 供注册表按下链判定：按下点 `(x,y)` 是否应作为「拖起当前选区」交给 DnD 总线（而非原生扩展选区）。
    pub fn press_starts_text_drag(&self, x: f32, y: f32) -> bool {
        if !self.has_nonempty_selection() {
            return false;
        }
        self.selection_screen_rect()
            .map(|(rx, ry, rw, rh)| x >= rx && x <= rx + rw && y >= ry && y <= ry + rh)
            .unwrap_or(false)
    }

    // =================== 布局（软换行 + 图片块） ===================

    fn content_width(&self) -> f32 {
        let border_w = self.border_width.unwrap_or(1.0);
        (self.width - self.padding_left - self.padding_right - 2.0 * border_w).max(10.0)
    }

    fn line_h(&self) -> f32 { self.font_size * self.line_height }

    fn content_top(&self) -> f32 {
        let border_w = self.border_width.unwrap_or(1.0);
        self.y + border_w + self.toolbar_height
    }

    fn content_text_x(&self) -> f32 {
        let border_w = self.border_width.unwrap_or(1.0);
        self.x + self.padding_left + border_w
    }

    /// 构建软换行/块布局：返回 Vec<WrappedLine>
    fn build_layout(&self, render: &dyn Render) -> Vec<WrappedLine> {
        let cw = self.content_width();
        let logical_lines: Vec<&str> = self.text.split('\n').collect();
        let mut out: Vec<WrappedLine> = Vec::new();
        let mut global_char = 0usize;
        let mut ol_counter: Vec<usize> = Vec::with_capacity(logical_lines.len());
        // 预计算有序列表编号
        {
            let mut run = 0usize;
            for (i, _) in logical_lines.iter().enumerate() {
                let p = self.para_at(i);
                if p.list == ListKind::Ordered { run += 1; } else { run = 0; }
                ol_counter.push(run);
            }
        }

        for (li, line_str) in logical_lines.iter().enumerate() {
            let line_start = global_char;
            let chars: Vec<char> = line_str.chars().collect();
            let nchars = chars.len();

            // 图片行：内容为单个 IMG_MARK
            if nchars == 1 && chars[0] == IMG_MARK
                && let Some(img) = self.image_at(line_start) {
                    out.push(WrappedLine {
                        para_idx: li,
                        height: img.h + 8.0,
                        x_offset: 0.0,
                        kind: LineKind::Image(line_start),
                    });
                    global_char += nchars + 1;
                    continue;
                }

            // 表格行：内容为单个 TABLE_MARK
            if nchars == 1 && chars[0] == TABLE_MARK
                && let Some(tb) = self.table_at(line_start) {
                    out.push(WrappedLine {
                        para_idx: li,
                        height: tb.nrows as f32 * tb.row_h + 8.0,
                        x_offset: 0.0,
                        kind: LineKind::Table(line_start),
                    });
                    global_char += nchars + 1;
                    continue;
                }

            let para = self.para_at(li);
            let base = self.base_size_for(para);
            let head_bold = para.heading.is_some();
            let prefix = match para.list {
                ListKind::None => String::new(),
                ListKind::Bullet => "• ".to_string(),
                ListKind::Ordered => format!("{}. ", ol_counter[li].max(1)),
            };
            let prefix_w = if prefix.is_empty() { 0.0 } else { render.get_text_width(&prefix, base) };
            let avail = (cw - prefix_w).max(10.0);
            let line_h = base * self.line_height;

            // 空逻辑行 → 一个空行
            if nchars == 0 {
                let w_off = align_offset(para.align, prefix_w, cw);
                out.push(WrappedLine {
                    para_idx: li,
                    height: line_h,
                    x_offset: w_off,
                    kind: LineKind::Text { segs: Vec::new(), prefix: prefix.clone(), prefix_w },
                });
                global_char += nchars + 1;
                continue;
            }

            // 逐字符累积，超宽断行
            let mut lines: Vec<Vec<Seg>> = Vec::new();
            let mut cur: Vec<Seg> = Vec::new();
            let mut cur_x = 0.0f32;
            let mut run: Option<Seg> = None;
            for (j, &ch) in chars.iter().enumerate() {
                let gi = line_start + j;
                let st = self.style_at(gi);
                let eff_size = st.font_size.unwrap_or(base);
                let eff_fam = st.font_family.clone().unwrap_or_else(|| self.font_family.clone());
                let chw = render.get_text_width_font(&ch.to_string(), eff_size, &eff_fam, st.bold || head_bold, st.italic);
                if cur_x + chw > avail && cur_x > 0.0 {
                    // 断行：先固化当前 run
                    if let Some(r) = run.take() { cur.push(r); }
                    lines.push(std::mem::take(&mut cur));
                    cur_x = 0.0;
                }
                match run.as_mut() {
                    Some(r) if r.style == st => {
                        r.text.push(ch);
                        r.width += chw;
                    }
                    _ => {
                        if let Some(r) = run.take() { cur.push(r); }
                        run = Some(Seg { text: ch.to_string(), style: st, start_char: gi, x: cur_x, width: chw, size: eff_size, family: eff_fam });
                    }
                }
                cur_x += chw;
            }
            if let Some(r) = run.take() { cur.push(r); }
            lines.push(cur);

            for segs in lines {
                let text_w: f32 = segs.iter().map(|s| s.width).sum();
                let line_w = prefix_w + text_w;
                let w_off = align_offset(para.align, line_w, cw);
                let max_size = segs.iter().map(|s| s.size).fold(base, f32::max);
                let h = (max_size * self.line_height).max(line_h);
                out.push(WrappedLine {
                    para_idx: li,
                    height: h,
                    x_offset: w_off,
                    kind: LineKind::Text { segs, prefix: prefix.clone(), prefix_w },
                });
            }

            global_char += nchars + 1;
        }
        out
    }

    fn line_step(&self, _render: &dyn Render) -> f32 { self.line_h() }

    /// content_height（含图片块高度）
    pub fn content_height(&self, render: &dyn Render) -> f32 {
        self.build_layout(render).iter().map(|l| l.height).sum()
    }

    pub fn calc_height_from_rows(&self) -> f32 {
        if self.rows > 0 {
            let line_h = self.font_size * self.line_height;
            let border_w = self.border_width.unwrap_or(1.0);
            self.rows as f32 * line_h + self.padding_top + self.padding_bottom + 2.0 * border_w + self.toolbar_height
        } else {
            self.height
        }
    }

    fn visible_height(&self) -> f32 {
        let border_w = self.border_width.unwrap_or(1.0);
        self.height - self.padding_top - self.padding_bottom - 2.0 * border_w - self.toolbar_height
    }

    pub fn max_scroll(&self, render: &dyn Render) -> f32 {
        (self.content_height(render) - self.visible_height()).max(0.0)
    }

    pub fn update_scroll(&self, render: &dyn Render) -> f32 {
        let cursor_y = self.char_y(self.cursor, render);
        let mut scroll = self.scroll_y;
        let vis = self.visible_height();
        let lh = self.line_h();
        if cursor_y - scroll + lh > vis { scroll = cursor_y + lh - vis; }
        if cursor_y < scroll { scroll = cursor_y; }
        scroll.clamp(0.0, self.max_scroll(render))
    }

    /// 滚到底的公开运行期入口（无需 `render`）。与 TextArea 同法：把一个足够大的
    /// 越界值交给未聚焦时每帧的 `scroll_y.clamp(0.0, 新 max_scroll)` 落回真正底部。
    /// （聚焦时 `update_scroll` 会改按光标跟随，与“到底”互斥，属预期行为。）
    pub fn scroll_to_end(&mut self) {
        self.scroll_y = 1e7_f32;
        self.y_anim.get_mut().cancel();
    }

    /// 滚到光标可见的公开运行期入口（无需 `render`）。光标所在内容 y 取自渲染
    /// 缓存 `dnd_positions`（缓存烘焙了当时的 `-scroll_y`，故加回当前 `scroll_y` 还原内容坐标）；
    /// 跟光标公式与 `update_scroll` 同口径，钳位用 `max_scroll_cache`。缓存未就绪时空转。
    pub fn scroll_to_cursor(&mut self) {
        let (y_top_abs, lh) = {
            let pos = self.dnd_positions.borrow();
            if pos.is_empty() {
                return;
            }
            let i = self.cursor.min(pos.len() - 1);
            (pos[i].1, pos[i].2)
        };
        let cursor_content_y = y_top_abs + self.scroll_y - self.content_top() - self.padding_top;
        let vis = self.visible_height();
        let max = self.max_scroll_cache.get();
        let mut scroll = self.scroll_y;
        if cursor_content_y - scroll + lh > vis {
            scroll = cursor_content_y + lh - vis;
        }
        if cursor_content_y < scroll {
            scroll = cursor_content_y;
        }
        self.scroll_y = scroll.clamp(0.0, max);
        self.y_anim.get_mut().cancel();
    }

    /// 该行起始 y（相对内容顶部，不含 scroll）到字符所在行的累计高度
    fn line_top_for(&self, line_idx: usize, layout: &[WrappedLine]) -> f32 {
        layout.iter().take(line_idx).map(|l| l.height).sum()
    }

    /// 字符索引所在行的顶部 y（相对内容原点，未计 scroll / padding_top / content_top）
    fn char_y(&self, char_idx: usize, render: &dyn Render) -> f32 {
        let layout = self.build_layout(render);
        for (i, l) in layout.iter().enumerate() {
            match &l.kind {
                LineKind::Text { .. } => {
                    let s = l.line_start(&self.text);
                    let e = line_end(l, &self.text);
                    if char_idx >= s && char_idx <= e { return self.line_top_for(i, &layout); }
                }
                LineKind::Image(anchor) | LineKind::Table(anchor) => {
                    if char_idx == *anchor || char_idx == anchor + 1 { return self.line_top_for(i, &layout); }
                }
            }
        }
        self.line_top_for(layout.len().saturating_sub(1), &layout)
    }

    /// 字符索引 → 视图坐标 (x, y)（含 scroll_y 偏移，绝对屏幕坐标）
    fn char_point(&self, char_idx: usize, render: &dyn Render) -> Option<(f32, f32)> {
        let layout = self.build_layout(render);
        let text_x = self.content_text_x();
        let base_y = self.content_top() + self.padding_top - self.scroll_y;
        for (i, l) in layout.iter().enumerate() {
            let line_y = base_y + self.line_top_for(i, &layout);
            match &l.kind {
                LineKind::Image(anchor) | LineKind::Table(anchor) => {
                    if char_idx == *anchor || char_idx == anchor + 1 {
                        return Some((text_x, line_y));
                    }
                }
                LineKind::Text { segs, prefix_w, .. } => {
                    let s = l.line_start(&self.text);
                    let e = line_end(l, &self.text);
                    if char_idx < s || char_idx > e { continue; }
                    let off = text_x + l.x_offset + prefix_w;
                    if segs.is_empty() { return Some((off, line_y)); }
                    let head_bold = self.para_at(l.para_idx).heading.is_some();
                    for (k, sg) in segs.iter().enumerate() {
                        let sg_len = sg.text.chars().count();
                        let is_last = k + 1 == segs.len();
                        if char_idx < sg.start_char + sg_len || is_last {
                            let before: String = self.text.chars()
                                .skip(sg.start_char).take(char_idx.saturating_sub(sg.start_char)).collect();
                            let w = render.get_text_width_font(&before, sg.size, &sg.family, sg.style.bold || head_bold, sg.style.italic);
                            return Some((off + sg.x + w, line_y));
                        }
                    }
                    let lw: f32 = segs.iter().map(|x| x.width).sum();
                    return Some((off + lw, line_y));
                }
            }
        }
        Some((text_x, base_y + self.line_top_for(layout.len(), &layout)))
    }

    /// 视图坐标 → 字符索引
    fn char_at_point(&self, click_x: f32, click_y: f32, render: &dyn Render) -> usize {
        let layout = self.build_layout(render);
        let text_x = self.content_text_x();
        let rel_y = click_y - (self.content_top() + self.padding_top) + self.scroll_y;
        if rel_y < 0.0 { return 0; }
        let mut acc = 0.0f32;
        for l in &layout {
            if rel_y < acc + l.height {
                return self.char_in_line(l, click_x, text_x, render);
            }
            acc += l.height;
        }
        // 低于最后一行 → 命中最后一行行尾
        if let Some(last) = layout.last() {
            return self.char_in_line(last, click_x, text_x, render).max(line_end(last, &self.text));
        }
        self.text.chars().count()
    }

    fn char_in_line(&self, l: &WrappedLine, click_x: f32, text_x: f32, render: &dyn Render) -> usize {
        match &l.kind {
            LineKind::Image(anchor) | LineKind::Table(anchor) => {
                if click_x > text_x { anchor + 1 } else { *anchor }
            }
            LineKind::Text { segs, prefix_w, .. } => {
                let line_start = l.line_start(&self.text);
                let le = line_end(l, &self.text);
                if segs.is_empty() { return line_start; }
                let rx = click_x - (text_x + l.x_offset + prefix_w);
                if rx <= 0.0 { return segs.first().map(|s| s.start_char).unwrap_or(line_start); }
                let head_bold = self.para_at(l.para_idx).heading.is_some();
                for sg in segs {
                    let sg_len = sg.text.chars().count();
                    if rx < sg.x { return sg.start_char; }
                    if rx <= sg.x + sg.width {
                        let mut best = sg.start_char;
                        let mut bestdiff = f32::MAX;
                        for k in 0..=sg_len {
                            let pref: String = sg.text.chars().take(k).collect();
                            let pw = render.get_text_width_font(&pref, sg.size, &sg.family, sg.style.bold || head_bold, sg.style.italic);
                            let d = (pw - (rx - sg.x)).abs();
                            if d < bestdiff { bestdiff = d; best = sg.start_char + k; }
                        }
                        return best;
                    }
                }
                le
            }
        }
    }

    /// 给定行内某字符的绝对 x（用于选区端点高亮）
    fn line_char_x(&self, l: &WrappedLine, char_idx: usize, render: &dyn Render) -> Option<f32> {
        let text_x = self.content_text_x();
        match &l.kind {
            LineKind::Text { segs, prefix_w, .. } => {
                let line_x = text_x + l.x_offset + prefix_w;
                if segs.is_empty() { return Some(line_x); }
                let head_bold = self.para_at(l.para_idx).heading.is_some();
                for (k, sg) in segs.iter().enumerate() {
                    let sg_len = sg.text.chars().count();
                    let is_last = k + 1 == segs.len();
                    if char_idx < sg.start_char + sg_len || is_last {
                        let before: String = self.text.chars()
                            .skip(sg.start_char).take(char_idx.saturating_sub(sg.start_char)).collect();
                        let w = render.get_text_width_font(&before, sg.size, &sg.family, sg.style.bold || head_bold, sg.style.italic);
                        return Some(line_x + sg.x + w);
                    }
                }
                None
            }
            LineKind::Image(_) | LineKind::Table(_) => None,
        }
    }

    // =================== 滚动条 ===================

    fn scrollbar_geom(&self, render: &dyn Render) -> Option<(f32, f32, f32, f32, f32, f32)> {
        let content_h = self.content_height(render);
        let track_h = self.visible_height();
        if content_h <= track_h { return None; }
        let scrollbar_w = 6.0;
        let x = self.x + self.width - scrollbar_w - 4.0;
        let track_top = self.content_top() + self.padding_top;
        let thumb_h = (track_h / content_h * track_h).max(20.0);
        let max_scroll = content_h - track_h;
        let thumb_y = track_top + if max_scroll > 0.0 { self.scroll_y / max_scroll * (track_h - thumb_h) } else { 0.0 };
        Some((x, scrollbar_w, track_top, track_h, thumb_h, thumb_y))
    }

    pub fn scrollbar_thumb_hit(&self, x: f32, y: f32, render: &dyn Render) -> bool {
        if let Some((sx, sw, _, _, th, ty)) = self.scrollbar_geom(render) {
            x >= sx - 3.0 && x <= sx + sw + 3.0 && y >= ty && y <= ty + th
        } else { false }
    }

    pub fn begin_scrollbar_drag(&mut self, y: f32, render: &dyn Render) {
        if let Some((_, _, _, _, _, ty)) = self.scrollbar_geom(render) {
            // 拖拽为 1:1 直接落位：取消动画，防安卓触屏合成滚轮喂入的动画与拖拽叠加 2 倍速
            self.y_anim.get_mut().cancel();
            self.is_scrollbar_dragging = true;
            self.scrollbar_drag_offset = y - ty;
        }
    }

    pub fn scroll_from_drag(&mut self, y: f32, render: &dyn Render) {
        if let Some((_, _, track_top, track_h, thumb_h, _)) = self.scrollbar_geom(render) {
            let content_h = self.content_height(render);
            let max_scroll = (content_h - track_h).max(0.0);
            let denom = (track_h - thumb_h).max(1.0);
            let ratio = ((y - track_top - self.scrollbar_drag_offset) / denom).clamp(0.0, 1.0);
            self.scroll_y = ratio * max_scroll;
            // 拖拽直接落位：幂等取消动画（防拖拽中途滑轮喂入动画后与拖拽互相拉扯）
            self.y_anim.get_mut().cancel();
        }
    }

    /// 汇入一次滚轮滚动输入（step_down 正值 = 向下，scroll_y 增大）。默认汇入渐进/惯性
    /// 动画追及；无纵向溢出（未出现滚动条）时返回 false 留给外层滚动容器继续外抛。
    /// 两开关均关时回到旧的即时落位语义（零回归）。
    pub fn handle_wheel_scroll(&mut self, step_down: f32) -> bool {
        // 上界用渲染缓存的 max_scroll_cache：事件路径无 render 上下文；只钳下界会把文字滚出裁剪区
        let max = self.max_scroll_cache.get();
        if max <= 0.0 || step_down.abs() < 0.01 {
            return false;
        }
        if !self.smooth_enabled && !self.inertia_enabled {
            let old = self.scroll_y;
            self.scroll_y = (self.scroll_y + step_down).clamp(0.0, max);
            return (self.scroll_y - old).abs() > 0.01;
        }
        let mut a = self.y_anim.get();
        let snap = a.feed(self.scroll_y, max, step_down, self.smooth_enabled, self.inertia_enabled);
        self.y_anim.set(a);
        if snap {
            self.scroll_y = a.target;
        }
        // 真落位变化或「目标已偏离当前位（动画待追及）」都视为已消费，需重绘
        snap || (a.target - self.scroll_y).abs() > 0.01
    }

    /// 每帧推进滚动动画（由 registry 顶层驱动 / 宿主 ScrollView 递归调用）。
    /// 返回 true 表示本帧有推进（需重绘），false 表示空闲（不产生空转重绘）。
    pub fn advance_scroll_anim(&mut self) -> bool {
        let mut a = self.y_anim.get();
        if let Some(val) = a.step(self.scroll_y, self.max_scroll_cache.get(), self.smooth_enabled, self.inertia_enabled) {
            self.scroll_y = val;
            self.y_anim.set(a);
            return true;
        }
        false
    }

    /// 是否有滚动动画在跑（供 has_animation 判定是否需保持 LoadingTick 逐帧驱动）。
    pub fn scroll_anim_active(&self) -> bool {
        self.y_anim.get().is_active()
    }

    // =================== 工具栏 ===================

    /// 计算全部按钮矩形 (idx → (x, y, w, h))，按行带均匀排布（多行分组）。
    fn tb_layout(&self) -> Vec<(usize, (f32, f32, f32, f32))> {
        let border_w = self.border_width.unwrap_or(1.0);
        let top = self.y + border_w;
        let start_x = self.x + border_w + 6.0;
        let row_h = self.toolbar_height / TB_ROWS as f32;
        let gap = 2.0;
        let sep = 8.0;
        let mut out = Vec::new();
        for row in 0..TB_ROWS {
            let mut x = start_x;
            let by = top + row as f32 * row_h;
            for sp in TB_SPECS.iter().filter(|s| s.row == row) {
                if sp.sep { x += sep; }
                out.push((sp.idx, (x, by, sp.w, row_h)));
                x += sp.w + gap;
            }
        }
        out
    }

    /// 工具栏按钮矩形（索引 → (x, y, w, h)）
    fn toolbar_btn_rect(&self, idx: usize) -> (f32, f32, f32, f32) {
        self.tb_layout()
            .into_iter()
            .find(|(i, _)| *i == idx)
            .map(|(_, r)| r)
            .unwrap_or((self.x, self.y, 0.0, 0.0))
    }

    pub fn toolbar_hit(&self, x: f32, y: f32) -> Option<usize> {
        for (i, (bx, by, bw, bh)) in self.tb_layout() {
            if x >= bx && x <= bx + bw && y >= by && y <= by + bh {
                return Some(i);
            }
        }
        None
    }

    pub fn in_toolbar(&self, x: f32, y: f32) -> bool {
        let border_w = self.border_width.unwrap_or(1.0);
        let by = self.y + border_w;
        x >= self.x && x <= self.x + self.width && y >= by && y <= by + self.toolbar_height
    }

    /// 应用工具栏动作。图片动作由外部经事件处理；正文/字号/字体/表格展开下拉菜单；代码/引用为外观占位（no-op）。
    pub fn apply_toolbar(&mut self, idx: usize) {
        match idx {
            TB_BOLD => self.toggle_bold(),
            TB_ITALIC => self.toggle_italic(),
            TB_UNDERLINE => self.toggle_underline(),
            TB_STRIKE => self.toggle_strike(),
            TB_COLOR => self.toggle_color_picker(ColorPickerKind::Text),
            TB_HILITE => self.toggle_color_picker(ColorPickerKind::Back),
            TB_LIST_BULLET => self.toggle_list(ListKind::Bullet),
            TB_LIST_ORDERED => self.toggle_list(ListKind::Ordered),
            TB_ALIGN_LEFT => self.set_align(ParaAlign::Left),
            TB_ALIGN_CENTER => self.set_align(ParaAlign::Center),
            TB_ALIGN_RIGHT => self.set_align(ParaAlign::Right),
            TB_ALIGN_JUSTIFY => self.set_align(ParaAlign::Justify),
            TB_LINK => self.enter_link_mode(),
            TB_UNDO => self.undo(),
            TB_REDO => self.redo(),
            TB_H1 | TB_FONTSIZE | TB_FONTFAM | TB_TABLE => self.toggle_menu(idx),
            // TB_IMAGE 由外部经事件处理；TB_CODE / TB_QUOTE：外观占位
            _ => {}
        }
    }

    /// 自绘单个工具栏图标的矢量图形（矩形/线/三角/圆/文字），不依赖字体 emoji。
    fn draw_toolbar_icon(&self, render: &mut dyn Render, idx: usize, cell: (f32, f32, f32, f32), fg: Color) {
        let (bx, _by, bw, bh) = cell;
        let cx = bx + bw / 2.0;
        let cy = _by + bh / 2.0;
        let fam = self.font_family.as_str();

        // —— 绘图小工具（内部函数，避免闭包借用冲突） ——
        fn rect(render: &mut dyn Render, x: f32, y: f32, w: f32, h: f32, c: Color) {
            let r = Rectangle::new(x.round() as i32, y.round() as i32, w.max(1.0).round() as i32, h.max(1.0).round() as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(r,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(c))))));
        }
        fn tri(render: &mut dyn Render, p: [(f32, f32); 3], c: Color) {
            let t = Triangle {
                p1: Point::new(p[0].0 as i32, p[0].1 as i32),
                p2: Point::new(p[1].0 as i32, p[1].1 as i32),
                p3: Point::new(p[2].0 as i32, p[2].1 as i32),
            };
            render.draw_shape(Shape::Triangle(ShapeAttr(t,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(c))))));
        }
        fn circ(render: &mut dyn Render, x: f32, y: f32, r: f32, c: Color) {
            render.draw_shape(Shape::Circle(ShapeAttr(Circle::new(x, y, r),
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(c))))));
        }
        fn line(render: &mut dyn Render, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, c: Color) {
            let l = Line { p1: Point::new(x0 as i32, y0 as i32), p2: Point::new(x1 as i32, y1 as i32), width: w, color: c };
            render.draw_shape(Shape::Line(ShapeAttr(l,
                DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(w.max(1.0) as u32).color_style(ColorStyle::Color(c))))));
        }
        fn glyph(args: GlyphArgs<'_>) {
    let GlyphArgs { render, fam, x, y, s, size, c, bold, italic } = args;
            let mut f = Font::new(fam.to_string(), size);
            if bold { f.weight = FontWeight::Bold; }
            if italic { f.style = FontStyle::Italic; }
            let mut t = Text::new(x as i32, y as i32, s.to_string());
            t.font = f;
            render.draw_shape(Shape::Text(ShapeAttr(t,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(c))))));
        }
        fn centered(args: CenteredArgs<'_>) {
    let CenteredArgs { render, fam, cx, cy, s, size, c, bold, italic } = args;
            let w = render.get_text_width(s, size);
            glyph(GlyphArgs { render, fam, x: cx - w / 2.0, y: cy - size * 0.62, s, size, c, bold, italic });
        }

        match idx {
            TB_H1 | TB_FONTSIZE | TB_FONTFAM => {
                let label = match idx { TB_H1 => "正文", TB_FONTSIZE => "字号", _ => "字体" };
                let tw = render.get_text_width(label, 12.0);
                let lx = bx + (bw - (tw + 12.0)) / 2.0;
                glyph(GlyphArgs { render, fam, x: lx, y: cy - 7.0, s: label, size: 12.0, c: fg, bold: false, italic: false });
                let ax = lx + tw + 3.0;
                tri(render, [(ax, cy - 2.0), (ax + 7.0, cy - 2.0), (ax + 3.5, cy + 3.0)], fg);
            }
            TB_BOLD => centered(CenteredArgs { render, fam, cx, cy, s: "B", size: 14.0, c: fg, bold: true, italic: false }),
            TB_ITALIC => centered(CenteredArgs { render, fam, cx, cy, s: "I", size: 14.0, c: fg, bold: false, italic: true }),
            TB_UNDERLINE => {
                centered(CenteredArgs { render, fam, cx, cy: cy - 1.0, s: "U", size: 13.0, c: fg, bold: false, italic: false });
                rect(render, cx - 6.0, cy + 9.0, 12.0, 1.5, fg);
            }
            TB_STRIKE => {
                centered(CenteredArgs { render, fam, cx, cy, s: "S", size: 13.0, c: fg, bold: false, italic: false });
                rect(render, cx - 6.0, cy, 12.0, 1.5, fg);
            }
            TB_COLOR => {
                let ind = self.current_color().unwrap_or(Color::rgb(231, 76, 60));
                centered(CenteredArgs { render, fam, cx, cy: cy - 1.0, s: "A", size: 13.0, c: fg, bold: false, italic: false });
                rect(render, cx - 7.0, cy + 9.0, 14.0, 3.0, ind);
            }
            TB_HILITE => {
                let ind = self.current_hilite().unwrap_or(Color::rgb(255, 212, 59));
                centered(CenteredArgs { render, fam, cx, cy: cy - 1.0, s: "A", size: 13.0, c: fg, bold: false, italic: false });
                rect(render, cx - 7.0, cy + 9.0, 14.0, 3.0, ind);
            }
            TB_LIST_BULLET => {
                for k in 0..3 {
                    let ly = cy - 6.0 + k as f32 * 6.0;
                    circ(render, bx + 5.0, ly, 1.6, fg);
                    rect(render, bx + 9.0, ly - 0.75, bw - 14.0, 1.5, fg);
                }
            }
            TB_LIST_ORDERED => {
                for k in 0..3 {
                    let ly = cy - 6.0 + k as f32 * 6.0;
                    glyph(GlyphArgs { render, fam, x: bx + 2.0, y: ly - 4.0, s: &(k + 1).to_string(), size: 7.0, c: fg, bold: false, italic: false });
                    rect(render, bx + 9.0, ly - 0.75, bw - 14.0, 1.5, fg);
                }
            }
            TB_ALIGN_LEFT | TB_ALIGN_CENTER | TB_ALIGN_RIGHT | TB_ALIGN_JUSTIFY => {
                let fractions = [1.0, 0.6, 1.0, 0.7];
                let full = bw - 10.0;
                let x0 = bx + 5.0;
                for (k, &frac_k) in fractions.iter().enumerate().take(4) {
                    let ly = cy - 7.0 + k as f32 * 4.6;
                    let frac = if idx == TB_ALIGN_JUSTIFY { 1.0 } else { frac_k };
                    let w = full * frac;
                    let xx = match idx {
                        TB_ALIGN_RIGHT => x0 + (full - w),
                        TB_ALIGN_CENTER => x0 + (full - w) / 2.0,
                        _ => x0,
                    };
                    rect(render, xx, ly, w, 1.5, fg);
                }
            }
            TB_LINK => {
                line(render, cx - 6.0, cy + 4.0, cx + 6.0, cy - 4.0, 2.0, fg);
                circ(render, cx - 6.0, cy + 4.0, 2.5, fg);
                circ(render, cx + 6.0, cy - 4.0, 2.5, fg);
            }
            TB_IMAGE => {
                let fx = bx + 3.0;
                let fy = cy - 6.0;
                let fw = bw - 6.0;
                let fh = 12.0;
                rect(render, fx, fy, fw, 1.3, fg);
                rect(render, fx, fy + fh - 1.3, fw, 1.3, fg);
                rect(render, fx, fy, 1.3, fh, fg);
                rect(render, fx + fw - 1.3, fy, 1.3, fh, fg);
                circ(render, fx + 3.5, fy + 3.5, 1.4, fg);
                tri(render, [(fx + 2.0, fy + fh - 1.8), (fx + 6.0, fy + 4.5), (fx + 10.0, fy + fh - 1.8)], fg);
            }
            TB_TABLE => {
                let gx = bx + 4.0;
                let gy = cy - 6.0;
                let gw = 16.0;
                let gh = 12.0;
                rect(render, gx, gy, gw, 1.2, fg);
                rect(render, gx, gy + gh - 1.2, gw, 1.2, fg);
                rect(render, gx, gy, 1.2, gh, fg);
                rect(render, gx + gw - 1.2, gy, 1.2, gh, fg);
                rect(render, gx + gw / 2.0 - 0.6, gy, 1.2, gh, fg);
                rect(render, gx, gy + gh / 2.0 - 0.6, gw, 1.2, fg);
                let ax = gx + gw + 3.0;
                tri(render, [(ax, cy - 2.0), (ax + 6.0, cy - 2.0), (ax + 3.0, cy + 2.0)], fg);
            }
            TB_CODE => centered(CenteredArgs { render, fam, cx, cy, s: "</>", size: 11.0, c: fg, bold: false, italic: false }),
            TB_QUOTE => {
                for dx in [-5.0f32, 4.0] {
                    circ(render, cx + dx, cy - 2.0, 2.3, fg);
                    rect(render, cx + dx - 1.6, cy - 1.0, 3.2, 5.5, fg);
                }
            }
            TB_UNDO | TB_REDO => {
                let dir: f32 = if idx == TB_UNDO { 1.0 } else { -1.0 };
                let ok = if idx == TB_UNDO { self.can_undo() } else { self.can_redo() };
                let col = if ok { fg } else { Color::rgba(fg.red, fg.green, fg.blue, 90) };
                let tip = cx - dir * 6.0;
                let end = cx + dir * 6.0;
                line(render, tip, cy + 3.0, end, cy + 3.0, 1.5, col);
                tri(render, [(tip - dir * 2.0, cy + 3.0), (tip + dir * 4.0, cy - 2.0), (tip + dir * 4.0, cy + 8.0)], col);
                line(render, end, cy + 3.0, end, cy - 3.0, 1.5, col);
                line(render, end, cy - 3.0, end - dir * 4.0, cy - 3.0, 1.5, col);
            }
            _ => {}
        }
    }

    // =================== 键盘 ===================

    pub fn handle_char_input(&mut self, c: char) {
        if self.table_focus.is_some() {
            self.table_insert_char(c);
            return;
        }
        if self.link_mode {
            if c == '\n' || c == '\r' { self.commit_link(); }
            else { self.link_draft.push(c); }
            return;
        }
        if self.is_readonly { return; }
        if c == '\n' || c == '\r' { self.insert_newline(); }
        else { self.insert_char(c); }
    }

    /// 按逻辑行上下移动光标（保持列，钳到目标行长度）——不依赖渲染器测量
    fn move_logical(&mut self, dir: isize, shift: bool) {
        let (line, col) = self.cursor_line();
        let lines: Vec<&str> = self.text.split('\n').collect();
        let new_line = if dir < 0 {
            line.saturating_sub((-dir) as usize)
        } else {
            (line + dir as usize).min(lines.len().saturating_sub(1))
        };
        let start = self.line_start_char(new_line);
        let len = lines.get(new_line).map(|l| l.chars().count()).unwrap_or(0);
        self.set_cursor_pos(start + col.min(len), shift);
    }

    pub fn set_ime_preedit(&mut self, text: Option<String>) {
        self.ime_preedit = text.filter(|t| !t.is_empty());
    }

    pub fn commit_ime_text(&mut self, text: &str) {
        if self.is_readonly { self.ime_preedit = None; return; }
        for c in text.chars() {
            if c == '\n' || c == '\r' { self.insert_newline(); }
            else { self.insert_char(c); }
        }
        self.ime_preedit = None;
    }

    /// 失焦 / 回调派发前对 IME 合成串做收尾（语义与 `Input::finalize_ime_preedit` 一致）。
    /// 幂等：`take()` 令重复调用第二次即空转。返回是否曾有非空合成串（据此标脏 / 重绘）。
    pub fn finalize_ime_preedit(&mut self, commit: bool) -> bool {
        let preedit = match self.ime_preedit.take() {
            Some(p) if !p.is_empty() => p,
            _ => return false,
        };
        if commit && !self.is_readonly {
            for c in preedit.chars() {
                if c == '\n' || c == '\r' { self.insert_newline(); }
                else { self.insert_char(c); }
            }
        }
        true
    }

    pub fn handle_key(&mut self, key: &str, mods: KeyMods) -> bool {
        if self.table_focus.is_some()
            && self.table_edit_key(key, mods) { return true; }
        if self.link_mode {
            match key {
                "Escape" => { self.cancel_link(); return true; }
                "Enter" => { self.commit_link(); return true; }
                "Backspace" => { self.link_draft.pop(); return true; }
                _ => return false,
            }
        }
        let shift = mods.shift;
        // Ctrl 组合键由框架编码为 "Ctrl+x" 形式的名称下发
        match key {
            "Ctrl+a" => { self.select_all(); return true; }
            "Ctrl+b" => { self.toggle_bold(); return true; }
            "Ctrl+i" => { self.toggle_italic(); return true; }
            "Ctrl+u" => { self.toggle_underline(); return true; }
            "Ctrl+k" => { self.enter_link_mode(); return true; }
            "Ctrl+z" => { self.undo(); return true; }
            "Ctrl+y" | "Ctrl+Shift+z" => { self.redo(); return true; }
            "Ctrl+c" => { if let Some(t) = self.get_selected_text() { clipboard_put(&t); } return true; }
            "Ctrl+x" => {
                if self.is_readonly { return false; }
                if let Some(t) = self.get_selected_text() { clipboard_put(&t); self.delete_selection(); return true; }
                return false;
            }
            "Ctrl+v" => {
                if self.is_readonly { return false; }
                if let Some(t) = clipboard_get() { self.paste(&t); return true; }
                return false;
            }
            _ => {}
        }
        match key {
            "ArrowLeft" => { self.move_cursor_left(shift); true }
            "ArrowRight" => { self.move_cursor_right(shift); true }
            "ArrowUp" => { self.move_logical(-1, shift); true }
            "ArrowDown" => { self.move_logical(1, shift); true }
            "Home" => { self.move_cursor_home(shift); true }
            "End" => { self.move_cursor_end(shift); true }
            "Backspace" => { if self.is_readonly { false } else { self.backspace(); true } }
            "Delete" => { if self.is_readonly { false } else { self.delete(); true } }
            "Enter" => { if self.is_readonly { false } else { self.insert_newline(); true } }
            "Escape" if self.link_mode => { self.cancel_link(); true }
            _ => false,
        }
    }
}

// =================== 布局辅助（自由函数） ===================

fn align_offset(align: ParaAlign, line_w: f32, avail: f32) -> f32 {
    match align {
        ParaAlign::Left => 0.0,
        ParaAlign::Justify => 0.0,
        ParaAlign::Center => ((avail - line_w) / 2.0).max(0.0),
        ParaAlign::Right => (avail - line_w).max(0.0),
    }
}

/// 该 wrapped line 覆盖的起始字符索引
impl WrappedLine {
    fn line_start(&self, text: &str) -> usize {
        let mut idx = 0usize;
        for (i, l) in text.split('\n').enumerate() {
            if i == self.para_idx { break; }
            idx += l.chars().count() + 1;
        }
        idx
    }
}

/// 行结束字符索引（不含换行符）
fn line_end(line: &WrappedLine, text: &str) -> usize {
    let start = line.line_start(text);
    let cnt = text.split('\n').nth(line.para_idx).map(|l| l.chars().count()).unwrap_or(0);
    start + cnt
}

fn merge_style(base: &SpanStyle, add: &SpanStyle) -> SpanStyle {
    SpanStyle {
        bold: base.bold || add.bold,
        italic: base.italic || add.italic,
        underline: base.underline || add.underline,
        strike: base.strike || add.strike,
        link: base.link.clone().or_else(|| add.link.clone()),
        color: add.color.or(base.color),
        bg_color: add.bg_color.or(base.bg_color),
        font_size: add.font_size.or(base.font_size),
        font_family: add.font_family.clone().or_else(|| base.font_family.clone()),
    }
}

/// 删除区间后的索引映射：<=a 保留，>=b 左移 d，(a,b) 内夹到 a
fn map_idx(i: usize, a: usize, b: usize, d: usize) -> usize {
    if i <= a { i }
    else if i >= b { i - d }
    else { a }
}

/// 解码图片为 RGBA（照抄 image.rs 的 exe_dir 回退）。返回 (data, w, h)。
fn load_image_rgba(path: &str) -> Option<(Arc<Vec<u8>>, u32, u32)> {
    let result = image::open(path).or_else(|_| {
        let abs = std::path::Path::new(path);
        if !abs.is_absolute() {
            std::env::current_exe().ok()
                .and_then(|exe| exe.parent().map(|p| p.join(path)))
                .map(|full| image::open(&full))
                .unwrap_or_else(|| Err(image::ImageError::IoError(std::io::Error::new(std::io::ErrorKind::NotFound, "nf"))))
        } else {
            Err(image::ImageError::IoError(std::io::Error::new(std::io::ErrorKind::NotFound, "nf")))
        }
    });
    match result {
        Ok(img) => {
            let rgba = img.to_rgba8();
            let (w, h) = (rgba.width(), rgba.height());
            Some((Arc::new(rgba.into_raw()), w, h))
        }
        Err(_) => None,
    }
}

// 【Phase 2 并发化的安全依据（审计结论）】与 `crate::platform::arboard_backend` 同型：
// `with_clipboard` 的 `FnOnce -> R` 在同步段内取还借用，本文件全链路零 `.await`
// （见 clipboard_get/clipboard_put 均为同步 fn），故 RefCell 借用不会跨任务交替点。
#[cfg(all(feature = "sys-clipboard", any(windows, target_os = "macos", target_os = "linux")))]
thread_local! {
    static CLIPBOARD: std::cell::RefCell<Option<arboard::Clipboard>> = const { std::cell::RefCell::new(None) };
}

#[cfg(all(feature = "sys-clipboard", any(windows, target_os = "macos", target_os = "linux")))]
fn with_clipboard<R>(f: impl FnOnce(&mut arboard::Clipboard) -> R) -> Option<R> {
    CLIPBOARD.with(|c| {
        let mut b = c.borrow_mut();
        if b.is_none() { *b = arboard::Clipboard::new().ok(); }
        b.as_mut().map(f)
    })
}

/// 读取剪贴板文本；未启用 `sys-clipboard`（或非桌面 target 无 arboard 后端）时恒返回 `None`（复制粘贴降级）。
#[cfg(all(feature = "sys-clipboard", any(windows, target_os = "macos", target_os = "linux")))]
fn clipboard_get() -> Option<String> { with_clipboard(|cb| cb.get_text().ok()).flatten() }
#[cfg(not(all(feature = "sys-clipboard", any(windows, target_os = "macos", target_os = "linux"))))]
fn clipboard_get() -> Option<String> { None }

/// 写入剪贴板文本；未启用 `sys-clipboard`（或非桌面 target 无 arboard 后端）时为无操作。
#[cfg(all(feature = "sys-clipboard", any(windows, target_os = "macos", target_os = "linux")))]
fn clipboard_put(text: &str) {
    let t = text.to_string();
    let _ = with_clipboard(move |cb| { let _ = cb.set_text(t); });
}
#[cfg(not(all(feature = "sys-clipboard", any(windows, target_os = "macos", target_os = "linux"))))]
fn clipboard_put(_text: &str) {}

// =================== Widget 实现 ===================

struct RichEditorRuntimeState {
    content: Option<EditorSnapshot>,
    cursor: usize,
    selection: (Option<usize>, Option<usize>),
    scroll_y: f32,
    focused: bool,
    text_on_focus: String,
    ime_preedit: Option<String>,
    typing_style: SpanStyle,
    undo: Vec<EditorSnapshot>,
    redo: Vec<EditorSnapshot>,
}

impl Widget for RichEditor {
    fn runtime_state_snapshot(&self, bound_attrs: &[String]) -> Option<crate::component::widget::widget_trait::RuntimeState> {
        let text_bound = bound_attrs.iter().any(|a| matches!(a.as_str(), "text" | "value"));
        Some(Box::new(RichEditorRuntimeState {
            content: (!text_bound).then(|| self.snapshot()),
            cursor: self.cursor,
            selection: (self.selection_start, self.selection_end),
            scroll_y: self.scroll_y,
            focused: self.is_focused,
            text_on_focus: self.text_on_focus.clone(),
            ime_preedit: self.ime_preedit.clone(),
            typing_style: self.typing_style.clone(),
            // 历史含全文，绑定内容归模型所有，不回注陈旧版本。
            undo: if text_bound { Vec::new() } else { self.undo_stack.clone() },
            redo: if text_bound { Vec::new() } else { self.redo_stack.clone() },
        }))
    }

    fn restore_runtime_state(&mut self, state: crate::component::widget::widget_trait::RuntimeState) {
        let Ok(st) = state.downcast::<RichEditorRuntimeState>() else { return };
        if let Some(content) = st.content { self.restore(content); }
        let len = self.text.chars().count();
        self.cursor = st.cursor.min(len);
        self.selection_start = st.selection.0.map(|v| v.min(len));
        self.selection_end = st.selection.1.map(|v| v.min(len));
        self.scroll_y = st.scroll_y.max(0.0);
        self.is_focused = st.focused;
        self.text_on_focus = st.text_on_focus;
        self.ime_preedit = st.ime_preedit;
        self.typing_style = st.typing_style;
        self.undo_stack = st.undo;
        self.redo_stack = st.redo;
        self.cursor_visible.set(st.focused);
        self.cursor_blink_counter.set(0);
    }
    // =====  文字选区拖拽：RichEditor 兼作「选区源 + 文本落点」，零 @drop 代码即得搬运/复制 =====

    /// 仅当按下落在非空选区内时才是拖拽源（携带选区文本）；否则返回 `None`，由原生「按下拖动扩展选区」接管。
    fn hit_drag_item(&self, x: f32, y: f32) -> Option<(usize, String, (f32, f32, f32, f32))> {
        if !self.has_nonempty_selection() {
            return None;
        }
        let rect = self.selection_screen_rect()?;
        if !(x >= rect.0 && x <= rect.0 + rect.2 && y >= rect.1 && y <= rect.1 + rect.3) {
            return None;
        }
        let text = self.get_selected_text()?;
        let anchor = self.selection_start.unwrap_or(0);
        Some((anchor, text, rect))
    }

    fn drag_item_any(&self, _index: usize) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        self.get_selected_text().map(|s| Box::new(s) as Box<dyn std::any::Any + Send + Sync>)
    }

    /// 落点插入位：把 `(x,y)` 用捕获的像素坐标表反算成光标 char 索引；落在组件框外或缓存未就绪则 `None`。
    fn drop_index_at(&self, x: f32, y: f32) -> Option<usize> {
        if x < self.x || x > self.x + self.width || y < self.y || y > self.y + self.height {
            return None;
        }
        self.caret_at_cached(x, y)
    }

    /// 插入指示线：落点光标处一条 2px 竖线（组件绝对坐标）。
    fn drag_insert_rect(&self, index: usize) -> Option<(f32, f32, f32, f32)> {
        let (cx, cy, ch) = self.caret_screen(index)?;
        Some((cx - 1.0, cy, 2.0, ch))
    }

    /// 边缘自动滚动：拖拽悬停工具栏下缘/底缘时按一个可视行步进滚动。
    fn drag_edge_scroll(&mut self, x: f32, y: f32) -> bool {
        if x < self.x || x > self.x + self.width || y < self.y || y > self.y + self.height {
            return false;
        }
        let edge = 24.0;
        let line_h = self.line_h();
        let before = self.scroll_y;
        self.y_anim.get_mut().cancel();
        if y < self.y + self.toolbar_height + edge {
            self.scroll_y = (self.scroll_y - line_h).max(0.0);
        } else if y > self.y + self.height - edge {
            let max = self.max_scroll_cache.get();
            self.scroll_y = (self.scroll_y + line_h).min(max);
        } else {
            return false;
        }
        (self.scroll_y - before).abs() > 0.01
    }

    fn dnd_requires_item_source(&self) -> bool {
        true
    }

    fn dnd_accepts_text(&self) -> bool {
        true
    }

    /// 同源移动：把当前选区文本搬到落点光标处（删原选区 → 插到新位）。落点落在选区内/紧贴视为不动。
    fn dnd_auto_drop(&mut self, _src_index: Option<usize>, x: f32, y: f32) -> DndAuto {
        if self.is_readonly {
            return DndAuto::Ignored;
        }
        let Some(text) = self.get_selected_text() else {
            return DndAuto::Ignored;
        };
        let Some(caret) = self.caret_at_cached(x, y) else {
            return DndAuto::Ignored;
        };
        let (s, e) = match (self.selection_start, self.selection_end) {
            (Some(a), Some(b)) if a != b => (a.min(b), a.max(b)),
            _ => return DndAuto::Ignored,
        };
        // 落点在选区内部或紧贴边界 → 自我移动无意义，交应用侧 @drop（不接管）。
        if caret >= s && caret <= e {
            return DndAuto::Ignored;
        }
        let sel_len = e - s;
        self.push_history();
        self.delete_selection(); // 光标停在 s，选区清空
        // 删除使 s 之后的索引整体前移 sel_len，据此校正落点。
        let new_caret = if caret > e { caret - sel_len } else { caret };
        self.cursor = new_caret.min(self.text.chars().count());
        self.insert_at_cursor(&text);
        DndAuto::Restructured
    }

    /// 跨控件复制：在落点光标处插入拖来的文字（若有选区先替换）。
    fn dnd_insert_text(&mut self, text: &str, x: f32, y: f32) -> bool {
        if self.is_readonly || text.is_empty() {
            return false;
        }
        let Some(caret) = self.caret_at_cached(x, y) else {
            return false;
        };
        self.clear_selection();
        self.cursor = caret.min(self.text.chars().count());
        self.insert_str(text);
        true
    }

    ///  残余：文字拖拽落地后交回纯文本快照，总线据此补发 `@input`（与逐键输入同一条绑定链路）。
    fn dnd_text_snapshot(&self) -> Option<String> {
        Some(self.plain_text())
    }

    fn render(&self, render: &mut dyn Render) {
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;
        if !self.visible { return; }

        let theme = crate::theme::get_theme();
        let border_w = self.border_width.unwrap_or(1.0);
        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);
        // 背景：纯色按 opacity 重组，渐变原样透传（端点由后端按包围盒计算）。
        let bg_style: ColorStyle = match &self.background_color {
            Some(ColorStyle::Color(c)) => ColorStyle::Color(Color::rgba(c.red, c.green, c.blue, self.opacity)),
            Some(other) => other.clone(),
            None => ColorStyle::Color(Color::rgba(theme.input_bg_normal.red, theme.input_bg_normal.green, theme.input_bg_normal.blue, self.opacity)),
        };

        // ---- 外框 + 背景 ----
        if border_w > 0.0 {
            let border_color = if self.is_focused { theme.input_border_focused }
                else if self.is_hovered { theme.input_border_hover }
                else { theme.input_border_normal };
            let mut mk = |x: f32, y: f32, w: f32, h: f32, r: f32, col: ColorStyle| {
                let rect = if r > 0.0 {
                    Rectangle::new_with_radius(x as i32, y as i32, w as i32, h as i32, Radius::new_with_same(Unit::Px(r as i32)))
                } else {
                    Rectangle::new(x as i32, y as i32, w as i32, h as i32)
                };
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(col)))));
            };
            mk(self.x, self.y, self.width, self.height, radius, ColorStyle::Color(border_color));
            let iw = self.width - 2.0 * border_w;
            let ih = self.height - 2.0 * border_w;
            if iw > 0.0 && ih > 0.0 {
                mk(self.x + border_w, self.y + border_w, iw, ih, (radius - border_w).max(0.0), bg_style.clone());
            }
        } else {
            let rect = if radius > 0.0 {
                Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, Radius::new_with_same(Unit::Px(radius as i32)))
            } else {
                Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32)
            };
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style)))));
        }

        // ---- 工具栏带 ----
        let tb_x = self.x + border_w;
        let tb_y = self.y + border_w;
        let tb_w = self.width - 2.0 * border_w;
        let tb_rect = Rectangle::new(tb_x as i32, tb_y as i32, tb_w as i32, self.toolbar_height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(tb_rect,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(248, 248, 250)))))));
        // 底部分隔线
        let sep = Rectangle::new(tb_x as i32, (tb_y + self.toolbar_height) as i32, tb_w as i32, 1);
        render.draw_shape(Shape::Rectangle(ShapeAttr(sep,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.border_color))))));

        let (st_bold, st_italic, st_under, st_strike) = self.style_state();
        let cur_align = self.current_align();
        let cur_list = self.current_list();
        let picker = self.color_picker;
        let active = |idx: usize| -> bool {
            match idx {
                TB_BOLD => st_bold,
                TB_ITALIC => st_italic,
                TB_UNDERLINE => st_under,
                TB_STRIKE => st_strike,
                TB_COLOR => picker == Some(ColorPickerKind::Text),
                TB_HILITE => picker == Some(ColorPickerKind::Back),
                TB_LIST_BULLET => cur_list == ListKind::Bullet,
                TB_LIST_ORDERED => cur_list == ListKind::Ordered,
                TB_ALIGN_LEFT => cur_align == ParaAlign::Left,
                TB_ALIGN_CENTER => cur_align == ParaAlign::Center,
                TB_ALIGN_RIGHT => cur_align == ParaAlign::Right,
                TB_ALIGN_JUSTIFY => cur_align == ParaAlign::Justify,
                TB_LINK => self.link_mode,
                TB_H1 | TB_FONTSIZE | TB_FONTFAM | TB_TABLE => self.open_menu == Some(idx),
                _ => false,
            }
        };
        // 行间分隔线（第一行底部淡线）
        {
            let mid = tb_y + self.toolbar_height / 2.0;
            let r = Rectangle::new((tb_x + 4.0) as i32, mid as i32, (tb_w - 8.0) as i32, 1);
            render.draw_shape(Shape::Rectangle(ShapeAttr(r,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(230, 230, 234)))))));
        }
        for (i, (bx, by, bw, bh)) in self.tb_layout() {
            let is_hot = self.toolbar_hot == Some(i);
            if active(i) || is_hot {
                let col = if active(i) { Color::rgba(66, 133, 244, 70) } else { Color::rgba(120, 120, 130, 40) };
                let br = Rectangle::new((bx + 2.0) as i32, (by + 3.0) as i32, (bw - 4.0) as i32, (bh - 6.0) as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(br,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(col))))));
            }
            let fg = if active(i) { theme.primary_color } else { theme.on_surface_color };
            self.draw_toolbar_icon(render, i, (bx, by, bw, bh), fg);
        }

        // ---- 内容裁剪区 ----
        let content_clip = Rect::new(
            self.x + border_w,
            tb_y + self.toolbar_height,
            self.width - 2.0 * border_w,
            (self.height - 2.0 * border_w - self.toolbar_height).max(0.0),
        );

        // 链接输入行
        if self.link_mode {
            let lx = self.x + border_w + 6.0;
            let ly = tb_y + self.toolbar_height + 4.0;
            let lw = self.width - 2.0 * border_w - 12.0;
            let lh = self.font_size * 1.6;
            let inp = Rectangle::new(lx as i32, ly as i32, lw as i32, lh as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(inp,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))))
                    .stroke_attr(huiyu_gui_graphics::attr::StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(theme.primary_color))))));
            let mut t = Text::new((lx + 4.0) as i32, (ly + 2.0) as i32, self.link_draft.clone());
            t.font = Font::new(self.font_family.clone(), self.font_size);
            render.draw_shape(Shape::Text(ShapeAttr(t,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.input_fg_color))))));
        }

        // ---- 内容行 ----
        let layout = self.build_layout(render);
        // 捕获逐 char 边界屏幕坐标，供拖拽总线在无 render 时反算光标/选区包围盒。
        *self.dnd_positions.borrow_mut() = self.capture_positions(render, &layout);
        let text_x = self.content_text_x();
        let base_y = self.content_top() + self.padding_top - self.scroll_y;
        let content_bottom = self.y + self.height - border_w;

        // 选区端点
        let sel = self.selection_start.zip(self.selection_end).map(|(a, b)| if a <= b { (a, b) } else { (b, a) });

        let mut y = base_y;
        for l in &layout {
            if y + l.height < tb_y + self.toolbar_height { y += l.height; continue; }
            if y > content_bottom { break; }
            match &l.kind {
                LineKind::Image(anchor) => {
                    if let Some(img) = self.image_at(*anchor)
                        && let Some(ref data) = img.data {
                            let ix = text_x + l.x_offset;
                            let img_data = ImageData::new(Arc::clone(data), img.nat_w, img.nat_h, ix, y + 4.0, img.w, img.h);
                            render.draw_shape(Shape::Image(img_data));
                        }
                }
                LineKind::Table(anchor) => {
                    if let Some(tb) = self.table_at(*anchor) {
                        self.render_table(render, tb, text_x + l.x_offset, y + 4.0, content_clip.clone());
                    }
                }
                LineKind::Text { segs, prefix, prefix_w } => {
                    let line_x = text_x + l.x_offset;
                    let head_bold = self.para_at(l.para_idx).heading.is_some();
                    let base = self.base_size_for(self.para_at(l.para_idx));
                    // 前缀（项目符号/编号）
                    if !prefix.is_empty() {
                        let mut pt = Text::new(line_x as i32, y as i32, prefix.clone());
                        pt.font = Font::new(self.font_family.clone(), base);
                        render.draw_shape(Shape::Text(ShapeAttr(pt,
                            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.foreground_color)))
                                .clip_mask(content_clip.clone()))));
                    }
                    for sg in segs {
                        if sg.text.is_empty() { continue; }
                        let sx = line_x + prefix_w + sg.x;
                        // 背景高亮色（先绘，铺于行高矩形内）
                        if let Some(bg) = sg.style.bg_color {
                            let r = Rectangle::new(sx as i32, y as i32, sg.width.max(1.0) as i32, l.height as i32);
                            render.draw_shape(Shape::Rectangle(ShapeAttr(r,
                                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg)))
                                    .clip_mask(content_clip.clone()))));
                        }
                        let color = match sg.style.color {
                            Some(c) => c,
                            None if sg.style.link.is_some() => theme.primary_color,
                            None => self.foreground_color,
                        };
                        let mut font = Font::new(sg.family.clone(), sg.size);
                        font.weight = if sg.style.bold || head_bold { FontWeight::Bold } else { FontWeight::Normal };
                        font.style = if sg.style.italic { FontStyle::Italic } else { FontStyle::Normal };
                        let mut t = Text::new(sx as i32, y as i32, sg.text.clone());
                        t.font = font;
                        render.draw_shape(Shape::Text(ShapeAttr(t,
                            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)))
                                .clip_mask(content_clip.clone()))));
                        // 下划线 / 删除线（手绘细矩形）
                        if sg.style.underline {
                            let uy = y + sg.size * 1.05;
                            let r = Rectangle::new(sx as i32, uy as i32, sg.width.max(1.0) as i32, 1);
                            render.draw_shape(Shape::Rectangle(ShapeAttr(r,
                                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)))
                                    .clip_mask(content_clip.clone()))));
                        }
                        if sg.style.strike {
                            let sy = y + sg.size * 0.55;
                            let r = Rectangle::new(sx as i32, sy as i32, sg.width.max(1.0) as i32, 1);
                            render.draw_shape(Shape::Rectangle(ShapeAttr(r,
                                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)))
                                    .clip_mask(content_clip.clone()))));
                        }
                    }
                    // 选区高亮
                    if let Some((lo, hi)) = sel {
                        let s = l.line_start(&self.text);
                        let e = line_end(l, &self.text);
                        let a = lo.max(s);
                        let b = hi.min(e);
                        if a < b {
                            let xa = self.line_char_x(l, a, render).unwrap_or(line_x + prefix_w);
                            let xb = self.line_char_x(l, b, render).unwrap_or(line_x + prefix_w);
                            if xb > xa {
                                let r = Rectangle::new(xa as i32, y as i32, (xb - xa) as i32, l.height as i32);
                                render.draw_shape(Shape::Rectangle(ShapeAttr(r,
                                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.selection_color)))
                                        .clip_mask(content_clip.clone()))));
                            }
                        }
                    }
                }
            }
            y += l.height;
        }

        // ---- 空内容占位符 ----
        if self.text.is_empty() && !self.link_mode {
            let mut t = Text::new(text_x as i32, base_y as i32, self.placeholder.clone());
            t.font = Font::new(self.font_family.clone(), self.font_size);
            render.draw_shape(Shape::Text(ShapeAttr(t,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.placeholder_color)))
                    .clip_mask(content_clip.clone()))));
        }

        // ---- 光标 ----
        if self.is_focused && !self.link_mode
            && let Some((cx, cy)) = self.char_point(self.cursor, render)
                && cy >= tb_y + self.toolbar_height && cy <= content_bottom {
                    // 光标隐藏时以「解析后纯色底」擦除（渐变取首色标）。
                    let erase_color = self.background_color.as_ref()
                        .map(|cs| cs.unwrap_or_color(theme.input_bg_normal))
                        .unwrap_or(theme.input_bg_normal);
                    let col = if self.cursor_visible.get() { self.cursor_color } else { erase_color };
                    let r = Rectangle::new(cx as i32, cy as i32, 2, self.line_h() as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(r,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(col)))
                            .clip_mask(content_clip.clone()))));
                }

        // ---- IME 预编辑文本（画在光标处） ----
        if self.is_focused
            && let Some(pre) = self.ime_preedit.as_ref()
                && let Some((cx, cy)) = self.char_point(self.cursor, render)
                    && cy >= tb_y + self.toolbar_height && cy <= content_bottom {
                        let mut t = Text::new(cx as i32, cy as i32, pre.clone());
                        t.font = Font::new(self.font_family.clone(), self.font_size);
                        render.draw_shape(Shape::Text(ShapeAttr(t,
                            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.foreground_color)))
                                .clip_mask(content_clip.clone()))));
                    }

        // ---- 颜色选择面板（置于最后，覆盖在内容之上） ----
        if self.color_picker.is_some() {
            let (px, py, pw, ph) = self.picker_rect();
            let panel = Rectangle::new(px as i32, py as i32, pw as i32, ph as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(panel,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))))
                    .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(theme.border_color))))));
            let cw = SWATCH + SWATCH_PAD;
            for i in 0..(PALETTE_RGB.len() + 1) {
                let r = i / PALETTE_COLS;
                let c = i % PALETTE_COLS;
                let sx = px + SWATCH_PAD + c as f32 * cw;
                let sy = py + SWATCH_PAD + r as f32 * cw;
                let cellr = Rectangle::new(sx as i32, sy as i32, SWATCH as i32, SWATCH as i32);
                if i == 0 {
                    render.draw_shape(Shape::Rectangle(ShapeAttr(cellr,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))))
                            .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(theme.border_color))))));
                    let slash = Line {
                        p1: Point::new((sx + 3.0) as i32, (sy + SWATCH - 3.0) as i32),
                        p2: Point::new((sx + SWATCH - 3.0) as i32, (sy + 3.0) as i32),
                        width: 1.5,
                        color: Color::rgb(200, 60, 60),
                    };
                    render.draw_shape(Shape::Line(ShapeAttr(slash,
                        DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(Color::rgb(200, 60, 60)))))));
                } else {
                    let (rr, gg, bb) = PALETTE_RGB[i - 1];
                    render.draw_shape(Shape::Rectangle(ShapeAttr(cellr,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(rr, gg, bb))))
                            .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(Color::rgba(0, 0, 0, 30)))))));
                }
            }
        }

        // ---- 工具栏下拉菜单（置于颜色面板之后、滚动条之前，覆盖内容层） ----
        if self.open_menu.is_some() {
            self.render_open_menu(render);
        }

        // ---- 滚动条 ----
        let content_h = self.content_height(render);
        let vis = self.visible_height();
        // 刷新最大滚动范围缓存：供无 render 上下文的滚轮/帧驱动路径钳上界（同 TextArea）
        self.max_scroll_cache.set((content_h - vis).max(0.0));
        if content_h > vis {
            let scrollbar_w = 6.0;
            let sbx = self.x + self.width - scrollbar_w - 4.0;
            let track_top = self.content_top() + self.padding_top;
            let thumb_h = (vis / content_h * vis).max(20.0);
            let max_scroll = content_h - vis;
            let thumb_y = track_top + if max_scroll > 0.0 { self.scroll_y / max_scroll * (vis - thumb_h) } else { 0.0 };
            let track = Rectangle::new(sbx as i32, track_top as i32, scrollbar_w as i32, vis as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(track,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(80, 80, 90, 60))))
                    .clip_mask(content_clip.clone()))));
            let thumb = Rectangle::new(sbx as i32, thumb_y as i32, scrollbar_w as i32, thumb_h as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(thumb,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(120, 120, 130))))
                    .clip_mask(content_clip))));
        }
    }

    fn set_position(&mut self, x: f32, y: f32) { self.x = x; self.y = y; }
    fn set_size(&mut self, width: f32, height: f32) { self.width = width; self.height = height; }
    fn get_position(&self) -> (f32, f32) { (self.x, self.y) }
    fn get_size(&self) -> (f32, f32) { (self.width, self.height) }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // value/text 需反转义 \n 并走 set_text（同步光标/选区）；其余属性交宏与公共处理
        match attr_name {
            "value" | "text" => {
                let v = value.replace("\\n", "\n");
                self.set_text(&v);
                return;
            }
            _ => {}
        }
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// §76 回归：TB_SPECS 里的每个按钮索引都必须指向一个真实存在的 TB_* 常量；
    /// 且不存在「声明了常量却不在工具栏表里」的死按钮（防止再留 TB_LIST_TODO/TB_FULL 这类空壳）。
    #[test]
    fn toolbar_specs_and_constants_are_consistent() {
        let declared = [
            TB_H1, TB_FONTSIZE, TB_FONTFAM, TB_BOLD, TB_ITALIC, TB_UNDERLINE, TB_STRIKE,
            TB_COLOR, TB_HILITE, TB_LIST_BULLET, TB_LIST_ORDERED, TB_ALIGN_LEFT,
            TB_ALIGN_CENTER, TB_ALIGN_RIGHT, TB_ALIGN_JUSTIFY, TB_LINK, TB_IMAGE, TB_TABLE,
            TB_CODE, TB_QUOTE, TB_UNDO, TB_REDO,
        ];
        // 表内索引全部是已声明常量
        for spec in TB_SPECS {
            assert!(declared.contains(&spec.idx), "TB_SPECS 含未声明的按钮索引 {}", spec.idx);
        }
        // 已声明常量全部出现在表里（无死按钮）
        for idx in declared {
            assert!(TB_SPECS.iter().any(|s| s.idx == idx), "TB_* 常量 {} 未出现在工具栏表", idx);
        }
    }

    #[test]
    fn m41_rich_rebuild_keeps_document_style_and_undo() {
        let mut old = RichEditor::new();
        old.set_text("中文");
        old.push_history();
        old.text.push('字');
        old.typing_style.bold = true;
        old.cursor = 2;
        old.selection_start = Some(0);
        old.selection_end = Some(2);
        old.set_focused(true);
        old.scroll_y = 35.0;
        let mut fresh = RichEditor::new();
        fresh.restore_runtime_state(old.runtime_state_snapshot(&[]).unwrap());
        assert_eq!(fresh.text, "中文字");
        assert_eq!((fresh.cursor, fresh.selection_start, fresh.selection_end), (2, Some(0), Some(2)));
        assert!(fresh.typing_style.bold && fresh.is_focused && fresh.cursor_visible.get());
        assert_eq!(fresh.scroll_y, 35.0);
        fresh.undo();
        assert_eq!(fresh.text, "中文");
    }

    #[test]
    fn m41_rich_bound_document_and_history_belong_to_model() {
        for attr in ["text", "value"] {
            let mut old = RichEditor::new();
            old.set_text("原来的长内容");
            old.push_history();
            old.selection_start = Some(3);
            old.selection_end = Some(6);
            let mut fresh = RichEditor::new();
            fresh.set_attr(attr, "新");
            fresh.restore_runtime_state(old.runtime_state_snapshot(&[attr.into()]).unwrap());
            assert_eq!(fresh.text, "新");
            assert_eq!((fresh.cursor, fresh.selection_start, fresh.selection_end), (1, Some(1), Some(1)));
            assert!(fresh.undo_stack.is_empty() && fresh.redo_stack.is_empty());
        }
    }

    /// 构造一个单可视行、可无 render 反算光标的 RichEditor：手动播种 `dnd_positions`（绕过 `render` 测宽）。
    /// 行首屏幕 x = `x + 9`（padding 8 + border 1），第 i 个插入位屏 x = `x + 9 + i*char_w`。
    fn rich_ta(text: &str, x: f32, char_w: f32) -> RichEditor {
        let mut re = RichEditor::new();
        re.x = x;
        re.y = 0.0;
        re.width = 400.0;
        re.height = 300.0;
        re.border_width = Some(1.0);
        re.padding_left = 8.0;
        re.padding_top = 6.0;
        re.toolbar_height = 68.0;
        re.font_size = 14.0;
        re.line_height = 1.5;
        re.scroll_y = 0.0;
        re.text = text.to_string();
        re.cursor = 0;
        let text_x = re.content_text_x();
        let base_y = re.content_top() + re.padding_top - re.scroll_y;
        let lh = re.line_h();
        let n = text.chars().count();
        let positions: Vec<(f32, f32, f32)> =
            (0..=n).map(|i| (text_x + i as f32 * char_w, base_y, lh)).collect();
        re.dnd_positions = RefCell::new(positions);
        re
    }

    /// 行中部屏幕 y（落在 base_y 行带内）。
    fn mid_y(re: &RichEditor) -> f32 {
        let base_y = re.content_top() + re.padding_top - re.scroll_y;
        base_y + re.line_h() * 0.5
    }

    /// 命中：仅当按下落在非空选区内才报拖拽源，区外/无选区均不报。
    #[test]
    fn hit_drag_item_only_inside_selection() {
        let mut ta = rich_ta("abcde", 0.0, 10.0);
        ta.selection_start = Some(1);
        ta.selection_end = Some(4); // "bcd"，选区屏 x 范围 [19, 49]
        let y = mid_y(&ta);
        let hit = Widget::hit_drag_item(&ta, 30.0, y).expect("区内应按为选区源");
        assert_eq!(hit.1, "bcd");
        assert!(Widget::hit_drag_item(&ta, 5.0, y).is_none());
        let ta2 = rich_ta("abcde", 0.0, 10.0);
        assert!(Widget::hit_drag_item(&ta2, 30.0, mid_y(&ta2)).is_none());
    }

    /// 同源移动：选区 "bcd" 拖到首部→"bcdae"，拖到尾部→"aebcd"。
    #[test]
    fn same_widget_move_forward_and_backward() {
        let mut ta = rich_ta("abcde", 0.0, 10.0);
        ta.selection_start = Some(1);
        ta.selection_end = Some(4);
        let y = mid_y(&ta);
        assert_eq!(ta.dnd_auto_drop(None, 9.0, y), DndAuto::Restructured);
        assert_eq!(ta.text, "bcdae");
        assert!(ta.selection_start.is_none() && ta.selection_end.is_none(), "移动后应清选区");

        let mut tb = rich_ta("abcde", 0.0, 10.0);
        tb.selection_start = Some(1);
        tb.selection_end = Some(4);
        let yb = mid_y(&tb);
        assert_eq!(tb.dnd_auto_drop(None, 59.0, yb), DndAuto::Restructured);
        assert_eq!(tb.text, "aebcd");
    }

    /// 落点落在选区内部→自我移动无意义，不接管。
    #[test]
    fn same_widget_drop_inside_selection_is_ignored() {
        let mut ta = rich_ta("abcde", 0.0, 10.0);
        ta.selection_start = Some(1);
        ta.selection_end = Some(4);
        let y = mid_y(&ta);
        assert_eq!(ta.dnd_auto_drop(None, 29.0, y), DndAuto::Ignored);
        assert_eq!(ta.text, "abcde", "不接管时文本不动");
    }

    /// 跨控件插入（复制）：在落点光标处插入拖来的文字。
    #[test]
    fn cross_widget_insert_at_caret() {
        let mut ta = rich_ta("XY", 200.0, 10.0); // 行首屏 x = 209
        let y = mid_y(&ta);
        assert!(ta.dnd_insert_text("bcd", 219.0, y), "应插入并返回需重绘");
        assert_eq!(ta.text, "XbcdY");
        assert!(ta.dnd_accepts_text());
    }

    /// 只读保护：只读框既不同源移动也不同跨控件插入。
    #[test]
    fn readonly_blocks_text_drag() {
        let mut ta = rich_ta("abcde", 0.0, 10.0);
        ta.is_readonly = true;
        ta.selection_start = Some(1);
        ta.selection_end = Some(4);
        let y = mid_y(&ta);
        assert_eq!(ta.dnd_auto_drop(None, 9.0, y), DndAuto::Ignored);
        assert!(!ta.dnd_insert_text("zz", 9.0, y));
        assert_eq!(ta.text, "abcde");
    }

    #[test]
    fn table_merge_resolves_anchor_and_rejects_overlap() {
        let mut tb = TableBlock::new(0, 3, 3, 20.0);
        *tb.cell_mut(1, 1).unwrap() = "附注".into();
        assert!(tb.merge_cells(0, 0, 2, 2), "合法合并应成功");
        assert_eq!(tb.resolve_cell(1, 1), (0, 0), "被覆盖格焦点回落到锚点");
        assert_eq!(tb.cell(0, 0), "附注", "被吞并格文本以换行并入锚点");
        assert!(!tb.merge_cells(1, 1, 2, 2), "与既有合并区重叠应拒绝");
        assert!(!tb.merge_cells(2, 2, 2, 2), "越界合并应拒绝");
        assert_eq!(tb.resolve_cell(2, 2), (2, 2));
    }

    #[test]
    fn table_column_weights_drive_pixel_widths() {
        let mut tb = TableBlock::new(0, 1, 3, 20.0);
        assert!(tb.set_col_boundary(1, 60.0, 40.0));
        assert!(tb.set_col_boundary(2, 40.0, 100.0));
        let w = tb.col_pixel_widths(200.0);
        assert_eq!(w.len(), 3);
        assert!((w[0] - 60.0).abs() < 0.01);
        assert!((w[1] - 40.0).abs() < 0.01);
        assert!((w[2] - 100.0).abs() < 0.01);
        assert!(!tb.set_col_boundary(0, 1.0, 1.0), "边界 0 不是可拖拽竖线");
    }

    #[test]
    fn cell_enter_inserts_newline_without_moving_document_cursor() {
        let mut ed = RichEditor::new();
        ed.insert_table(2, 2);
        let anchor = ed.table_focus.unwrap().0;
        let doc_cursor = ed.cursor;
        ed.handle_char_input('a');
        ed.handle_key("Enter", Default::default());
        ed.handle_char_input('b');
        assert_eq!(ed.table_at(anchor).unwrap().cell(0, 0), "a\nb", "单元格内应支持换行");
        assert_eq!(ed.cursor, doc_cursor, "单元格编辑不得移动主文档光标");
    }

    #[test]
    fn column_drag_state_can_begin_and_end() {
        let mut ed = RichEditor::new();
        ed.insert_table(2, 2);
        let anchor = ed.table_focus.unwrap().0;
        ed.begin_col_drag(anchor, 1);
        assert_eq!(ed.table_col_drag, Some((anchor, 1)));
        assert!(ed.end_col_drag());
        assert!(ed.table_col_drag.is_none());
        assert!(!ed.end_col_drag());
    }

}

