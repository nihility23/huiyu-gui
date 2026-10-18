//! 通知提示控件模块
//! 提供自动消失的通知消息组件，支持多种消息类型和位置

use crate::component::widget::common::MessageType;
use crate::component::widget::widget_trait::{OverlayEntry, OverlayRenderFn, OverlayClickFn};
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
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

    /// 获取消息类型对应的主题色
    #[allow(dead_code)]
    fn get_theme_color(&self) -> Color {
        match self.message_type {
            MessageType::Info => Color::rgb(100, 150, 250),
            MessageType::Warning => Color::rgb(250, 173, 20),
            MessageType::Error => Color::rgb(245, 63, 63),
            MessageType::Success => Color::rgb(82, 196, 26),
        }
    }

    /// 获取消息类型对应的图标
    #[allow(dead_code)]
    fn get_icon(&self) -> &str {
        match self.message_type {
            MessageType::Info => "i",
            MessageType::Warning => "!",
            MessageType::Error => "x",
            MessageType::Success => "ok",
        }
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

    // 获取消息类型对应的主题色
    let theme_color = match message_type {
        MessageType::Info => Color::rgb(100, 150, 250),
        MessageType::Warning => Color::rgb(250, 173, 20),
        MessageType::Error => Color::rgb(245, 63, 63),
        MessageType::Success => Color::rgb(82, 196, 26),
    };

    // 绘制背景（浅灰色）
    let bg_color = Color::rgba(242, 242, 242, alpha);
    let bg_rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
    let bg_draw_attr = DrawAttr::new()
        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
    render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));

    // 绘制左侧主题色条
    let strip_color = Color::rgba(theme_color.red, theme_color.green, theme_color.blue, alpha);
    let strip_rect = Rectangle::new(x as i32, y as i32, 4, height as i32);
    let strip_draw_attr = DrawAttr::new()
        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(strip_color)));
    render.draw_shape(Shape::Rectangle(ShapeAttr(strip_rect, strip_draw_attr)));

    // 绘制边框
    let border_color = Color::rgba(220, 220, 220, alpha);
    let border_draw_attr = DrawAttr::new()
        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
    let border_width = 1;
    let top = Rectangle::new(x as i32, y as i32, width as i32, border_width);
    render.draw_shape(Shape::Rectangle(ShapeAttr(top, border_draw_attr.clone())));
    let bottom = Rectangle::new(x as i32, (y + height - 1.0) as i32, width as i32, border_width);
    render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, border_draw_attr.clone())));
    let left = Rectangle::new(x as i32, y as i32, border_width, height as i32);
    render.draw_shape(Shape::Rectangle(ShapeAttr(left, border_draw_attr.clone())));
    let right = Rectangle::new((x + width - 1.0) as i32, y as i32, border_width, height as i32);
    render.draw_shape(Shape::Rectangle(ShapeAttr(right, border_draw_attr)));

    // 绘制图标（字号/垂直居中方式与 Button 文字保持一致）
    let icon = match message_type {
        MessageType::Info => "i",
        MessageType::Warning => "!",
        MessageType::Error => "x",
        MessageType::Success => "ok",
    };
    let icon_font_size = 14.0;
    let icon_color = Color::rgba(theme_color.red, theme_color.green, theme_color.blue, alpha);
    let icon_text = Text::new((x + 14.0) as i32, (y + (height - icon_font_size) / 2.0) as i32, icon.to_string())
        .with_font(Font::new(crate::theme::get_theme().font_family.clone(), icon_font_size));
    let icon_draw_attr = DrawAttr::new()
        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(icon_color)));
    render.draw_shape(Shape::Text(ShapeAttr(icon_text, icon_draw_attr)));

    // 绘制标题
    if !title.is_empty() {
        let title_color = Color::rgba(48, 49, 51, alpha);
        let title_text = Text::new((x + 36.0) as i32, (y + 18.0) as i32, title.to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let title_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(title_color)));
        render.draw_shape(Shape::Text(ShapeAttr(title_text, title_draw_attr)));
    }

    // 绘制消息内容
    if !message.is_empty() {
        let msg_color = Color::rgba(96, 98, 102, alpha);
        let msg_y = if title.is_empty() {
            y + (height - 12.0) / 2.0
        } else {
            y + 36.0
        };
        let msg_text = Text::new((x + 36.0) as i32, msg_y as i32, message.to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
        let msg_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(msg_color)));
        render.draw_shape(Shape::Text(ShapeAttr(msg_text, msg_draw_attr)));
    }

    // 绘制关闭按钮
    if show_close_button {
        let close_color = Color::rgba(96, 98, 102, alpha);
        let close_text = Text::new(
            (x + width - 20.0) as i32,
            (y + (height - 12.0) / 2.0) as i32,
            "x".to_string(),
        ).with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
        let close_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(close_color)));
        render.draw_shape(Shape::Text(ShapeAttr(close_text, close_draw_attr)));
    }
}
