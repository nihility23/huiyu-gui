use std::time::Instant;
use crate::operation::clickable::Clickable;
use crate::operation::hoverable::Hoverable;
use crate::operation::focusable::Focusable;
use huiyu_gui_graphics::basic_shape::text::Text;

pub struct CheckBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub label: String,
    pub checked: bool,
    pub is_focused: bool,
    pub is_hovered: bool,
    pub animation_progress: f32,
    pub is_animating: bool,
    last_animation_time: Instant,
    is_pressed: bool,
}

impl CheckBox {
    pub fn new(x: f32, y: f32, label: &str) -> Self {
        Self {
            x, y,
            width: 20.0,
            height: 20.0,
            label: label.to_string(),
            checked: false,
            is_focused: false,
            is_hovered: false,
            animation_progress: 0.0,
            is_animating: false,
            last_animation_time: Instant::now(),
            is_pressed: false,
        }
    }

    pub fn set_checked(&mut self, checked: bool) {
        if self.checked != checked {
            self.checked = checked;
            self.start_animation();
        }
    }

    pub fn toggle(&mut self) {
        self.set_checked(!self.checked);
    }

    fn start_animation(&mut self) {
        self.is_animating = true;
        self.animation_progress = 0.0;
        self.last_animation_time = Instant::now();
    }

    pub fn update_animation(&mut self) {
        if !self.is_animating {
            return;
        }

        let elapsed = self.last_animation_time.elapsed().as_secs_f32();
        self.animation_progress = (elapsed * 10.0).min(1.0);

        if self.animation_progress >= 1.0 {
            self.is_animating = false;
        }
    }

    fn contains_point(&self, mx: f32, my: f32) -> bool {
        mx >= self.x && mx <= self.x + self.width + (self.label.len() as f32 * 8.0) + 5.0 &&
            my >= self.y && my <= self.y + self.height
    }
}

impl Clickable for CheckBox {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        if self.contains_point(mx, my) {
            self.toggle();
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

impl Hoverable for CheckBox {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        self.is_hovered = self.contains_point(mx, my);
    }

    fn is_hovered(&self) -> bool {
        self.is_hovered
    }
}

impl Focusable for CheckBox {
    fn focus(&mut self) {
        self.is_focused = true;
    }

    fn unfocus(&mut self) {
        self.is_focused = false;
    }

    fn is_focused(&self) -> bool {
        self.is_focused
    }

    fn handle_key_press(&mut self, _key: &str) {}

    fn handle_key_release(&mut self, _key: &str) {}
}

impl CheckBox {
    pub fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
        use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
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

        let box_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(box_rect, draw_attr)));

        let border_width = 1.5;
        let border_color = if self.is_focused {
            Color::rgb(100, 150, 250)
        } else {
            Color::rgb(100, 100, 110)
        };
        let border_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));

        let top_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top_rect, border_draw_attr.clone())));
        let bottom_rect = Rectangle::new(self.x as i32, (self.y + self.height - border_width) as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_rect, border_draw_attr.clone())));
        let left_rect = Rectangle::new(self.x as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left_rect, border_draw_attr.clone())));
        let right_rect = Rectangle::new((self.x + self.width - border_width) as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right_rect, border_draw_attr)));

        if self.checked || self.animation_progress > 0.0 {
            let anim_scale = if self.is_animating {
                self.animation_progress
            } else {
                1.0
            };

            let check_size = self.width * 0.4 * anim_scale;
            let check_x = self.x + self.width * 0.3;
            let check_y = self.y + self.height * 0.3;
            let check_rect = Rectangle::new(check_x as i32, check_y as i32, check_size as i32, check_size as i32);
            let check_color = Color::rgba(255, 255, 255, (255.0 * anim_scale) as u8);
            let check_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(check_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(check_rect, check_draw_attr)));
        }

        let text_x = self.x + self.width + 5.0;
        let text_y = self.y + self.height - 5.0;
        let text_color = Color::rgb(220, 220, 220);
        let text = Text::new(text_x as i32, text_y as i32, self.label.clone());
        let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));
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

    pub fn update_animation(&mut self) {
        for check_box in &mut self.check_boxes {
            check_box.update_animation();
        }
    }
}

impl Clickable for CheckBoxGroup {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        for check_box in &mut self.check_boxes {
            if check_box.handle_mouse_click(mx, my) {
                return true;
            }
        }
        false
    }

    fn handle_mouse_release(&mut self) {
        for check_box in &mut self.check_boxes {
            check_box.handle_mouse_release();
        }
    }

    fn is_pressed(&self) -> bool {
        self.check_boxes.iter().any(|cb| cb.is_pressed())
    }
}

impl Hoverable for CheckBoxGroup {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        for check_box in &mut self.check_boxes {
            check_box.handle_mouse_move(mx, my);
        }
    }

    fn is_hovered(&self) -> bool {
        self.check_boxes.iter().any(|cb| cb.is_hovered())
    }
}
