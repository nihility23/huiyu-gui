//! 状态栏模块
//!
//! 提供窗口底部状态栏组件，支持多面板布局、对齐方式和临时消息显示。

use crate::component::widget::common::Alignment;
use crate::component::widget::widget_trait::Widget;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use std::time::{Instant, Duration};

/// 状态面板结构体
///
/// 表示状态栏中的一个信息面板，包含显示文本、宽度和对齐方式。
pub struct StatusPanel {
    /// 面板显示的内容文本
    pub content: String,
    /// 面板的宽度（像素）
    pub width: f32,
    /// 内容的对齐方式（左/中/右/拉伸）
    pub align: Alignment,
}

impl StatusPanel {
    pub fn new(content: &str, width: f32) -> Self {
        Self {
            content: content.to_string(),
            width,
            align: Alignment::Start,
        }
    }

    pub fn with_alignment(mut self, align: Alignment) -> Self {
        self.align = align;
        self
    }
}

/// 状态栏结构体
///
/// 窗口底部的状态栏组件，可包含多个信息面板和临时提示消息。
/// 支持面板分割、文本对齐、定时消息显示等功能。
pub struct StatusBar {
    /// 状态栏的 X 坐标位置
    pub x: f32,
    /// 状态栏的 Y 坐标位置
    pub y: f32,
    /// 状态栏的总宽度
    pub width: f32,
    /// 状态栏的高度（默认 25 像素）
    pub height: f32,
    /// 包含的状态面板列表
    pub panels: Vec<StatusPanel>,
    /// 临时显示的消息（可选，用于提示信息）
    temporary_message: Option<String>,
    /// 临时消息的超时时间点（可选）
    message_timeout: Option<Instant>,
    /// 状态栏是否可见
    pub is_visible: bool,
}

impl StatusBar {
    pub fn new(x: f32, y: f32, width: f32) -> Self {
        Self {
            x, y,
            width,
            height: 25.0,
            panels: Vec::new(),
            temporary_message: None,
            message_timeout: None,
            is_visible: true,
        }
    }

    pub fn add_panel(&mut self, content: &str, width: f32) {
        self.panels.push(StatusPanel::new(content, width));
    }

    pub fn add_panel_with_align(&mut self, content: &str, width: f32, align: Alignment) {
        self.panels.push(StatusPanel::new(content, width).with_alignment(align));
    }

    pub fn set_panel_text(&mut self, index: usize, text: &str) {
        if index < self.panels.len() {
            self.panels[index].content = text.to_string();
        }
    }

    pub fn show_message(&mut self, message: &str, duration_ms: u64) {
        self.temporary_message = Some(message.to_string());
        self.message_timeout = Some(Instant::now() + Duration::from_millis(duration_ms));
    }

    pub fn clear_message(&mut self) {
        self.temporary_message = None;
        self.message_timeout = None;
    }

    pub fn update(&mut self) {
        if let Some(timeout) = self.message_timeout {
            if Instant::now() >= timeout {
                self.clear_message();
            }
        }
    }

    pub fn get_temporary_message(&self) -> Option<&String> {
        self.temporary_message.as_ref()
    }
}

impl StatusBar {
    pub fn render(&self, render: &mut dyn Render) {
        if !self.is_visible {
            return;
        }

        let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let bg_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(45, 45, 50))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));

        let top_line = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, 1);
        let top_line_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(80, 80, 90))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(top_line, top_line_draw_attr)));

        if let Some(msg) = &self.temporary_message {
            let text = Text::new((self.x + 10.0) as i32, (self.y + (self.height - 14.0) / 2.0) as i32, msg.clone());
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 200, 100))));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
            return;
        }

        let mut x_offset = self.x;
        for panel in &self.panels {
            let panel_rect = Rectangle::new(x_offset as i32, self.y as i32, panel.width as i32, self.height as i32);
            let panel_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(50, 50, 55))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(panel_rect, panel_draw_attr)));

            let divider = Rectangle::new((x_offset + panel.width - 1.0) as i32, self.y as i32, 1, self.height as i32);
            let divider_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(70, 70, 80))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(divider, divider_draw_attr)));

            let text_x = match panel.align {
                Alignment::Start => x_offset + 5.0,
                Alignment::Center => x_offset + (panel.width - render.get_text_width(&panel.content, 12.0)) / 2.0,
                Alignment::End => x_offset + panel.width - render.get_text_width(&panel.content, 12.0) - 5.0,
                Alignment::Stretch => x_offset + 5.0,
            };

            let text = Text::new(text_x as i32, (self.y + (self.height - 14.0) / 2.0) as i32, panel.content.clone());
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(200, 200, 200))));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
            x_offset += panel.width;
        }
    }
}

impl Widget for StatusBar {
    fn render(&self, render: &mut dyn Render) {
        StatusBar::render(self, render);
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

    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
}
