use huiyu_gui_graphics::basic_shape::text::Text;

#[derive(Debug, Clone, PartialEq)]
pub enum CheckBoxSize {
    Medium,
    Small,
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
            Self::Medium => 28.0,
            Self::Small => 20.0,
            Self::Mini => 14.0,
        }
    }
    
    pub fn border_width(&self) -> f32 {
        match self {
            Self::Medium => 2.0,
            Self::Small => 1.5,
            Self::Mini => 1.0,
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
            font_size: 16.0,
            font_family: "微软雅黑".to_string(),
            font_weight: "normal".to_string(),
            size: CheckBoxSize::Medium,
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
            font_size: 16.0,
            font_family: "微软雅黑".to_string(),
            font_weight: "normal".to_string(),
            size: CheckBoxSize::Medium,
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
        use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
        use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
        use huiyu_gui_graphics::basic_shape::line::Line;
        use huiyu_gui_graphics::basic_shape::point::Point;
        use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
        use huiyu_gui_ui::style::color::Color;
        use huiyu_gui_ui::style::color_style::ColorStyle;

        let bg_color = if self.checked {
            Color::rgb(100, 150, 250)
        } else if self.is_hovered {
            Color::rgb(70, 70, 80)
        } else {
            Color::rgb(50, 50, 55)
        };

        let box_size = self.size.box_size();
        let border_width = self.size.border_width();
        let box_x = self.x;
        let box_y = self.y + (self.height - box_size) / 2.0;

        let box_rect = Rectangle::new(box_x as i32, box_y as i32, box_size as i32, box_size as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(box_rect, draw_attr)));

        let border_color = if self.is_focused {
            Color::rgb(100, 150, 250)
        } else if self.is_hovered {
            Color::rgb(120, 120, 130)
        } else {
            Color::rgb(100, 100, 110)
        };
        let border_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));

        let top_rect = Rectangle::new(box_x as i32, box_y as i32, box_size as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top_rect, border_draw_attr.clone())));
        let bottom_rect = Rectangle::new(box_x as i32, (box_y + box_size - border_width) as i32, box_size as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_rect, border_draw_attr.clone())));
        let left_rect = Rectangle::new(box_x as i32, box_y as i32, border_width as i32, box_size as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left_rect, border_draw_attr.clone())));
        let right_rect = Rectangle::new((box_x + box_size - border_width) as i32, box_y as i32, border_width as i32, box_size as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right_rect, border_draw_attr)));

        if self.checked {
            let check_color = Color::rgb(255, 255, 255);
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
            
            let text_x = self.x + box_size + 8.0;
            let font_size = self.font_size;
            let box_center_y = box_y + box_size / 2.0;
            let text_y = box_center_y + font_size / 2.0 - 2.0;
            let text_color = Color::rgb(220, 220, 220);
            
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
