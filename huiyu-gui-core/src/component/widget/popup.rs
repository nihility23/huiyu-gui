//! 弹出面板模块
//! 轻量级弹出内容面板，通过 Overlay 层渲染，可覆盖兄弟组件

use crate::component::widget::widget_trait::{Widget, Clickable, OverlayEntry, OverlayRenderFn, OverlayClickFn};
use crate::operation::hoverable::Hoverable;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

/// 弹出面板结构体
pub struct Popup {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 面板内容文本
    pub content: String,
    /// 是否可见
    pub is_visible: bool,
    /// 是否点击外部关闭
    pub close_on_click_outside: bool,
    /// 是否显示阴影
    pub show_shadow: bool,

    pub is_hovered: bool,

    pub background_color: Option<Color>,
    pub border_color: Option<String>,
    pub border_width: Option<f32>,
    pub border_radius: f32,
    /// 内容内边距
    pub padding: f32,
}

impl Popup {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            content: String::new(),
            is_visible: false,
            close_on_click_outside: true,
            show_shadow: true,
            is_hovered: false,
            background_color: None,
            border_color: None,
            border_width: None,
            border_radius: 4.0,
            padding: 12.0,
        }
    }

    pub fn set_content(&mut self, content: &str) {
        self.content = content.to_string();
    }

    pub fn show(&mut self) {
        self.is_visible = true;
    }

    pub fn show_at(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
        self.is_visible = true;
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
    }

    /// 处理鼠标点击，返回 true 表示点击了 Popup 内部
    pub fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        if !self.is_visible {
            return false;
        }

        let inside = mx >= self.x && mx <= self.x + self.width
            && my >= self.y && my <= self.y + self.height;

        if !inside && self.close_on_click_outside {
            self.hide();
            return false;
        }

        inside
    }

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        if !self.is_visible {
            return;
        }
        self.is_hovered = mx >= self.x && mx <= self.x + self.width
            && my >= self.y && my <= self.y + self.height;
    }

    /// 创建 Overlay 条目
    pub fn create_overlay_entry(&self, source_id: u64) -> OverlayEntry {
        let bounds = (self.x, self.y, self.width, self.height);

        let x = self.x;
        let y = self.y;
        let width = self.width;
        let height = self.height;
        let content = self.content.clone();
        let show_shadow = self.show_shadow;
        let padding = self.padding;
        let border_radius = self.border_radius;

        let render_fn: OverlayRenderFn = Box::new(move |render: &mut dyn Render| {
            let theme = crate::theme::get_theme();

            // 阴影
            if show_shadow {
                let shadow_offset = 4.0_f32;
                let shadow_rect = Rectangle::new(
                    (x + shadow_offset) as i32,
                    (y + shadow_offset) as i32,
                    width as i32,
                    height as i32,
                );
                render.draw_shape(Shape::Rectangle(ShapeAttr(shadow_rect,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(0, 0, 0, 60)))))));
            }

            // 主体背景
            let popup_rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(popup_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.surface_color))))));

            // 边框
            let border_color = theme.border_color;
            let bw = 1.0_f32;
            let top = Rectangle::new(x as i32, y as i32, width as i32, bw as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(top, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color))))));
            let bottom = Rectangle::new(x as i32, (y + height - bw) as i32, width as i32, bw as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color))))));
            let left = Rectangle::new(x as i32, y as i32, bw as i32, height as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(left, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color))))));
            let right = Rectangle::new((x + width - bw) as i32, y as i32, bw as i32, height as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(right, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color))))));

            // 内容文本
            if !content.is_empty() {
                let content_text = Text::new((x + padding) as i32, (y + padding) as i32, content.clone())
                    .with_font(Font::new(theme.font_family.clone(), 14.0));
                render.draw_shape(Shape::Text(ShapeAttr(content_text,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color))))));
            }
        });

        let click_x = self.x;
        let click_y = self.y;
        let click_width = self.width;
        let click_height = self.height;

        let click_fn: OverlayClickFn = Box::new(move |mx: f32, my: f32| -> bool {
            mx >= click_x && mx <= click_x + click_width
                && my >= click_y && my <= click_y + click_height
        });

        OverlayEntry {
            source_id,
            render_fn,
            click_fn,
            bounds,
        }
    }
}

impl Widget for Popup {
    fn render(&self, _render: &mut dyn Render) {
        // Popup 主体不渲染，全部通过 Overlay 层渲染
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
        None
    }
}
