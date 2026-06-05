//! 进度对话框模块
//! 提供显示操作进度的模态对话框组件，支持进度条、百分比显示和取消功能

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

/// 进度对话框结构体
/// 用于显示长时间运行操作的进度，包含进度条和状态信息
pub struct ProgressDialog {
    /// 对话框的x坐标位置
    pub x: f32,
    /// 对话框的y坐标位置
    pub y: f32,
    /// 对话框的宽度
    pub width: f32,
    /// 对话框的高度
    pub height: f32,
    /// 对话框是否可见
    pub is_visible: bool,
    /// 是否为模态对话框
    pub is_modal: bool,
    /// 对话框标题文本
    pub title: String,
    /// 状态消息文本
    pub message: String,
    /// 当前进度值
    pub progress: f32,
    /// 进度最小值
    pub min_value: f32,
    /// 进度最大值
    pub max_value: f32,
    /// 是否显示百分比文本
    pub show_percentage: bool,
    /// 是否显示取消按钮
    pub cancel_button: bool,
    /// 用户是否点击了取消
    pub is_canceled: bool,
}

impl ProgressDialog {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            is_visible: false,
            is_modal: true,
            title: "Progress".to_string(),
            message: "Working...".to_string(),
            progress: 0.0,
            min_value: 0.0,
            max_value: 100.0,
            show_percentage: true,
            cancel_button: true,
            is_canceled: false,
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

    pub fn set_range(&mut self, min: f32, max: f32) {
        self.min_value = min;
        self.max_value = max;
    }

    pub fn set_progress(&mut self, value: f32) {
        self.progress = value.clamp(self.min_value, self.max_value);
    }

    pub fn set_message(&mut self, message: &str) {
        self.message = message.to_string();
    }

    pub fn show(&mut self) {
        self.is_visible = true;
        self.is_canceled = false;
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
    }

    pub fn cancel(&mut self) {
        self.is_canceled = true;
    }

    pub fn get_percentage(&self) -> f32 {
        let range = self.max_value - self.min_value;
        if range == 0.0 {
            return 0.0;
        }
        (self.progress - self.min_value) / range * 100.0
    }
}

impl ProgressDialog {
    pub fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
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
        let border_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(80, 80, 90)),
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
        let title_bg_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(70, 70, 80)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(title_rect, title_bg_draw_attr)));

        let title_text = Text::new((self.x + 10.0) as i32, (self.y + 22.0) as i32, self.title.clone())
            .with_font(Font::new("Microsoft YaHei".to_string(), 16.0));
        let title_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(220, 220, 220)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(title_text, title_draw_attr)));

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

        let progress_bar_x = self.x + 20.0;
        let progress_bar_y = self.y + 90.0;
        let progress_bar_width = self.width - 40.0;
        let progress_bar_height = 20.0;

        let progress_bg = Rectangle::new(progress_bar_x as i32, progress_bar_y as i32, progress_bar_width as i32, progress_bar_height as i32);
        let progress_bg_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(40, 40, 45)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(progress_bg, progress_bg_draw_attr)));

        let percentage = self.get_percentage();
        let progress_fill_width = progress_bar_width * (percentage / 100.0);
        let progress_fill = Rectangle::new(progress_bar_x as i32, progress_bar_y as i32, progress_fill_width as i32, progress_bar_height as i32);
        let progress_fill_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(100, 150, 250)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(progress_fill, progress_fill_draw_attr)));

        if self.show_percentage {
            let percent_text_content = format!("{:.0}%", percentage);
            let percent_text = Text::new((self.x + self.width / 2.0 - 15.0) as i32, (progress_bar_y + 15.0) as i32, percent_text_content)
                .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
            let percent_draw_attr = DrawAttr {
                stroke_attr: None,
                fill_attr: Some(FillAttr {
                    color_style: ColorStyle::Color(Color::rgb(220, 220, 220)),
                }),
                clip_mask: None,
                transform: None,
            };
            render.draw_shape(Shape::Text(ShapeAttr(percent_text, percent_draw_attr)));
        }
    }
}
