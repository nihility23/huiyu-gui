use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use crate::component::widget::widget_trait::{Widget, Clickable, ClickCallback, parse_color};

pub struct Button {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub label: String,
    pub font_size: f32,
    pub is_hovered: bool,
    pub is_pressed: bool,
    pub is_disabled: bool,
    pub border_width: Option<f32>,
    pub border_color: Option<String>,
    pub border_radius: f32,
    pub hover_bg_color: Option<String>,
    pub hover_border_color: Option<String>,
    pub hover_text_color: Option<String>,
    click_callback: Option<ClickCallback>,
}

impl Button {
    pub fn new(x: f32, y: f32, width: f32, height: f32, label: &str) -> Self {
        Self {
            x, y, width, height,
            label: label.to_string(),
            font_size: 14.0,
            is_hovered: false,
            is_pressed: false,
            is_disabled: false,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
            hover_bg_color: None,
            hover_border_color: None,
            hover_text_color: None,
            click_callback: None,
        }
    }
    
    pub fn set_font_size(&mut self, size: f32) {
        self.font_size = size;
    }

    pub fn handle_click(&mut self, mx: f32, my: f32) -> bool {
        if self.is_disabled {
            return false;
        }
        mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height
    }

    pub fn handle_hover(&mut self, mx: f32, my: f32) {
        self.is_hovered = !self.is_disabled && mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height;
    }

    pub fn handle_press(&mut self, mx: f32, my: f32) -> bool {
        if self.is_disabled {
            return false;
        }
        let in_rect = mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height;
        self.is_pressed = in_rect;
        in_rect
    }

    pub fn handle_release(&mut self) {
        self.is_pressed = false;
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.is_disabled = !enabled;
    }

    pub fn is_enabled(&self) -> bool {
        !self.is_disabled
    }
}

impl Button {
    pub fn render(&self, render: &mut dyn Render) {
        use huiyu_gui_graphics::attr::StrokeAttr;
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;
        
        tracing::debug!("Button::render called: x={}, y={}, w={}, h={}, label='{}'", 
                       self.x, self.y, self.width, self.height, self.label);
        
        let theme = crate::theme::get_theme();

        let bg_color = if self.is_disabled {
            theme.button_bg_disabled
        } else if self.is_pressed {
            theme.button_bg_pressed
        } else if self.is_hovered {
            if let Some(ref color) = self.hover_bg_color {
                parse_color(color).unwrap_or(theme.button_bg_hover)
            } else {
                theme.button_bg_hover
            }
        } else {
            theme.button_bg_normal
        };

        let actual_border_width = self.border_width.unwrap_or(2.0);
        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);

        if radius > 0.0 {
            let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
            let button_rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(button_rect, draw_attr)));

            if actual_border_width > 0.0 {
                let border_color = if let Some(ref color) = self.border_color {
                    parse_color(color).unwrap_or(theme.button_border_normal)
                } else if self.is_disabled {
                    theme.button_border_disabled
                } else if self.is_pressed {
                    theme.button_border_pressed
                } else if self.is_hovered {
                    if let Some(ref color) = self.hover_border_color {
                        parse_color(color).unwrap_or(theme.button_border_hover)
                    } else {
                        theme.button_border_hover
                    }
                } else {
                    theme.button_border_normal
                };
                let border_rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
                let border_draw_attr = DrawAttr::new()
                    .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(ColorStyle::Color(border_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, border_draw_attr)));
            }
        } else {
            let button_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(button_rect, draw_attr)));

            if actual_border_width > 0.0 {
                let border_color = if let Some(ref color) = self.border_color {
                    parse_color(color).unwrap_or(theme.button_border_normal)
                } else if self.is_disabled {
                    theme.button_border_disabled
                } else if self.is_pressed {
                    theme.button_border_pressed
                } else if self.is_hovered {
                    theme.button_border_hover
                } else {
                    theme.button_border_normal
                };
                let border_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));

                let top_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, actual_border_width as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(top_rect, border_draw_attr.clone())));

                let bottom_rect = Rectangle::new(self.x as i32, (self.y + self.height - actual_border_width) as i32, self.width as i32, actual_border_width as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_rect, border_draw_attr.clone())));

                let left_rect = Rectangle::new(self.x as i32, self.y as i32, actual_border_width as i32, self.height as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(left_rect, border_draw_attr.clone())));

                let right_rect = Rectangle::new((self.x + self.width - actual_border_width) as i32, self.y as i32, actual_border_width as i32, self.height as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(right_rect, border_draw_attr)));
            }
        }

        let text_color = if self.is_disabled {
            Color::rgb(120, 120, 130)
        } else if self.is_hovered {
            if let Some(ref color) = self.hover_text_color {
                parse_color(color).unwrap_or(Color::rgb(255, 255, 255))
            } else {
                Color::rgb(255, 255, 255)
            }
        } else {
            Color::rgb(255, 255, 255)
        };
        let text_x = self.x + (self.width - render.get_text_width(&self.label, self.font_size)) / 2.0;
        let text_y = self.y + (self.height - self.font_size) / 2.0;
        let text = Text::new(text_x as i32, text_y as i32, self.label.clone())
            .with_font(huiyu_gui_ui::style::font::Font::new(crate::theme::get_theme().font_family.clone(), self.font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
    }
}

impl Widget for Button {
    fn render(&self, render: &mut dyn Render) {
        Button::render(self, render);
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

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        Some(self)
    }
}

impl Clickable for Button {
    fn on_click(&mut self) {
        if let Some(callback) = &mut self.click_callback {
            tracing::info!("Button '{}' clicked, executing callback", self.label);
            callback();
        }
    }

    fn set_click_callback(&mut self, callback: ClickCallback) {
        self.click_callback = Some(callback);
    }
}
