//! 弹出面板模块
//! 轻量级弹出内容面板，通过 Overlay 层渲染，可覆盖兄弟组件

use crate::component::widget::widget_trait::{Widget, Clickable, OverlayEntry, OverlayRenderFn, OverlayClickFn};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};

/// 上下文菜单每项高度（逻辑像素）
pub const MENU_ITEM_H: f32 = 32.0;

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

    /// 组件名（供 WidgetFactory 按名定位并弹出上下文菜单）
    pub name: String,
    /// 菜单项标签列表。非空时 Popup 作为「上下文菜单」渲染：每项可点击，
    /// 点击派发 `@select`（value=标签，item_index=序号）并自动关闭；为空时退化为纯文本面板。
    pub items: Vec<String>,
    /// 当前悬停菜单项索引（-1 无）。用共享原子以便 Overlay 渲染闭包读到实时值而无需重注册。
    pub hovered_item: Arc<AtomicI32>,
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
            name: String::new(),
            items: Vec::new(),
            hovered_item: Arc::new(AtomicI32::new(-1)),
        }
    }

    pub fn set_content(&mut self, content: &str) {
        self.content = content.to_string();
    }

    /// 设置菜单项（上下文菜单模式）
    pub fn set_items(&mut self, items: Vec<String>) {
        self.items = items;
    }

    /// 菜单模式下面板自适应高度
    pub fn menu_height(&self) -> f32 {
        self.items.len() as f32 * MENU_ITEM_H
    }

    /// 命中菜单项索引（仅在菜单模式、且点/光标落在某项行内时返回 Some）
    pub fn item_index_at(&self, mx: f32, my: f32) -> Option<usize> {
        if self.items.is_empty() {
            return None;
        }
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            return None;
        }
        let idx = ((my - self.y) / MENU_ITEM_H) as usize;
        if idx < self.items.len() {
            Some(idx)
        } else {
            None
        }
    }

    /// 在指定坐标弹出上下文菜单：定位到 (x,y)、按项数自适应高度、重置悬停。
    /// 超出窗口右下角时自动向左/上翻转（best-effort，窗口尺寸由调用方传入）。
    pub fn show_menu_at(&mut self, x: f32, y: f32, win_w: f32, win_h: f32) {
        let h = self.menu_height().max(self.height);
        self.height = h;
        let mut nx = x;
        let mut ny = y;
        if win_w > 0.0 && nx + self.width > win_w {
            nx = (win_w - self.width - 4.0).max(4.0);
        }
        if win_h > 0.0 && ny + h > win_h {
            ny = (win_h - h - 4.0).max(4.0);
        }
        self.x = nx;
        self.y = ny;
        self.hovered_item.store(-1, Ordering::Relaxed);
        self.is_visible = true;
    }

    /// 更新菜单项悬停高亮（仅菜单模式）；返回悬停索引是否发生变化（供 overlay 标脏）。
    pub fn update_menu_hover(&self, mx: f32, my: f32) -> bool {
        if self.items.is_empty() {
            return false;
        }
        let idx = self.item_index_at(mx, my).map(|i| i as i32).unwrap_or(-1);
        let prev = self.hovered_item.swap(idx, Ordering::Relaxed);
        prev != idx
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
        let _border_radius = self.border_radius;
        let items = self.items.clone();
        let menu_mode = !self.items.is_empty();
        let hovered = Arc::clone(&self.hovered_item);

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

            if menu_mode {
                // 上下文菜单：逐行渲染，悬停行高亮，文本左对齐垂直居中。
                let hov_idx = hovered.load(Ordering::Relaxed);
                for (i, label) in items.iter().enumerate() {
                    let iy = y + i as f32 * MENU_ITEM_H;
                    if hov_idx == i as i32 {
                        let hr = Rectangle::new(x as i32, iy as i32, width as i32, MENU_ITEM_H as i32);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(hr,
                            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_bg_hover))))));
                    }
                    let t = Text::new(
                        (x + 14.0) as i32,
                        (iy + (MENU_ITEM_H - 14.0) / 2.0) as i32,
                        label.clone(),
                    ).with_font(Font::new(theme.font_family.clone(), 13.0));
                    render.draw_shape(Shape::Text(ShapeAttr(t,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color))))));
                }
            } else {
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
