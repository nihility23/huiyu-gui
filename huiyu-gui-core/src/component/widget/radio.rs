use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;

use crate::operation::clickable::Clickable;
use crate::operation::hoverable::Hoverable;

pub struct RadioButton {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub label: String,
    pub selected: bool,
    pub group_id: usize,
    pub is_focused: bool,
    pub is_hovered: bool,
    pub is_pressed: bool,
}

impl RadioButton {
    pub fn new(x: f32, y: f32, radius: f32, label: &str, group_id: usize) -> Self {
        Self {
            x, y, radius,
            label: label.to_string(),
            selected: false,
            group_id,
            is_focused: false,
            is_hovered: false,
            is_pressed: false,
        }
    }

    pub fn set_selected(&mut self, selected: bool) {
        self.selected = selected;
    }
}

impl Clickable for RadioButton {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        let dx = mx - (self.x + self.radius);
        let dy = my - (self.y + self.radius);
        let distance = (dx * dx + dy * dy).sqrt();

        let label_width = self.label.len() as f32 * 8.0;
        if distance <= self.radius ||
            (mx >= self.x + self.radius * 2.0 + 5.0 &&
                mx <= self.x + self.radius * 2.0 + 5.0 + label_width &&
                my >= self.y && my <= self.y + self.radius * 2.0) {
            self.set_selected(true);
            self.is_pressed = true;
            return true;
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

impl Hoverable for RadioButton {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        let dx = mx - (self.x + self.radius);
        let dy = my - (self.y + self.radius);
        let distance = (dx * dx + dy * dy).sqrt();

        let label_width = self.label.len() as f32 * 8.0;
        self.is_hovered = distance <= self.radius ||
            (mx >= self.x + self.radius * 2.0 + 5.0 &&
                mx <= self.x + self.radius * 2.0 + 5.0 + label_width &&
                my >= self.y && my <= self.y + self.radius * 2.0);
    }

    fn is_hovered(&self) -> bool {
        self.is_hovered
    }
}

#[cfg(feature = "tiny-skia")]
impl RadioButton {
    pub fn render(&self, render: &mut dyn Render) {
        let size = self.radius * 2.0;
        
        let bg_color = if self.selected {
            Color::rgb(100, 150, 250)
        } else if self.is_hovered {
            Color::rgb(70, 70, 80)
        } else {
            Color::rgb(50, 50, 55)
        };

        let radio_rect = Rectangle::new(self.x as i32, self.y as i32, size as i32, size as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(radio_rect, draw_attr)));

        let border_width = 1.5;
        let border_color = if self.is_focused {
            Color::rgb(100, 150, 250)
        } else {
            Color::rgb(100, 100, 110)
        };
        let border_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
        
        let top_rect = Rectangle::new(self.x as i32, self.y as i32, size as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top_rect, border_draw_attr.clone())));
        let bottom_rect = Rectangle::new(self.x as i32, (self.y + size - border_width) as i32, size as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_rect, border_draw_attr.clone())));
        let left_rect = Rectangle::new(self.x as i32, self.y as i32, border_width as i32, size as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left_rect, border_draw_attr.clone())));
        let right_rect = Rectangle::new((self.x + size - border_width) as i32, self.y as i32, border_width as i32, size as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right_rect, border_draw_attr)));

        if self.selected {
            let inner_radius = self.radius * 0.4;
            let inner_size = inner_radius * 2.0;
            let inner_x = self.x + self.radius - inner_radius;
            let inner_y = self.y + self.radius - inner_radius;
            let inner_rect = Rectangle::new(inner_x as i32, inner_y as i32, inner_size as i32, inner_size as i32);
            let inner_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(inner_rect, inner_draw_attr)));
        }

        let text_x = self.x + size + 5.0;
        let text_y = self.y + size - 5.0;
        let text_color = Color::rgb(220, 220, 220);
        let text = Text::new(text_x as i32, text_y as i32, self.label.clone());
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
    }
}

pub struct RadioGroup {
    pub radios: Vec<RadioButton>,
    pub selected_index: Option<usize>,
    pub x: f32,
    pub y: f32,
    pub spacing: f32,
}

impl RadioGroup {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            radios: Vec::new(),
            selected_index: None,
            x, y,
            spacing: 35.0,
        }
    }

    pub fn add_radio(&mut self, label: &str) -> usize {
        let index = self.radios.len();
        let radio_y = self.y + index as f32 * self.spacing;
        self.radios.push(RadioButton::new(self.x, radio_y, 10.0, label, index));
        index
    }

    pub fn select(&mut self, index: usize) {
        if index >= self.radios.len() {
            return;
        }

        if let Some(selected) = self.selected_index {
            if selected == index {
                return;
            }
            self.radios[selected].set_selected(false);
        }

        self.selected_index = Some(index);
        self.radios[index].set_selected(true);
    }

    pub fn get_selected(&self) -> Option<usize> {
        self.selected_index
    }

    pub fn get_selected_label(&self) -> Option<String> {
        self.selected_index.map(|i| self.radios[i].label.clone())
    }
}

impl Clickable for RadioGroup {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        for (i, radio) in self.radios.iter_mut().enumerate() {
            if radio.handle_mouse_click(mx, my) {
                self.select(i);
                return true;
            }
        }
        false
    }

    fn handle_mouse_release(&mut self) {
        for radio in &mut self.radios {
            radio.handle_mouse_release();
        }
    }

    fn is_pressed(&self) -> bool {
        self.radios.iter().any(|r| r.is_pressed())
    }
}

impl Hoverable for RadioGroup {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        for radio in &mut self.radios {
            radio.handle_mouse_move(mx, my);
        }
    }

    fn is_hovered(&self) -> bool {
        self.radios.iter().any(|r| r.is_hovered())
    }
}

impl RadioGroup {
    pub fn render(&self, render: &mut dyn Render) {
        for radio in &self.radios {
            radio.render(render);
        }
    }
}
