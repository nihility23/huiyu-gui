use crate::component::widget::widget_trait::Widget;
use crate::component::widget::select::SelectOption;
use crate::operation::clickable::Clickable;
use crate::operation::hoverable::Hoverable;

#[cfg(feature = "tiny-skia")]
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
#[cfg(feature = "tiny-skia")]
use huiyu_gui_graphics::basic_shape::circle::Circle;
#[cfg(feature = "tiny-skia")]
use huiyu_gui_graphics::basic_shape::text::Text;
#[cfg(feature = "tiny-skia")]
use huiyu_gui_graphics::render::Render;
#[cfg(feature = "tiny-skia")]
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
#[cfg(feature = "tiny-skia")]
use huiyu_gui_ui::style::color::Color;
#[cfg(feature = "tiny-skia")]
use huiyu_gui_ui::style::color_style::ColorStyle;
#[cfg(feature = "tiny-skia")]
use huiyu_gui_ui::style::font::Font;

pub struct RadioGroup {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    pub options: Vec<SelectOption>,
    pub selected_index: usize,
    pub is_hovered: bool,
    pub hovered_index: Option<usize>,
    pub item_height: f32,
    pub radio_size: f32,
    pub direction: RadioDirection,
    pub font_size: f32,
    pub border_color: Option<String>,
    pub spacing: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RadioDirection {
    Vertical,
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
            item_height: 32.0,
            radio_size: 12.0,
            direction: RadioDirection::Horizontal,
            font_size: 14.0,
            border_color: None,
            spacing: 24.0,
        }
    }

    pub fn set_options(&mut self, options: Vec<SelectOption>) {
        self.options = options;
        if self.selected_index >= self.options.len() {
            self.selected_index = 0;
        }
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

    /// Estimate text width for layout
    fn estimate_text_width(&self, text: &str) -> f32 {
        let char_count = text.chars().count();
        char_count as f32 * self.font_size * 0.6
    }

    /// Get the horizontal offset of each item for horizontal layout
    fn get_horizontal_offsets(&self) -> Vec<f32> {
        let mut offsets = Vec::with_capacity(self.options.len());
        let mut current_x = 0.0f32;
        for option in &self.options {
            offsets.push(current_x);
            let text_w = self.estimate_text_width(&option.label);
            let item_w = self.radio_size * 2.0 + 8.0 + text_w + self.spacing;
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
                let item_w = self.radio_size * 2.0 + 8.0 + text_w + self.spacing;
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
        #[cfg(feature = "tiny-skia")]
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

#[cfg(feature = "tiny-skia")]
impl RadioGroup {
    fn render_internal(&self, render: &mut dyn Render) {
        use crate::component::widget::widget_trait::parse_color;

        let border_width = 2.0f32;

        for (i, option) in self.options.iter().enumerate() {
            let (ix, iy, _iw, ih) = self.get_item_rect(i);
            let is_selected = i == self.selected_index;
            let is_item_hovered = self.hovered_index == Some(i);

            // Circle center position - vertically centered in item area
            let cx = ix + self.radio_size + border_width;
            let cy = iy + ih / 2.0;

            // --- Draw outer circle (border ring) ---
            // Use two filled circles instead of stroke for smoother edges:
            // 1. Draw outer filled circle (border color)
            // 2. Draw inner filled circle (background color) on top
            let border_color = if let Some(ref color) = self.border_color {
                parse_color(color).unwrap_or(Color::rgb(100, 100, 110))
            } else if is_selected {
                Color::rgb(64, 158, 255)
            } else if is_item_hovered {
                Color::rgb(130, 130, 140)
            } else {
                Color::rgb(100, 100, 110)
            };

            let outer_circle = Circle::new(cx, cy, self.radio_size);
            let outer_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Circle(ShapeAttr(outer_circle, outer_draw_attr)));

            // --- Draw inner circle (background) ---
            let inner_radius = self.radio_size - border_width;
            let bg_color = if is_selected {
                Color::rgb(64, 158, 255)
            } else if is_item_hovered {
                Color::rgb(55, 55, 65)
            } else {
                Color::rgb(40, 40, 48)
            };

            let inner_circle = Circle::new(cx, cy, inner_radius);
            let inner_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            render.draw_shape(Shape::Circle(ShapeAttr(inner_circle, inner_draw_attr)));

            // --- Draw inner dot when selected ---
            if is_selected {
                let dot_radius = inner_radius * 0.5;
                let dot_circle = Circle::new(cx, cy, dot_radius);
                let dot_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))));
                render.draw_shape(Shape::Circle(ShapeAttr(dot_circle, dot_draw_attr)));
            }

            // --- Draw label text ---
            let text_x = cx + self.radio_size + 8.0;
            let text_y = cy + self.font_size * 0.35;
            let text_color = if is_selected {
                Color::rgb(230, 230, 230)
            } else {
                Color::rgb(200, 200, 200)
            };
            let text = Text::new(text_x as i32, text_y as i32, option.label.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), self.font_size));
            let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));
        }
    }
}
