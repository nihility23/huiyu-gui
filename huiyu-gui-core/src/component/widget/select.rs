//! 下拉选择框控件模块
//! 提供下拉式选择组件，支持单选、悬停效果和自定义样式

use crate::component::widget::widget_trait::Widget;
use crate::operation::clickable::Clickable;
use crate::operation::hoverable::Hoverable;

/// 选择选项结构体
/// 表示下拉列表中的一个可选项
#[derive(Clone)]
pub struct SelectOption {
    /// 选项显示的标签文本
    pub label: String,
    /// 选项对应的值
    pub value: String,
}

/// 选择选项的实现方法
impl SelectOption {
    /// 创建一个新的选择选项
    pub fn new(label: &str, value: &str) -> Self {
        Self {
            label: label.to_string(),
            value: value.to_string(),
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

#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Select {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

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
}

impl Select {
    const FONT_SIZE: f32 = 12.0;
    const VERTICAL_PADDING: f32 = 10.0;
    /// 下拉弹出面板最多同时显示的选项行数，超出则钳制高度并启用内部滚动，
    /// 避免选项过多时弹出面板过长（溢出窗口/滚动产生残影黑条）。
    const MAX_DROPDOWN_ROWS: usize = 8;

    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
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
        }
    }

    /// wrap_content模式：高度由字体大小+内边距决定
    pub fn wrap_content_height(&self) -> f32 {
        self.font_size + Self::VERTICAL_PADDING * 2.0
    }

    /// 下拉选项高度：主体高度的80%
    pub fn dropdown_item_height(&self) -> f32 {
        self.wrap_content_height() * 0.8
    }

    /// 下拉列表全部选项展开后的完整高度（未钳制）。
    pub fn dropdown_full_height(&self) -> f32 {
        (self.visible_option_count() as f32) * self.dropdown_item_height()
    }

    /// 下拉列表实际可见高度：完整高度与行数上限钳制后的较小值。
    pub fn dropdown_visible_height(&self) -> f32 {
        let cap = (Self::MAX_DROPDOWN_ROWS as f32) * self.dropdown_item_height();
        self.dropdown_full_height().min(cap)
    }

    /// 下拉列表最大可滚动偏移（完整高度减去可见高度）。
    pub fn dropdown_scroll_max(&self) -> f32 {
        (self.dropdown_full_height() - self.dropdown_visible_height()).max(0.0)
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
        let vis_h = self.dropdown_visible_height();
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

    /// 多选：切换某选项的选中状态，下拉保持展开，并记录待派发的 @change 值
    pub fn toggle_option(&mut self, orig_idx: usize) {
        if orig_idx >= self.options.len() {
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

    /// 多选：当前选中项的标签列表（用于主体文本显示）
    fn selected_labels(&self) -> Vec<String> {
        self.selected_set.iter()
            .filter_map(|&i| self.options.get(i).map(|o| o.label.clone()))
            .collect()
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

    pub fn set_options(&mut self, options: Vec<SelectOption>) {
        self.options = options;
        if self.selected_index >= self.options.len() {
            self.selected_index = 0;
        }
        self.selected_set.retain(|&i| i < self.options.len());
        self.update_filtered_indices();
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
}

impl Clickable for Select {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        let display_h = self.wrap_content_height();
        let in_main = mx >= self.x && mx <= self.x + self.width
            && my >= self.y && my <= self.y + display_h;

        tracing::debug!("Select handle_mouse_click: mx={}, my={}, x={}, y={}, w={}, display_h={}, in_main={}", 
            mx, my, self.x, self.y, self.width, display_h, in_main);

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
            }
            tracing::debug!("Select toggled: is_expanded={}, options_count={}", self.is_expanded, self.options.len());
            return true;
        }

        if self.is_expanded {
            let item_h = self.dropdown_item_height();
            let list_y = self.y + display_h;
            let visible_count = self.visible_option_count();
            // 钳制后的可见高度：命中判定不得超出该范围，否则点击到窗口内
            // 面板外的空白会被误判为选项。
            let list_height = self.dropdown_visible_height();
            let scroll = self.dropdown_scroll;

            if mx >= self.x && mx <= self.x + self.width
                && my >= list_y && my <= list_y + list_height {
                let clicked_display_index = ((my - list_y + scroll) / item_h) as usize;
                if clicked_display_index < visible_count {
                    // 通过 filtered_indices 映射回原始索引
                    let orig_idx = self.filtered_indices[clicked_display_index];
                    if self.is_multiple {
                        // 多选：切换选中态，下拉保持展开，不重置过滤
                        self.toggle_option(orig_idx);
                        self.is_pressed = true;
                        return true;
                    }
                    self.selected_index = orig_idx;
                    self.is_expanded = false;
                    self.is_pressed = true;
                    self.reset_filter_state();
                    return true;
                }
            }
        }

        if self.is_expanded || self.is_focused {
            self.is_expanded = false;
            self.is_focused = false;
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
        let display_h = self.wrap_content_height();
        let in_main = mx >= self.x && mx <= self.x + self.width
            && my >= self.y && my <= self.y + display_h;

        let item_h = self.dropdown_item_height();
        let list_y = self.y + display_h;
        let visible_count = self.visible_option_count();
        let list_height = self.dropdown_visible_height();
        let scroll = self.dropdown_scroll;

        // 更新主体 hover 状态
        self.is_hovered = in_main || (self.is_expanded && {
            mx >= self.x && mx <= self.x + self.width
                && my >= list_y && my <= list_y + list_height
        });

        if !self.is_expanded {
            self.set_hovered_index(None);
            return;
        }

        if mx >= self.x && mx <= self.x + self.width
            && my >= list_y && my <= list_y + list_height {
            let hovered_display_idx = ((my - list_y + scroll) / item_h) as usize;
            if hovered_display_idx < visible_count {
                // 通过 filtered_indices 映射回原始索引
                self.set_hovered_index(Some(self.filtered_indices[hovered_display_idx]));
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
        (self.width, self.wrap_content_height())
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

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // multiple 需附带副作用：关闭多选时清空 selected_set，不走字段宏。
        if attr_name == "multiple" {
            self.is_multiple = crate::ui::attr_parse::parse_bool(value);
            if !self.is_multiple {
                self.selected_set.clear();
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
        let display_h = self.wrap_content_height();

        // 主体背景色（纯色或渐变；hover 对纯色作增亮，渐变原样透传）
        let bg_style: ColorStyle = if self.is_hovered {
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

        if self.is_expanded && self.is_filterable {
            // 展开且可过滤时，主体变为搜索输入框
            if self.filter_text.is_empty() {
                // 显示 placeholder
                let ph_text = if self.placeholder.is_empty() { "搜索..." } else { &self.placeholder };
                let text = Text::new(text_x as i32, text_y as i32, ph_text.to_string())
                    .with_font(Font::new(theme.font_family.clone(), self.font_size));
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.input_placeholder_color)));
                render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
            } else {
                // 显示 filter_text + 光标
                let text = Text::new(text_x as i32, text_y as i32, self.filter_text.clone())
                    .with_font(Font::new(theme.font_family.clone(), self.font_size));
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_text_color)));
                render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));

                // 渲染光标线
                let text_before_cursor: String = self.filter_text.chars().take(self.filter_cursor).collect();
                let cursor_x = text_x + render.get_text_width(&text_before_cursor, self.font_size);
                let cursor_y1 = self.y + 4.0;
                let cursor_y2 = self.y + display_h - 4.0;
                let cursor_line = Line {
                    p1: Point::new(cursor_x as i32, cursor_y1 as i32),
                    p2: Point::new(cursor_x as i32, cursor_y2 as i32),
                    width: 1.0,
                    color: theme.input_cursor_color,
                };
                let cursor_draw_attr = DrawAttr::new()
                    .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(theme.input_cursor_color)));
                render.draw_shape(Shape::Line(ShapeAttr(cursor_line, cursor_draw_attr)));
            }
        } else if self.is_multiple {
            // 多选：主体显示已选项标签拼接（无选中时显示占位符）
            let labels = self.selected_labels();
            let (disp, is_placeholder) = if labels.is_empty() {
                (
                    if self.placeholder.is_empty() { "请选择".to_string() } else { self.placeholder.clone() },
                    true,
                )
            } else {
                (labels.join(", "), false)
            };
            let text = Text::new(text_x as i32, text_y as i32, disp)
                .with_font(Font::new(theme.font_family.clone(), self.font_size));
            let color = if is_placeholder {
                theme.input_placeholder_color
            } else {
                theme.select_option_text_color
            };
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        } else if !self.options.is_empty() {
            // 非过滤模式：显示选中项文本
            let text = Text::new(
                text_x as i32,
                text_y as i32,
                self.options[self.selected_index].label.clone(),
            ).with_font(Font::new(theme.font_family.clone(), self.font_size));
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        }

        // 下拉箭头（V/Λ 形）
        let arrow_cx = self.x + self.width - 10.0;
        let arrow_cy = self.y + display_h / 2.0;
        let arrow_color = theme.select_arrow_color;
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

    /// 渲染下拉弹出内容（在 Overlay 层调用）
    pub fn render_dropdown(&self, render: &mut dyn Render) {
        if !self.is_expanded {
            return;
        }

        let theme = crate::theme::get_theme();
        let display_h = self.wrap_content_height();
        let item_h = self.dropdown_item_height();
        let list_y = self.y + display_h;
        let visible_count = self.visible_option_count();
        let list_height = (visible_count as f32) * item_h;

        // 下拉列表边框：外层矩形（边框色）+ 内层矩形（背景色）
        let border_color = theme.border_color;
        let border_width = 1.0;
        let outer_rect = Rectangle::new(self.x as i32, list_y as i32, self.width as i32, list_height as i32);
        let outer_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(outer_rect, outer_draw_attr)));

        let inner_x = self.x + border_width;
        let inner_y = list_y + border_width;
        let inner_w = self.width - 2.0 * border_width;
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

            if Some(orig_idx) == self.hovered_index || self.is_option_selected(orig_idx) {
                let option_rect = Rectangle::new(self.x as i32, option_y as i32, self.width as i32, item_h as i32);
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_bg_hover)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(option_rect, draw_attr)));
            }

            // 多选：为已选项绘制勾选标记
            if self.is_multiple && self.is_option_selected(orig_idx) {
                let check = Text::new(
                    (self.x + 8.0) as i32,
                    (option_y + (item_h - self.font_size) / 2.0) as i32,
                    "✓".to_string(),
                ).with_font(Font::new(theme.font_family.clone(), self.font_size));
                let check_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_text_color)));
                render.draw_shape(Shape::Text(ShapeAttr(check, check_attr)));
            }

            let text = Text::new(
                (self.x + if self.is_multiple { 26.0 } else { 8.0}) as i32,
                (option_y + (item_h - self.font_size) / 2.0) as i32,
                option.label.clone(),
            ).with_font(Font::new(theme.font_family.clone(), self.font_size));
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        }
    }

    /// 创建 Overlay 条目（展开时调用）
    ///
    /// 将下拉弹出内容注册到 Overlay 层，使其能覆盖兄弟节点
    /// hovered_index 通过 Arc<AtomicI32> 共享，hover 变化时无需重新注册 overlay
    pub fn create_overlay_entry(&self, source_id: u64) -> crate::component::widget::widget_trait::OverlayEntry {
        let display_h = self.wrap_content_height();
        // 钳制后的可见高度：选项超过 MAX_DROPDOWN_ROWS 时列表固定高度 + 内部滚动，
        // 不再无限拉长（溢出窗口/滚动残影 → 黑条）。
        let list_height = self.dropdown_visible_height();
        // 屏幕坐标：overlay 由 registry 以屏幕坐标渲染/命中，故 y 需减去滚动偏移。
        // 顶层 Select scroll_offset=0，行为与之前一致。
        let screen_y = self.y - self.scroll_offset;
        // bounds 包含主体区域和（钳制后的）下拉列表区域，确保点击主体时也能被 overlay 检测到
        let bounds = (self.x, screen_y, self.width, display_h + list_height);

        // 渲染回调：克隆 Select 的渲染所需数据（hovered_index / dropdown_scroll 通过共享原子读取，无需重新注册）
        let x = self.x;
        let y = screen_y;
        let width = self.width;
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
                if !is_expanded {
                    return;
                }

                let theme = crate::theme::get_theme();
                let display_h = font_size + Self::VERTICAL_PADDING * 2.0;
                let item_h_val = display_h * 0.8;
                let list_y = y + display_h;
                let count = filtered_indices.len();
                let full_height = (count as f32) * item_h_val;
                let cap = (Self::MAX_DROPDOWN_ROWS as f32) * item_h_val;
                let vis_h = full_height.min(cap);
                let scroll_max = (full_height - vis_h).max(0.0);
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
                let outer_rect = Rectangle::new(x as i32, list_y as i32, width as i32, vis_h as i32);
                let outer_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(outer_rect, outer_draw_attr)));

                let inner_x = x + border_width;
                let inner_y = list_y + border_width;
                let inner_w = width - 2.0 * border_width;
                let inner_h = vis_h - 2.0 * border_width;
                if inner_w > 0.0 && inner_h > 0.0 {
                    let inner_rect = Rectangle::new(inner_x as i32, inner_y as i32, inner_w as i32, inner_h as i32);
                    let inner_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_dropdown_bg)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(inner_rect, inner_draw_attr)));
                }

                // 选项列表 - 裁剪到可见高度，超出部分随 scroll 位移，仅绘制可见范围内的项
                render.push_clip(x as i32, list_y as i32, width as u32, vis_h as u32);
                for (display_idx, &orig_idx) in filtered_indices.iter().enumerate() {
                    let option_y = list_y + (display_idx as f32) * item_h_val - scroll;
                    // 跳过完全不在可见窗口内的项（上下各留一行余量）
                    if option_y + item_h_val < list_y || option_y > list_y + vis_h {
                        continue;
                    }
                    let option = &options[orig_idx];

                    let is_selected = if is_multiple {
                        selected_set.contains(&orig_idx)
                    } else {
                        orig_idx == selected_index
                    };
                    if Some(orig_idx) == hovered_index || is_selected {
                        let option_rect = Rectangle::new(x as i32, option_y as i32, width as i32, item_h_val as i32);
                        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_bg_hover)));
                        render.draw_shape(Shape::Rectangle(ShapeAttr(option_rect, draw_attr)));
                    }

                    // 多选：为已选项绘制勾选标记
                    if is_multiple && is_selected {
                        let check = Text::new(
                            (x + 10.0) as i32,
                            (option_y + (item_h_val - font_size) / 2.0) as i32,
                            "✓".to_string(),
                        ).with_font(Font::new(theme.font_family.clone(), font_size));
                        let check_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_text_color)));
                        render.draw_shape(Shape::Text(ShapeAttr(check, check_attr)));
                    }

                    let text = Text::new(
                        (x + if is_multiple { 28.0 } else { 10.0 }) as i32,
                        (option_y + (item_h_val - font_size) / 2.0) as i32,
                        option.label.clone(),
                    ).with_font(Font::new(theme.font_family.clone(), font_size));
                    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_text_color)));
                    render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
                }
                render.pop_clip();

                // 滚动条：仅当内容超过可见高度时绘制（提示可滚动，与主题浅色滚动条一致）
                if scroll_max > 0.0 {
                    let sb_w = 6.0;
                    let sb_x = x + width - sb_w - 2.0;
                    let track_h = vis_h;
                    let thumb_h = (track_h * (vis_h / full_height)).max(16.0);
                    let thumb_y = list_y + (scroll / scroll_max) * (track_h - thumb_h);
                    let thumb = Rectangle::new(sb_x as i32, thumb_y as i32, sb_w as i32, thumb_h as i32);
                    let thumb_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.list_scrollbar_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(thumb, thumb_attr)));
                }
            });

        // 点击检测回调
        let click_x = self.x;
        let click_y = self.y - self.scroll_offset;
        let click_width = self.width;
        let click_display_h = display_h;
        let click_list_h = list_height;

        let click_fn: crate::component::widget::widget_trait::OverlayClickFn =
            Box::new(move |mx: f32, my: f32| -> bool {
                // 检测主体区域和（钳制后的）下拉列表区域
                let list_y = click_y + click_display_h;
                mx >= click_x && mx <= click_x + click_width
                    && my >= click_y && my <= list_y + click_list_h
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
