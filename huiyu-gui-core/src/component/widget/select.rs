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

    pub options: Vec<SelectOption>,
    pub selected_index: usize,
    pub is_expanded: bool,
    pub is_focused: bool,
    hovered_index: Option<usize>,
    is_pressed: bool,
}

impl Select {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            options: Vec::new(),
            selected_index: 0,
            is_expanded: false,
            is_focused: false,
            hovered_index: None,
            is_pressed: false,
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
        if self.selected_index >= self.options.len() {
            self.selected_index = 0;
        }
    }
}

impl Clickable for Select {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        let in_main = mx >= self.x && mx <= self.x + self.width
            && my >= self.y && my <= self.y + self.height;

        if in_main {
            self.is_focused = true;
            self.is_expanded = !self.is_expanded;
            self.is_pressed = true;
            return true;
        }

        if self.is_expanded {
            let list_y = self.y + self.height;
            let list_height = (self.options.len() as f32) * self.height;

            if mx >= self.x && mx <= self.x + self.width
                && my >= list_y && my <= list_y + list_height {
                let clicked_index = ((my - list_y) / self.height) as usize;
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
        if !self.is_expanded {
            self.hovered_index = None;
            return;
        }

        let list_y = self.y + self.height;
        let list_height = (self.options.len() as f32) * self.height;

        if mx >= self.x && mx <= self.x + self.width
            && my >= list_y && my <= list_y + list_height {
            let hovered_idx = ((my - list_y) / self.height) as usize;
            if hovered_idx < self.options.len() {
                self.hovered_index = Some(hovered_idx);
            }
        } else {
            self.hovered_index = None;
        }
    }

    fn is_hovered(&self) -> bool {
        self.hovered_index.is_some()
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
        (self.width, self.height)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[cfg(feature = "tiny-skia")]
impl Select {
    fn render_internal(&self, render: &mut dyn Render) {
        let bg_color = if self.is_focused {
            Color::rgb(60, 60, 70)
        } else {
            Color::rgb(50, 50, 55)
        };

        let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));

        let border_color = if self.is_focused {
            Color::rgb(100, 150, 250)
        } else {
            Color::rgb(80, 80, 90)
        };

        let border_width = 2.0;
        let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, border_width as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(top, draw_attr)));
        let bottom = Rectangle::new(self.x as i32, (self.y + self.height - border_width) as i32, self.width as i32, border_width as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, draw_attr)));
        let left = Rectangle::new(self.x as i32, self.y as i32, border_width as i32, self.height as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(left, draw_attr)));
        let right = Rectangle::new((self.x + self.width - border_width) as i32, self.y as i32, border_width as i32, self.height as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(right, draw_attr)));

        if !self.options.is_empty() {
            let text = Text::new(
                (self.x + 10.0) as i32,
                (self.y + self.height / 2.0 + 6.0) as i32,
                self.options[self.selected_index].label.clone(),
            ).with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(220, 220, 220))));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        }

        let arrow_x = self.x + self.width - 15.0;
        let arrow_y = self.y + self.height / 2.0;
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
            let list_y = self.y + self.height;
            let list_height = (self.options.len() as f32) * self.height;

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
                let option_y = list_y + (i as f32) * self.height;

                if Some(i) == self.hovered_index || i == self.selected_index {
                    let option_rect = Rectangle::new(self.x as i32, option_y as i32, self.width as i32, self.height as i32);
                    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(70, 70, 80))));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(option_rect, draw_attr)));
                }

                let text = Text::new(
                    (self.x + 10.0) as i32,
                    (option_y + self.height / 2.0 + 6.0) as i32,
                    option.label.clone(),
                ).with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(220, 220, 220))));
                render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
            }
        }
    }
}
