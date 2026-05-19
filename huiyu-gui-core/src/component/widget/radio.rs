use crate::component::widget::common::render;
#[cfg(feature = "tiny-skia")]
use tiny_skia::{Pixmap, Paint, Rect};
#[cfg(feature = "tiny-skia")]
use std::sync::Arc;
#[cfg(feature = "tiny-skia")]
use fontdue::Font;

pub struct RadioButton {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub label: String,
    pub selected: bool,
    pub group_id: usize,
    pub is_focused: bool,
    pub is_hovered: bool,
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
        }
    }

    pub fn set_selected(&mut self, selected: bool) {
        self.selected = selected;
    }

    pub fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        let dx = mx - (self.x + self.radius);
        let dy = my - (self.y + self.radius);
        let distance = (dx * dx + dy * dy).sqrt();

        let label_width = self.label.len() as f32 * 8.0;
        if distance <= self.radius ||
            (mx >= self.x + self.radius * 2.0 + 5.0 &&
                mx <= self.x + self.radius * 2.0 + 5.0 + label_width &&
                my >= self.y && my <= self.y + self.radius * 2.0) {
            self.set_selected(true);
            return true;
        }
        false
    }

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        let dx = mx - (self.x + self.radius);
        let dy = my - (self.y + self.radius);
        let distance = (dx * dx + dy * dy).sqrt();

        let label_width = self.label.len() as f32 * 8.0;
        self.is_hovered = distance <= self.radius ||
            (mx >= self.x + self.radius * 2.0 + 5.0 &&
                mx <= self.x + self.radius * 2.0 + 5.0 + label_width &&
                my >= self.y && my <= self.y + self.radius * 2.0);
    }
}

#[cfg(feature = "tiny-skia")]
impl RadioButton {
    pub fn render(&self, font: &Option<Arc<Font>>, pixmap: &mut Pixmap) {
        let size = self.radius * 2.0;
        
        // 外框矩形
        let bg_color = if self.selected {
            tiny_skia::Color::from_rgba8(100, 150, 250, 255)
        } else if self.is_hovered {
            tiny_skia::Color::from_rgba8(70, 70, 80, 255)
        } else {
            tiny_skia::Color::from_rgba8(50, 50, 55, 255)
        };

        let radio_rect = Rect::from_xywh(self.x, self.y, size, size).unwrap();
        let mut paint = Paint::default();
        paint.set_color(bg_color);
        pixmap.fill_rect(radio_rect, &paint, tiny_skia::Transform::identity(), None);

        // 边框
        let border_width = 1.5;
        let border_color = if self.is_focused {
            tiny_skia::Color::from_rgba8(100, 150, 250, 255)
        } else {
            tiny_skia::Color::from_rgba8(100, 100, 110, 255)
        };
        paint.set_color(border_color);
        let top_rect = Rect::from_xywh(self.x, self.y, size, border_width).unwrap();
        pixmap.fill_rect(top_rect, &paint, tiny_skia::Transform::identity(), None);
        let bottom_rect = Rect::from_xywh(self.x, self.y + size - border_width, size, border_width).unwrap();
        pixmap.fill_rect(bottom_rect, &paint, tiny_skia::Transform::identity(), None);
        let left_rect = Rect::from_xywh(self.x, self.y, border_width, size).unwrap();
        pixmap.fill_rect(left_rect, &paint, tiny_skia::Transform::identity(), None);
        let right_rect = Rect::from_xywh(self.x + size - border_width, self.y, border_width, size).unwrap();
        pixmap.fill_rect(right_rect, &paint, tiny_skia::Transform::identity(), None);

        // 选中状态的内圈
        if self.selected {
            let inner_radius = self.radius * 0.4;
            let inner_size = inner_radius * 2.0;
            let inner_x = self.x + self.radius - inner_radius;
            let inner_y = self.y + self.radius - inner_radius;
            let inner_rect = Rect::from_xywh(inner_x, inner_y, inner_size, inner_size).unwrap();
            paint.set_color(tiny_skia::Color::from_rgba8(255, 255, 255, 255));
            pixmap.fill_rect(inner_rect, &paint, tiny_skia::Transform::identity(), None);
        }

        // 标签
        let text_x = self.x + size + 5.0;
        let text_y = self.y + size - 5.0;
        let text_color = tiny_skia::Color::from_rgba8(220, 220, 220, 255);
        render::render_text(font, pixmap, &self.label, text_x, text_y, 14.0, text_color);
    }
}

// RadioGroup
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

    pub fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        for (i, radio) in self.radios.iter_mut().enumerate() {
            if radio.handle_mouse_click(mx, my) {
                self.select(i);
                return true;
            }
        }
        false
    }

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        for radio in &mut self.radios {
            radio.handle_mouse_move(mx, my);
        }
    }
}

#[cfg(feature = "tiny-skia")]
impl RadioGroup {
    pub fn render(&self, font: &Option<Arc<Font>>, pixmap: &mut Pixmap) {
        for radio in &self.radios {
            radio.render(font, pixmap);
        }
    }
}
