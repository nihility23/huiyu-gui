//! 轮播图模块
//! 提供轮播/走马灯组件，支持自动播放、手动切换、指示点等功能

use std::sync::Arc;
use std::time::Instant;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use crate::component::widget::widget_trait::Widget;

/// 轮播项结构体
pub struct CarouselItem {
    /// 轮播项的内容文本
    pub content: String,
    /// 轮播项背景色
    pub bg_color: Option<Color>,
    /// 幻灯片图片的 RGBA 像素数据（解码后共享引用）；为 `None` 表示纯文本幻灯片
    pub image: Option<Arc<Vec<u8>>>,
    /// 图片原始宽度（像素）
    pub img_w: u32,
    /// 图片原始高度（像素）
    pub img_h: u32,
}

impl CarouselItem {
    pub fn new(content: &str) -> Self {
        Self { content: content.to_string(), bg_color: None, image: None, img_w: 0, img_h: 0 }
    }

    /// 构造一个图片幻灯片：`content` 作为叠加在图片上的标题（可为空）。
    pub fn with_image(content: &str, data: Arc<Vec<u8>>, w: u32, h: u32) -> Self {
        Self { content: content.to_string(), bg_color: None, image: Some(data), img_w: w, img_h: h }
    }
}

/// 轮播图组件
pub struct Carousel {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    items: Vec<CarouselItem>,
    pub current_index: usize,
    pub autoplay: bool,
    pub autoplay_interval: u64,
    last_autoplay: Instant,
    /// 鼠标悬停在左箭头
    pub hover_prev: bool,
    /// 鼠标悬停在右箭头
    pub hover_next: bool,
    /// 鼠标悬停在指示点上
    pub hover_dot: Option<usize>,
}

impl Carousel {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            items: Vec::new(),
            current_index: 0,
            autoplay: false,
            autoplay_interval: 3000,
            last_autoplay: Instant::now(),
            hover_prev: false,
            hover_next: false,
            hover_dot: None,
        }
    }

    pub fn add_item(&mut self, content: &str) {
        self.items.push(CarouselItem::new(content));
    }

    /// 追加一个图片幻灯片：从 `src` 路径加载图片（路径解析与 Image 控件一致），
    /// `content` 为叠加显示的标题。加载失败时退化为纯文本幻灯片（保留标题）。
    pub fn add_image_item(&mut self, content: &str, src: &str) {
        match Self::load_rgba(src) {
            Some((data, w, h)) => self.items.push(CarouselItem::with_image(content, data, w, h)),
            None => {
                tracing::warn!("Carousel: image '{}' 加载失败，退化为文本幻灯片", src);
                self.items.push(CarouselItem::new(content));
            }
        }
    }

    /// 从路径加载图片为 RGBA 像素。优先按原路径打开（相对工作目录，如
    /// `assets/image/a.jpg`），失败则相对可执行文件目录再试一次。
    fn load_rgba(path: &str) -> Option<(Arc<Vec<u8>>, u32, u32)> {
        let opened = image::open(path).or_else(|_| {
            let abs = std::path::Path::new(path);
            if abs.is_absolute() {
                return Err(image::ImageError::IoError(std::io::Error::from(std::io::ErrorKind::NotFound)));
            }
            match std::env::current_exe().ok().and_then(|exe| exe.parent().map(|p| p.join(path))) {
                Some(p) => image::open(p),
                None => Err(image::ImageError::IoError(std::io::Error::from(std::io::ErrorKind::NotFound))),
            }
        });
        match opened {
            Ok(img) => {
                let rgba = img.to_rgba8();
                let (w, h) = (rgba.width(), rgba.height());
                Some((Arc::new(rgba.into_raw()), w, h))
            }
            Err(e) => {
                tracing::warn!("Carousel failed to load image '{}': {}", path, e);
                None
            }
        }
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
    }

    pub fn prev(&mut self) {
        if self.items.is_empty() { return; }
        self.current_index = (self.current_index + self.items.len() - 1) % self.items.len();
    }

    pub fn go_to(&mut self, index: usize) {
        if index < self.items.len() {
            self.current_index = index;
        }
    }

    pub fn update(&mut self) {
        if self.autoplay && !self.items.is_empty() {
            let elapsed = self.last_autoplay.elapsed().as_millis() as u64;
            if elapsed >= self.autoplay_interval {
                self.next();
                self.last_autoplay = Instant::now();
            }
        }
    }

    /// 处理鼠标点击，返回是否切换了页面
    pub fn handle_click(&mut self, mx: f32, my: f32) -> bool {
        if self.items.is_empty() { return false; }

        // 检查左箭头
        let btn_size = 28.0;
        let btn_y = self.y + (self.height - btn_size) / 2.0;
        if mx >= self.x + 8.0 && mx <= self.x + 8.0 + btn_size && my >= btn_y && my <= btn_y + btn_size {
            self.prev();
            return true;
        }

        // 检查右箭头
        if mx >= self.x + self.width - btn_size - 8.0 && mx <= self.x + self.width - 8.0 && my >= btn_y && my <= btn_y + btn_size {
            self.next();
            return true;
        }

        // 检查指示点
        if self.items.len() > 1 {
            let dot_size = 8.0;
            let dot_spacing = 14.0;
            let total_width = (self.items.len() as f32) * dot_spacing;
            let start_x = self.x + (self.width - total_width) / 2.0;
            let dot_y = self.y + self.height - 18.0;

            for i in 0..self.items.len() {
                let dot_x = start_x + (i as f32) * dot_spacing;
                if mx >= dot_x && mx <= dot_x + dot_size && my >= dot_y && my <= dot_y + dot_size {
                    if i != self.current_index {
                        self.go_to(i);
                        return true;
                    }
                }
            }
        }

        false
    }

    /// 处理鼠标移动
    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        let btn_size = 28.0;
        let btn_y = self.y + (self.height - btn_size) / 2.0;

        self.hover_prev = mx >= self.x + 8.0 && mx <= self.x + 8.0 + btn_size && my >= btn_y && my <= btn_y + btn_size;
        self.hover_next = mx >= self.x + self.width - btn_size - 8.0 && mx <= self.x + self.width - 8.0 && my >= btn_y && my <= btn_y + btn_size;

        // 检查指示点 hover
        self.hover_dot = None;
        if self.items.len() > 1 {
            let dot_size = 8.0;
            let dot_spacing = 14.0;
            let total_width = (self.items.len() as f32) * dot_spacing;
            let start_x = self.x + (self.width - total_width) / 2.0;
            let dot_y = self.y + self.height - 18.0;

            for i in 0..self.items.len() {
                let dot_x = start_x + (i as f32) * dot_spacing;
                if mx >= dot_x && mx <= dot_x + dot_size && my >= dot_y && my <= dot_y + dot_size {
                    self.hover_dot = Some(i);
                    break;
                }
            }
        }
    }

    pub fn get_current_item(&self) -> Option<&CarouselItem> {
        self.items.get(self.current_index)
    }

    pub fn get_item_count(&self) -> usize {
        self.items.len()
    }
}

impl Widget for Carousel {
    fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        // 背景
        let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let bg_color = Color::rgb(40, 40, 48);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, draw_attr)));

        // 当前项内容
        if let Some(item) = self.get_current_item() {
            let item_bg = item.bg_color.unwrap_or(Color::rgb(55, 55, 68));
            let item_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(item_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(item_bg))))));

            // 图片幻灯片：以 Cover 方式铺满轮播区域（等比放大后裁剪溢出）
            let has_image = item.image.is_some();
            if let Some(ref data) = item.image {
                let iw = item.img_w as f32;
                let ih = item.img_h as f32;
                if iw > 0.0 && ih > 0.0 && self.width > 0.0 && self.height > 0.0 {
                    let scale = (self.width / iw).max(self.height / ih);
                    let dw = iw * scale;
                    let dh = ih * scale;
                    let dx = self.x + (self.width - dw) / 2.0;
                    let dy = self.y + (self.height - dh) / 2.0;
                    render.push_clip(self.x as i32, self.y as i32, self.width as u32, self.height as u32);
                    let img_data = ImageData::new(
                        Arc::clone(data), item.img_w, item.img_h, dx, dy, dw, dh);
                    render.draw_shape(Shape::Image(img_data));
                    render.pop_clip();
                }
            }

            // 内容文本：图片幻灯片作为左下标题，纯文本幻灯片居中显示
            let text_color = Color::rgb(230, 230, 240);
            let font_size = 16.0;
            let text_width = render.get_text_width(&item.content, font_size);
            let (text_x, text_y) = if has_image {
                (self.x + 12.0, self.y + self.height - font_size - 26.0)
            } else {
                (self.x + (self.width - text_width) / 2.0, self.y + (self.height - font_size) / 2.0 - 10.0)
            };
            if !item.content.is_empty() {
                let text = Text::new(text_x as i32, text_y as i32, item.content.clone())
                    .with_font(Font::new(theme.font_family.clone(), font_size));
                render.draw_shape(Shape::Text(ShapeAttr(text,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));
            }

            // 页码：图片幻灯片靠右下，纯文本幻灯片居中于标题下方
            let page_text = format!("{}/{}", self.current_index + 1, self.items.len());
            let page_font_size = 12.0;
            let page_x = if has_image {
                self.x + self.width - render.get_text_width(&page_text, page_font_size) - 12.0
            } else {
                text_x
            };
            let page_y = if has_image {
                self.y + self.height - page_font_size - 26.0
            } else {
                self.y + (self.height - page_font_size) / 2.0 + 10.0
            };
            let page_text_shape = Text::new(page_x as i32, page_y as i32, page_text)
                .with_font(Font::new(theme.font_family.clone(), page_font_size));
            render.draw_shape(Shape::Text(ShapeAttr(page_text_shape,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(140, 140, 155)))))));
        }

        // 左右箭头按钮
        let btn_size = 28.0;
        let btn_y = self.y + (self.height - btn_size) / 2.0;

        // 左箭头
        let prev_btn_color = if self.hover_prev { Color::rgba(100, 100, 115, 220) } else { Color::rgba(70, 70, 85, 180) };
        let _prev_rect = Rectangle::new((self.x + 8.0) as i32, btn_y as i32, btn_size as i32, btn_size as i32);
        let prev_radius = Radius::new_with_same(Unit::Px(4));
        let prev_rounded = Rectangle::new_with_radius((self.x + 8.0) as i32, btn_y as i32, btn_size as i32, btn_size as i32, prev_radius);
        render.draw_shape(Shape::Rectangle(ShapeAttr(prev_rounded,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(prev_btn_color))))));
        let prev_text = Text::new((self.x + 16.0) as i32, (btn_y + (btn_size - 14.0) / 2.0) as i32, "<".to_string())
            .with_font(Font::new(theme.font_family.clone(), 14.0));
        render.draw_shape(Shape::Text(ShapeAttr(prev_text,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(200, 200, 210)))))));

        // 右箭头
        let next_btn_color = if self.hover_next { Color::rgba(100, 100, 115, 220) } else { Color::rgba(70, 70, 85, 180) };
        let next_rounded = Rectangle::new_with_radius((self.x + self.width - btn_size - 8.0) as i32, btn_y as i32, btn_size as i32, btn_size as i32, Radius::new_with_same(Unit::Px(4)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(next_rounded,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(next_btn_color))))));
        let next_text = Text::new((self.x + self.width - btn_size - 1.0) as i32, (btn_y + (btn_size - 14.0) / 2.0) as i32, ">".to_string())
            .with_font(Font::new(theme.font_family.clone(), 14.0));
        render.draw_shape(Shape::Text(ShapeAttr(next_text,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(200, 200, 210)))))));

        // 指示点
        if self.items.len() > 1 {
            let dot_size = 8.0;
            let dot_spacing = 14.0;
            let total_width = (self.items.len() as f32) * dot_spacing;
            let start_x = self.x + (self.width - total_width) / 2.0;
            let dot_y = self.y + self.height - 18.0;

            for i in 0..self.items.len() {
                let dot_x = start_x + (i as f32) * dot_spacing;
                let dot_color = if i == self.current_index {
                    theme.primary_color
                } else if self.hover_dot == Some(i) {
                    Color::rgb(140, 140, 155)
                } else {
                    Color::rgb(90, 90, 100)
                };
                let dot_rect = Rectangle::new(dot_x as i32, dot_y as i32, dot_size as i32, dot_size as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(dot_rect,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(dot_color))))));
            }
        }
    }

    fn set_position(&mut self, x: f32, y: f32) { self.x = x; self.y = y; }
    fn set_size(&mut self, width: f32, height: f32) { self.width = width; self.height = height; }
    fn get_position(&self) -> (f32, f32) { (self.x, self.y) }
    fn get_size(&self) -> (f32, f32) { (self.width, self.height) }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
}
