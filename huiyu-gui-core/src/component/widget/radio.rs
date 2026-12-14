//! 单选按钮组控件模块
//! 提供单选按钮组组件，支持垂直/水平排列和互斥选择

use crate::component::widget::widget_trait::Widget;
use crate::component::widget::select::SelectOption;
use crate::operation::clickable::Clickable;
use crate::operation::hoverable::Hoverable;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::circle::Circle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

/// 单选按钮组结构体
/// 一组互斥的单选按钮，同一时间只能选中一个选项
pub struct RadioGroup {
    /// 控件组的x坐标位置
    pub x: f32,
    /// 控件组的y坐标位置
    pub y: f32,
    /// 控件组的宽度
    pub width: f32,
    /// 控件组的高度
    pub height: f32,

    /// 可选项列表
    pub options: Vec<SelectOption>,
    /// 当前选中项的索引
    pub selected_index: usize,
    /// 鼠标是否悬停在控件组上
    pub is_hovered: bool,
    /// 当前悬停的项索引（可选）
    pub hovered_index: Option<usize>,
    /// 每个选项项的高度（垂直模式）
    pub item_height: f32,
    /// 单选按钮圆圈的尺寸
    pub radio_size: f32,
    /// 排列方向
    pub direction: RadioDirection,
    /// 文本字体大小
    pub font_size: f32,
    /// 边框颜色（可选，支持颜色字符串解析）
    pub border_color: Option<String>,
    /// 选项之间的间距
    pub spacing: f32,
}

/// 单选按钮排列方向枚举
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RadioDirection {
    /// 垂直排列（从上到下）
    Vertical,
    /// 水平排列（从左到右）
    Horizontal,
}

impl RadioGroup {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            options: Vec::new(),
            selected_index: 0,
            is_hovered: false,
            hovered_index: None,
            item_height: 20.0,
            radio_size: 6.0,
            direction: RadioDirection::Horizontal,
            font_size: 12.0,
            border_color: None,
            spacing: 12.0,
        }
    }

    /// 设置选项列表，返回选项是否真的发生了变化（同值重灌不标脏）。
    pub fn set_options(&mut self, options: Vec<SelectOption>) -> bool {
        if self.options == options {
            return false;
        }
        self.options = options;
        if self.selected_index >= self.options.len() {
            self.selected_index = 0;
        }
        true
    }

    pub fn add_option(&mut self, label: &str, value: &str) {
        self.options.push(SelectOption::new(label, value));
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
    }

    fn estimate_text_width(&self, text: &str) -> f32 {
        let char_count = text.chars().count();
        char_count as f32 * self.font_size * 0.6
    }

    fn get_horizontal_offsets(&self) -> Vec<f32> {
        let mut offsets = Vec::with_capacity(self.options.len());
        let mut current_x = 0.0f32;
        for option in &self.options {
            offsets.push(current_x);
            let text_w = self.estimate_text_width(&option.label);
            let item_w = self.radio_size * 2.0 + 6.0 + text_w + self.spacing;
            current_x += item_w;
        }
        offsets
    }

    fn get_item_rect(&self, index: usize) -> (f32, f32, f32, f32) {
        match self.direction {
            RadioDirection::Vertical => {
                let iy = self.y + index as f32 * self.item_height;
                (self.x, iy, self.width, self.item_height)
            }
            RadioDirection::Horizontal => {
                let offsets = self.get_horizontal_offsets();
                let ix = self.x + offsets.get(index).copied().unwrap_or(0.0);
                let text_w = self.estimate_text_width(&self.options[index].label);
                let item_w = self.radio_size * 2.0 + 6.0 + text_w + self.spacing;
                (ix, self.y, item_w, self.height)
            }
        }
    }

    fn hit_test(&self, mx: f32, my: f32) -> Option<usize> {
        for i in 0..self.options.len() {
            let (ix, iy, iw, ih) = self.get_item_rect(i);
            if mx >= ix && mx <= ix + iw && my >= iy && my <= iy + ih {
                return Some(i);
            }
        }
        None
    }
}

impl Clickable for RadioGroup {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        if let Some(index) = self.hit_test(mx, my) {
            self.selected_index = index;
            return true;
        }
        false
    }

    fn handle_mouse_release(&mut self) {}

    fn is_pressed(&self) -> bool {
        false
    }
}

impl Hoverable for RadioGroup {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        self.hovered_index = self.hit_test(mx, my);
        self.is_hovered = self.hovered_index.is_some();
    }

    fn is_hovered(&self) -> bool {
        self.is_hovered
    }
}

impl Widget for RadioGroup {
    fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        use crate::component::widget::widget_trait::parse_color;

        let theme = crate::theme::get_theme();

        for (i, option) in self.options.iter().enumerate() {
            let (ix, iy, _iw, ih) = self.get_item_rect(i);
            let is_selected = i == self.selected_index;
            let is_item_hovered = self.hovered_index == Some(i);

            // 圆心居中于行高
            let cx = ix + self.radio_size + 1.0;
            let cy = iy + ih / 2.0;
            let r = self.radio_size;

            // 1. 绘制外圈背景填充——走主题 `radio_unselected_bg`（浅主题 = 白、深主题 = 深灰）。
            //    悬停不再改变背景亮度（无专属主题字段），仅以边框颜色变化提供反馈，保持主题一致。
            let bg_circle = Circle::new(cx, cy, r);
            let bg_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.radio_unselected_bg)));
            render.draw_shape(Shape::Circle(ShapeAttr(bg_circle, bg_draw_attr)));

            // 2. 绘制外圈边框（1px 细线）——优先级：`self.border_color`（DSL 显式声明）> 选中 > 悬停 > 常态；
            //    后三档全部读主题（`radio_selected_dot` / `radio_border_focused` / `radio_border_normal`），
            //    不再硬编 rgb()，保证浅底上能看见「白圈 + 深字」、深色下同样自适应。
            let border_color = if let Some(ref color) = self.border_color {
                parse_color(color).unwrap_or(theme.radio_border_normal)
            } else if is_selected {
                theme.radio_selected_dot
            } else if is_item_hovered {
                theme.radio_border_focused
            } else {
                theme.radio_border_normal
            };
            let ring_circle = Circle::new(cx, cy, r);
            let ring_draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().color_style(ColorStyle::Color(border_color)).line_width(1));
            render.draw_shape(Shape::Circle(ShapeAttr(ring_circle, ring_draw_attr)));

            // 3. 选中时绘制内圆点（半径为外圈的 40%，更精致）
            if is_selected {
                let dot_radius = r * 0.4;
                let dot_circle = Circle::new(cx, cy, dot_radius);
                let dot_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.radio_selected_dot)));
                render.draw_shape(Shape::Circle(ShapeAttr(dot_circle, dot_draw_attr)));
            }

            // 4. 绘制文本（文本视觉中心与圆心对齐）——走主题 `radio_text_color`（浅主题 = 深字、深主题 = 浅字），
            //    选中/悬停不再以文本亮度变体（无专属主题字段），选中信号已由内点与边框承担。
            let text_x = cx + r + 4.0;
            // 与 Label 的 VAlign::Center 一致：text_y = center_y - font_size / 2
            let text_y = cy - self.font_size / 2.0;
            let text = Text::new(text_x as i32, text_y as i32, option.label.clone())
                .with_font(Font::new(theme.font_family.clone(), self.font_size));
            let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.radio_text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));
        }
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
        match self.direction {
            RadioDirection::Vertical => {
                let total_h = if self.height > 0.0 {
                    self.height
                } else {
                    self.options.len().max(1) as f32 * self.item_height
                };
                (self.width, total_h)
            }
            RadioDirection::Horizontal => {
                let offsets = self.get_horizontal_offsets();
                let total_w = if self.width > 0.0 {
                    self.width
                } else if let Some(&last_offset) = offsets.last() {
                    let last_text_w = self.estimate_text_width(&self.options.last().map(|o| o.label.as_str()).unwrap_or(""));
                    last_offset + self.radio_size * 2.0 + 8.0 + last_text_w
                } else {
                    100.0
                };
                let h = self.height.max(self.item_height);
                (total_w, h)
            }
        }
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
}

impl crate::component::widget::widget_trait::Clickable for RadioGroup {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}
