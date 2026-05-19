use std::time::Instant;
use crate::component::widget::common::render;
#[cfg(feature = "tiny-skia")]
use tiny_skia::{Pixmap, Paint, Rect};
#[cfg(feature = "tiny-skia")]
use std::sync::Arc;
#[cfg(feature = "tiny-skia")]
use fontdue::Font;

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

    pub fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        if mx >= self.x && mx <= self.x + self.width + (self.label.len() as f32 * 8.0) + 5.0 &&
            my >= self.y && my <= self.y + self.height {
            self.toggle();
            return true;
        }
        false
    }

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        self.is_hovered = mx >= self.x && mx <= self.x + self.width + (self.label.len() as f32 * 8.0) + 5.0 &&
            my >= self.y && my <= self.y + self.height;
    }
}

#[cfg(feature = "tiny-skia")]
impl CheckBox {
    pub fn render(&self, font: &Option<Arc<Font>>, pixmap: &mut Pixmap) {
        let bg_color = if self.checked {
            tiny_skia::Color::from_rgba8(100, 150, 250, 255)
        } else if self.is_hovered {
            tiny_skia::Color::from_rgba8(70, 70, 80, 255)
        } else {
            tiny_skia::Color::from_rgba8(50, 50, 55, 255)
        };

        let box_rect = Rect::from_xywh(self.x, self.y, self.width, self.height).unwrap();
        let mut paint = Paint::default();
        paint.set_color(bg_color);
        pixmap.fill_rect(box_rect, &paint, tiny_skia::Transform::identity(), None);

        let border_width = 1.5;
        let border_color = if self.is_focused {
            tiny_skia::Color::from_rgba8(100, 150, 250, 255)
        } else {
            tiny_skia::Color::from_rgba8(100, 100, 110, 255)
        };
        paint.set_color(border_color);
        let top_rect = Rect::from_xywh(self.x, self.y, self.width, border_width).unwrap();
        pixmap.fill_rect(top_rect, &paint, tiny_skia::Transform::identity(), None);
        let bottom_rect = Rect::from_xywh(self.x, self.y + self.height - border_width, self.width, border_width).unwrap();
        pixmap.fill_rect(bottom_rect, &paint, tiny_skia::Transform::identity(), None);
        let left_rect = Rect::from_xywh(self.x, self.y, border_width, self.height).unwrap();
        pixmap.fill_rect(left_rect, &paint, tiny_skia::Transform::identity(), None);
        let right_rect = Rect::from_xywh(self.x + self.width - border_width, self.y, border_width, self.height).unwrap();
        pixmap.fill_rect(right_rect, &paint, tiny_skia::Transform::identity(), None);

        if self.checked || self.animation_progress > 0.0 {
            let anim_scale = if self.is_animating {
                self.animation_progress
            } else {
                1.0
            };

            let check_size = self.width * 0.4 * anim_scale;
            let check_x = self.x + self.width * 0.3;
            let check_y = self.y + self.height * 0.3;
            let check_rect = Rect::from_xywh(check_x, check_y, check_size, check_size).unwrap();
            paint.set_color(tiny_skia::Color::from_rgba8(255, 255, 255, (255.0 * anim_scale) as u8));
            pixmap.fill_rect(check_rect, &paint, tiny_skia::Transform::identity(), None);
        }

        let text_x = self.x + self.width + 5.0;
        let text_y = self.y + self.height - 5.0;
        let text_color = tiny_skia::Color::from_rgba8(220, 220, 220, 255);
        render::render_text(font, pixmap, &self.label, text_x, text_y, 14.0, text_color);
    }
}

// CheckBoxGroup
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

    pub fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        for check_box in &mut self.check_boxes {
            if check_box.handle_mouse_click(mx, my) {
                return true;
            }
        }
        false
    }

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        for check_box in &mut self.check_boxes {
            check_box.handle_mouse_move(mx, my);
        }
    }

    pub fn update_animation(&mut self) {
        for check_box in &mut self.check_boxes {
            check_box.update_animation();
        }
    }
}
