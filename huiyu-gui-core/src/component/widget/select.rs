use crate::component::widget::widget_trait::Widget;
use crate::operation::clickable::Clickable;
use crate::operation::hoverable::Hoverable;

#[derive(Clone)]
pub struct SelectOption {
    pub label: String,
    pub value: String,
}

impl SelectOption {
    pub fn new(label: &str, value: &str) -> Self {
        Self {
            label: label.to_string(),
            value: value.to_string(),
        }
    }
}

#[derive(Clone)]
pub struct SelectOptions {
    pub options: Vec<SelectOption>,
}

#[cfg(feature = "tiny-skia")]
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
#[cfg(feature = "tiny-skia")]
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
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

pub struct Select {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub item_height: f32,

    pub options: Vec<SelectOption>,
    pub selected_index: usize,
    pub is_expanded: bool,
    pub is_focused: bool,
    pub is_hovered: bool,
    hovered_index: Option<usize>,
    is_pressed: bool,
    pub background_color: Option<Color>,
    pub hover_bg_color: Option<String>,
    pub border_radius: f32,
    pub border_width: Option<f32>,
    pub border_color: Option<String>,
}

impl Select {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            item_height: 24.0,
            options: Vec::new(),
            selected_index: 0,
            is_expanded: false,
            is_focused: false,
            is_hovered: false,
            hovered_index: None,
            is_pressed: false,
            background_color: None,
            hover_bg_color: None,
            border_radius: 0.0,
            border_width: None,
            border_color: None,
        }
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
}

impl Clickable for Select {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        let display_h = if self.height > 0.0 { self.height } else { self.item_height };
        let in_main = mx >= self.x && mx <= self.x + self.width
            && my >= self.y && my <= self.y + display_h;

        tracing::debug!("Select handle_mouse_click: mx={}, my={}, x={}, y={}, w={}, h={}, display_h={}, in_main={}", 
            mx, my, self.x, self.y, self.width, self.height, display_h, in_main);

        if in_main {
            self.is_focused = true;
            self.is_expanded = !self.is_expanded;
            self.is_pressed = true;
            tracing::debug!("Select toggled: is_expanded={}, options_count={}", self.is_expanded, self.options.len());
            return true;
        }

        if self.is_expanded {
            let item_h = if self.height > 0.0 { self.height } else { self.item_height };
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
        let display_h = if self.height > 0.0 { self.height } else { self.item_height };
        let in_main = mx >= self.x && mx <= self.x + self.width
            && my >= self.y && my <= self.y + display_h;

        // 更新主体 hover 状态
        self.is_hovered = in_main || (self.is_expanded && {
            let item_h = if self.height > 0.0 { self.height } else { self.item_height };
            let list_y = self.y + display_h;
            let list_height = (self.options.len() as f32) * item_h;
            mx >= self.x && mx <= self.x + self.width
                && my >= list_y && my <= list_y + list_height
        });

        if !self.is_expanded {
            self.hovered_index = None;
            return;
        }

        let item_h = if self.height > 0.0 { self.height } else { self.item_height };
        let list_y = self.y + display_h;
        let list_height = (self.options.len() as f32) * item_h;

        if mx >= self.x && mx <= self.x + self.width
            && my >= list_y && my <= list_y + list_height {
            let hovered_idx = ((my - list_y) / item_h) as usize;
            if hovered_idx < self.options.len() {
                self.hovered_index = Some(hovered_idx);
            }
        } else {
            self.hovered_index = None;
        }
    }

    fn is_hovered(&self) -> bool {
        self.is_hovered
    }
}

impl Widget for Select {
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
        let display_h = if self.height > 0.0 { self.height } else { self.item_height };
        (self.width, display_h)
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

impl crate::component::widget::widget_trait::Clickable for Select {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

#[cfg(feature = "tiny-skia")]
impl Select {
    fn render_internal(&self, render: &mut dyn Render) {
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;
        use crate::component::widget::widget_trait::parse_color;

        let display_h = if self.height > 0.0 { self.height } else { self.item_height };

        // 主体背景色
        let bg_color = if self.is_hovered {
            if let Some(ref hover_bg) = self.hover_bg_color {
                parse_color(hover_bg).unwrap_or(Color::rgb(60, 60, 70))
            } else if let Some(ref bg) = self.background_color {
                Color::rgba(
                    (bg.red as f32 * 1.1).min(255.0) as u8,
                    (bg.green as f32 * 1.1).min(255.0) as u8,
                    (bg.blue as f32 * 1.1).min(255.0) as u8,
                    255,
                )
            } else {
                Color::rgb(60, 60, 70)
            }
        } else if let Some(ref bg) = self.background_color {
            *bg
        } else if self.is_focused {
            Color::rgb(60, 60, 70)
        } else {
            Color::rgb(50, 50, 55)
        };

        let radius = self.border_radius.min(self.width.min(display_h) / 2.0);

        if radius > 0.0 {
            let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
            let rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, display_h as i32, rounded_radius);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        } else {
            let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, display_h as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }

        // 边框
        let border_color = if let Some(ref color) = self.border_color {
            parse_color(color).unwrap_or(Color::rgb(80, 80, 90))
        } else if self.is_focused {
            Color::rgb(100, 150, 250)
        } else if self.is_hovered {
            Color::rgb(100, 100, 110)
        } else {
            Color::rgb(80, 80, 90)
        };

        let actual_border_width = self.border_width.unwrap_or(2.0);

        if radius > 0.0 {
            use huiyu_gui_graphics::attr::StrokeAttr;
            let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
            let border_rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, display_h as i32, rounded_radius);
            let border_draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, border_draw_attr)));
        } else {
            let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, actual_border_width as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(top, draw_attr)));
            let bottom = Rectangle::new(self.x as i32, (self.y + display_h - actual_border_width) as i32, self.width as i32, actual_border_width as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, draw_attr)));
            let left = Rectangle::new(self.x as i32, self.y as i32, actual_border_width as i32, display_h as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(left, draw_attr)));
            let right = Rectangle::new((self.x + self.width - actual_border_width) as i32, self.y as i32, actual_border_width as i32, display_h as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(right, draw_attr)));
        }

        if !self.options.is_empty() {
            let display_h = if self.height > 0.0 { self.height } else { self.item_height };
            let text = Text::new(
                (self.x + 10.0) as i32,
                (self.y + display_h / 2.0 + 6.0) as i32,
                self.options[self.selected_index].label.clone(),
            ).with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(220, 220, 220))));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        }

        let display_h = if self.height > 0.0 { self.height } else { self.item_height };
        let arrow_x = self.x + self.width - 15.0;
        let arrow_y = self.y + display_h / 2.0;
        let arrow_color = Color::rgb(200, 200, 200);

        if !self.is_expanded {
            let p1 = Rectangle::new((arrow_x - 5.0) as i32, (arrow_y - 2.0) as i32, 4, 2);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(arrow_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(p1, draw_attr)));
            let p2 = Rectangle::new((arrow_x + 1.0) as i32, (arrow_y - 2.0) as i32, 4, 2);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(arrow_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(p2, draw_attr)));
            let p3 = Rectangle::new((arrow_x - 2.0) as i32, arrow_y as i32, 4, 4);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(arrow_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(p3, draw_attr)));
        } else {
            let p1 = Rectangle::new((arrow_x - 5.0) as i32, arrow_y as i32, 4, 2);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(arrow_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(p1, draw_attr)));
            let p2 = Rectangle::new((arrow_x + 1.0) as i32, arrow_y as i32, 4, 2);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(arrow_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(p2, draw_attr)));
            let p3 = Rectangle::new((arrow_x - 2.0) as i32, (arrow_y - 4.0) as i32, 4, 4);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(arrow_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(p3, draw_attr)));
        }

        if self.is_expanded {
            let item_h = if self.height > 0.0 { self.height } else { self.item_height };
            let list_y = self.y + display_h;
            let list_height = (self.options.len() as f32) * item_h;

            tracing::debug!("Select rendering expanded: list_y={}, list_height={}, item_h={}, options={}", 
                list_y, list_height, item_h, self.options.len());

            let list_rect = Rectangle::new(self.x as i32, list_y as i32, self.width as i32, list_height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(45, 45, 50))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(list_rect, draw_attr)));

            let border_color = Color::rgb(80, 80, 90);
            let border_width = 1.0;
            let top = Rectangle::new(self.x as i32, list_y as i32, self.width as i32, border_width as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(top, draw_attr)));
            let bottom = Rectangle::new(self.x as i32, (list_y + list_height - border_width) as i32, self.width as i32, border_width as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, draw_attr)));
            let left = Rectangle::new(self.x as i32, list_y as i32, border_width as i32, list_height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(left, draw_attr)));
            let right = Rectangle::new((self.x + self.width - border_width) as i32, list_y as i32, border_width as i32, list_height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(right, draw_attr)));

            for (i, option) in self.options.iter().enumerate() {
                let option_y = list_y + (i as f32) * item_h;

                if Some(i) == self.hovered_index || i == self.selected_index {
                    let option_rect = Rectangle::new(self.x as i32, option_y as i32, self.width as i32, item_h as i32);
                    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(70, 70, 80))));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(option_rect, draw_attr)));
                }

                let text = Text::new(
                    (self.x + 10.0) as i32,
                    (option_y + item_h / 2.0 + 6.0) as i32,
                    option.label.clone(),
                ).with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(220, 220, 220))));
                render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
            }
        }
    }
}
