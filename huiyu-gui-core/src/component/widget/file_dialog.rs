//! 文件选择对话框模块
//! 提供文件打开/保存/目录选择的模态对话框组件

use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

/// 文件对话框模式枚举
/// 定义文件对话框的操作模式
pub enum FileDialogMode {
    /// 打开文件模式
    Open,
    /// 保存文件模式
    Save,
    /// 选择目录模式
    Directory,
}

/// 文件对话框结构体
/// 用于文件选择操作的模态对话框，支持路径浏览和文件过滤
pub struct FileDialog {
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
    /// 文件对话框的操作模式
    pub mode: FileDialogMode,
    /// 对话框标题文本
    pub title: String,
    /// 当前浏览的文件路径
    pub current_path: String,
    /// 用户选择的文件路径（可选）
    pub selected_path: Option<String>,
    /// 文件过滤器列表（如"*.txt","*.png"等）
    pub filters: Vec<String>,
    /// 当前激活的过滤器索引（可选）
    pub current_filter: Option<usize>,
    /// 对话框操作结果
    pub result: Option<FileDialogResult>,
}

/// 文件对话框结果枚举
/// 表示用户操作文件对话框后返回的结果
pub enum FileDialogResult {
    /// 用户确认选择，返回选中的文件路径
    Ok(String),
    /// 用户取消操作
    Cancel,
}

impl FileDialog {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            is_visible: false,
            is_modal: true,
            mode: FileDialogMode::Open,
            title: "Select File".to_string(),
            current_path: ".".to_string(),
            selected_path: None,
            filters: Vec::new(),
            current_filter: None,
            result: None,
        }
    }

    pub fn with_mode(mut self, mode: FileDialogMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn with_title(mut self, title: &str) -> Self {
        self.title = title.to_string();
        self
    }

    pub fn add_filter(&mut self, filter: &str) {
        self.filters.push(filter.to_string());
    }

    pub fn show(&mut self) {
        self.is_visible = true;
        self.result = None;
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
    }

    pub fn set_path(&mut self, path: &str) {
        self.current_path = path.to_string();
    }

    pub fn set_result_ok(&mut self, path: &str) {
        self.result = Some(FileDialogResult::Ok(path.to_string()));
        self.hide();
    }

    pub fn set_result_cancel(&mut self) {
        self.result = Some(FileDialogResult::Cancel);
        self.hide();
    }
}

impl FileDialog {
    pub fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        if !self.is_visible {
            return;
        }

        if self.is_modal {
            let mask_rect = Rectangle::new(0, 0, 800, 600);
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(0, 0, 0, 180))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(mask_rect, draw_attr)));
        }

        let dialog_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(50, 50, 55))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(dialog_rect, draw_attr)));

        let border_width = 2.0;
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(80, 80, 90))));

        let top_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top_rect, draw_attr.clone())));
        let bottom_rect = Rectangle::new(self.x as i32, (self.y + self.height - border_width) as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_rect, draw_attr.clone())));
        let left_rect = Rectangle::new(self.x as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left_rect, draw_attr.clone())));
        let right_rect = Rectangle::new((self.x + self.width - border_width) as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right_rect, draw_attr)));

        let title_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, 30);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(70, 70, 80))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(title_rect, draw_attr)));

        let title_text = Text::new((self.x + 10.0) as i32, (self.y + 22.0) as i32, self.title.clone())
            .with_font(Font::new("Microsoft YaHei".to_string(), 16.0));
        let title_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(220, 220, 220))));
        render.draw_shape(Shape::Text(ShapeAttr(title_text, title_draw_attr)));

        let path_rect = Rectangle::new((self.x + 10.0) as i32, (self.y + 40.0) as i32, (self.width - 20.0) as i32, 30);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(40, 40, 45))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(path_rect, draw_attr)));

        let path_text = Text::new((self.x + 15.0) as i32, (self.y + 60.0) as i32, self.current_path.clone())
            .with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
        let path_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(180, 180, 180))));
        render.draw_shape(Shape::Text(ShapeAttr(path_text, path_draw_attr)));

        let content_rect = Rectangle::new((self.x + 10.0) as i32, (self.y + 80.0) as i32, (self.width - 20.0) as i32, (self.height - 160.0) as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(45, 45, 50))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(content_rect, draw_attr)));

        let item1_text = Text::new((self.x + 20.0) as i32, (self.y + 100.0) as i32, "📁 ..".to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let item1_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(200, 200, 200))));
        render.draw_shape(Shape::Text(ShapeAttr(item1_text, item1_draw_attr)));

        let item2_text = Text::new((self.x + 20.0) as i32, (self.y + 125.0) as i32, "📄 example.txt".to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let item2_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(200, 200, 200))));
        render.draw_shape(Shape::Text(ShapeAttr(item2_text, item2_draw_attr)));

        let btn_width = 80.0;
        let btn_height = 30.0;
        let btn_y = self.y + self.height - 50.0;

        let cancel_x = self.x + self.width - 180.0;
        let cancel_rect = Rectangle::new(cancel_x as i32, btn_y as i32, btn_width as i32, btn_height as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(80, 80, 90))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(cancel_rect, draw_attr)));

        let cancel_text = Text::new((cancel_x + 15.0) as i32, (btn_y + 20.0) as i32, "Cancel".to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let cancel_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(200, 200, 200))));
        render.draw_shape(Shape::Text(ShapeAttr(cancel_text, cancel_draw_attr)));

        let ok_x = self.x + self.width - 90.0;
        let ok_rect = Rectangle::new(ok_x as i32, btn_y as i32, btn_width as i32, btn_height as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(100, 150, 250))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(ok_rect, draw_attr)));

        let ok_text = Text::new((ok_x + 22.0) as i32, (btn_y + 20.0) as i32, "Open".to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let ok_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))));
        render.draw_shape(Shape::Text(ShapeAttr(ok_text, ok_draw_attr)));
    }
}
