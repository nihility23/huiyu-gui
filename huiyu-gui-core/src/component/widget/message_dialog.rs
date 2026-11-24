//! 消息对话框模块
//! 提供用于显示信息、警告、错误和成功消息的模态对话框组件

use crate::component::widget::common::MessageType;
use crate::component::widget::widget_trait::{Widget, OverlayEntry, OverlayRenderFn, OverlayClickFn};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

/// 消息框结构体
/// 用于向用户显示各种类型消息的模态对话框
pub struct MessageBox {
    /// 对话框的x坐标位置
    pub x: f32,
    /// 对话框的y坐标位置
    pub y: f32,
    /// 对话框的宽度
    pub width: f32,
    /// 对话框的高度
    pub height: f32,
    /// 对话框标题文本
    pub title: String,
    /// 消息内容文本
    pub message: String,
    /// 消息类型（决定图标和颜色）
    pub message_type: MessageType,
    /// 对话框是否可见
    pub is_visible: bool,
    /// 是否为模态对话框
    pub is_modal: bool,
    /// 用户操作结果（可选）
    pub result: Option<MessageBoxResult>,
}

/// 消息框结果枚举
/// 表示用户对消息框的操作响应
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MessageBoxResult {
    /// 确认/确定
    Ok,
    /// 取消
    Cancel,
    /// 是
    Yes,
    /// 否
    No,
    /// 中止
    Abort,
    /// 重试
    Retry,
    /// 忽略
    Ignore,
}

impl MessageBox {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            title: "Message".to_string(),
            message: "".to_string(),
            message_type: MessageType::Info,
            is_visible: false,
            is_modal: true,
            result: None,
        }
    }

    pub fn with_title(mut self, title: &str) -> Self {
        self.title = title.to_string();
        self
    }

    pub fn with_message(mut self, message: &str) -> Self {
        self.message = message.to_string();
        self
    }

    pub fn with_type(mut self, msg_type: MessageType) -> Self {
        self.message_type = msg_type;
        self
    }

    pub fn show(&mut self) {
        self.is_visible = true;
        self.result = None;
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
    }

    pub fn set_result(&mut self, result: MessageBoxResult) {
        self.result = Some(result);
        self.hide();
    }
}

impl MessageBox {
    pub fn render(&self, render: &mut dyn Render) {
        if !self.is_visible {
            return;
        }

        if self.is_modal {
            let mask_rect = Rectangle::new(0, 0, 0, 0);
            let mask_draw_attr = DrawAttr {
                stroke_attr: None,
                fill_attr: Some(FillAttr {
                    color_style: ColorStyle::Color(Color::rgba(0, 0, 0, 180)),
                }),
                clip_mask: None,
                transform: None,
            };
            render.draw_shape(Shape::Rectangle(ShapeAttr(mask_rect, mask_draw_attr)));
        }

        let dialog_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let dialog_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(50, 50, 55)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(dialog_rect, dialog_draw_attr)));

        let border_width = 2.0;
        let border_color = Color::rgb(80, 80, 90);
        let border_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(border_color),
            }),
            clip_mask: None,
            transform: None,
        };

        let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top, border_draw_attr.clone())));
        let bottom = Rectangle::new(self.x as i32, (self.y + self.height - border_width) as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, border_draw_attr.clone())));
        let left = Rectangle::new(self.x as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left, border_draw_attr.clone())));
        let right = Rectangle::new((self.x + self.width - border_width) as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right, border_draw_attr)));

        let title_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, 30);
        let title_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(crate::theme::get_theme().dialog_title_bg_color),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(title_rect, title_draw_attr)));

        let icon_color = match self.message_type {
            MessageType::Info => Color::rgb(100, 150, 250),
            MessageType::Warning => Color::rgb(250, 200, 100),
            MessageType::Error => Color::rgb(250, 100, 100),
            MessageType::Success => Color::rgb(100, 200, 100),
        };

        let icon = match self.message_type {
            MessageType::Info => "ℹ",
            MessageType::Warning => "⚠",
            MessageType::Error => "✖",
            MessageType::Success => "✓",
        };
        let icon_text = Text::new((self.x + 15.0) as i32, (self.y + 22.0) as i32, icon.to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 16.0));
        let icon_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(icon_color),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(icon_text, icon_draw_attr)));

        let title_text = Text::new((self.x + 35.0) as i32, (self.y + 22.0) as i32, self.title.clone())
            .with_font(Font::new("Microsoft YaHei".to_string(), 16.0));
        let title_text_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(220, 220, 220)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(title_text, title_text_draw_attr)));

        let message_text = Text::new((self.x + 20.0) as i32, (self.y + 60.0) as i32, self.message.clone())
            .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let message_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(200, 200, 200)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(message_text, message_draw_attr)));

        let btn_width = 80.0;
        let btn_height = 30.0;
        let btn_x = self.x + (self.width - btn_width) / 2.0;
        let btn_y = self.y + self.height - 50.0;

        let btn_rect = Rectangle::new(btn_x as i32, btn_y as i32, btn_width as i32, btn_height as i32);
        let btn_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(100, 150, 250)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(btn_rect, btn_draw_attr)));

        let ok_text = Text::new((btn_x + btn_width / 2.0 - 10.0) as i32, (btn_y + 20.0) as i32, "OK".to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let ok_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(255, 255, 255)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(ok_text, ok_draw_attr)));
    }
}

impl MessageBox {
    /// 创建 Overlay 条目
    pub fn create_overlay_entry(&self, source_id: u64, window_width: f32, window_height: f32) -> OverlayEntry {
        let bounds = (0.0, 0.0, window_width, window_height);
        let width = self.width; let height = self.height;
        // 面板坐标取布局层算定的自有位：缺省由 locate 居中，显式 x/y 或 position 可覆盖。
        let x = self.x; let y = self.y;
        let title = self.title.clone();
        let message = self.message.clone();
        let icon_color = match self.message_type {
            MessageType::Info => Color::rgb(100, 150, 250),
            MessageType::Warning => Color::rgb(250, 200, 100),
            MessageType::Error => Color::rgb(250, 100, 100),
            MessageType::Success => Color::rgb(100, 200, 100),
        };
        let render_fn: OverlayRenderFn = Box::new(move |render: &mut dyn Render| {
            let mask_rect = Rectangle::new(0, 0, window_width as i32, window_height as i32);
            let mask_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(0, 0, 0, 180))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(mask_rect, mask_attr)));
            let dialog_rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
            let dialog_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(50, 50, 55))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(dialog_rect, dialog_attr)));
            let title_text = Text::new((x + 35.0) as i32, (y + 22.0) as i32, title.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), 16.0));
            let title_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(220, 220, 220))));
            render.draw_shape(Shape::Text(ShapeAttr(title_text, title_attr)));
            let msg_text = Text::new((x + 20.0) as i32, (y + 60.0) as i32, message.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
            let msg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(200, 200, 200))));
            render.draw_shape(Shape::Text(ShapeAttr(msg_text, msg_attr)));
            let _ = icon_color;
        });
        let click_fn: OverlayClickFn = Box::new(move |_mx: f32, _my: f32| -> bool {
            // 模态遮罩：捕获窗口内全部点击（点击任意处关闭对话框）
            true
        });
        OverlayEntry { source_id, render_fn, click_fn, bounds }
    }
}

impl Widget for MessageBox {
    fn render(&self, _render: &mut dyn Render) {
        // MessageBox 通过 Overlay 层渲染
    }

    fn set_position(&mut self, x: f32, y: f32) { self.x = x; self.y = y; }
    fn set_size(&mut self, width: f32, height: f32) { self.width = width; self.height = height; }
    fn get_position(&self) -> (f32, f32) { (self.x, self.y) }
    fn get_size(&self) -> (f32, f32) { (self.width, self.height) }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
}
