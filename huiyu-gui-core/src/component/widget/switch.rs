use std::time::Instant;
#[cfg(feature = "tiny-skia")]
use tiny_skia::{Pixmap, Paint, Rect};
#[cfg(feature = "tiny-skia")]
use std::sync::Arc;
#[cfg(feature = "tiny-skia")]
use fontdue::Font;

pub struct Switch {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub checked: bool,
    pub is_focused: bool,
    pub is_hovered: bool,
    pub animation_progress: f32,
    pub is_animating: bool,
    last_animation_time: Instant,
}

impl Switch {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x, y,
            width: 50.0,
            height: 26.0,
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
        self.animation_progress = (elapsed * 8.0).min(1.0);
        if self.animation_progress >= 1.0 {
            self.is_animating = false;
        }
    }

    pub fn handle_click(&mut self, mx: f32, my: f32) -> bool {
        if mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height {
            self.toggle();
            return true;
        }
        false
    }

    pub fn handle_hover(&mut self, mx: f32, my: f32) {
        self.is_hovered = mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height;
    }
}

#[cfg(feature = "tiny-skia")]
impl Switch {
    pub fn render(&self, font: &Option<Arc<Font>>, pixmap: &mut Pixmap) {
        let mut anim_value = if self.checked { 1.0 } else { 0.0 };
        if self.is_animating {
            anim_value = if self.checked {
                self.animation_progress
            } else {
                1.0 - self.animation_progress
            };
        }

        // 背景
        let bg_color = if self.checked {
            tiny_skia::Color::from_rgba8(100, 150, 250, 255)
        } else {
            tiny_skia::Color::from_rgba8(80, 80, 85, 255)
        };

        let switch_rect = Rect::from_xywh(self.x, self.y, self.width, self.height).unwrap();
        let mut paint = Paint::default();
        paint.set_color(bg_color);
        pixmap.fill_rect(switch_rect, &paint, tiny_skia::Transform::identity(), None);

        // 边框
        let border_color = if self.is_focused {
            tiny_skia::Color::from_rgba8(100, 150, 250, 255)
        } else {
            tiny_skia::Color::from_rgba8(100, 100, 110, 255)
        };
        let border_width = 1.0;
        paint.set_color(border_color);
        let top_rect = Rect::from_xywh(self.x, self.y, self.width, border_width).unwrap();
        pixmap.fill_rect(top_rect, &paint, tiny_skia::Transform::identity(), None);
        let bottom_rect = Rect::from_xywh(self.x, self.y + self.height - border_width, self.width, border_width).unwrap();
        pixmap.fill_rect(bottom_rect, &paint, tiny_skia::Transform::identity(), None);
        let left_rect = Rect::from_xywh(self.x, self.y, border_width, self.height).unwrap();
        pixmap.fill_rect(left_rect, &paint, tiny_skia::Transform::identity(), None);
        let right_rect = Rect::from_xywh(self.x + self.width - border_width, self.y, border_width, self.height).unwrap();
        pixmap.fill_rect(right_rect, &paint, tiny_skia::Transform::identity(), None);

        // 滑块
        let knob_size = self.height - 4.0;
        let interpolated_x = if self.is_animating {
            self.x + 2.0 + (self.width - knob_size - 4.0) * anim_value
        } else if self.checked {
            self.x + self.width - knob_size - 2.0
        } else {
            self.x + 2.0
        };

        let knob_rect = Rect::from_xywh(interpolated_x, self.y + 2.0, knob_size, knob_size).unwrap();
        paint.set_color(tiny_skia::Color::from_rgba8(255, 255, 255, 255));
        pixmap.fill_rect(knob_rect, &paint, tiny_skia::Transform::identity(), None);

        // 滑块边框
        paint.set_color(tiny_skia::Color::from_rgba8(200, 200, 200, 255));
        let knob_top = Rect::from_xywh(interpolated_x, self.y + 2.0, knob_size, border_width).unwrap();
        pixmap.fill_rect(knob_top, &paint, tiny_skia::Transform::identity(), None);
        let knob_bottom = Rect::from_xywh(interpolated_x, self.y + 2.0 + knob_size - border_width, knob_size, border_width).unwrap();
        pixmap.fill_rect(knob_bottom, &paint, tiny_skia::Transform::identity(), None);
        let knob_left = Rect::from_xywh(interpolated_x, self.y + 2.0, border_width, knob_size).unwrap();
        pixmap.fill_rect(knob_left, &paint, tiny_skia::Transform::identity(), None);
        let knob_right = Rect::from_xywh(interpolated_x + knob_size - border_width, self.y + 2.0, border_width, knob_size).unwrap();
        pixmap.fill_rect(knob_right, &paint, tiny_skia::Transform::identity(), None);
    }
}
