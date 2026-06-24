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

pub struct Select {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    pub options: Vec<SelectOption>,
    pub selected_index: usize,
    pub is_expanded: bool,
    pub is_focused: bool,
    pub is_hovered: bool,
    hovered_index: Option<usize>,
    /// 与 overlay render_fn 共享的 hovered_index（-1 表示 None）
    hovered_index_shared: Arc<AtomicI32>,
    is_pressed: bool,
    pub background_color: Option<Color>,
    pub hover_bg_color: Option<String>,
    pub border_radius: f32,
    pub border_width: Option<f32>,
    pub border_color: Option<String>,
    pub font_size: f32,
    /// 占位符文本（无选项选中时显示）
    pub placeholder: String,
    /// 文本颜色（可选，支持颜色字符串解析）
    pub color: Option<String>,
}

impl Select {
    const FONT_SIZE: f32 = 12.0;
    const VERTICAL_PADDING: f32 = 10.0;

    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            options: Vec::new(),
            selected_index: 0,
            is_expanded: false,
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
        self.is_expanded = false;
    }

    pub fn set_options(&mut self, options: Vec<SelectOption>) {
        self.options = options;
        if self.selected_index >= self.options.len() {
            self.selected_index = 0;
        }
    }

    pub fn set_options_from_pairs(&mut self, options: Vec<(String, String)>) {
        self.options = options.into_iter()
            .map(|(label, value)| SelectOption::new(&label, &value))
            .collect();
    }

    pub fn get_hovered_index(&self) -> Option<usize> {
        self.hovered_index
    }

    /// 设置 hovered_index，同时更新共享的原子值供 overlay render_fn 读取
    fn set_hovered_index(&mut self, index: Option<usize>) {
        self.hovered_index = index;
        self.hovered_index_shared.store(
            index.map_or(-1, |i| i as i32),
            Ordering::Relaxed,
        );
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
            self.is_expanded = !self.is_expanded;
            self.is_pressed = true;
            tracing::debug!("Select toggled: is_expanded={}, options_count={}", self.is_expanded, self.options.len());
            return true;
        }

        if self.is_expanded {
            let item_h = self.dropdown_item_height();
            let list_y = self.y + display_h;
            let list_height = (self.options.len() as f32) * item_h;

            if mx >= self.x && mx <= self.x + self.width
                && my >= list_y && my <= list_y + list_height {
                let clicked_index = ((my - list_y) / item_h) as usize;
                if clicked_index < self.options.len() {
                    self.selected_index = clicked_index;
                    self.is_expanded = false;
                    self.is_pressed = true;
                    return true;
                }
            }
        }

        if self.is_expanded || self.is_focused {
            self.is_expanded = false;
            self.is_focused = false;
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
        let list_height = (self.options.len() as f32) * item_h;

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
            let hovered_idx = ((my - list_y) / item_h) as usize;
            if hovered_idx < self.options.len() {
                self.set_hovered_index(Some(hovered_idx));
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
        match attr_name {
            "placeholder" => self.placeholder = value.to_string(),
            "color" => self.color = Some(value.to_string()),
            "border-color" => self.border_color = Some(value.to_string()),
            _ => {}
        }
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

        // 主体背景色
        let bg_color = if self.is_hovered {
            if let Some(ref hover_bg) = self.hover_bg_color {
                parse_color(hover_bg).unwrap_or(theme.select_option_bg_hover)
            } else if let Some(ref bg) = self.background_color {
                Color::rgba(
                    (bg.red as f32 * 1.1).min(255.0) as u8,
                    (bg.green as f32 * 1.1).min(255.0) as u8,
                    (bg.blue as f32 * 1.1).min(255.0) as u8,
                    255,
                )
            } else {
                theme.select_option_bg_normal
            }
        } else if let Some(ref bg) = self.background_color {
            *bg
        } else if self.is_focused {
            theme.select_option_bg_normal
        } else {
            theme.surface_color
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
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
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
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(inner_rect, inner_draw_attr)));
            }
        }

        // 选中项文本
        if !self.options.is_empty() {
            let text = Text::new(
                (self.x + 8.0) as i32,
                (self.y + (display_h - self.font_size) / 2.0) as i32,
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
        let list_height = (self.options.len() as f32) * item_h;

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

        // 选项列表
        for (i, option) in self.options.iter().enumerate() {
            let option_y = list_y + (i as f32) * item_h;

            if Some(i) == self.hovered_index || i == self.selected_index {
                let option_rect = Rectangle::new(self.x as i32, option_y as i32, self.width as i32, item_h as i32);
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_bg_hover)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(option_rect, draw_attr)));
            }

            let text = Text::new(
                (self.x + 8.0) as i32,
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
        let item_h = self.dropdown_item_height();
        let list_height = (self.options.len() as f32) * item_h;
        // bounds 包含主体区域和下拉列表区域，确保点击主体时也能被 overlay 检测到
        let bounds = (self.x, self.y, self.width, display_h + list_height);

        // 渲染回调：克隆 Select 的渲染所需数据（hovered_index 通过共享原子读取，无需重新注册）
        let x = self.x;
        let y = self.y;
        let width = self.width;
        let options = self.options.clone();
        let selected_index = self.selected_index;
        let hovered_index_shared = Arc::clone(&self.hovered_index_shared);
        let font_size = self.font_size;
        let is_expanded = self.is_expanded;

        let render_fn: crate::component::widget::widget_trait::OverlayRenderFn =
            Box::new(move |render: &mut dyn Render| {
                if !is_expanded {
                    return;
                }

                let theme = crate::theme::get_theme();
                let display_h = font_size + Self::VERTICAL_PADDING * 2.0;
                let item_h_val = display_h * 0.8;
                let list_y = y + display_h;
                let list_height = (options.len() as f32) * item_h_val;

                // 从共享原子读取当前 hovered_index
                let hovered_index = {
                    let val = hovered_index_shared.load(Ordering::Relaxed);
                    if val >= 0 { Some(val as usize) } else { None }
                };

                // 下拉列表边框：外层矩形（边框色）+ 内层矩形（背景色）
                let border_color = theme.border_color;
                let border_width = 1.0;
                let outer_rect = Rectangle::new(x as i32, list_y as i32, width as i32, list_height as i32);
                let outer_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(outer_rect, outer_draw_attr)));

                let inner_x = x + border_width;
                let inner_y = list_y + border_width;
                let inner_w = width - 2.0 * border_width;
                let inner_h = list_height - 2.0 * border_width;
                if inner_w > 0.0 && inner_h > 0.0 {
                    let inner_rect = Rectangle::new(inner_x as i32, inner_y as i32, inner_w as i32, inner_h as i32);
                    let inner_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_dropdown_bg)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(inner_rect, inner_draw_attr)));
                }

                // 选项列表
                for (i, option) in options.iter().enumerate() {
                    let option_y = list_y + (i as f32) * item_h_val;

                    if Some(i) == hovered_index || i == selected_index {
                        let option_rect = Rectangle::new(x as i32, option_y as i32, width as i32, item_h_val as i32);
                        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_bg_hover)));
                        render.draw_shape(Shape::Rectangle(ShapeAttr(option_rect, draw_attr)));
                    }

                    let text = Text::new(
                        (x + 10.0) as i32,
                        (option_y + (item_h_val - font_size) / 2.0) as i32,
                        option.label.clone(),
                    ).with_font(Font::new(theme.font_family.clone(), font_size));
                    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_text_color)));
                    render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
                }
            });

        // 点击检测回调
        let click_x = self.x;
        let click_y = self.y;
        let click_width = self.width;
        let click_options_count = self.options.len();
        let click_display_h = display_h;
        let click_item_h = item_h;

        let click_fn: crate::component::widget::widget_trait::OverlayClickFn =
            Box::new(move |mx: f32, my: f32| -> bool {
                // 检测主体区域和下拉列表区域
                let list_y = click_y + click_display_h;
                let list_height = (click_options_count as f32) * click_item_h;
                mx >= click_x && mx <= click_x + click_width
                    && my >= click_y && my <= list_y + list_height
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
