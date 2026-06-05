//! 开关控件模块
//! 提供开关/切换按钮组件，支持动画过渡效果和状态切换

use std::time::Instant;

/// 开关控件结构体
/// 一个带滑动动画的双态切换按钮，用于表示开/关状态
pub struct Switch {
    /// 控件的x坐标位置
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 控件的宽度
    pub width: f32,
    /// 控件的高度
    pub height: f32,
    /// 是否处于开启状态
    pub checked: bool,
    /// 是否获得焦点
    pub is_focused: bool,
    /// 鼠标是否悬停在控件上
    pub is_hovered: bool,
    /// 切换动画进度（0.0-1.0）
    pub animation_progress: f32,
    /// 是否正在执行切换动画
    pub is_animating: bool,
    /// 上次动画更新时间（私有）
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

impl Switch {
    pub fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
        use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
        use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
        use huiyu_gui_ui::style::color::Color;
        use huiyu_gui_ui::style::color_style::ColorStyle;

        let mut anim_value = if self.checked { 1.0 } else { 0.0 };
        if self.is_animating {
            anim_value = if self.checked {
                self.animation_progress
            } else {
                1.0 - self.animation_progress
            };
        }

        let bg_color = if self.checked {
            Color::rgb(100, 150, 250)
        } else {
            Color::rgb(80, 80, 85)
        };

        let switch_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(switch_rect, draw_attr)));

        let border_color = if self.is_focused {
            Color::rgb(100, 150, 250)
        } else {
            Color::rgb(100, 100, 110)
        };
        let border_width = 1.0;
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

        let knob_size = self.height - 4.0;
        let interpolated_x = if self.is_animating {
            self.x + 2.0 + (self.width - knob_size - 4.0) * anim_value
        } else if self.checked {
            self.x + self.width - knob_size - 2.0
        } else {
            self.x + 2.0
        };

        let knob_rect = Rectangle::new(interpolated_x as i32, (self.y + 2.0) as i32, knob_size as i32, knob_size as i32);
        let knob_color = Color::rgb(255, 255, 255);
        let knob_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(knob_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(knob_rect, knob_draw_attr)));

        let knob_border_color = Color::rgb(200, 200, 200);
        let knob_border_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(knob_border_color)));

        let knob_top = Rectangle::new(interpolated_x as i32, (self.y + 2.0) as i32, knob_size as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(knob_top, knob_border_draw_attr.clone())));
        let knob_bottom = Rectangle::new(interpolated_x as i32, (self.y + 2.0 + knob_size - border_width) as i32, knob_size as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(knob_bottom, knob_border_draw_attr.clone())));
        let knob_left = Rectangle::new(interpolated_x as i32, (self.y + 2.0) as i32, border_width as i32, knob_size as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(knob_left, knob_border_draw_attr.clone())));
        let knob_right = Rectangle::new((interpolated_x + knob_size - border_width) as i32, (self.y + 2.0) as i32, border_width as i32, knob_size as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(knob_right, knob_border_draw_attr)));
    }
}
