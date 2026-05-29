use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;

pub struct Tooltip {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub is_visible: bool,
    pub delay_ms: u64,
    pub show_timer: Option<std::time::Instant>,
    pub fade_in_progress: f32,
    pub is_fading: bool,
}

impl Tooltip {
    pub fn new() -> Self {
        Self {
            text: String::new(),
            x: 0.0,
            y: 0.0,
            width: 200.0,
            height: 50.0,
            is_visible: false,
            delay_ms: 500,
            show_timer: None,
            fade_in_progress: 0.0,
            is_fading: false,
        }
    }

    pub fn show_at(&mut self, x: f32, y: f32, text: &str) {
        self.x = x;
        self.y = y;
        self.text = text.to_string();
        self.is_visible = true;
        self.show_timer = Some(std::time::Instant::now());
        self.fade_in_progress = 0.0;
        self.is_fading = true;
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
        self.show_timer = None;
        self.is_fading = false;
    }

    pub fn update(&mut self) {
        if self.is_fading && self.is_visible {
            self.fade_in_progress += 0.05;
            if self.fade_in_progress >= 1.0 {
                self.fade_in_progress = 1.0;
                self.is_fading = false;
            }
        }
    }

    pub fn get_opacity(&self) -> f32 {
        self.fade_in_progress.min(1.0)
    }
}

impl Tooltip {
    pub fn render(&self, render: &mut dyn Render) {
        if !self.is_visible {
            return;
        }

        let opacity = (self.get_opacity() * 255.0) as u8;
        let bg_color = Color::rgba(60, 60, 70, opacity);
        let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, draw_attr)));

        let border_width = 1.0;
        let border_color = Color::rgba(100, 100, 110, opacity);
        let border_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));

        let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top, border_draw_attr.clone())));

        let bottom = Rectangle::new(self.x as i32, (self.y + self.height - border_width) as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, border_draw_attr.clone())));

        let left = Rectangle::new(self.x as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left, border_draw_attr.clone())));

        let right = Rectangle::new((self.x + self.width - border_width) as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right, border_draw_attr)));

        let text_color = Color::rgba(220, 220, 220, opacity);
        let text = Text::new((self.x + 10.0) as i32, (self.y + self.height / 2.0 + 5.0) as i32, self.text.clone());
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
    }
}
