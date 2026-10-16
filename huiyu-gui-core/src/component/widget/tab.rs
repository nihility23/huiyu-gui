//! Tab 选项卡组件模块
//! 支持多标签页切换，通过 UI 文件定义标签页，支持子组件布局

use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::polyline::Polyline;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};

use crate::component::widget::widget_trait::{Widget, Clickable, WidgetPtr};
use crate::operation::hoverable::Hoverable;
use std::cell::RefCell;
use std::collections::HashMap;

// ========== 标签条（卡片式）几何常量 ==========
/// 卡片与标签条上下边距（浮动药丸效果）
const TAB_INSET_Y: f32 = 6.0;
/// 相邻卡片之间的水平间隙
const TAB_GAP: f32 = 4.0;
/// closable 时每个标签右侧 × 关闭按钮区宽度
const TAB_CLOSE_W: f32 = 20.0;
/// addable 时末尾 + 添加按钮宽度
const TAB_ADD_W: f32 = 30.0;
/// 标签文字字号
const TAB_FONT: f32 = 13.0;
/// 标签条溢出时叠加的横向滚动条高度（贴条带底缘细条，不占布局）
const TAB_STRIP_SB_H: f32 = 4.0;

/// 构造未选中标签的“开口”边框折线点序列：左竖边 → 顶部圆角 → 右竖边，**不含底边**。
/// 底边交由头部基线（分隔线）承担，避免居中描边在基线下方再画一条错位的“下边框”。
fn open_top_border_points(x: f32, y: f32, w: f32, bottom_y: f32, r: f32) -> Vec<Point> {
    let r = r.min((w * 0.5).max(0.0)).min((bottom_y - y).max(0.0));
    let mut pts: Vec<Point> = Vec::new();
    pts.push(Point::new(x.round() as i32, bottom_y.round() as i32)); // 左下（开口端点）
    pts.push(Point::new(x.round() as i32, (y + r).round() as i32)); // 左竖边至左上弧起点
    let steps = 5i32;
    // 左上角圆弧：180° → 270°
    for s in 1..=steps {
        let a = std::f32::consts::PI + std::f32::consts::FRAC_PI_2 * (s as f32 / steps as f32);
        pts.push(Point::new(((x + r) + r * a.cos()).round() as i32, ((y + r) + r * a.sin()).round() as i32));
    }
    // 顶边至右上弧起点
    pts.push(Point::new((x + w - r).round() as i32, y.round() as i32));
    // 右上角圆弧：270° → 360°
    for s in 1..=steps {
        let a = std::f32::consts::PI * 1.5 + std::f32::consts::FRAC_PI_2 * (s as f32 / steps as f32);
        pts.push(Point::new(((x + w - r) + r * a.cos()).round() as i32, ((y + r) + r * a.sin()).round() as i32));
    }
    pts.push(Point::new((x + w).round() as i32, bottom_y.round() as i32)); // 右下（开口端点）
    pts
}

/// 标签条点击命中结果
#[derive(Debug, Clone)]
pub enum TabStripAction {
    /// 未命中标签条（应转发内容区点击）
    Ignored,
    /// 点中标签主体（携带索引，选中态可能变化）
    Selected(usize),
    /// 点击 × 关闭了某标签（索引 + 原标题）
    Closed(usize, String),
    /// 点击 + 新增了标签（新索引 + 标题）
    Added(usize, String),
    /// 按中标签条溢出滚动条滑块（进入拖拽，无业务语义事件）
    StripThumb,
}

/// 标签条视觉风格
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabStyle {
    /// 圆角卡片 / 浏览器标签风格（默认）
    Card,
    /// 无边框下划线风格：纯文字标签 + 选中项底部主色下划线 + 标签条底部分隔线
    Line,
}

/// 缓存的布局位置信息
struct CachedLayout {
    /// 计算布局时的 Tab 宽度（用于判断是否需要重新计算）
    tab_width: f32,
    /// 计算布局时的内容区高度
    content_h: f32,
    /// 计算布局时 Tab 的 y 坐标（内容位置以此为基准烘焙）。
    /// 当外层 ScrollView 滚动改变 self.y 时，据此算出位移量整体平移内容，
    /// 使标签页内容随外层滚动条一起移动（否则内容会钉在构建时的旧位置）。
    built_y: f32,
    /// 每个子组件的 (x, y, width, height, component_id)
    positions: Vec<(f32, f32, f32, f32, u64)>,
}

/// 缓存的子组件信息
struct CachedWidget {
    /// 组件在模板中的 id（用于匹配）
    template_id: u64,
    /// 组件 tag
    tag: String,
    /// widget 实例
    widget: WidgetPtr,
    /// @click 回调 handler 名称
    click_handler: Option<String>,
    /// 缓存的 x 坐标
    x: f32,
    /// 缓存的 y 坐标
    y: f32,
    /// 缓存的宽度
    width: f32,
    /// 缓存的高度
    height: f32,
}

/// 单个标签页定义
pub struct TabPage {
    /// 标签页标题
    pub title: String,
    /// 标签页内容模板（来自 UI 文件中的子组件）
    pub content_template: Option<Component>,
    /// 标签页宽度（根据标题文本自动计算）
    pub width: f32,
    /// 已创建的内容 widget 列表（用于交互，非容器模板的直接子组件）
    pub content_widgets: Vec<WidgetPtr>,
    /// content_widgets 中每个 widget 对应的 template_id（component.id）
    content_widget_ids: Vec<u64>,
    /// 所有叶子组件的缓存（交互+非交互），避免每帧 create_widget
    cached_widgets: Vec<CachedWidget>,
    /// 按 template_id 索引的缓存 map，加速查找
    cached_widget_map: HashMap<u64, WidgetPtr>,
    /// 缓存的布局位置（避免每帧重新计算）
    cached_layout: Option<CachedLayout>,
}

/// 渲染内容时使用的信息（避免持有 RefCell borrow）
enum ContentInfo {
    Widgets(Vec<WidgetPtr>),
    Template(Component),
    Title(String),
}

impl TabPage {
    pub fn new(title: &str) -> Self {
        let width = 20.0 + title.len() as f32 * 9.0; // padding + estimated text width
        Self {
            title: title.to_string(),
            content_template: None,
            width,
            content_widgets: Vec::new(),
            content_widget_ids: Vec::new(),
            cached_widgets: Vec::new(),
            cached_widget_map: HashMap::new(),
            cached_layout: None,
        }
    }
}

/// Tab 选项卡组件
pub struct TabControl {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    /// 标签页列表（使用 RefCell 以便在 render(&self) 中创建缓存 widget）
    pages: RefCell<Vec<TabPage>>,
    /// 当前选中的标签页索引
    pub selected_index: usize,
    /// 标签栏高度
    pub tab_height: f32,
    /// 标签页内边距
    pub tab_padding: f32,
    /// 是否获得焦点
    pub is_focused: bool,
    /// 当前悬停的标签索引
    pub hovered_tab: Option<usize>,
    /// 当前悬停的关闭按钮(×)所属标签索引
    pub hovered_close: Option<usize>,
    /// 添加按钮(+)是否悬停
    pub hovered_add: bool,
    /// 是否可关闭（每个标签显示 × 删除按钮，默认 false）
    pub closable: bool,
    /// 是否可添加（末尾显示 + 按钮，默认 false）
    pub addable: bool,
    /// 标签条视觉风格（Card 卡片 / Line 无边框下划线），默认 Card
    pub tab_style: TabStyle,
    /// 是否按下
    is_pressed: bool,

    /// 背景颜色
    pub background_color: Option<ColorStyle>,
    /// 边框颜色
    pub border_color: Option<String>,
    /// 边框宽度
    pub border_width: Option<f32>,
    /// 边框圆角
    pub border_radius: f32,
    /// 内容区域滚动偏移
    pub scroll_offset: f32,
    /// 标签条横向滚动偏移（px，>0 表示左侧有该宽度量的标签被滚出视口）。
    /// 仅当标签条总宽超出 Tab 宽度时可增大；命中/绘制均按此偏移折算。
    pub strip_scroll: f32,
    /// 标签条溢出滚动条滑块是否正在拖拽
    is_strip_dragging: bool,
    /// 滚动条滑块拖拽按下点相对滑块左缘的偏移（px）
    strip_drag_grab_x: f32,
    /// 内容 widget（ContentInfo::Widgets 路径）构建时 Tab 的 y 坐标。
    /// 构建时把内容位置烘焙为当时的绝对 content_y；外层 ScrollView 滚动会改变 self.y，
    /// 渲染时按 (self.y - content_built_y) 平移这些 widget，使内容随外层滚动一起移动。
    content_built_y: std::cell::Cell<f32>,
    /// 内容实际高度（用于判断是否需要滚动条）
    pub content_total_height: f32,
    /// 页面模板子树的「继承底色来源」映射（component.id → BgSource）。
    /// 以 TabControl 自身 background-color 为种子沿当前页模板计算，供内部无显式底色 Label 注入。
    inner_bg_map: RefCell<HashMap<u64, crate::component::widget::label::BgSource>>,
}

impl TabControl {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            pages: RefCell::new(Vec::new()),
            selected_index: 0,
            tab_height: 36.0,
            tab_padding: 16.0,
            is_focused: false,
            hovered_tab: None,
            hovered_close: None,
            hovered_add: false,
            closable: false,
            addable: false,
            tab_style: TabStyle::Card,
            is_pressed: false,
            background_color: None,
            border_color: None,
            border_width: None,
            border_radius: 0.0,
            scroll_offset: 0.0,
            strip_scroll: 0.0,
            is_strip_dragging: false,
            strip_drag_grab_x: 0.0,
            content_built_y: std::cell::Cell::new(y),
            content_total_height: 0.0,
            inner_bg_map: RefCell::new(HashMap::new()),
        }
    }

    /// 添加标签页
    pub fn add_page(&mut self, title: &str) -> usize {
        let pages = self.pages.get_mut();
        let index = pages.len();
        pages.push(TabPage::new(title));
        index
    }

    /// 添加带模板的标签页
    pub fn add_page_with_template(&mut self, title: &str, template: Component) -> usize {
        let pages = self.pages.get_mut();
        let index = pages.len();
        let mut page = TabPage::new(title);
        page.content_template = Some(template);
        pages.push(page);
        index
    }

    /// 选择标签页
    pub fn select_page(&mut self, index: usize) {
        if index < self.pages.borrow().len() && index != self.selected_index {
            self.selected_index = index;
            // 横向滚出视口的标签被程序化选中时，滚动标签条使其可见
            self.ensure_strip_visible(index);
        }
    }

    /// 获取标签页数量
    pub fn get_page_count(&self) -> usize {
        self.pages.borrow().len()
    }

    /// 获取当前选中标签标题
    pub fn get_selected_title(&self) -> Option<String> {
        self.pages.borrow().get(self.selected_index).map(|p| p.title.clone())
    }

    /// 计算第 i 个标签卡片的左边界与槽位宽（与渲染几何一致）。
    /// 返回 (card_left, card_right)；若越界返回 None。
    fn slot_bounds(&self, page: &TabPage, x_offset: f32) -> (f32, f32) {
        let slot_w = page.width + if self.closable { TAB_CLOSE_W } else { 0.0 };
        let card_left = x_offset + TAB_GAP * 0.5;
        (card_left, card_left + slot_w)
    }

    /// 标签卡片总宽（不含 + 按钮）：所有卡片槽位 + 间隙。
    fn strip_pages_width(&self) -> f32 {
        let pages = self.pages.borrow();
        pages
            .iter()
            .map(|p| p.width + if self.closable { TAB_CLOSE_W } else { 0.0 } + TAB_GAP)
            .sum()
    }

    /// 溢出时 + 按钮是否钉在条带右缘：addable 且「卡片总宽 + 按钮宽」超出可视宽（即会出现横向滚动条）。
    /// 钉住后按钮不再随标签条滚动滚出视口，标签可视区相应让出按钮宽度（同 Table 锁定列语义）。
    fn strip_add_pinned(&self) -> bool {
        self.addable && self.strip_pages_width() + TAB_ADD_W > self.width
    }

    /// 标签条可视区宽度：+ 钉住时让出按钮宽与其前间隙，否则为整个 Tab 宽度。
    fn strip_viewport_width(&self) -> f32 {
        if self.strip_add_pinned() {
            (self.width - TAB_ADD_W - TAB_GAP).max(0.0)
        } else {
            self.width
        }
    }

    /// 标签条内容总宽右界（含未钉住的 + 按钮），用于 mx 右边界判定。
    fn strip_right_edge(&self) -> f32 {
        let mut x = self.x + self.strip_pages_width();
        if self.addable && !self.strip_add_pinned() {
            x += TAB_ADD_W;
        }
        x
    }

    /// 标签条可横向滚动的最大偏移：卡片总宽超出可视区的部分。
    fn strip_max_scroll(&self) -> f32 {
        (self.strip_pages_width() - self.strip_viewport_width()).max(0.0)
    }

    /// 标签条是否处于溢出可横向滚动状态：供宿主滚轮派发判定——溢出时条带内滚轮归标签条，
    /// 不再穿透给外层 ScrollView。
    pub fn strip_can_hscroll(&self) -> bool {
        self.strip_max_scroll() > 0.0
    }

    /// 按偏移量推动标签条（正值=向右露出更多右侧标签），钳制后返回是否发生变化。
    pub fn strip_scroll_by(&mut self, delta: f32) -> bool {
        let before = self.strip_scroll;
        self.strip_scroll = (self.strip_scroll + delta).clamp(0.0, self.strip_max_scroll());
        (self.strip_scroll - before).abs() > 0.01
    }

    /// 重建（resize/reload）后恢复标签条横向位置：按新 Tab 宽度下的溢出量钳制。
    /// 否则窗口最大化/还原一次，刚滚到可见的尾部标签（及钉住的 + 按钮前的视口）会弹回第一个标签。
    pub fn restore_strip_scroll(&mut self, offset: f32) {
        if offset <= 0.0 {
            return;
        }
        self.strip_scroll = offset.clamp(0.0, self.strip_max_scroll());
    }

    /// 标签条带内滚轮（winit 约定：正值=向上/向右）。触控板横向增量优先，
    /// 否则用纵向滚轮映射横向：下滚=右移。返回是否发生变化（调用方据此标脏重绘）。
    pub fn handle_strip_wheel(&mut self, delta_x: f32, delta_y: f32) -> bool {
        let amount = if delta_x.abs() >= delta_y.abs() { delta_x } else { -delta_y };
        self.strip_scroll_by(amount)
    }

    /// 标签条溢出滚动条轨道（叠加贴条带底缘，不占布局）：(x, y, w)。
    /// 轨道只跨可视区（+ 钉住时让出按钮区），与标签裁剪区一致。
    fn strip_sb_track(&self) -> (f32, f32, f32) {
        let vw = self.strip_viewport_width();
        (self.x + 2.0, self.y + self.tab_height - TAB_STRIP_SB_H, (vw - 4.0).max(0.0))
    }

    /// 溢出滚动条滑块几何 (x, w)；无溢出时返回 None。
    /// 滑块宽 = 可视区占比，轨道长恒为可视宽（strip_max_scroll 已含溢出量）。
    fn strip_sb_thumb(&self) -> Option<(f32, f32)> {
        let max = self.strip_max_scroll();
        if max <= 0.0 || self.width <= 0.0 {
            return None;
        }
        let (track_x, _, track_w) = self.strip_sb_track();
        let vw = self.strip_viewport_width();
        let tw = (vw / (vw + max) * track_w).max(24.0).min(track_w);
        let tx = track_x + if track_w > tw { (self.strip_scroll / max) * (track_w - tw) } else { 0.0 };
        Some((tx, tw))
    }

    /// 按下是否命中标签条溢出滚动条（滑块或轨道带，my 须落在条带底部滚动条行）。
    /// 命中则进入拖拽：按下点吸附到滑块左缘并记录抓取偏移。
    fn begin_strip_thumb_drag(&mut self, mx: f32, my: f32) -> bool {
        if self.strip_max_scroll() <= 0.0 {
            return false;
        }
        let ty = self.y + self.tab_height - TAB_STRIP_SB_H;
        // 仅响应条带底部滚动条行（含 1px 上容差），不抢走卡片主体的选中点击
        if my < ty - 1.0 {
            return false;
        }
        if mx < self.x || mx > self.x + self.strip_viewport_width() {
            return false;
        }
        if let Some((tx, tw)) = self.strip_sb_thumb() {
            self.is_strip_dragging = true;
            self.strip_drag_grab_x = (mx - tx).clamp(0.0, tw);
            self.strip_scroll_to_screen_x(mx);
        }
        self.is_strip_dragging
    }

    /// 屏幕 x 映射为标签条滚动偏移：以该点为滑块抓取点，滑块左缘跟随指针。
    fn strip_scroll_to_screen_x(&mut self, mx: f32) {
        let max = self.strip_max_scroll();
        if max <= 0.0 {
            self.strip_scroll = 0.0;
            return;
        }
        let (track_x, _, track_w) = self.strip_sb_track();
        if let Some((_, tw)) = self.strip_sb_thumb() {
            let span = (track_w - tw).max(1.0);
            let ratio = ((mx - track_x - self.strip_drag_grab_x) / span).clamp(0.0, 1.0);
            self.strip_scroll = ratio * max;
        }
    }

    /// 溢出滚动条滑块是否正在拖拽（供宿主派发拖拽/抬起路径判定）。
    pub fn is_strip_dragging(&self) -> bool {
        self.is_strip_dragging
    }

    /// 滚动条滑块拖拽（registry/ScrollView 拖拽路径转发）：返回偏移是否变化。
    pub fn handle_strip_drag(&mut self, mx: f32) -> bool {
        if !self.is_strip_dragging {
            return false;
        }
        let before = self.strip_scroll;
        self.strip_scroll_to_screen_x(mx);
        (self.strip_scroll - before).abs() > 0.01
    }

    /// 结束滚动条滑块拖拽（鼠标抬起），返回此前是否正在拖拽。
    pub fn end_strip_drag(&mut self) -> bool {
        let was = self.is_strip_dragging;
        self.is_strip_dragging = false;
        was
    }

    /// 绘制标签条溢出横向滚动条（叠加于条带底缘，Card/Line 风格共用）：
    /// 仅标签总宽溢出时出现；半透明轨道底 + 实心滑块，与 List/Table 滚动条观感一致。
    fn render_strip_scrollbar(&self, render: &mut dyn Render) {
        let max = self.strip_max_scroll();
        if max <= 0.0 || self.width <= 0.0 {
            return;
        }
        let theme = crate::theme::get_theme();
        let (_, ty, _) = self.strip_sb_track();
        let track = Rectangle::new(self.x as i32, ty as i32, self.strip_viewport_width() as i32, TAB_STRIP_SB_H as i32);
        let track_color = Color::rgba(
            theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 22);
        let track_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(track_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(track, track_attr)));
        if let Some((tx, tw)) = self.strip_sb_thumb() {
            let thumb = Rectangle::new(tx as i32, (ty + 1.0) as i32, tw as i32, (TAB_STRIP_SB_H - 2.0).max(2.0) as i32);
            let thumb_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.list_scrollbar_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(thumb, thumb_attr)));
        }
    }

    /// 绘制 + 按钮（addable）于指定左边界：Card 风格带底色 + 描边卡片，Line 风格仅纯文字。
    /// 未溢出时由流内（最后一张标签之后）调用；溢出钉住时在标签条裁剪区之外调用，
    /// 使其不被滚出的卡片遮盖、也不随标签条滚动。
    fn render_add_button(&self, render: &mut dyn Render, x_left: f32, card: bool, card_y: f32, card_h: f32) {
        let theme = crate::theme::get_theme();
        if card {
            let radius = ((card_h * 0.5).min(5.0)) as i32;
            let unsel_radius = Radius::new(Unit::Px(radius), Unit::Px(radius), Unit::Px(0), Unit::Px(0));
            let add_fill = if self.hovered_add { theme.surface_color } else { theme.background_color };
            let add_border = if self.hovered_add { theme.primary_color } else { theme.border_color };
            let fill_rect = Rectangle::new_with_radius(x_left as i32, card_y as i32, TAB_ADD_W as i32, card_h as i32, unsel_radius);
            render.draw_shape(Shape::Rectangle(ShapeAttr(fill_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(add_fill))))));
            let stroke_rect = Rectangle::new_with_radius(x_left as i32, card_y as i32, TAB_ADD_W as i32, card_h as i32, unsel_radius);
            render.draw_shape(Shape::Rectangle(ShapeAttr(stroke_rect,
                DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(add_border))))));
        }
        let acol = if self.hovered_add {
            theme.primary_color
        } else {
            Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 200)
        };
        let gs = 16.0_f32;
        let gx = x_left + TAB_ADD_W * 0.5 - gs * 0.5;
        let gy = self.y + (self.tab_height - gs) / 2.0;
        let pt = Text::new(gx as i32, gy as i32, "+".to_string())
            .with_font(Font::new(theme.font_family.clone(), gs));
        render.draw_shape(Shape::Text(ShapeAttr(pt,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(acol))))));
    }

    /// 确保第 index 个标签卡片在标签条视口内（不足则最小滚动量对齐左/右缘）。
    fn ensure_strip_visible(&mut self, index: usize) {
        let max = self.strip_max_scroll();
        if max <= 0.0 {
            self.strip_scroll = 0.0;
            return;
        }
        let (left, right) = 'find: {
            let pages = self.pages.borrow();
            let mut acc = 0.0f32; // 相对 self.x 的内容空间偏移
            for (i, page) in pages.iter().enumerate() {
                let slot_w = page.width + if self.closable { TAB_CLOSE_W } else { 0.0 };
                if i == index {
                    break 'find (acc, acc + slot_w);
                }
                acc += slot_w + TAB_GAP;
            }
            // index 越界兜底：滚到条尾
            break 'find (acc, acc);
        };
        if left < self.strip_scroll {
            self.strip_scroll = left.clamp(0.0, max);
        } else if right > self.strip_scroll + self.strip_viewport_width() {
            self.strip_scroll = (right - self.strip_viewport_width()).clamp(0.0, max);
        }
    }

    /// 处理标签条点击：命中标签主体则选中；命中 × 则删除该页；命中 + 则追加新页。
    /// 横向滚动后屏幕 x 需加回 strip_scroll 折算为标签条内容空间 x 再命中。
    pub fn handle_mouse_pressed(&mut self, mx: f32, my: f32) -> TabStripAction {
        if my < self.y || my > self.y + self.tab_height
            || mx < self.x || mx > self.x + self.width {
            return TabStripAction::Ignored;
        }
        // 溢出时 + 按钮钉在条带右缘：按屏幕坐标直接命中，优先于滚动条与标签卡片
        if self.strip_add_pinned() && mx >= self.x + self.width - TAB_ADD_W {
            let (idx, title) = self.append_page();
            return TabStripAction::Added(idx, title);
        }
        // 溢出滚动条优先于标签命中（滑块叠加在条带底缘，与卡片底部区域重叠）
        if self.begin_strip_thumb_drag(mx, my) {
            return TabStripAction::StripThumb;
        }
        let mx = mx + self.strip_scroll;
        if mx > self.strip_right_edge() {
            return TabStripAction::Ignored;
        }

        enum Hit { Sel(usize), Close(usize), Add, None }
        let mut hit = Hit::None;
        {
            let pages = self.pages.borrow();
            let mut x_offset = self.x;
            for (i, page) in pages.iter().enumerate() {
                let (card_left, card_right) = self.slot_bounds(page, x_offset);
                if mx >= card_left && mx <= card_right {
                    hit = if self.closable && mx >= card_left + page.width {
                        Hit::Close(i)
                    } else {
                        Hit::Sel(i)
                    };
                    break;
                }
                x_offset += page.width + if self.closable { TAB_CLOSE_W } else { 0.0 } + TAB_GAP;
            }
            if let Hit::None = hit {
                if self.addable && mx >= x_offset && mx <= x_offset + TAB_ADD_W {
                    hit = Hit::Add;
                }
            }
        }

        match hit {
            Hit::Sel(i) => {
                self.select_page(i);
                self.is_pressed = true;
                TabStripAction::Selected(i)
            }
            Hit::Close(i) => match self.remove_page_at(i) {
                Some(title) => TabStripAction::Closed(i, title),
                None => TabStripAction::Ignored,
            },
            Hit::Add => {
                let (idx, title) = self.append_page();
                TabStripAction::Added(idx, title)
            }
            Hit::None => TabStripAction::Ignored,
        }
    }

    /// 删除指定索引标签页，返回其原标题；同步收缩选中索引。同时失效悬停态。
    fn remove_page_at(&mut self, index: usize) -> Option<String> {
        let title = {
            let mut pages = self.pages.borrow_mut();
            if index >= pages.len() {
                return None;
            }
            pages.remove(index).title
        };
        let count = self.pages.borrow().len();
        if count == 0 {
            self.selected_index = 0;
        } else if index < self.selected_index {
            self.selected_index -= 1;
        } else if self.selected_index >= count {
            self.selected_index = count - 1;
        }
        self.hovered_tab = None;
        self.hovered_close = None;
        // 标签变少后可能不再溢出：回收超出可滚范围的偏移，避免视口空白
        self.strip_scroll = self.strip_scroll.min(self.strip_max_scroll());
        Some(title)
    }

    /// 追加一个默认标题的新标签页并选中，返回 (新索引, 标题)。
    fn append_page(&mut self) -> (usize, String) {
        let (idx, title) = {
            let mut pages = self.pages.borrow_mut();
            let title = format!("标签 {}", pages.len() + 1);
            pages.push(TabPage::new(&title));
            (pages.len() - 1, title)
        };
        self.selected_index = idx;
        self.hovered_tab = Some(idx);
        // 新增标签滚入视口
        self.ensure_strip_visible(idx);
        (idx, title)
    }

    /// 更新标签条悬停态（主体 / × / +），供固有方法与 Hoverable 共用。
    /// 屏幕 x 加回 strip_scroll 折算为标签条内容空间 x，与点击命中一致。
    fn update_strip_hover(&mut self, mx: f32, my: f32) {
        let mut h_tab = None;
        let mut h_close = None;
        let mut h_add = false;
        if my >= self.y && my <= self.y + self.tab_height
            && mx >= self.x && mx <= self.x + self.width {
            // 钉住的 + 按钮（溢出时）按屏幕坐标命中，不进内容空间折算
            let pinned_add = self.strip_add_pinned() && mx >= self.x + self.width - TAB_ADD_W;
            let sx = mx + self.strip_scroll;
            if pinned_add {
                h_add = true;
            } else if sx <= self.strip_right_edge() {
                let pages = self.pages.borrow();
                let mut x_offset = self.x;
                for (i, page) in pages.iter().enumerate() {
                    let (card_left, card_right) = self.slot_bounds(page, x_offset);
                    if sx >= card_left && sx <= card_right {
                        if self.closable && sx >= card_left + page.width {
                            h_close = Some(i);
                        } else {
                            h_tab = Some(i);
                        }
                        break;
                    }
                    x_offset += page.width + if self.closable { TAB_CLOSE_W } else { 0.0 } + TAB_GAP;
                }
                if h_tab.is_none() && h_close.is_none() {
                    if self.addable && sx >= x_offset && sx <= x_offset + TAB_ADD_W {
                        h_add = true;
                    }
                }
            }
        }
        self.hovered_tab = h_tab;
        self.hovered_close = h_close;
        self.hovered_add = h_add;
    }

    pub fn handle_mouse_release(&mut self) -> bool {
        let was_pressed = self.is_pressed;
        self.is_pressed = false;

        let mut any_released = false;

        if self.selected_index < self.pages.borrow().len() {
            let interactive = self.find_interactive_widgets();
            for widget_ptr in &interactive {
                if let Ok(mut w) = widget_ptr.lock() {
                    if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                        if splitter.is_dragging {
                            use crate::operation::clickable::Clickable;
                            splitter.handle_mouse_release();
                            any_released = true;
                        }
                    }
                    if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                        if slider.is_dragging {
                            use crate::operation::clickable::Clickable;
                            slider.handle_mouse_release();
                            any_released = true;
                        }
                    }
                }
            }
        }

        was_pressed || any_released
    }

    /// 转发字符输入到内容组件（Input/TextArea 等）
    pub fn handle_char_input(&mut self, c: char) -> bool {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_readonly {
                        input.insert_char(c);
                        return true;
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused && !textarea.is_readonly {
                        if c == '\n' || c == '\r' {
                            textarea.insert_newline();
                        } else {
                            textarea.insert_char(c);
                        }
                        return true;
                    }
                }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused {
                        rich.handle_char_input(c);
                        return true;
                    }
                }
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    if table.is_editing() {
                        if table.handle_edit_char(c) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    /// 转发按键事件到内容组件
    pub fn handle_key_event(&mut self, key: &str, mods: crate::event::KeyMods) -> bool {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_readonly {
                        let handled = match key {
                            "Backspace" => { input.backspace(); true }
                            "Delete" => { input.delete(); true }
                            "ArrowLeft" => { input.move_cursor_left(); true }
                            "ArrowRight" => { input.move_cursor_right(); true }
                            "Home" => { input.move_cursor_home(); true }
                            "End" => { input.move_cursor_end(); true }
                            _ => false,
                        };
                        if handled { return true; }
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused {
                        if textarea.handle_key(key, mods) { return true; }
                    }
                }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused {
                        if rich.handle_key(key, mods) { return true; }
                    }
                }
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    if table.is_editing() {
                        if table.handle_edit_key(key) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    /// 转发 IME 预编辑到内容组件
    pub fn handle_ime_preedit(&mut self, text: &str) -> bool {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused {
                        input.set_ime_preedit(Some(text.to_string()));
                        return true;
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused {
                        textarea.set_ime_preedit(Some(text.to_string()));
                        return true;
                    }
                }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused {
                        rich.set_ime_preedit(Some(text.to_string()));
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 转发 IME 提交到内容组件
    pub fn handle_ime_commit(&mut self, text: &str) -> bool {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_readonly {
                        input.commit_ime_text(text);
                        return true;
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused && !textarea.is_readonly {
                        textarea.commit_ime_text(text);
                        return true;
                    }
                }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused && !rich.is_readonly {
                        rich.commit_ime_text(text);
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 转发异步粘贴结果到内容组件中处于 `paste_pending` 认领态的 TextArea
    pub fn handle_paste_result(&mut self, text: Option<String>) -> bool {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused && textarea.paste_pending {
                        if textarea.apply_paste_result(text.clone()) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    /// 转发文件选择结果到内容组件中 `pick_token` 匹配的 Upload 组件
    pub fn handle_file_picked(&mut self, token: u64, path: Option<String>) -> bool {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(upload) = w.as_any_mut().downcast_mut::<crate::component::widget::upload::UploadComponent>() {
                    if upload.pick_token == Some(token) && upload.apply_file_picked(token, path.clone()) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 检查内容组件中是否有聚焦的输入控件
    pub fn has_focused_input(&self) -> bool {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                    if input.is_focused {
                        return true;
                    }
                }
                if let Some(textarea) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused {
                        return true;
                    }
                }
                if let Some(rich) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 清除所有页面中 Input/TextArea 的焦点和 hover 状态
    /// 当外部组件（如 Select）获得焦点时调用
    pub fn clear_input_focus(&self) -> bool {
        let mut any_changed = false;
        let pages = self.pages.borrow();
        for (_page_idx, page) in pages.iter().enumerate() {
            for c in &page.cached_widgets {
                if let Ok(mut w) = c.widget.lock() {
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                        if input.is_focused { input.set_focused(false); any_changed = true; }
                        if input.is_hovered { input.is_hovered = false; any_changed = true; }
                    }
                    if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                        if textarea.is_focused { textarea.set_focused(false); any_changed = true; }
                        if textarea.is_hovered { textarea.is_hovered = false; any_changed = true; }
                    }
                    if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                        if rich.is_focused { rich.set_focused(false); any_changed = true; }
                        if rich.is_hovered { rich.is_hovered = false; any_changed = true; }
                    }
                    if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                        if select.is_focused { select.is_focused = false; any_changed = true; }
                        if select.is_hovered { select.is_hovered = false; any_changed = true; }
                    }
                    if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                        if button.is_hovered { button.is_hovered = false; any_changed = true; }
                    }
                }
            }
            for widget_ptr in &page.content_widgets {
                if let Ok(mut w) = widget_ptr.lock() {
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                        if input.is_focused { input.set_focused(false); any_changed = true; }
                        if input.is_hovered { input.is_hovered = false; any_changed = true; }
                    }
                    if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                        if textarea.is_focused { textarea.set_focused(false); any_changed = true; }
                        if textarea.is_hovered { textarea.is_hovered = false; any_changed = true; }
                    }
                    if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                        if rich.is_focused { rich.set_focused(false); any_changed = true; }
                        if rich.is_hovered { rich.is_hovered = false; any_changed = true; }
                    }
                    if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                        if select.is_focused { select.is_focused = false; any_changed = true; }
                        if select.is_hovered { select.is_hovered = false; any_changed = true; }
                    }
                    if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                        if button.is_hovered { button.is_hovered = false; any_changed = true; }
                    }
                }
            }
            for (_key, widget_ptr) in &page.cached_widget_map {
                if let Ok(mut w) = widget_ptr.lock() {
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                        if input.is_focused { input.set_focused(false); any_changed = true; }
                        if input.is_hovered { input.is_hovered = false; any_changed = true; }
                    }
                    if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                        if textarea.is_focused { textarea.set_focused(false); any_changed = true; }
                        if textarea.is_hovered { textarea.is_hovered = false; any_changed = true; }
                    }
                    if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                        if rich.is_focused { rich.set_focused(false); any_changed = true; }
                        if rich.is_hovered { rich.is_hovered = false; any_changed = true; }
                    }
                    if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                        if select.is_focused { select.is_focused = false; any_changed = true; }
                        if select.is_hovered { select.is_hovered = false; any_changed = true; }
                    }
                    if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                        if button.is_hovered { button.is_hovered = false; any_changed = true; }
                    }
                }
            }
        }
        any_changed
    }

    /// 转发光标闪烁到内容组件
    /// 帧同步驱动光标闪烁，返回是否有光标变化
    pub fn tick_cursor(&self) -> bool {
        let interactive = self.find_interactive_widgets();
        let mut any_changed = false;
        for widget_ptr in &interactive {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                    if input.tick_cursor() {
                        any_changed = true;
                    }
                }
                if let Some(textarea) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                    if textarea.tick_cursor() {
                        any_changed = true;
                    }
                }
                if let Some(rich) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.tick_cursor() {
                        any_changed = true;
                    }
                }
            }
        }
        any_changed
    }

    /// 转发滚动偏移更新到内容组件
    pub fn update_scroll_offsets(&self, render: &mut dyn Render) {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused {
                        input.update_scroll_offset(render);
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused {
                        textarea.scroll_y = textarea.update_scroll(render);
                    }
                }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused {
                        rich.scroll_y = rich.update_scroll(render);
                    }
                }
            }
        }
    }

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        self.update_strip_hover(mx, my);
    }

    /// 确保当前选中页的内容 widget 已创建
    pub fn ensure_content_widgets(&self) {
        let content_y = self.y + self.tab_height;
        let content_h = self.height - self.tab_height;

        let pages = self.pages.borrow();
        if self.selected_index >= pages.len() {
            return;
        }

        // 先检查是否已有 widgets
        if !pages[self.selected_index].content_widgets.is_empty() {
            return;
        }

        // 检查容器模板的 cached_widgets 是否已创建
        let has_cached = !pages[self.selected_index].cached_widgets.is_empty();

        // 克隆模板以避免借用冲突
        let template = match pages[self.selected_index].content_template.clone() {
            Some(t) => t,
            None => return,
        };
        drop(pages); // 释放 borrow 再 borrow_mut

        // 顶层构建当前页前先刷新继承底色映射（覆盖整棵模板子树，下方两条分支均可按 id 命中）
        self.refresh_inner_bg_map(&template);

        // 对于 VLayout/HLayout 容器模板，不创建 content_widgets，
        // 让渲染走 render_template_content 分支（递归渲染所有子组件）
        if template.tag == "VLayout" || template.tag == "HLayout" || template.tag == "BoxLayout" {
            // 缓存所有叶子组件（交互+非交互），避免每帧 create_widget
            if !has_cached {
                let cached = self.collect_all_widgets(&template, self.x + 8.0, content_y + 8.0, self.width - 16.0, content_h - 16.0);
                let mut map = HashMap::new();
                for c in &cached {
                    map.insert(c.template_id, c.widget.clone());
                }
                let page = &mut self.pages.borrow_mut()[self.selected_index];
                page.cached_widget_map = map;
                page.cached_widgets = cached;
            }
            return;
        }

        let widget_pairs = self.create_widgets_from_template(&template, self.x + 8.0, content_y + 8.0, self.width - 16.0, content_h - 16.0);
        let (widgets, ids): (Vec<_>, Vec<_>) = widget_pairs.into_iter().unzip();
        let page = &mut self.pages.borrow_mut()[self.selected_index];
        page.content_widgets = widgets;
        page.content_widget_ids = ids;
        // 记录构建时 self.y，供渲染时按外层滚动位移平移内容（见 render 的 ContentInfo::Widgets 分支）。
        self.content_built_y.set(self.y);
    }

    /// 从模板创建 widget 列表，返回 (WidgetPtr, template_id) 元组
    fn create_widgets_from_template(&self, template: &Component, x: f32, y: f32, width: f32, height: f32) -> Vec<(WidgetPtr, u64)> {
        
        

        let mut widgets = Vec::new();

        if template.tag == "HLayout" || template.tag == "BoxLayout" {
            let child_positions = self.calc_hlayout_child_positions(template, x, y, width, height);
            for (child_x, child_w, child_h, child) in child_positions {
                if let Some(w) = self.create_single_widget(child, child_x, y, child_w, child_h) {
                    widgets.push((w, child.id));
                }
            }
        } else if template.tag == "VLayout" {
            let space = self.get_attr_px(template, "space").unwrap_or(0.0);
            let mut total_weight = 0.0f32;
            let mut fixed_height = 0.0f32;
            for child in &template.children {
                if self.is_match_parent(child, "height") {
                    // match_parent 高度不参与权重/固定高度累加
                } else if let Some(w) = self.get_attr_weight(child, "weight") {
                    total_weight += w;
                } else {
                    fixed_height += self.get_attr_px(child, "height").unwrap_or(0.0);
                }
            }
            let weight_available = (height - fixed_height - space * (if template.children.len() > 0 { template.children.len() - 1 } else { 0 }) as f32).max(0.0);
            let mut child_y = y;
            for (i, child) in template.children.iter().enumerate() {
                let child_h = if self.is_match_parent(child, "height") {
                    height
                } else if let Some(weight) = self.get_attr_weight(child, "weight") {
                    if total_weight > 0.0 { weight_available * weight / total_weight } else { 0.0 }
                } else {
                    self.get_attr_px(child, "height").unwrap_or(height)
                };
                let child_w = if self.is_match_parent(child, "width") {
                    width
                } else {
                    self.get_attr_px(child, "width").unwrap_or(width)
                };
                if let Some(w) = self.create_single_widget(child, x, child_y, child_w, child_h) {
                    widgets.push((w, child.id));
                }
                child_y += child_h + if i < template.children.len() - 1 { space } else { 0.0 };
            }
        } else {
            if let Some(w) = self.create_single_widget(template, x, y, width, height) {
                widgets.push((w, template.id));
            }
        }

        widgets
    }

    /// 创建单个 widget
    fn create_single_widget(&self, component: &Component, x: f32, y: f32, width: f32, height: f32) -> Option<WidgetPtr> {
        use crate::component::widget::widget_trait::create_widget;
        use huiyu_gui_ui::tree::locate::LayoutResult;

        let layout = LayoutResult {
            id: component.id,
            name: component.tag.clone(),
            x, y, width, height,
            children: Vec::new(),
        };
        let widget = create_widget(component, &layout, 1.0);
        // 无显式底色的内部 Label 注入继承底色（映射由 refresh_inner_bg_map 以本容器底色播种算出）
        if let Some(w) = &widget {
            let bg_map = self.inner_bg_map.borrow();
            crate::component::widget::widget_trait::apply_inherited_bg(w, component, &bg_map);
        }
        widget
    }

    /// 以 TabControl 自身底色为种子，沿页面模板子树计算「继承底色来源」映射，
    /// 供 create_single_widget 为内部无显式底色的 Label 注入，替代旧「恒铺主题 surface(白)」语义。
    /// 在每次顶层构建页面前调用一次（映射覆盖整棵模板子树，递归创建的叶子均可按 id 命中）。
    fn refresh_inner_bg_map(&self, template: &Component) {
        let seed = self.background_color.as_ref().and_then(|cs| match cs {
            // 渐变视为「非纯色」，不作为子件继承底色种子（避免把渐变铺给子件）。
            ColorStyle::Color(c) => Some(crate::component::widget::label::BgSource::Explicit(*c)),
            _ => None,
        });
        let mut bg_map = HashMap::new();
        crate::component::widget::widget_trait::compute_inherited_bg_map(std::slice::from_ref(template), seed, &mut bg_map);
        *self.inner_bg_map.borrow_mut() = bg_map;
    }

    /// 递归收集容器模板中的所有叶子子组件（交互+非交互），缓存避免每帧 create_widget
    fn collect_all_widgets(&self, template: &Component, x: f32, y: f32, width: f32, height: f32) -> Vec<CachedWidget> {
        let mut widgets = Vec::new();

        if template.tag == "HLayout" || template.tag == "BoxLayout" {
            let child_positions = self.calc_hlayout_child_positions(template, x, y, width, height);
            for (child_x, child_w, child_h, child) in child_positions {
                widgets.extend(self.collect_all_widgets(child, child_x, y, child_w, child_h));
            }
        } else if template.tag == "VLayout" {
            let space = self.get_attr_px(template, "space").unwrap_or(0.0);
            let mut total_weight = 0.0f32;
            let mut fixed_height = 0.0f32;
            for child in &template.children {
                if self.is_match_parent(child, "height") {
                    // match_parent 高度不参与权重/固定高度累加
                } else if let Some(w) = self.get_attr_weight(child, "weight") {
                    total_weight += w;
                } else {
                    fixed_height += self.get_attr_px(child, "height").unwrap_or(0.0);
                }
            }
            let weight_available = (height - fixed_height - space * (if template.children.len() > 0 { template.children.len() - 1 } else { 0 }) as f32).max(0.0);
            let mut child_y = y;
            for (i, child) in template.children.iter().enumerate() {
                let child_h = if self.is_match_parent(child, "height") {
                    height
                } else if let Some(weight) = self.get_attr_weight(child, "weight") {
                    if total_weight > 0.0 { weight_available * weight / total_weight } else { 0.0 }
                } else {
                    self.get_attr_px(child, "height").unwrap_or(height)
                };
                let child_w = if self.is_match_parent(child, "width") {
                    width
                } else {
                    self.get_attr_px(child, "width").unwrap_or(width)
                };
                widgets.extend(self.collect_all_widgets(child, x, child_y, child_w, child_h));
                child_y += child_h + if i < template.children.len() - 1 { space } else { 0.0 };
            }
        } else {
            // 叶子组件：创建并缓存
            if let Some(w) = self.create_single_widget(template, x, y, width, height) {
                let click_handler = template.attributes.get("@click")
                    .and_then(|v| match v {
                        AttrValue::String(s) => Some(s.clone()),
                        _ => None,
                    });
                widgets.push(CachedWidget {
                    template_id: template.id,
                    tag: template.tag.clone(),
                    widget: w,
                    click_handler,
                    x, y, width, height,
                });
            }
        }

        widgets
    }

    /// 从 cached_widget_map 中查找匹配的 widget 实例（O(1) 查找）
    fn find_cached_widget(&self, component: &Component) -> Option<WidgetPtr> {
        let pages = self.pages.borrow();
        if self.selected_index >= pages.len() {
            return None;
        }
        pages[self.selected_index].cached_widget_map.get(&component.id).cloned()
    }

    /// 通过 component id 在所有页面的缓存中查找 widget 实例
    /// 用于外部（如 WidgetRegistry）通过 widget_id 查找 TabControl 内部的 List/Tree 等组件
    /// 如果缓存为空，会先创建所有页面的缓存 widget
    pub fn find_widget_by_id(&self, widget_id: u64) -> Option<WidgetPtr> {
        // 先尝试查找
        {
            let pages = self.pages.borrow();
            for (_page_idx, page) in pages.iter().enumerate() {
                if let Some(widget_ptr) = page.cached_widget_map.get(&widget_id) {
                    return Some(widget_ptr.clone());
                }
                // 也搜索 content_widgets
                for (i, id) in page.content_widget_ids.iter().enumerate() {
                    if *id == widget_id {
                        if let Some(widget_ptr) = page.content_widgets.get(i) {
                            return Some(widget_ptr.clone());
                        }
                    }
                }
            }
        }

        // 缓存为空，确保所有页面的 widget 都被创建后再查找
        self.ensure_all_pages_widgets();

        let pages = self.pages.borrow();
        for page in pages.iter() {
            if let Some(widget_ptr) = page.cached_widget_map.get(&widget_id) {
                return Some(widget_ptr.clone());
            }
            for (i, id) in page.content_widget_ids.iter().enumerate() {
                if *id == widget_id {
                    if let Some(widget_ptr) = page.content_widgets.get(i) {
                        return Some(widget_ptr.clone());
                    }
                }
            }
        }
        None
    }

    /// 确保所有页面的缓存 widget 都已创建
    /// 暴露所有页面内的子组件（缓存与直接创建的），供跨重建滚动偏移递归下钻收集/恢复。
    /// 若缓存尚未创建，先触发全页构建。
    pub fn inner_widget_entries(&self) -> Vec<(u64, WidgetPtr)> {
        self.ensure_all_pages_widgets();
        let pages = self.pages.borrow();
        let mut out = Vec::new();
        for page in pages.iter() {
            for c in &page.cached_widgets {
                out.push((c.template_id, c.widget.clone()));
            }
            for (i, id) in page.content_widget_ids.iter().enumerate() {
                if let Some(w) = page.content_widgets.get(i) {
                    out.push((*id, w.clone()));
                }
            }
        }
        out
    }

    fn ensure_all_pages_widgets(&self) {
        let content_y = self.y + self.tab_height;
        let content_h = self.height - self.tab_height;
        let page_count = self.pages.borrow().len();

        for page_idx in 0..page_count {
            let needs_create = {
                let pages = self.pages.borrow();
                if page_idx >= pages.len() {
                    false
                } else {
                    pages[page_idx].cached_widgets.is_empty() && pages[page_idx].content_widgets.is_empty()
                }
            };

            if !needs_create {
                continue;
            }

            let template = {
                let pages = self.pages.borrow();
                if page_idx >= pages.len() {
                    continue;
                }
                pages[page_idx].content_template.clone()
            };

            if let Some(template) = template {
                // 顶层构建该页前刷新继承底色映射（覆盖整棵模板子树，两条分支均可按 id 命中）
                self.refresh_inner_bg_map(&template);
                if template.tag == "VLayout" || template.tag == "HLayout" || template.tag == "BoxLayout" {
                    let cached = self.collect_all_widgets(&template, self.x + 8.0, content_y + 8.0, self.width - 16.0, content_h - 16.0);
                    let mut map = HashMap::new();
                    for c in &cached {
                        map.insert(c.template_id, c.widget.clone());
                    }
                    let page = &mut self.pages.borrow_mut()[page_idx];
                    page.cached_widget_map = map;
                    page.cached_widgets = cached;
                } else {
                    let widget_pairs = self.create_widgets_from_template(&template, self.x + 8.0, content_y + 8.0, self.width - 16.0, content_h - 16.0);
                    let (widgets, ids): (Vec<_>, Vec<_>) = widget_pairs.into_iter().unzip();
                    let page = &mut self.pages.borrow_mut()[page_idx];
                    page.content_widgets = widgets;
                    page.content_widget_ids = ids;
                }
            }
        }
    }

    /// 从 cached_widgets 和 content_widgets 中查找所有可交互 widget（用于事件处理）
    fn find_interactive_widgets(&self) -> Vec<WidgetPtr> {
        let pages = self.pages.borrow();
        if self.selected_index >= pages.len() {
            return Vec::new();
        }
        let page = &pages[self.selected_index];

        // From cached_widgets (container templates)
        let mut result: Vec<WidgetPtr> = page.cached_widgets.iter()
            .filter(|c| self.is_interactive_tag(&c.tag))
            .map(|c| c.widget.clone())
            .collect();

        // From content_widgets (non-container templates) - include all, callers filter by type
        result.extend(page.content_widgets.iter().cloned());

        result
    }

    fn is_interactive_tag(&self, tag: &str) -> bool {
        matches!(tag,
            "Splitter" | "Slider" | "Calendar" | "Collapse" |
            "List" | "Tree" | "Table" | "CheckBox" | "Switch" |
            "RadioGroup" | "Input" | "TextArea" | "RichEditor" | "Select" | "Button"
        )
    }

    /// 右键菜单命中：收集当前页内容区 bounds 包含点击点（屏幕坐标）的组件 template_id
    /// （含 Label 等非交互组件），供 registry 派发 ContextMenu 事件
    pub fn collect_context_menu_targets(&self, mx: f32, my: f32) -> Vec<u64> {
        let content_y = self.y + self.tab_height;
        let content_h = self.height - self.tab_height;
        if mx < self.x || mx > self.x + self.width || my < content_y || my > content_y + content_h {
            return Vec::new();
        }
        let adjusted_y = my + self.scroll_offset;
        let pages = self.pages.borrow();
        let Some(page) = pages.get(self.selected_index) else {
            return Vec::new();
        };
        page.cached_widgets.iter()
            .filter(|c| mx >= c.x && mx <= c.x + c.width && adjusted_y >= c.y && adjusted_y <= c.y + c.height)
            .map(|c| c.template_id)
            .collect()
    }

    /// 处理内容区域的鼠标点击
    /// 返回 Some(handler_name) 表示点击了带 @click 的组件，None 表示未命中
    pub fn handle_content_click(&mut self, mx: f32, my: f32) -> Option<String> {
        let content_y = self.y + self.tab_height;
        let content_h = self.height - self.tab_height;

        // 检查是否在内容区域内
        if mx < self.x || mx > self.x + self.width || my < content_y || my > content_y + content_h {
            return None;
        }

        self.ensure_content_widgets();

        if self.selected_index >= self.pages.borrow().len() {
            return None;
        }

        let adjusted_y = my + self.scroll_offset;

        // 统一使用 find_interactive_widgets()（包含 content_widgets 和 cached_widgets）
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                let (wx, wy) = w.get_position();
                let (ww, wh) = w.get_size();
                if mx >= wx && mx <= wx + ww && adjusted_y >= wy && adjusted_y <= wy + wh {
                    if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                        use crate::operation::clickable::Clickable;
                        if splitter.handle_mouse_click(mx, adjusted_y) {
                            return Some(String::new()); // Splitter 点击无 handler
                        }
                    }
                    if let Some(calendar) = w.as_any_mut().downcast_mut::<crate::component::widget::calendar::Calendar>() {
                        if calendar.handle_click(mx, adjusted_y).is_some() {
                            return Some(String::new());
                        }
                    }
                    if let Some(collapse) = w.as_any_mut().downcast_mut::<crate::component::widget::collapse::Collapse>() {
                        if collapse.handle_click(mx, adjusted_y).is_some() {
                            return Some(String::new());
                        }
                    }
                    if let Some(checkbox) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>() {
                        checkbox.toggle();
                        return Some(String::new());
                    }
                    if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>() {
                        use crate::operation::clickable::Clickable;
                        radio.handle_mouse_click(mx, adjusted_y);
                        return Some(String::new());
                    }
                    if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                        use crate::operation::clickable::Clickable;
                        if slider.handle_mouse_click(mx, adjusted_y) {
                            return Some(String::new());
                        }
                    }
                    if let Some(switch) = w.as_any_mut().downcast_mut::<crate::component::widget::switch::Switch>() {
                        switch.toggle();
                        return Some(String::new());
                    }
                    if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                        list.handle_mouse_pressed(mx, adjusted_y);
                        return Some(String::new());
                    }
                    if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                        tree.handle_mouse_pressed(mx, adjusted_y);
                        return Some(String::new());
                    }
                    if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                        btn.is_pressed = true;
                        let handler = self.find_click_handler_for_button(btn);
                        return Some(handler.unwrap_or_default());
                    }
                }
            }
        }
        None
    }

    /// 在 cached_widgets 中查找 Button 的 @click handler（不加锁，使用缓存位置匹配）
    /// 处理内容区域双击：转发给命中的可编辑 Table（进入编辑/提交上一编辑）
    pub fn handle_content_dbclick(&mut self, mx: f32, my: f32) -> bool {
        let content_y = self.y + self.tab_height;
        let content_h = self.height - self.tab_height;
        if mx < self.x || mx > self.x + self.width || my < content_y || my > content_y + content_h {
            return false;
        }
        self.ensure_content_widgets();
        if self.selected_index >= self.pages.borrow().len() {
            return false;
        }
        let adjusted_y = my + self.scroll_offset;
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    if mx >= table.x && mx <= table.x + table.width && adjusted_y >= table.y && adjusted_y <= table.y + table.height {
                        table.handle_mouse_dbclick(mx, adjusted_y);
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 取出各页内部 Table 最近一次提交编辑的记录 (table_component_id, row, field, value)，
    /// 供事件派发器以对应 Table 的 component.id 发出 @change。
    pub fn take_inner_table_commits(&mut self) -> Vec<(u64, usize, String, String)> {
        let mut out = Vec::new();
        let mut pages = self.pages.borrow_mut();
        for page in pages.iter_mut() {
            for c in page.cached_widgets.iter_mut() {
                if let Ok(mut w) = c.widget.lock() {
                    if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                        if let Some((row, field, value)) = table.take_last_committed() {
                            out.push((c.template_id, row, field, value));
                        }
                    }
                }
            }
            for (i, id) in page.content_widget_ids.iter().enumerate() {
                if let Some(w) = page.content_widgets.get(i) {
                    if let Ok(mut ww) = w.lock() {
                        if let Some(table) = ww.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                            if let Some((row, field, value)) = table.take_last_committed() {
                                out.push((*id, row, field, value));
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// 失焦提交：对各页内部处于编辑态的 Table 调用 commit_edit 并收集变更记录。
    /// 点击落在表格外部时由顶层派发器调用，确保编辑单元格被提交并发出 @change。
    pub fn commit_inner_table_edits(&mut self, _mx: f32, _my: f32) -> Vec<(u64, usize, String, String)> {
        let mut out = Vec::new();
        let mut pages = self.pages.borrow_mut();
        for page in pages.iter_mut() {
            for c in page.cached_widgets.iter_mut() {
                if let Ok(mut w) = c.widget.lock() {
                    if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                        if table.is_editing() {
                            table.commit_edit();
                            if let Some((row, field, value)) = table.take_last_committed() {
                                out.push((c.template_id, row, field, value));
                            }
                        }
                    }
                }
            }
            for (i, id) in page.content_widget_ids.iter().enumerate() {
                if let Some(w) = page.content_widgets.get(i) {
                    if let Ok(mut ww) = w.lock() {
                        if let Some(table) = ww.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                            if table.is_editing() {
                                table.commit_edit();
                                if let Some((row, field, value)) = table.take_last_committed() {
                                    out.push((*id, row, field, value));
                                }
                            }
                        }
                    }
                }
            }
        }
        out
    }

    fn find_click_handler_for_button(&self, btn: &crate::component::widget::button::Button) -> Option<String> {
        let pages = self.pages.borrow();
        if self.selected_index >= pages.len() {
            return None;
        }
        let (bx, by) = btn.get_position();
        let (bw, bh) = btn.get_size();
        for cw in &pages[self.selected_index].cached_widgets {
            if cw.tag != "Button" {
                continue;
            }
            // 使用缓存的位置匹配，避免加锁死锁
            if (cw.x - bx).abs() < 1.0 && (cw.y - by).abs() < 1.0 && (cw.width - bw).abs() < 1.0 && (cw.height - bh).abs() < 1.0 {
                return cw.click_handler.clone();
            }
        }
        None
    }

    /// 处理内容区域的鼠标移动，返回是否有状态变化需要重绘
    pub fn handle_content_mouse_move(&mut self, mx: f32, my: f32) -> bool {
        let content_y = self.y + self.tab_height;
        let content_h = self.height - self.tab_height;

        if self.selected_index >= self.pages.borrow().len() {
            return false;
        }

        let adjusted_y = my + self.scroll_offset;
        let mut changed = false;

        // 1. 先检查是否有正在拖拽的组件（Splitter/Slider），拖拽时不做 bounds 检查
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                // Splitter 拖拽中：直接转发鼠标移动，不做 bounds 检查
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if splitter.is_dragging {
                        use crate::operation::hoverable::Hoverable;
                        let old_ratio = splitter.split_ratio;
                        splitter.handle_mouse_move(mx, adjusted_y);
                        if (old_ratio - splitter.split_ratio).abs() > 0.001 {
                            changed = true;
                        }
                        continue;
                    }
                }
                // Slider 拖拽中：直接转发鼠标移动
                if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                    if slider.is_dragging {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = slider.is_hovered;
                        slider.handle_mouse_move(mx, adjusted_y);
                        if was_hovered != slider.is_hovered || slider.is_dragging {
                            changed = true;
                        }
                        continue;
                    }
                }
            }
        }
        if changed {
            return true;
        }

        // 2. 非拖拽状态：检查是否在内容区域内
        if mx < self.x || mx > self.x + self.width || my < content_y || my > content_y + content_h {
            return false;
        }

        // 3. 正常处理 hover
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                let (wx, wy) = w.get_position();
                let (ww, wh) = w.get_size();
                let in_bounds = mx >= wx && mx <= wx + ww && adjusted_y >= wy && adjusted_y <= wy + wh;
                if in_bounds {
                    if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = splitter.is_hovered;
                        splitter.handle_mouse_move(mx, adjusted_y);
                        if was_hovered != splitter.is_hovered {
                            changed = true;
                        }
                    }
                    if let Some(calendar) = w.as_any_mut().downcast_mut::<crate::component::widget::calendar::Calendar>() {
                        let old_hovered = calendar.hovered_cell;
                        calendar.handle_mouse_move(mx, adjusted_y);
                        if old_hovered != calendar.hovered_cell {
                            changed = true;
                        }
                    }
                    if let Some(collapse) = w.as_any_mut().downcast_mut::<crate::component::widget::collapse::Collapse>() {
                        let old_hovered = collapse.hovered_header;
                        collapse.handle_mouse_move(mx, adjusted_y);
                        if old_hovered != collapse.hovered_header {
                            changed = true;
                        }
                    }
                    if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = slider.is_hovered;
                        slider.handle_mouse_move(mx, adjusted_y);
                        if was_hovered != slider.is_hovered {
                            changed = true;
                        }
                    }
                    if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                        let was_hovered = btn.is_hovered;
                        btn.is_hovered = true;
                        btn.is_pressed = false; // 鼠标移动时重置按下状态
                        if was_hovered != btn.is_hovered {
                            changed = true;
                        }
                    }
                    if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = list.is_hovered();
                        list.handle_mouse_move(mx, adjusted_y);
                        if was_hovered != list.is_hovered() {
                            changed = true;
                        }
                    }
                    if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = tree.is_hovered();
                        tree.handle_mouse_move(mx, adjusted_y);
                        if was_hovered != tree.is_hovered() {
                            changed = true;
                        }
                    }
                } else {
                    // 鼠标不在该组件上，取消 hover 和 pressed
                    if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                        let was_hovered = btn.is_hovered;
                        btn.is_hovered = false;
                        btn.is_pressed = false;
                        if was_hovered {
                            changed = true;
                        }
                    }
                    if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                        if list.is_hovered() {
                            list.clear_hover();
                            changed = true;
                        }
                    }
                    if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                        if tree.is_hovered() {
                            tree.clear_hover();
                            changed = true;
                        }
                    }
                }
            }
        }
        changed
    }

    /// 处理滚动
    pub fn handle_scroll(&mut self, delta: f32) {
        let content_h = self.height - self.tab_height;
        let max_scroll = (self.content_total_height - content_h).max(0.0);
        self.scroll_offset = (self.scroll_offset + delta).clamp(0.0, max_scroll);
    }

    /// 获取选中标签页的克隆数据（用于事件回调）
    pub fn get_selected_cloned_any(&self) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        if self.selected_index < self.pages.borrow().len() {
            Some(Box::new(self.selected_index))
        } else {
            None
        }
    }

    // ========== 模板辅助方法（与 List/Tree 一致） ==========

    fn get_attr_px(&self, component: &Component, key: &str) -> Option<f32> {
        component.attributes.get(key).and_then(|v| match v {
            AttrValue::Number(n, unit) => {
                let unit_str = unit.as_deref();
                Some(match unit_str {
                    Some("hx") => *n,
                    Some("dp") => n * 96.0 / 160.0,
                    Some("pt") => n * 96.0 / 72.0,
                    Some("px") => *n,
                    _ => *n,
                })
            }
            _ => None,
        })
    }

    fn is_match_parent(&self, component: &Component, key: &str) -> bool {
        matches!(component.attributes.get(key), Some(AttrValue::MatchParent))
    }

    fn get_attr_weight(&self, component: &Component, key: &str) -> Option<f32> {
        component.attributes.get(key).and_then(|v| match v {
            AttrValue::Weight(n) => Some(*n as f32),
            _ => None,
        })
    }

    /// 计算 HLayout 中每个子组件的水平位置和宽度
    fn calc_hlayout_child_positions<'a>(
        &self,
        layout: &'a Component,
        item_x: f32,
        _item_y: f32,
        item_w: f32,
        item_h: f32,
    ) -> Vec<(f32, f32, f32, &'a Component)> {
        // (x, width, height, component)
        let mut positions = Vec::new();
        let mut x_offset = 0.0f32;
        let mut match_parent_count = 0usize;
        let mut total_weight = 0.0f32;

        for child in &layout.children {
            if self.is_match_parent(child, "width") {
                match_parent_count += 1;
            } else if let Some(weight) = self.get_attr_weight(child, "weight") {
                total_weight += weight;
            } else {
                let w = self.get_attr_px(child, "width").unwrap_or(80.0);
                x_offset += w;
            }
        }

        let remaining_width = (item_w - x_offset).max(0.0);
        let match_parent_width = if match_parent_count > 0 {
            remaining_width / match_parent_count as f32
        } else {
            0.0
        };

        let mut x_offset = 0.0f32;
        for child in &layout.children {
            let w = if self.is_match_parent(child, "width") {
                match_parent_width
            } else if let Some(weight) = self.get_attr_weight(child, "weight") {
                if total_weight > 0.0 { remaining_width * weight / total_weight } else { 0.0 }
            } else {
                self.get_attr_px(child, "width").unwrap_or(80.0)
            };
            let h = if self.is_match_parent(child, "height") {
                item_h
            } else {
                self.get_attr_px(child, "height").unwrap_or(item_h)
            };

            positions.push((item_x + x_offset, w, h, child));
            x_offset += w;
        }
        positions
    }

    // ========== 渲染辅助方法 ==========

    /// 绘制边框
    #[allow(dead_code)]
    fn draw_border(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        let actual_border_width = self.border_width.unwrap_or(1.0);
        let border_style = if let Some(ref color) = self.border_color {
            crate::ui::gradient_util::resolve_paint(Some(color), theme.border_color)
        } else if self.is_focused {
            ColorStyle::Color(theme.border_focused_color)
        } else {
            ColorStyle::Color(theme.border_color)
        };

        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);

        if radius > 0.0 {
            let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
            let border_rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
            let border_draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(border_style));
            render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, border_draw_attr)));
        } else {
            match border_style {
                // 纯色：四矩形填充（保持既有像素观感、规避 stroke 截断毛边）。
                ColorStyle::Color(border_color) => {
                    let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, actual_border_width as i32);
                    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(top, draw_attr)));
                    let bottom = Rectangle::new(self.x as i32, (self.y + self.height - actual_border_width) as i32, self.width as i32, actual_border_width as i32);
                    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, draw_attr)));
                    let left = Rectangle::new(self.x as i32, self.y as i32, actual_border_width as i32, self.height as i32);
                    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(left, draw_attr)));
                    let right = Rectangle::new((self.x + self.width - actual_border_width) as i32, self.y as i32, actual_border_width as i32, self.height as i32);
                    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(right, draw_attr)));
                }
                // 渐变：改走一次描边（四矩形各自渐变会割裂）。
                ColorStyle::Gradient(_) => {
                    let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                    let draw_attr = DrawAttr::new()
                        .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(border_style));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
                }
                ColorStyle::None => {}
            }
        }
    }

    /// 渲染标签页内容模板（使用缓存的布局位置，避免每帧重新计算）
    fn render_template_content(&self, render: &mut dyn Render, template: &Component, content_y: f32, content_h: f32) {
        // 检查是否可以使用缓存的布局
        let need_recalc = {
            let pages = self.pages.borrow();
            if self.selected_index >= pages.len() {
                return;
            }
            match &pages[self.selected_index].cached_layout {
                Some(layout) => {
                    (layout.tab_width - self.width).abs() > 1.0
                        || (layout.content_h - content_h).abs() > 1.0
                }
                None => true,
            }
        };

        if need_recalc {
            // 重新计算布局并缓存
            let positions = self.calc_layout_positions(template, content_y, content_h);
            let mut pages = self.pages.borrow_mut();
            if self.selected_index < pages.len() {
                pages[self.selected_index].cached_layout = Some(CachedLayout {
                    tab_width: self.width,
                    content_h,
                    built_y: self.y,
                    positions,
                });
            }
        }

        // 使用缓存的布局位置渲染
        let pages = self.pages.borrow();
        if self.selected_index >= pages.len() {
            return;
        }
        if let Some(ref layout) = pages[self.selected_index].cached_layout {
            // 外层 ScrollView 滚动会改变 self.y：按与构建时的位移量整体平移内容，
            // 使标签页内容随外层滚动条一起移动（宽度/高度未变时不重算布局，仅平移）。
            let dy = self.y - layout.built_y;
            for &(x, y, w, h, comp_id) in &layout.positions {
                let y = y + dy;
                // 通过 comp_id 查找缓存 widget
                if let Some(widget_ptr) = pages[self.selected_index].cached_widget_map.get(&comp_id) {
                    if let Ok(mut widget) = widget_ptr.lock() {
                        let (ww, wh) = widget.get_size();
                        let (wx, wy) = widget.get_position();
                        if (wx - x).abs() > 0.5 || (wy - y).abs() > 0.5
                            || (ww - w).abs() > 1.0 || (wh - h).abs() > 1.0 {
                            widget.set_position(x, y);
                            widget.set_size(w, h);
                        }
                        widget.render(render);
                    }
                } else {
                    // 没有缓存 widget，使用 render_child_component 回退
                    // 需要从模板中找到对应 component
                    if let Some(comp) = self.find_component_by_id(template, comp_id) {
                        drop(pages);
                        self.render_child_component(render, comp, x, y, w, h);
                        return;
                    }
                }
            }
        }
    }

    /// 计算模板中所有叶子组件的布局位置
    fn calc_layout_positions(&self, template: &Component, content_y: f32, content_h: f32) -> Vec<(f32, f32, f32, f32, u64)> {
        let mut positions = Vec::new();
        self.collect_layout_positions(template, self.x + 8.0, content_y + 8.0, self.width - 16.0, content_h - 16.0, &mut positions);
        positions
    }

    /// 递归收集布局位置
    fn collect_layout_positions(&self, template: &Component, x: f32, y: f32, width: f32, height: f32, positions: &mut Vec<(f32, f32, f32, f32, u64)>) {
        if template.tag == "HLayout" || template.tag == "BoxLayout" {
            let child_positions = self.calc_hlayout_child_positions(template, x, y, width, height);
            for (child_x, child_w, child_h, child) in child_positions {
                self.collect_layout_positions(child, child_x, y, child_w, child_h, positions);
            }
        } else if template.tag == "VLayout" {
            let space = self.get_attr_px(template, "space").unwrap_or(0.0);
            let mut total_weight = 0.0f32;
            let mut fixed_height = 0.0f32;
            for child in &template.children {
                if self.is_match_parent(child, "height") {
                    // match_parent 高度不参与权重/固定高度累加
                } else if let Some(w) = self.get_attr_weight(child, "weight") {
                    total_weight += w;
                } else {
                    fixed_height += self.get_attr_px(child, "height").unwrap_or(0.0);
                }
            }
            let weight_available = (height - fixed_height - space * (if template.children.len() > 0 { template.children.len() - 1 } else { 0 }) as f32).max(0.0);
            let mut child_y = y;
            for (i, child) in template.children.iter().enumerate() {
                let child_h = if self.is_match_parent(child, "height") {
                    height
                } else if let Some(weight) = self.get_attr_weight(child, "weight") {
                    if total_weight > 0.0 { weight_available * weight / total_weight } else { 0.0 }
                } else {
                    self.get_attr_px(child, "height").unwrap_or(height)
                };
                let child_w = if self.is_match_parent(child, "width") {
                    width
                } else {
                    self.get_attr_px(child, "width").unwrap_or(width)
                };
                self.collect_layout_positions(child, x, child_y, child_w, child_h, positions);
                child_y += child_h + if i < template.children.len() - 1 { space } else { 0.0 };
            }
        } else {
            // 叶子组件
            positions.push((x, y, width, height, template.id));
        }
    }

    /// 根据 id 在模板树中查找组件
    fn find_component_by_id<'a>(&self, template: &'a Component, id: u64) -> Option<&'a Component> {
        if template.id == id {
            return Some(template);
        }
        for child in &template.children {
            if let Some(found) = self.find_component_by_id(child, id) {
                return Some(found);
            }
        }
        None
    }

    /// 渲染子组件：优先使用 cached_widgets 中的缓存实例，否则创建临时实例
    fn render_child_component(&self, render: &mut dyn Render, component: &Component, x: f32, y: f32, width: f32, height: f32) {
        // 先尝试从 cached_widgets 中查找缓存实例（保留交互状态，避免 create_widget）
        if let Some(widget_ptr) = self.find_cached_widget(component) {
            if let Ok(mut w) = widget_ptr.lock() {
                // 始终更新位置和尺寸（Tab 移动或内容变化时位置可能改变）
                let (ww, wh) = w.get_size();
                let (wx, wy) = w.get_position();
                if (wx - x).abs() > 0.5 || (wy - y).abs() > 0.5
                    || (ww - width).abs() > 1.0 || (wh - height).abs() > 1.0 {
                    w.set_position(x, y);
                    w.set_size(width, height);
                }
                w.render(render);
                return;
            }
        }

        // 先尝试用已知组件类型手动渲染
        match component.tag.as_str() {
            "Label" | "Text" => {
                self.render_label_at(render, component, x, y, width, height);
                return;
            }
            "Button" => {
                self.render_button_at(render, component, x, y, width, height);
                return;
            }
            _ => {}
        }

        // 其他组件使用 create_widget 创建临时实例并渲染
        use crate::component::widget::widget_trait::create_widget;
        use huiyu_gui_ui::tree::locate::LayoutResult;
        let layout = LayoutResult {
            id: component.id,
            name: component.tag.clone(),
            x, y, width, height,
            children: Vec::new(),
        };
        if let Some(widget_ptr) = create_widget(component, &layout, 1.0) {
            if let Ok(w) = widget_ptr.lock() {
                w.render(render);
            }
        }
    }

    fn render_label_at(
        &self,
        render: &mut dyn Render,
        component: &Component,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) {
        let theme = crate::theme::get_theme();
        let raw_text = component.attributes.get("text")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();

        let font_size = self.get_attr_px(component, "font-size").unwrap_or(14.0);

        let color = component.attributes.get("color")
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
            .unwrap_or(theme.list_item_text_color);

        let h_align = component.attributes.get("h-align")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                _ => None,
            });

        let text_width = raw_text.len() as f32 * font_size * 0.6;
        let text_x = match h_align.as_deref() {
            Some("center") => x + (width - text_width) / 2.0,
            Some("right") => x + width - text_width - 5.0,
            _ => x + 10.0,
        };

        let text_y = y + (height - font_size) / 2.0;

        let text_obj = Text::new(text_x as i32, text_y as i32, raw_text)
            .with_font(Font::new(theme.font_family.clone(), font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
    }

    fn render_button_at(
        &self,
        render: &mut dyn Render,
        component: &Component,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) {
        let theme = crate::theme::get_theme();

        let raw_text = component.attributes.get("text")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();

        let font_size = self.get_attr_px(component, "font-size").unwrap_or(14.0);

        let bg_color = component.attributes.get("background-color")
            .or(component.attributes.get("background"))
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
            .unwrap_or(theme.list_button_bg_normal);

        let text_color = component.attributes.get("color")
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
            .unwrap_or(theme.list_button_text_normal);

        // 按钮背景
        let rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));

        // 按钮文本居中
        let text_width = raw_text.len() as f32 * font_size * 0.6;
        let text_x = x + (width - text_width) / 2.0;
        let text_y = y + (height - font_size) / 2.0;
        let text_obj = Text::new(text_x as i32, text_y as i32, raw_text)
            .with_font(Font::new(theme.font_family.clone(), font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
    }

    /// 渲染无边框下划线风格标签条：纯文字标签 + 选中项底部主色下划线 + 标签条底部分隔线。
    /// 布局几何与卡片风格完全一致（slot_bounds），故命中测试无需区分风格。
    fn render_line_strip(&self, render: &mut dyn Render, pages: &[TabPage]) {
        let theme = crate::theme::get_theme();
        let content_y = self.y + self.tab_height;
        let text_y = self.y + (self.tab_height - TAB_FONT) / 2.0;

        // 标签条区域与内容区同底色（无边框、无独立色带），仅靠底部分隔线区分
        let strip_bg_color = match &self.background_color {
            Some(ColorStyle::Color(c)) => *c,
            _ => theme.surface_color,
        };
        let strip_bg = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.tab_height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(strip_bg,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(strip_bg_color))))));

        // 标签条底部分隔线（横贯整宽，浅色 border）
        let divider = Rectangle::new(self.x as i32, (content_y - 1.0) as i32, self.width as i32, 1);
        render.draw_shape(Shape::Rectangle(ShapeAttr(divider,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.border_color))))));

        // 标签卡片：横向滚动后起点左移 strip_scroll；裁剪到标签条视口带，
        // 滚出左/右缘的卡片被截断不外泄到相邻区域（底色/分隔线在裁剪外整宽绘制）。
        let mut x_offset = self.x - self.strip_scroll;
        // 裁剪只跨可视区：+ 钉住时让出按钮区，滚出的卡片不会滑到按钮下方
        render.push_clip(self.x as i32, self.y as i32, self.strip_viewport_width().max(0.0) as u32, self.tab_height as u32);
        for (i, page) in pages.iter().enumerate() {
            let is_selected = i == self.selected_index;
            let is_hovered = self.hovered_tab == Some(i);
            let close_hover = self.hovered_close == Some(i);
            let slot_w = page.width + if self.closable { TAB_CLOSE_W } else { 0.0 };
            let card_x = x_offset + TAB_GAP * 0.5;

            // 纯文字标题（无卡片底 / 无边框）：用实测字宽水平居中，垂直以标签条高度居中
            let tw = render.get_text_width(&page.title, TAB_FONT);
            let tx = card_x + (page.width - tw) * 0.5;
            let text_color = if is_selected {
                theme.primary_color
            } else if is_hovered {
                theme.on_surface_color
            } else {
                Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 200)
            };
            let text = Text::new(tx as i32, text_y as i32, page.title.clone())
                .with_font(Font::new(theme.font_family.clone(), TAB_FONT));
            render.draw_shape(Shape::Text(ShapeAttr(text,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));

            // 选中项底部主色下划线（覆盖分隔线形成强调条）
            if is_selected {
                let bar_w = page.width.max(tw + 8.0);
                let bar_x = card_x + (page.width - bar_w) * 0.5;
                let bar = Rectangle::new(bar_x as i32, (content_y - 2.0) as i32, bar_w as i32, 2);
                render.draw_shape(Shape::Rectangle(ShapeAttr(bar,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.primary_color))))));
            }

            // 关闭按钮 ×
            if self.closable {
                let close_cx = card_x + page.width + TAB_CLOSE_W * 0.5;
                let xcol = if close_hover {
                    theme.primary_color
                } else {
                    Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 170)
                };
                let gs = 14.0_f32;
                let gx = close_cx - gs * 0.5;
                let gy = self.y + (self.tab_height - gs) / 2.0;
                let xt = Text::new(gx as i32, gy as i32, "×".to_string())
                    .with_font(Font::new(theme.font_family.clone(), gs));
                render.draw_shape(Shape::Text(ShapeAttr(xt,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(xcol))))));
            }

            x_offset += slot_w + TAB_GAP;
        }

        // 添加按钮 +（纯文字，无边框）：未溢出时留在流内，溢出时改由裁剪外钉住绘制
        if self.addable && !self.strip_add_pinned() {
            self.render_add_button(render, x_offset + TAB_GAP * 0.5, false, 0.0, 0.0);
        }
        render.pop_clip();
        // 溢出钉在条带右缘的 + 按钮（在裁剪区之外，不被标签滚动影响）
        if self.strip_add_pinned() {
            self.render_add_button(render, self.x + self.width - TAB_ADD_W, false, 0.0, 0.0);
        }
        // 溢出横向滚动条（叠加条带底缘，无溢出不绘制）
        self.render_strip_scrollbar(render);
    }
}

// ======================== Widget trait 实现 ========================

impl Widget for TabControl {
    fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        if self.pages.borrow().is_empty() {
            return;
        }

        // 确保当前选中页的 widget 已创建（缓存，避免每帧重建）
        self.ensure_content_widgets();

        // 内容区域
        let content_y = self.y + self.tab_height;
        let content_h = self.height - self.tab_height;

        // 内容区域背景
        let content_style = if let Some(ref bg) = self.background_color {
            bg.clone()
        } else {
            ColorStyle::Color(theme.surface_color)
        };
        let content_rect = Rectangle::new(self.x as i32, content_y as i32, self.width as i32, content_h as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(content_rect,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(content_style)))));

        // 标签栏：closable/addable 可选；风格由 tab_style 决定（Card 卡片 / Line 无边框下划线）
        let pages = self.pages.borrow();
        if self.tab_style == TabStyle::Line {
            self.render_line_strip(render, pages.as_slice());
        } else {
            // 头部底色：与内容区 surface 区分的 background 色
            let header_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.tab_height as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(header_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.background_color))))));

            // 未选中标签/加号按钮：底边对齐基线上一行（content_y-1），使填充不遮盖基线，
            // 再由开口折线边框（不含底边）+ 基线共同形成连续底线，避免重复错位的“下边框”。
            let card_h = (self.tab_height - TAB_INSET_Y - 1.0).max(1.0);
            let card_y = self.y + TAB_INSET_Y;
            let radius = ((card_h * 0.5).min(5.0)) as i32;
            // 浏览器风格选中标签：顶部圆角、底部开口并与内容区相接（填充与内容同底色）。
            // 高度不额外 +1：使左右竖边框正好终止于分隔线（content_y），不再向下超出横线。
            let content_y = self.y + self.tab_height;
            let sel_card_h = (self.tab_height - TAB_INSET_Y).max(1.0);
            let sel_radius = Radius::new(Unit::Px(radius), Unit::Px(radius), Unit::Px(0), Unit::Px(0));
            // 未选中标签/加号：仅顶部圆角、底部直角，使底边平贴分隔线（底部不倒角）。
            let unsel_radius = Radius::new(Unit::Px(radius), Unit::Px(radius), Unit::Px(0), Unit::Px(0));
            let content_solid = match &self.background_color {
                Some(ColorStyle::Color(c)) => *c,
                _ => theme.surface_color,
            };

            // 头部底部分隔线：与外框（顶部边框）同色的灰线，横跨整个头部底边 content_y。
            // 需在标签绘制之前画——选中标签靠自身实心填充+底部开口覆盖此线，形成与内容区无缝相接。
            {
                let bw = self.border_width.unwrap_or(1.0).max(1.0) as i32;
                let divider = Rectangle::new(self.x as i32, (content_y - bw as f32) as i32, self.width as i32, bw);
                render.draw_shape(Shape::Rectangle(ShapeAttr(divider,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.border_color))))));
            }

            // 卡片起点随标签条横向滚动左移；裁剪只跨可视区（+ 钉住时让出按钮区），滚出边缘的卡片被截断。
            render.push_clip(self.x as i32, self.y as i32, self.strip_viewport_width().max(0.0) as u32, self.tab_height as u32);
            let mut x_offset = self.x - self.strip_scroll;

            for (i, page) in pages.iter().enumerate() {
                let is_selected = i == self.selected_index;
                let is_hovered = self.hovered_tab == Some(i);
                let close_hover = self.hovered_close == Some(i);
                let slot_w = page.width + if self.closable { TAB_CLOSE_W } else { 0.0 };
                let card_x = x_offset + TAB_GAP * 0.5;

                // 选中：内容底色实心 + 顶圆角、向下延伸到内容区；未选中：与头部同底的描边药丸卡片
                let (fill_color, cur_card_h, cur_radius) = if is_selected {
                    (content_solid, sel_card_h, sel_radius)
                } else {
                    let fc = if is_hovered {
                        Color::rgba(theme.surface_color.red, theme.surface_color.green, theme.surface_color.blue, 150)
                    } else {
                        theme.background_color
                    };
                    (fc, card_h, unsel_radius)
                };
                let fill_rect = Rectangle::new_with_radius(card_x as i32, card_y as i32, slot_w as i32, cur_card_h as i32, cur_radius);
                render.draw_shape(Shape::Rectangle(ShapeAttr(fill_rect,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill_color))))));

                // 卡片描边：统一灰色细边框。选中项不再用主色加粗，而是靠
                // 「底部开口 + 蓝色文字 + 与内容同色实心」与未选中项区分（对齐参考样式）。
                let border_col = theme.border_color;
                let stroke_w = 1;
                if is_selected {
                    let stroke_rect = Rectangle::new_with_radius(card_x as i32, card_y as i32, slot_w as i32, cur_card_h as i32, cur_radius);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(stroke_rect,
                        DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(stroke_w).color_style(ColorStyle::Color(border_col))))));
                } else {
                    // 未选中：只画左/上/右三边，底边交给头部基线，避免重复且错位的“下边框”。
                    let pts = open_top_border_points(card_x, card_y, slot_w, content_y - 1.0, radius as f32);
                    render.draw_shape(Shape::Polyline(ShapeAttr(Polyline::from_points(pts),
                        DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(stroke_w).color_style(ColorStyle::Color(border_col))))));
                }

                // 选中标签：抹去底边描边，形成“开口”与内容区无缝相接
                if is_selected {
                    let open_rect = Rectangle::new((card_x + 1.0) as i32, (content_y - 1.0) as i32, (slot_w - 2.0) as i32, 3);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(open_rect,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(content_solid))))));
                }

                // 标题（在文字区内水平+垂直居中）
                // 水平：用渲染器实测字宽，避免按字节数估算导致的偏移；
                // 垂直：以卡片实际高度居中（选中/未选中卡片高度不同），文字顶边坐标据此推算。
                let text_y = card_y + (cur_card_h - TAB_FONT) / 2.0;
                let tw = render.get_text_width(&page.title, TAB_FONT);
                let tx = card_x + (page.width - tw) * 0.5;
                let text_color = if is_selected {
                    theme.primary_color
                } else if is_hovered {
                    theme.on_surface_color
                } else {
                    Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 200)
                };
                let text = Text::new(tx as i32, text_y as i32, page.title.clone())
                    .with_font(Font::new(theme.font_family.clone(), TAB_FONT));
                render.draw_shape(Shape::Text(ShapeAttr(text,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));

                // 关闭按钮 ×
                if self.closable {
                    let close_cx = card_x + page.width + TAB_CLOSE_W * 0.5;
                    let xcol = if close_hover {
                        theme.primary_color
                    } else {
                        Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 170)
                    };
                    let gs = 14.0_f32;
                    let gx = close_cx - gs * 0.5;
                    let gy = self.y + (self.tab_height - gs) / 2.0;
                    let xt = Text::new(gx as i32, gy as i32, "×".to_string())
                        .with_font(Font::new(theme.font_family.clone(), gs));
                    render.draw_shape(Shape::Text(ShapeAttr(xt,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(xcol))))));
                }

                x_offset += slot_w + TAB_GAP;
            }

            // 添加按钮 +：未溢出时留在流内（紧跟最后一张标签），溢出时改由裁剪外钉住绘制
            if self.addable && !self.strip_add_pinned() {
                self.render_add_button(render, x_offset, true, card_y, card_h);
            }
            render.pop_clip();
            // 溢出钉在条带右缘的 + 按钮（在裁剪区之外，不被标签滚动影响）
            if self.strip_add_pinned() {
                self.render_add_button(render, self.x + self.width - TAB_ADD_W, true, card_y, card_h);
            }
            // 溢出横向滚动条（叠加条带底缘，无溢出不绘制）
            self.render_strip_scrollbar(render);
        }

        // 外边框：Card 与 Line 风格均不绘制整体外框，使标签条更简洁（仅保留头部基线分隔线 + 卡片描边）。

        // 渲染选中标签页的内容（使用 clip 裁剪 + 滚动偏移）
        // 先提取需要的信息，然后释放 borrow，避免 render_template_content 中的 borrow_mut 冲突
        let selected_idx = self.selected_index;
        let content_info = {
            if selected_idx >= pages.len() {
                None
            } else {
                let page = &pages[selected_idx];
                if !page.content_widgets.is_empty() {
                    Some(ContentInfo::Widgets(page.content_widgets.clone()))
                } else if let Some(ref template) = page.content_template {
                    Some(ContentInfo::Template(template.clone()))
                } else {
                    Some(ContentInfo::Title(page.title.clone()))
                }
            }
        };
        drop(pages); // 释放 borrow，允许 render_template_content 中 borrow_mut

        if let Some(info) = content_info {
            // 推入裁剪区域
            render.push_clip(self.x as i32, content_y as i32, self.width as u32, content_h as u32);

            match info {
                ContentInfo::Widgets(widgets) => {
                    // 外层 ScrollView 滚动会改变 self.y：widget 位置在构建时烘焙为当时的绝对 content_y，
                    // 这里按 (self.y - content_built_y) 平移，使内容随外层滚动一起移动；再叠加 Tab 自身内容滚动。
                    let dy = self.y - self.content_built_y.get();
                    for widget_ptr in &widgets {
                        if let Ok(mut w) = widget_ptr.lock() {
                            // 应用滚动偏移
                            let (wx, wy) = w.get_position();
                            w.set_position(wx, wy + dy - self.scroll_offset);
                            w.render(render);
                            w.set_position(wx, wy);
                        }
                    }
                }
                ContentInfo::Template(template) => {
                    self.render_template_content(render, &template, content_y, content_h);
                }
                ContentInfo::Title(title) => {
                    let content_text = Text::new((self.x + 16.0) as i32, (content_y + 16.0) as i32, title)
                        .with_font(Font::new(theme.font_family.clone(), 14.0));
                    render.draw_shape(Shape::Text(ShapeAttr(content_text,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color))))));
                }
            }

            // 弹出裁剪区域
            render.pop_clip();

            // 绘制滚动条
            if self.content_total_height > content_h {
                let scrollbar_width = 6.0;
                let scrollbar_x = self.x + self.width - scrollbar_width - 2.0;
                let scrollbar_track_h = content_h - 4.0;
                let scrollbar_thumb_h = (content_h / self.content_total_height * scrollbar_track_h).max(20.0);
                let max_scroll = self.content_total_height - content_h;
                let scrollbar_thumb_y = content_y + 2.0 + (self.scroll_offset / max_scroll * (scrollbar_track_h - scrollbar_thumb_h));

                // 滚动条轨道
                let track_rect = Rectangle::new(scrollbar_x as i32, (content_y + 2.0) as i32, scrollbar_width as i32, scrollbar_track_h as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(track_rect,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(80, 80, 90, 80)))))));

                // 滚动条滑块
                let thumb_rect = Rectangle::new(scrollbar_x as i32, scrollbar_thumb_y as i32, scrollbar_width as i32, scrollbar_thumb_h as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(thumb_rect,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(120, 120, 130)))))));
            }
        }
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        if (self.width - width).abs() > 1.0 || (self.height - height).abs() > 1.0 {
            self.width = width;
            self.height = height;
            // 尺寸变化时清除缓存布局，避免使用过时的布局数据
            let mut pages = self.pages.borrow_mut();
            for page in pages.iter_mut() {
                page.cached_layout = None;
            }
        }
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "tab-style" => {
                self.tab_style = if value == "line" || value == "underline" { TabStyle::Line } else { TabStyle::Card };
            }
            "current" | "current-index" | "currentIndex" | "index" => {
                if let Ok(idx) = value.trim().parse::<usize>() {
                    if idx < self.get_page_count() {
                        self.select_page(idx);
                    }
                }
            }
            "width" => {
                if let Ok(w) = value.parse::<f32>() {
                    let (_, h) = self.get_size();
                    self.set_size(w, h);
                }
            }
            "height" => {
                if let Ok(h) = value.parse::<f32>() {
                    let (w, _) = self.get_size();
                    self.set_size(w, h);
                }
            }
            _ => { let _ = value; }
        }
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

// ======================== Clickable trait 实现 ========================

impl Clickable for TabControl {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

// ======================== Hoverable trait 实现 ========================

impl Hoverable for TabControl {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        self.update_strip_hover(mx, my);
    }

    fn is_hovered(&self) -> bool {
        self.hovered_tab.is_some()
    }
}
