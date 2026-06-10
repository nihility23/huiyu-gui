//! 轮播图模块
//! 提供轮播/走马灯组件，支持自动播放、手动切换、滑动操作等功能

use std::time::Instant;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

/// 轮播项结构体
/// 表示轮播图中的一张幻灯片或内容项
pub struct CarouselItem {
    /// 轮播项的内容文本
    pub content: String,
}

/// 轮播项的实现方法
impl CarouselItem {
    /// 创建一个新的轮播项
    pub fn new(content: &str) -> Self {
        Self {
            content: content.to_string(),
        }
    }
}

/// 轮播图组件结构体
/// 支持自动播放、手动翻页、触摸滑动等交互方式的内容轮播组件
pub struct Carousel {
    /// 组件的x坐标位置
    pub x: f32,
    /// 组件的y坐标位置
    pub y: f32,
    /// 轮播图的宽度
    pub width: f32,
    /// 轮播图的高度
    pub height: f32,

    /// 轮播项列表
    items: Vec<CarouselItem>,
    /// 当前显示的轮播项索引
    pub current_index: usize,
    /// 是否启用自动播放
    pub autoplay: bool,
    /// 自动播放间隔时间（毫秒）
    pub autoplay_interval: u64,
    /// 上次自动播放的时间戳（私有）
    last_autoplay: Instant,
    /// 切换动画进度（0.0-1.0）
    pub animation_progress: f32,
    /// 是否正在执行切换动画
    pub is_animating: bool,
    /// 滑动开始时的x坐标（用于检测滑动手势）
    swipe_start_x: Option<f32>,
}

/// 轮播图核心功能的实现
impl Carousel {
    /// 创建一个新的轮播图实例
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            items: Vec::new(),
            current_index: 0,
            autoplay: false,
            autoplay_interval: 3000,
            last_autoplay: Instant::now(),
            animation_progress: 0.0,
            is_animating: false,
            swipe_start_x: None,
        }
    }

    pub fn add_item(&mut self, content: &str) {
        self.items.push(CarouselItem {
            content: content.to_string(),
        });
    }

    pub fn set_autoplay(&mut self, enabled: bool) {
        self.autoplay = enabled;
        self.last_autoplay = Instant::now();
    }

    pub fn set_autoplay_interval(&mut self, interval_ms: u64) {
        self.autoplay_interval = interval_ms;
    }

    pub fn next(&mut self) {
        if self.items.is_empty() { return; }
        self.current_index = (self.current_index + 1) % self.items.len();
        self.start_animation();
    }

    pub fn prev(&mut self) {
        if self.items.is_empty() { return; }
        self.current_index = (self.current_index + self.items.len() - 1) % self.items.len();
        self.start_animation();
    }

    pub fn go_to(&mut self, index: usize) {
        if index < self.items.len() && index != self.current_index {
            self.current_index = index;
            self.start_animation();
        }
    }

    fn start_animation(&mut self) {
        self.is_animating = true;
        self.animation_progress = 0.0;
    }

    pub fn update(&mut self) {
        if self.autoplay && !self.items.is_empty() {
            let elapsed = self.last_autoplay.elapsed().as_millis() as u64;
            if elapsed >= self.autoplay_interval {
                self.next();
                self.last_autoplay = Instant::now();
            }
        }

        if self.is_animating {
            self.animation_progress += 0.05;
            if self.animation_progress >= 1.0 {
                self.animation_progress = 1.0;
                self.is_animating = false;
            }
        }
    }

    pub fn handle_swipe_start(&mut self, x: f32) {
        self.swipe_start_x = Some(x);
    }

    pub fn handle_swipe_end(&mut self, x: f32) {
        if let Some(start_x) = self.swipe_start_x {
            let dx = x - start_x;
            if dx.abs() > 50.0 {
                if dx > 0.0 {
                    self.prev();
                } else {
                    self.next();
                }
            }
            self.swipe_start_x = None;
        }
    }

    pub fn get_current_item(&self) -> Option<&CarouselItem> {
        self.items.get(self.current_index)
    }

    pub fn get_items(&self) -> &[CarouselItem] {
        &self.items
    }

    pub fn get_item_count(&self) -> usize {
        self.items.len()
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.current_index = 0;
    }
}

impl Carousel {
    pub fn render(&self, render: &mut dyn Render) {
        let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let bg_color = Color::rgb(45, 45, 50);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, draw_attr)));

        if let Some(item) = self.get_current_item() {
            let text_color = Color::rgb(220, 220, 220);
            let text = Text::new(
                (self.x + 20.0) as i32,
                (self.y + self.height / 2.0 + 5.0) as i32,
                item.content.clone(),
            ).with_font(Font::new("Microsoft YaHei".to_string(), 16.0));
            let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));
        }

        let border_width = 1.0;
        let border_color = Color::rgb(80, 80, 90);
        let border_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));

        let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top, border_draw_attr.clone())));
        let bottom = Rectangle::new(self.x as i32, (self.y + self.height - border_width) as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, border_draw_attr.clone())));
        let left = Rectangle::new(self.x as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left, border_draw_attr.clone())));
        let right = Rectangle::new((self.x + self.width - border_width) as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right, border_draw_attr)));

        let btn_size = 30.0;
        let btn_y = self.y + (self.height - btn_size) / 2.0;

        let prev_btn_rect = Rectangle::new((self.x + 10.0) as i32, btn_y as i32, btn_size as i32, btn_size as i32);
        let btn_color = Color::rgba(80, 80, 90, 200);
        let btn_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(btn_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(prev_btn_rect, btn_draw_attr.clone())));
        let btn_text_color = Color::rgb(200, 200, 200);
        let prev_btn_text = Text::new(
            (self.x + 18.0) as i32,
            (btn_y + 20.0) as i32,
            "◀".to_string(),
        ).with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let prev_btn_text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(btn_text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(prev_btn_text, prev_btn_text_draw_attr)));

        let next_btn_rect = Rectangle::new((self.x + self.width - btn_size - 10.0) as i32, btn_y as i32, btn_size as i32, btn_size as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(next_btn_rect, btn_draw_attr)));
        let next_btn_text = Text::new(
            (self.x + self.width - btn_size - 2.0) as i32,
            (btn_y + 20.0) as i32,
            "▶".to_string(),
        ).with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let next_btn_text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(btn_text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(next_btn_text, next_btn_text_draw_attr)));

        if self.items.len() > 1 {
            let dot_size = 8.0;
            let dot_spacing = 12.0;
            let total_width = (self.items.len() as f32) * dot_spacing;
            let start_x = self.x + (self.width - total_width) / 2.0;
            let dot_y = self.y + self.height - 20.0;

            for i in 0..self.items.len() {
                let dot_x = start_x + (i as f32) * dot_spacing;
                let dot_rect = Rectangle::new(dot_x as i32, dot_y as i32, dot_size as i32, dot_size as i32);
                let dot_color = if i == self.current_index {
                    Color::rgb(100, 150, 250)
                } else {
                    Color::rgb(100, 100, 110)
                };
                let dot_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(dot_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(dot_rect, dot_draw_attr)));
            }
        }
    }
}
