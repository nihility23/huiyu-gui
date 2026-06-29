use huiyu_gui_graphics::basic_shape::text::Text;

fn parse_border_color(color: &str) -> huiyu_gui_ui::style::color::Color {
    use huiyu_gui_ui::style::color::Color;
    
    let color = color.trim();
    if color.starts_with('#') {
        let hex = color.trim_start_matches('#');
        match hex.len() {
            6 => {
                let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
                let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
                let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
                Color::rgb(r, g, b)
            }
            8 => {
                let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
                let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
                let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
                let _a = u8::from_str_radix(&hex[6..8], 16).unwrap_or(255);
                Color::rgb(r, g, b)
            }
            _ => Color::rgb(100, 100, 110),
        }
    } else {
        match color.to_lowercase().as_str() {
            "red" => Color::rgb(255, 0, 0),
            "green" => Color::rgb(0, 255, 0),
            "blue" => Color::rgb(0, 0, 255),
            "white" => Color::rgb(255, 255, 255),
            "black" => Color::rgb(0, 0, 0),
            "gray" => Color::rgb(128, 128, 128),
            _ => Color::rgb(100, 100, 110),
        }
    }
}

/// 复选框尺寸枚举
/// 定义复选框支持的三种预设尺寸
#[derive(Debug, Clone, PartialEq)]
pub enum CheckBoxSize {
    /// 中等尺寸（默认）
    Medium,
    /// 小尺寸
    Small,
    /// 超小尺寸
    Mini,
}

impl Default for CheckBoxSize {
    fn default() -> Self {
        Self::Medium
    }
}

impl CheckBoxSize {
    pub fn box_size(&self) -> f32 {
        match self {
            Self::Medium => 20.0,
            Self::Small => 16.0,
            Self::Mini => 12.0,
        }
    }

    pub fn border_width(&self) -> f32 {
        match self {
            Self::Medium => 1.0,
            Self::Small => 1.0,
            Self::Mini => 0.8,
        }
    }
    
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "small" => Self::Small,
            "mini" => Self::Mini,
            _ => Self::Medium,
        }
    }
}

pub struct CheckBox {
    pub id: i64,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub label: String,
    pub checked: bool,
    pub is_focused: bool,
    pub is_hovered: bool,
    pub is_pressed: bool,
    pub font_size: f32,
    pub font_family: String,
    pub font_weight: String,
    pub size: CheckBoxSize,
    pub border_width: Option<f32>,
    pub border_color: Option<String>,
    pub border_radius: f32,
    /// 文本颜色（可选，支持颜色字符串解析）
    pub color: Option<String>,
    /// 是否禁用（禁用时不可交互、外观变暗）
    pub is_disabled: bool,
}

impl CheckBox {
    pub fn new(x: f32, y: f32, label: &str) -> Self {
        Self {
            id: 0,
            x, y,
            width: 14.0,
            height: 14.0,
            label: label.to_string(),
            checked: false,
            is_focused: false,
            is_hovered: false,
            is_pressed: false,
            font_size: 13.0,
            font_family: "微软雅黑".to_string(),
            font_weight: "normal".to_string(),
            size: CheckBoxSize::Medium,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
            color: None,
            is_disabled: false,
        }
    }

    pub fn with_size(x: f32, y: f32, width: f32, height: f32, label: &str) -> Self {
        Self {
            id: 0,
            x, y,
            width, height,
            label: label.to_string(),
            checked: false,
            is_focused: false,
            is_hovered: false,
            is_pressed: false,
            font_size: 13.0,
            font_family: "微软雅黑".to_string(),
            font_weight: "normal".to_string(),
            size: CheckBoxSize::Medium,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
            color: None,
            is_disabled: false,
        }
    }

    pub fn set_checked(&mut self, checked: bool) {
        self.checked = checked;
    }

    pub fn toggle(&mut self) {
        self.set_checked(!self.checked);
    }

    fn contains_point(&self, mx: f32, my: f32) -> bool {
        mx >= self.x && mx <= self.x + self.width + (self.label.len() as f32 * 8.0) + 5.0 &&
            my >= self.y && my <= self.y + self.height
    }
}

impl crate::component::widget::widget_trait::Widget for CheckBox {
    fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
        use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
        use huiyu_gui_graphics::basic_shape::line::Line;
        use huiyu_gui_graphics::basic_shape::point::Point;
        use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
        use huiyu_gui_ui::style::color::Color;
        use huiyu_gui_ui::style::color_style::ColorStyle;
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;

        let theme = crate::theme::get_theme();

        // 先填充整个 widget 区域的背景色，清除旧内容（增量渲染时避免残影）
        let bg_clear_color = Color::rgba(30, 30, 35, 255);
        let clear_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let clear_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_clear_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(clear_rect, clear_draw_attr)));

        let bg_color = if self.is_disabled {
            theme.checkbox_bg_disabled
        } else if self.checked {
            theme.primary_color
        } else if self.is_hovered {
            theme.checkbox_hover_bg
        } else {
            theme.checkbox_unchecked_bg
        };

        let box_size = self.size.box_size();
        let default_border_width = self.size.border_width();
        let actual_border_width = self.border_width.unwrap_or(default_border_width);
        let box_x = self.x;
        let box_y = self.y + (self.height - box_size) / 2.0;
        let radius = self.border_radius.min(box_size / 2.0);

        // 边框颜色：禁用时用禁用边框色，选中时与填充色一致，hover 时用主题色，否则用普通边框色
        let border_color = if self.is_disabled {
            theme.checkbox_border_disabled
        } else if self.checked {
            theme.primary_color
        } else if self.is_hovered {
            theme.checkbox_border_hover
        } else {
            theme.checkbox_border_normal
        };

        if actual_border_width > 0.0 {
            // 统一使用外层+内层矩形方案，避免整数截断和 stroke 毛边问题
            if radius > 0.0 {
                // 有圆角：外层圆角矩形（边框色）+ 内层圆角矩形（背景色）
                let outer_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let outer_rect = Rectangle::new_with_radius(
                    box_x as i32, box_y as i32,
                    box_size as i32, box_size as i32,
                    outer_radius,
                );
                let outer_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(outer_rect, outer_draw_attr)));

                let inner_bw = actual_border_width;
                let inner_x = box_x + inner_bw;
                let inner_y = box_y + inner_bw;
                let inner_size = box_size - 2.0 * inner_bw;
                if inner_size > 0.0 {
                    let inner_radius_val = (radius - inner_bw).max(0.0);
                    let inner_radius = Radius::new_with_same(Unit::Px(inner_radius_val as i32));
                    let inner_rect = Rectangle::new_with_radius(
                        inner_x as i32, inner_y as i32,
                        inner_size as i32, inner_size as i32,
                        inner_radius,
                    );
                    let inner_draw_attr = DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(inner_rect, inner_draw_attr)));
                }
            } else {
                // 无圆角：外层矩形（边框色）+ 内层矩形（背景色）
                let outer_rect = Rectangle::new(box_x as i32, box_y as i32, box_size as i32, box_size as i32);
                let outer_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(outer_rect, outer_draw_attr)));

                let inner_x = box_x + actual_border_width;
                let inner_y = box_y + actual_border_width;
                let inner_size = box_size - 2.0 * actual_border_width;
                if inner_size > 0.0 {
                    let inner_rect = Rectangle::new(inner_x as i32, inner_y as i32, inner_size as i32, inner_size as i32);
                    let inner_draw_attr = DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(inner_rect, inner_draw_attr)));
                }
            }
        } else {
            // 无边框：直接填充背景
            if radius > 0.0 {
                let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let rounded_rect = Rectangle::new_with_radius(
                    box_x as i32, box_y as i32,
                    box_size as i32, box_size as i32,
                    rounded_radius,
                );
                let draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(rounded_rect, draw_attr)));
            } else {
                let box_rect = Rectangle::new(box_x as i32, box_y as i32, box_size as i32, box_size as i32);
                let draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(box_rect, draw_attr)));
            }
        }

        if self.checked {
            use huiyu_gui_graphics::attr::StrokeAttr;
            use huiyu_gui_ui::style::font::{Font, FontWeight};

            let check_color = if self.is_disabled {
                theme.checkbox_text_disabled
            } else {
                theme.checkbox_check_mark_color
            };
            let line_width = box_size * 0.08;

            let padding = box_size * 0.22;
            let check_height = box_size * 0.5;
            let check_width = box_size * 0.25;

            let short_line_start_x = box_x + padding;
            let short_line_start_y = box_y + box_size * 0.55;
            let short_line_end_x = short_line_start_x + check_width;
            let short_line_end_y = short_line_start_y + check_height * 0.4;

            let long_line_end_x = box_x + box_size - padding;
            let long_line_end_y = box_y + padding;

            let short_line = Line {
                p1: Point::new(short_line_start_x as i32, short_line_start_y as i32),
                p2: Point::new(short_line_end_x as i32, short_line_end_y as i32),
                width: line_width,
                color: check_color,
            };
            let line_draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(line_width as u32).color_style(ColorStyle::Color(check_color)));
            render.draw_shape(Shape::Line(ShapeAttr(short_line, line_draw_attr.clone())));

            let long_line = Line {
                p1: Point::new(short_line_end_x as i32, short_line_end_y as i32),
                p2: Point::new(long_line_end_x as i32, long_line_end_y as i32),
                width: line_width,
                color: check_color,
            };
            render.draw_shape(Shape::Line(ShapeAttr(long_line, line_draw_attr)));
        }

        if !self.label.is_empty() {
            use huiyu_gui_ui::style::font::{Font, FontWeight};

            let text_x = self.x + box_size + 6.0;
            let font_size = self.font_size;
            let box_center_y = box_y + box_size / 2.0;
            let text_y = box_center_y - font_size / 2.0;
            let text_color = if self.is_disabled {
                theme.checkbox_text_disabled
            } else {
                theme.checkbox_text_color
            };

            let weight = match self.font_weight.to_lowercase().as_str() {
                "bold" => FontWeight::Bold,
                "thin" => FontWeight::Thin,
                "light" => FontWeight::Light,
                "medium" => FontWeight::Medium,
                _ => FontWeight::Normal,
            };

            let font = Font {
                family: self.font_family.clone(),
                size: font_size,
                weight,
                ..Default::default()
            };

            let text = Text::new(text_x as i32, text_y as i32, self.label.clone())
                .with_font(font);
            let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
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
        (self.width, self.height)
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
            "text" => self.label = value.to_string(),
            "color" => self.color = Some(value.to_string()),
            "font-size" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.font_size = v;
                }
            }
            "checked" => self.checked = value == "true" || value == "1",
            "disabled" => {
                let was_disabled = self.is_disabled;
                self.is_disabled = value == "true" || value == "1";
                // 切换为 disabled 时主动清除 focus/hover/pressed 状态
                if self.is_disabled && !was_disabled {
                    self.is_focused = false;
                    self.is_hovered = false;
                    self.is_pressed = false;
                }
            }
            _ => {}
        }
    }
}

impl crate::component::widget::widget_trait::Clickable for CheckBox {
    fn on_click(&mut self) {
        self.toggle();
    }
    
    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {
    }
}

pub struct CheckBoxGroup {
    pub check_boxes: Vec<CheckBox>,
    pub x: f32,
    pub y: f32,
    pub spacing: f32,
}

impl CheckBoxGroup {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            check_boxes: Vec::new(),
            x, y,
            spacing: 30.0,
        }
    }

    pub fn add_check_box(&mut self, label: &str) -> usize {
        let index = self.check_boxes.len();
        let cb_y = self.y + index as f32 * self.spacing;
        self.check_boxes.push(CheckBox::new(self.x, cb_y, label));
        index
    }

    pub fn get_checked(&self) -> Vec<bool> {
        self.check_boxes.iter().map(|cb| cb.checked).collect()
    }

    pub fn get_checked_indices(&self) -> Vec<usize> {
        self.check_boxes.iter()
            .enumerate()
            .filter(|(_, cb)| cb.checked)
            .map(|(i, _)| i)
            .collect()
    }
}
