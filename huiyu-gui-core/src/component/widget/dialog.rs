//! 通用对话框模块
//! 支持模态/非模态对话框，通过 Overlay 层渲染，可覆盖兄弟组件

use crate::component::widget::widget_trait::{Widget, Clickable, OverlayEntry, OverlayRenderFn, OverlayClickFn};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::basic_shape::line::Line;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

/// 对话框结果枚举
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DialogResult {
    None,
    Confirm,
    Cancel,
    Close,
}

/// 通用对话框结构体
pub struct Dialog {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub title: String,
    pub content: String,
    pub is_visible: bool,
    pub is_modal: bool,
    pub result: DialogResult,

    pub is_pressed: bool,
    pub is_hovered: bool,

    pub is_dragging: bool,
    pub drag_start_x: f32,
    pub drag_start_y: f32,
    pub drag_start_dialog_x: f32,
    pub drag_start_dialog_y: f32,

    /// 标题栏高度
    pub title_bar_height: f32,
    /// 按钮区域高度
    pub button_area_height: f32,

    pub background_color: Option<ColorStyle>,
    pub border_color: Option<String>,
    pub border_width: Option<f32>,
    pub border_radius: f32,
}

impl Dialog {
    pub fn new(x: f32, y: f32, width: f32, height: f32, title: &str) -> Self {
        Self {
            x, y, width, height,
            title: title.to_string(),
            content: String::new(),
            is_visible: false,
            is_modal: true,
            result: DialogResult::None,
            is_pressed: false,
            is_hovered: false,
            is_dragging: false,
            drag_start_x: 0.0,
            drag_start_y: 0.0,
            drag_start_dialog_x: 0.0,
            drag_start_dialog_y: 0.0,
            title_bar_height: 36.0,
            button_area_height: 50.0,
            background_color: None,
            border_color: None,
            border_width: None,
            border_radius: 4.0,
        }
    }

    pub fn set_content(&mut self, content: &str) {
        self.content = content.to_string();
    }

    pub fn show(&mut self) {
        self.is_visible = true;
        self.result = DialogResult::None;
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
        self.is_dragging = false;
    }

    /// 处理鼠标点击，返回点击结果
    pub fn handle_mouse_click(&mut self, mx: f32, my: f32) -> Option<DialogResult> {
        if !self.is_visible {
            return None;
        }

        self.is_pressed = true;

        // 检查关闭按钮区域（右上角 X）
        let close_x = self.x + self.width - 30.0;
        let close_y = self.y + 5.0;
        if mx >= close_x && mx <= close_x + 25.0 && my >= close_y && my <= close_y + 25.0 {
            self.result = DialogResult::Close;
            self.hide();
            return Some(DialogResult::Close);
        }

        // 检查确认按钮区域
        let confirm_x = self.x + self.width - 160.0;
        let confirm_y = self.y + self.height - 45.0;
        if mx >= confirm_x && mx <= confirm_x + 70.0 && my >= confirm_y && my <= confirm_y + 30.0 {
            self.result = DialogResult::Confirm;
            self.hide();
            return Some(DialogResult::Confirm);
        }

        // 检查取消按钮区域
        let cancel_x = self.x + self.width - 80.0;
        let cancel_y = self.y + self.height - 45.0;
        if mx >= cancel_x && mx <= cancel_x + 70.0 && my >= cancel_y && my <= cancel_y + 30.0 {
            self.result = DialogResult::Cancel;
            self.hide();
            return Some(DialogResult::Cancel);
        }

        // 检查标题栏拖拽区域
        if mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.title_bar_height {
            self.is_dragging = true;
            self.drag_start_x = mx;
            self.drag_start_y = my;
            self.drag_start_dialog_x = self.x;
            self.drag_start_dialog_y = self.y;
            return None; // 拖拽不返回结果
        }

        // 模态对话框点击蒙版区域（对话框外部）关闭
        if self.is_modal {
            if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
                self.result = DialogResult::Close;
                self.hide();
                return Some(DialogResult::Close);
            }
            return None;
        }

        // 非模态对话框点击外部关闭
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            self.result = DialogResult::Close;
            self.hide();
            return Some(DialogResult::Close);
        }

        None
    }

    pub fn handle_mouse_release(&mut self) {
        self.is_dragging = false;
        self.is_pressed = false;
    }

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        if !self.is_visible {
            return;
        }

        self.is_hovered = mx >= self.x && mx <= self.x + self.width
            && my >= self.y && my <= self.y + self.height;

        if self.is_dragging {
            let dx = mx - self.drag_start_x;
            let dy = my - self.drag_start_y;
            self.x = self.drag_start_dialog_x + dx;
            self.y = self.drag_start_dialog_y + dy;
        }
    }

    /// 创建 Overlay 条目（show 时调用）
    pub fn create_overlay_entry(&self, source_id: u64, window_width: f32, window_height: f32) -> OverlayEntry {
        // 模态对话框的 bounds 覆盖整个窗口，确保点击蒙版时也能命中
        let bounds = if self.is_modal {
            (0.0, 0.0, window_width, window_height)
        } else {
            (self.x, self.y, self.width, self.height)
        };

        // 克隆渲染所需数据
        let x = self.x;
        let y = self.y;
        let width = self.width;
        let height = self.height;
        let title = self.title.clone();
        let content = self.content.clone();
        let is_modal = self.is_modal;
        let title_bar_height = self.title_bar_height;
        let _button_area_height = self.button_area_height;
        let _is_hovered = self.is_hovered;
        let _is_dragging = self.is_dragging;
        let _border_radius = self.border_radius;
        // 面板背景/边框：支持纯色与渐变（渐变时边框改走一次描边）。
        let bg_opt = self.background_color.clone();
        let border_opt = self.border_color.clone();
        let bw_opt = self.border_width;

        let render_fn: OverlayRenderFn = Box::new(move |render: &mut dyn Render| {
            let theme = crate::theme::get_theme();

            // 模态遮罩 - 使用渲染器的实际逻辑尺寸，确保覆盖整个窗口
            if is_modal {
                let (rw, rh) = render.get_logical_size();
                let mask_rect = Rectangle::new(0, 0, rw as i32, rh as i32);
                let draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(128, 128, 128, 80))));
                render.draw_shape(Shape::Rectangle(ShapeAttr(mask_rect, draw_attr)));
            }

            // 对话框主体
            let bg_style = bg_opt.clone().unwrap_or(ColorStyle::Color(theme.surface_color));
            let dialog_rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(bg_style));
            render.draw_shape(Shape::Rectangle(ShapeAttr(dialog_rect, draw_attr)));

            // 边框（纯色走 4 矩形；渐变走一次描边，端点由后端按包围盒计算）
            let border_style = border_opt.as_ref()
                .map(|s| crate::ui::gradient_util::resolve_paint(Some(s), theme.border_color))
                .unwrap_or(ColorStyle::Color(theme.border_color));
            let bw = bw_opt.unwrap_or(1.0);
            match border_style {
                ColorStyle::Color(bc) => {
                    let top = Rectangle::new(x as i32, y as i32, width as i32, bw as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(top, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
                    let bottom = Rectangle::new(x as i32, (y + height - bw) as i32, width as i32, bw as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
                    let left = Rectangle::new(x as i32, y as i32, bw as i32, height as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(left, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
                    let right = Rectangle::new((x + width - bw) as i32, y as i32, bw as i32, height as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(right, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
                }
                ColorStyle::Gradient(g) => {
                    let stroke_rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(stroke_rect, DrawAttr::new().stroke_attr(StrokeAttr::new().line_width((bw.max(1.0)) as u32).color_style(ColorStyle::Gradient(g))))));
                }
                ColorStyle::None => {}
            }

            // 标题栏背景
            let title_rect = Rectangle::new(x as i32, y as i32, width as i32, title_bar_height as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(title_rect, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(60, 60, 68)))))));

            // 标题文本
            let title_text = Text::new((x + 12.0) as i32, (y + (title_bar_height - 16.0) / 2.0) as i32, title.clone())
                .with_font(Font::new(theme.font_family.clone(), 14.0));
            render.draw_shape(Shape::Text(ShapeAttr(title_text, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color))))));

            // 关闭按钮 (X)
            let close_x = x + width - 30.0;
            let close_y = y + (title_bar_height - 16.0) / 2.0;
            let close_size = 5.0_f32;
            let close_cx = close_x + 12.0;
            let close_cy = close_y + 8.0;
            let line_draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(2).color_style(ColorStyle::Color(theme.on_surface_color)));
            let line1 = Line {
                p1: Point::new((close_cx - close_size) as i32, (close_cy - close_size) as i32),
                p2: Point::new((close_cx + close_size) as i32, (close_cy + close_size) as i32),
                width: 2.0,
                color: theme.on_surface_color,
            };
            let line2 = Line {
                p1: Point::new((close_cx + close_size) as i32, (close_cy - close_size) as i32),
                p2: Point::new((close_cx - close_size) as i32, (close_cy + close_size) as i32),
                width: 2.0,
                color: theme.on_surface_color,
            };
            render.draw_shape(Shape::Line(ShapeAttr(line1, line_draw_attr.clone())));
            render.draw_shape(Shape::Line(ShapeAttr(line2, line_draw_attr)));

            // 内容文本
            let content_text = Text::new((x + 20.0) as i32, (y + title_bar_height + 15.0) as i32, content.clone())
                .with_font(Font::new(theme.font_family.clone(), 14.0));
            render.draw_shape(Shape::Text(ShapeAttr(content_text, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color))))));

            // 确认按钮
            let confirm_x = x + width - 160.0;
            let confirm_y = y + height - 45.0;
            let confirm_rect = Rectangle::new(confirm_x as i32, confirm_y as i32, 70, 30);
            render.draw_shape(Shape::Rectangle(ShapeAttr(confirm_rect, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.primary_color))))));
            let confirm_text = Text::new((confirm_x + 10.0) as i32, (confirm_y + 7.0) as i32, "确定".to_string())
                .with_font(Font::new(theme.font_family.clone(), 14.0));
            render.draw_shape(Shape::Text(ShapeAttr(confirm_text, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_primary_color))))));

            // 取消按钮
            let cancel_x = x + width - 80.0;
            let cancel_y = y + height - 45.0;
            let cancel_rect = Rectangle::new(cancel_x as i32, cancel_y as i32, 70, 30);
            render.draw_shape(Shape::Rectangle(ShapeAttr(cancel_rect, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.button_bg_normal))))));
            let cancel_text = Text::new((cancel_x + 10.0) as i32, (cancel_y + 7.0) as i32, "取消".to_string())
                .with_font(Font::new(theme.font_family.clone(), 14.0));
            render.draw_shape(Shape::Text(ShapeAttr(cancel_text, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.button_text_color))))));
        });

        // 点击检测回调
        let click_x = self.x;
        let click_y = self.y;
        let click_width = self.width;
        let click_height = self.height;
        let click_is_modal = self.is_modal;

        let click_fn: OverlayClickFn = Box::new(move |mx: f32, my: f32| -> bool {
            if click_is_modal {
                // 模态对话框：整个窗口都是点击区域（遮罩+对话框）
                true
            } else {
                // 非模态：只有对话框本身
                mx >= click_x && mx <= click_x + click_width && my >= click_y && my <= click_y + click_height
            }
        });

        OverlayEntry {
            source_id,
            render_fn,
            click_fn,
            bounds,
        }
    }
}

impl Widget for Dialog {
    fn render(&self, _render: &mut dyn Render) {
        // Dialog 主体不渲染，全部通过 Overlay 层渲染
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
        None // Dialog uses custom click handling
    }
}
