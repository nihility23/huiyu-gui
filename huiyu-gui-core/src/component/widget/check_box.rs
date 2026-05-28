use std::time::Instant;
use huiyu_gui_graphics::basic_shape::text::Text;

pub struct CheckBox {
    pub id: i64,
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
    pub is_pressed: bool,
}

impl CheckBox {
    pub fn new(x: f32, y: f32, label: &str) -> Self {
        Self {
            id: 0,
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
    
    pub fn with_size(x: f32, y: f32, width: f32, height: f32, label: &str) -> Self {
        Self {
            id: 0,
            x, y,
            width, height,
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

impl crate::component::widget::widget_trait::Widget for CheckBox {
    fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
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

        let box_size = self.height.min(self.width);
        let box_x = self.x;
        let box_y = self.y + (self.height - box_size) / 2.0;

        let box_rect = Rectangle::new(box_x as i32, box_y as i32, box_size as i32, box_size as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(box_rect, draw_attr)));

        let border_width = 1.5f32;
        let border_color = if self.is_focused {
            Color::rgb(100, 150, 250)
        } else if self.is_hovered {
            Color::rgb(120, 120, 130)
        } else {
            Color::rgb(100, 100, 110)
        };
        let border_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));

        let top_rect = Rectangle::new(box_x as i32, box_y as i32, box_size as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top_rect, border_draw_attr.clone())));
        let bottom_rect = Rectangle::new(box_x as i32, (box_y + box_size - border_width) as i32, box_size as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_rect, border_draw_attr.clone())));
        let left_rect = Rectangle::new(box_x as i32, box_y as i32, border_width as i32, box_size as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left_rect, border_draw_attr.clone())));
        let right_rect = Rectangle::new((box_x + box_size - border_width) as i32, box_y as i32, border_width as i32, box_size as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right_rect, border_draw_attr)));

        if self.checked || self.animation_progress > 0.0 {
            let anim_scale = if self.is_animating {
                self.animation_progress
            } else {
                1.0
            };

            let check_size = box_size * 0.4 * anim_scale;
            let check_x = box_x + box_size * 0.3;
            let check_y = box_y + box_size * 0.3;
            let check_rect = Rectangle::new(check_x as i32, check_y as i32, check_size as i32, check_size as i32);
            let check_color = Color::rgba(255, 255, 255, (255.0 * anim_scale) as u8);
            let check_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(check_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(check_rect, check_draw_attr)));
        }

        if !self.label.is_empty() {
            let text_x = self.x + box_size + 8.0;
            let text_y = self.y + self.height - 6.0;
            let text_color = Color::rgb(220, 220, 220);
            let text = Text::new(text_x as i32, text_y as i32, self.label.clone());
            let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));
        }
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
    
    fn as_clickable(&mut self) -> Option<&mut dyn crate::component::widget::widget_trait::Clickable> {
        Some(self)
    }
}

impl crate::component::widget::widget_trait::Clickable for CheckBox {
    fn on_click(&mut self) {
        self.toggle();
    }
    
    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {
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
