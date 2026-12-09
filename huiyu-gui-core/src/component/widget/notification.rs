//! 通知提示控件模块
//! 提供自动消失的通知消息组件，支持多种消息类型和位置

use crate::component::widget::common::MessageType;
use crate::component::widget::widget_trait::{OverlayEntry, OverlayRenderFn, OverlayClickFn};
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::circle::Circle;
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
use std::time::Duration;

use crate::common::time_compat::Instant;

/// 通知位置枚举
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum NotificationPosition {
    /// 右上角
    TopRight,
    /// 右下角
    BottomRight,
    /// 左上角
    TopLeft,
    /// 左下角
    BottomLeft,
    /// 顶部居中
    TopCenter,
    /// 底部居中
    BottomCenter,
}

/// 通知控件结构体
/// 用于显示自动消失的提示消息，支持多种消息类型和淡出动画
pub struct Notification {
    /// 控件的x坐标位置（布局位置，作为 Overlay 显示时根据 position 重新计算）
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 控件的宽度
    pub width: f32,
    /// 控件的高度
    pub height: f32,
    /// 通知标题
    pub title: String,
    /// 通知内容
    pub message: String,
    /// 消息类型
    pub message_type: MessageType,
    /// 是否可见
    pub is_visible: bool,
    /// 自动关闭延迟（毫秒），0 表示不自动关闭
    pub duration_ms: u64,
    /// 显示时间戳
    show_time: Option<Instant>,
    /// 淡出进度（0.0=完全可见，1.0=完全透明）
    fade_out_progress: f32,
    /// 是否正在淡出
    is_fading_out: bool,
    /// 淡出动画持续时间（毫秒）
    fade_out_duration_ms: u64,
    /// 通知位置
    pub position: NotificationPosition,
    /// 是否显示关闭按钮
    pub show_close_button: bool,
    /// 窗口宽度（用于计算 Overlay 位置）
    pub window_width: f32,
    /// 窗口高度（用于计算 Overlay 位置）
    pub window_height: f32,
    /// 通知距离窗口边缘的间距
    pub margin: f32,
}

impl Notification {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            title: String::new(),
            message: String::new(),
            message_type: MessageType::Info,
            is_visible: false,
            duration_ms: 3000,
            show_time: None,
            fade_out_progress: 0.0,
            is_fading_out: false,
            fade_out_duration_ms: 300,
            position: NotificationPosition::TopRight,
            show_close_button: true,
            window_width: 800.0,
            window_height: 600.0,
            margin: 16.0,
        }
    }

    /// 根据 position 和窗口尺寸计算通知的实际显示位置
    pub fn get_display_position(&self) -> (f32, f32) {
        let margin = self.margin;
        match self.position {
            NotificationPosition::TopRight => {
                (self.window_width - self.width - margin, margin)
            }
            NotificationPosition::BottomRight => {
                (self.window_width - self.width - margin, self.window_height - self.height - margin)
            }
            NotificationPosition::TopLeft => {
                (margin, margin)
            }
            NotificationPosition::BottomLeft => {
                (margin, self.window_height - self.height - margin)
            }
            NotificationPosition::TopCenter => {
                ((self.window_width - self.width) / 2.0, margin)
            }
            NotificationPosition::BottomCenter => {
                ((self.window_width - self.width) / 2.0, self.window_height - self.height - margin)
            }
        }
    }

    /// 显示通知
    pub fn show(&mut self) {
        self.is_visible = true;
        self.show_time = Some(Instant::now());
        self.fade_out_progress = 0.0;
        self.is_fading_out = false;
    }

    /// 显示带内容的通知
    pub fn show_with(&mut self, title: &str, message: &str, msg_type: MessageType) {
        self.title = title.to_string();
        self.message = message.to_string();
        self.message_type = msg_type;
        self.show();
    }

    /// 隐藏通知
    pub fn hide(&mut self) {
        self.is_visible = false;
        self.show_time = None;
        self.fade_out_progress = 0.0;
        self.is_fading_out = false;
    }

    /// 开始淡出动画
    pub fn start_fade_out(&mut self) {
        self.is_fading_out = true;
        self.fade_out_progress = 0.0;
    }

    /// 更新通知状态（检查自动关闭和淡出动画）
    /// 返回 true 表示通知已完全消失
    pub fn update(&mut self) -> bool {
        if !self.is_visible {
            return true;
        }

        // 检查是否需要开始淡出
        if !self.is_fading_out && self.duration_ms > 0 {
            if let Some(show_time) = self.show_time {
                if Instant::now() >= show_time + Duration::from_millis(self.duration_ms) {
                    self.start_fade_out();
                }
            }
        }

        // 更新淡出动画
        if self.is_fading_out {
            let fade_step = 1.0 / (self.fade_out_duration_ms as f32 / 33.0);
            self.fade_out_progress += fade_step;
            if self.fade_out_progress >= 1.0 {
                self.hide();
                return true;
            }
        }

        false
    }

    /// 获取当前透明度
    fn get_opacity(&self) -> f32 {
        1.0 - self.fade_out_progress
    }

    /// 检测关闭按钮是否被点击（使用实际显示位置）
    pub fn is_close_button_clicked(&self, mx: f32, my: f32) -> bool {
        if !self.show_close_button || !self.is_visible {
            return false;
        }
        let (display_x, display_y) = self.get_display_position();
        let btn_x = display_x + self.width - 24.0;
        let btn_y = display_y + 4.0;
        let btn_size = 20.0;
        mx >= btn_x && mx <= btn_x + btn_size && my >= btn_y && my <= btn_y + btn_size
    }

    /// 创建 Overlay 条目，将通知渲染到浮层（基于窗口尺寸固定到四角）
    pub fn create_overlay_entry(&self, source_id: u64) -> OverlayEntry {
        let (display_x, display_y) = self.get_display_position();
        let width = self.width;
        let height = self.height;
        let title = self.title.clone();
        let message = self.message.clone();
        let message_type = self.message_type;
        let opacity = self.get_opacity();
        let show_close_button = self.show_close_button;

        let render_fn: OverlayRenderFn = Box::new(move |render: &mut dyn Render| {
            draw_notification_shape(
                render,
                display_x,
                display_y,
                width,
                height,
                &title,
                &message,
                message_type,
                opacity,
                show_close_button,
            );
        });

        let click_fn: OverlayClickFn = Box::new(move |mx: f32, my: f32| {
            // 点击在通知区域内即命中
            mx >= display_x && mx <= display_x + width && my >= display_y && my <= display_y + height
        });

        OverlayEntry {
            source_id,
            render_fn,
            click_fn,
            bounds: (display_x, display_y, self.width, self.height),
        }
    }
}

impl Widget for Notification {
    fn render(&self, render: &mut dyn Render) {
        // 作为普通 Widget 时不渲染（由 Overlay 系统渲染）
        // 如果可见，则什么都不做，因为通知通过 Overlay 层渲染
        let _ = render;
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
}

/// 在给定的窗口坐标上绘制一个通知气泡。
///
/// 同时服务于：
/// - [`Notification::create_overlay_entry`]（UI 声明的 Notification widget）
/// - [`crate::component::widget::widget_trait::NotificationOverlay::render`]（全局
///   `App::notification()` 弹层）
///
/// 抽取为公共函数避免两处重复维护样式/排版。
///
/// 版式：浅色调圆角卡片（底色 / 1px 同色系描边）+ 左侧实心圆形图标（白色字形）
/// + 同色系文字，四种消息类型各一套配色。
pub fn draw_notification_shape(
    render: &mut dyn Render,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    title: &str,
    message: &str,
    message_type: MessageType,
    opacity: f32,
    show_close_button: bool,
) {
    let alpha = (opacity.clamp(0.0, 1.0) * 255.0) as u8;
    if alpha == 0 || width < 8.0 || height < 8.0 {
        return;
    }

    // 四态调色板：(主色, 浅色底, 描边色)
    let (accent, bg, border) = match message_type {
        MessageType::Info => (
            Color::rgb(144, 147, 153),
            Color::rgb(236, 242, 250),
            Color::rgb(219, 229, 246),
        ),
        MessageType::Warning => (
            Color::rgb(230, 162, 60),
            Color::rgb(253, 246, 236),
            Color::rgb(250, 236, 216),
        ),
        MessageType::Error => (
            Color::rgb(245, 108, 108),
            Color::rgb(254, 240, 240),
            Color::rgb(253, 226, 226),
        ),
        MessageType::Success => (
            Color::rgb(103, 194, 58),
            Color::rgb(240, 249, 235),
            Color::rgb(225, 243, 216),
        ),
    };
    let accent_color = Color::rgba(accent.red, accent.green, accent.blue, alpha);
    let bg_color = Color::rgba(bg.red, bg.green, bg.blue, alpha);
    let border_color = Color::rgba(border.red, border.green, border.blue, alpha);
    let white = Color::rgba(255, 255, 255, alpha);

    // 用「外层描边色圆角矩形 + 内缩 1px 底色圆角矩形」画出 1px 圆角边框
    let radius = 4.0_f32.min(height / 2.0);
    let outer = Rectangle::new_with_radius(
        x as i32,
        y as i32,
        width as i32,
        height as i32,
        Radius::new_with_same(Unit::Px(radius as i32)),
    );
    let outer_attr = DrawAttr::new()
        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
    render.draw_shape(Shape::Rectangle(ShapeAttr(outer, outer_attr)));

    let inner_radius = (radius - 1.0).max(0.0);
    let inner = Rectangle::new_with_radius(
        x as i32 + 1,
        y as i32 + 1,
        (width as i32 - 2).max(1),
        (height as i32 - 2).max(1),
        Radius::new_with_same(Unit::Px(inner_radius as i32)),
    );
    let inner_attr = DrawAttr::new()
        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
    render.draw_shape(Shape::Rectangle(ShapeAttr(inner, inner_attr)));

    let font_family = crate::theme::get_theme().font_family.clone();

    // 左侧实心圆形图标 + 白色字形
    let icon_radius = 8.5_f32.min(height / 2.0 - 4.0).max(4.0);
    let icon_cx = x + 12.0 + icon_radius;
    let icon_cy = y + height / 2.0;
    let icon_circle = Circle::new(icon_cx, icon_cy, icon_radius);
    let icon_circle_attr = DrawAttr::new()
        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(accent_color)));
    render.draw_shape(Shape::Circle(ShapeAttr(icon_circle, icon_circle_attr)));

    let glyph = match message_type {
        MessageType::Info => "i",
        MessageType::Warning => "!",
        MessageType::Error => "✕",
        MessageType::Success => "✓",
    };
    let glyph_font_size = 11.0;
    let glyph_w = render.get_text_width(glyph, glyph_font_size);
    let glyph_text = Text::new(
        (icon_cx - glyph_w / 2.0) as i32,
        (icon_cy - glyph_font_size / 2.0) as i32,
        glyph.to_string(),
    )
    .with_font(Font::new(font_family.clone(), glyph_font_size));
    let glyph_attr = DrawAttr::new()
        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(white)));
    render.draw_shape(Shape::Text(ShapeAttr(glyph_text, glyph_attr)));

    // 文字区（左内缘起点 38px；右侧按是否有关闭按钮留白），超宽则省略号截断
    let text_x = x + 38.0;
    let text_right_pad = if show_close_button { 30.0 } else { 14.0 };
    let avail_w = (width - 38.0 - text_right_pad).max(0.0);
    let title_font_size = 13.5;
    let msg_font_size = 12.0;

    if !title.is_empty() && !message.is_empty() {
        // 标题 + 内容两行：整体垂直居中
        let block_h = title_font_size + 4.0 + msg_font_size;
        let top = y + (height - block_h) / 2.0;
        let title_line = fit_text(render, title, title_font_size, avail_w);
        let title_text = Text::new(text_x as i32, top as i32, title_line)
            .with_font(Font::new(font_family.clone(), title_font_size));
        let title_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(accent_color)));
        render.draw_shape(Shape::Text(ShapeAttr(title_text, title_attr)));

        let msg_line = fit_text(render, message, msg_font_size, avail_w);
        let msg_text = Text::new(
            text_x as i32,
            (top + title_font_size + 4.0) as i32,
            msg_line,
        )
        .with_font(Font::new(font_family.clone(), msg_font_size));
        let msg_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(accent_color)));
        render.draw_shape(Shape::Text(ShapeAttr(msg_text, msg_attr)));
    } else {
        // 单行（仅标题或仅内容）：垂直居中
        let line = if message.is_empty() { title } else { message };
        if !line.is_empty() {
            let font_size = 13.5;
            let text = fit_text(render, line, font_size, avail_w);
            let text_shape = Text::new(
                text_x as i32,
                (y + (height - font_size) / 2.0) as i32,
                text,
            )
            .with_font(Font::new(font_family, font_size));
            let text_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(accent_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text_shape, text_attr)));
        }
    }

    // 关闭按钮（同色系淡色 ✕）
    if show_close_button {
        let close_font_size = 12.0;
        let close_glyph = "✕";
        let close_w = render.get_text_width(close_glyph, close_font_size);
        let close_color = Color::rgba(accent.red, accent.green, accent.blue, (alpha as u16 * 160 / 255) as u8);
        let close_text = Text::new(
            (x + width - 16.0 - close_w / 2.0) as i32,
            (y + (height - close_font_size) / 2.0) as i32,
            close_glyph.to_string(),
        )
        .with_font(Font::new("Microsoft YaHei".to_string(), close_font_size));
        let close_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(close_color)));
        render.draw_shape(Shape::Text(ShapeAttr(close_text, close_attr)));
    }
}

/// 文本按可用宽度收口：放得下原样返回，放不下才走统一的省略号截断
/// （`truncate_text_to_width` 的契约是「已确认超宽」，总是先砍一字，不能直接复用）。
fn fit_text(render: &dyn Render, text: &str, font_size: f32, max_w: f32) -> String {
    if render.get_text_width(text, font_size) <= max_w {
        text.to_string()
    } else {
        crate::component::widget::button::truncate_text_to_width(render, text, font_size, max_w)
    }
}
