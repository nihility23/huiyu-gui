//! 弹出面板模块
//! 轻量级「文本」弹出面板，通过 Overlay 层渲染，可覆盖兄弟组件。
//!
//! 说明：本组件只承载「单面板文本」的弹出/关闭；右键「上下文菜单」（可级联的菜单树）
//! 已拆分到独立组件 [`super::context_menu::ContextMenu`]，二者互不耦合。

use crate::component::widget::widget_trait::{Widget, Clickable, OverlayEntry, OverlayRenderFn, OverlayClickFn};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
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

    pub background_color: Option<ColorStyle>,
    pub border_color: Option<String>,
    pub border_width: Option<f32>,
    pub border_radius: f32,
    /// 内容内边距
    pub padding: f32,

    /// 组件名（供 WidgetFactory 按名定位并弹出）
    pub name: String,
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

    /// 创建 Overlay 条目。`win_w`/`win_h` 为窗口尺寸（当前文本面板不使用，保留以统一调用签名）。
    pub fn create_overlay_entry(&self, source_id: u64, _win_w: f32, _win_h: f32) -> OverlayEntry {
        let x = self.x;
        let y = self.y;
        let width = self.width;
        let height = self.height;
        let content = self.content.clone();
        let show_shadow = self.show_shadow;
        let padding = self.padding;
        let bg_opt = self.background_color.clone();
        let border_opt = self.border_color.clone();
        let bw_opt = self.border_width;
        let bounds = (x, y, width, height);

        // render 闭包
        let render_fn: OverlayRenderFn = Box::new(move |render: &mut dyn Render| {
            let theme = crate::theme::get_theme();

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
            let popup_rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
            // 默认底色取主题的浮层底色（灰），未显式设置 background-color 时生效
            let bg_style = bg_opt.clone().unwrap_or(ColorStyle::Color(theme.dialog_bg_color));
            render.draw_shape(Shape::Rectangle(ShapeAttr(popup_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style)))));

            let border_style = border_opt.as_ref()
                .map(|s| crate::ui::gradient_util::resolve_paint(Some(s), theme.border_color))
                .unwrap_or(ColorStyle::Color(theme.border_color));
            let bw = bw_opt.unwrap_or(1.0);
            match border_style {
                // 纯色：四矩形（保持既有像素观感）。
                ColorStyle::Color(border_color) => {
                    let top = Rectangle::new(x as i32, y as i32, width as i32, bw as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(top, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color))))));
                    let bottom = Rectangle::new(x as i32, (y + height - bw) as i32, width as i32, bw as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color))))));
                    let left = Rectangle::new(x as i32, y as i32, bw as i32, height as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(left, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color))))));
                    let right = Rectangle::new((x + width - bw) as i32, y as i32, bw as i32, height as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(right, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color))))));
                }
                // 渐变：改走一次描边。
                ColorStyle::Gradient(_) => {
                    let rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(rect, DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(bw as u32).color_style(border_style)))));
                }
                ColorStyle::None => {}
            }

            if !content.is_empty() {
                let content_text = Text::new((x + padding) as i32, (y + padding) as i32, content.clone())
                    .with_font(Font::new(theme.font_family.clone(), 14.0));
                render.draw_shape(Shape::Text(ShapeAttr(content_text,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color))))));
            }
        });

        // click 闭包：命中判定为面板矩形
        let click_fn: OverlayClickFn = Box::new(move |mx: f32, my: f32| -> bool {
            mx >= x && mx <= x + width && my >= y && my <= y + height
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

    // ===== 浮层宿主统一钩子 =====

    fn overlay_host_state(&self) -> Option<crate::component::widget::widget_trait::OverlayHostState> {
        Some(crate::component::widget::widget_trait::OverlayHostState {
            kind: "Popup",
            is_visible: self.is_visible,
            x: self.x,
            y: self.y,
            dragged: false,
        })
    }

    fn apply_overlay_host_state(&mut self, state: &crate::component::widget::widget_trait::OverlayHostState) {
        self.x = state.x;
        self.y = state.y;
        self.is_visible = state.is_visible;
    }

    fn show_host_create_overlay(&mut self, id: u64, win_w: f32, win_h: f32) -> Option<OverlayEntry> {
        self.show();
        Some(self.create_overlay_entry(id, win_w, win_h))
    }

    fn hide_host(&mut self) -> bool {
        self.hide();
        true
    }

    fn runtime_state_snapshot(
        &self,
        bound_attrs: &[String],
    ) -> Option<crate::component::widget::widget_trait::RuntimeState> {
        // `visible` 已声明 `{{}}` 绑定的不认领（同款判据，详见 dialog.rs 同名覆写）
        if bound_attrs.iter().any(|a| a == "visible") {
            return None;
        }
        self.overlay_host_state()
            .map(|s| Box::new(s) as crate::component::widget::widget_trait::RuntimeState)
    }

    fn restore_runtime_state(&mut self, state: crate::component::widget::widget_trait::RuntimeState) {
        if let Some(h) = state.downcast_ref::<crate::component::widget::widget_trait::OverlayHostState>() {
            self.apply_overlay_host_state(h);
        }
    }
}
