use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::Widget;

pub enum UploadStatus {
    Idle,
    Uploading,
    Success,
    Error,
    Canceled,
}

pub struct UploadComponent {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub status: UploadStatus,
    pub is_focused: bool,
    pub is_dragging: bool,
    pub is_hovered: bool,
    pub upload_progress: f32,
    pub uploaded_files: Vec<String>,
    pub max_files: usize,
    pub max_file_size: u64,
    pub allowed_extensions: Vec<String>,
    pub error_message: Option<String>,
}

impl UploadComponent {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            status: UploadStatus::Idle,
            is_focused: false,
            is_dragging: false,
            is_hovered: false,
            upload_progress: 0.0,
            uploaded_files: Vec::new(),
            max_files: 10,
            max_file_size: 10_000_000,
            allowed_extensions: Vec::new(),
            error_message: None,
        }
    }

    pub fn set_allowed_extensions(&mut self, extensions: Vec<&str>) {
        self.allowed_extensions = extensions.iter().map(|&s| s.to_string()).collect();
    }

    pub fn add_file(&mut self, filename: &str) -> bool {
        if self.uploaded_files.len() >= self.max_files {
            self.error_message = Some("Maximum number of files reached".to_string());
            return false;
        }
        self.uploaded_files.push(filename.to_string());
        self.error_message = None;
        true
    }

    pub fn remove_file(&mut self, index: usize) {
        if index < self.uploaded_files.len() {
            self.uploaded_files.remove(index);
        }
    }

    pub fn clear(&mut self) {
        self.uploaded_files.clear();
        self.status = UploadStatus::Idle;
        self.upload_progress = 0.0;
        self.error_message = None;
    }

    pub fn start_upload(&mut self) {
        self.status = UploadStatus::Uploading;
        self.upload_progress = 0.0;
    }

    pub fn set_progress(&mut self, progress: f32) {
        self.upload_progress = progress.clamp(0.0, 100.0);
    }

    pub fn complete(&mut self) {
        self.status = UploadStatus::Success;
        self.upload_progress = 100.0;
    }

    pub fn error(&mut self, message: &str) {
        self.status = UploadStatus::Error;
        self.error_message = Some(message.to_string());
    }

    pub fn cancel(&mut self) {
        self.status = UploadStatus::Canceled;
    }
}

impl UploadComponent {
    pub fn render(&self, render: &mut dyn Render) {
        let bg_color = if self.is_dragging {
            Color::rgb(70, 100, 150)
        } else if self.is_hovered {
            Color::rgb(60, 60, 70)
        } else {
            Color::rgb(50, 50, 55)
        };

        let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));

        let border_color = if self.is_focused {
            Color::rgb(100, 150, 250)
        } else if self.is_dragging {
            Color::rgb(100, 150, 250)
        } else {
            Color::rgb(80, 80, 90)
        };

        let border_width = 2.0;
        let border_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));

        let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top, border_draw_attr.clone())));
        let bottom = Rectangle::new(self.x as i32, (self.y + self.height - border_width) as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, border_draw_attr.clone())));
        let left = Rectangle::new(self.x as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left, border_draw_attr.clone())));
        let right = Rectangle::new((self.x + self.width - border_width) as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right, border_draw_attr)));

        let center_text = match self.status {
            UploadStatus::Idle => "Drop files here or click to upload",
            UploadStatus::Uploading => "Uploading...",
            UploadStatus::Success => "Upload complete!",
            UploadStatus::Error => "Upload failed",
            UploadStatus::Canceled => "Upload canceled",
        };
        let text_obj = Text::new((self.x + 20.0) as i32, (self.y + (self.height - 14.0) / 2.0) as i32, center_text.to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(200, 200, 200))));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, text_draw_attr)));

        if matches!(self.status, UploadStatus::Uploading) {
            let progress_width = (self.width - 40.0) * (self.upload_progress / 100.0);
            let progress_rect = Rectangle::new((self.x + 20.0) as i32, (self.y + self.height - 30.0) as i32, progress_width as i32, 10);
            let progress_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(100, 150, 250))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(progress_rect, progress_draw_attr)));

            let progress_text = format!("{:.0}%", self.upload_progress);
            let progress_text_obj = Text::new((self.x + self.width / 2.0 - 15.0) as i32, (self.y + self.height - 45.0) as i32, progress_text)
                .with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
            let progress_text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(180, 180, 180))));
            render.draw_shape(Shape::Text(ShapeAttr(progress_text_obj, progress_text_draw_attr)));
        }

        if let Some(error) = &self.error_message {
            let error_text_obj = Text::new((self.x + 20.0) as i32, (self.y + self.height - 15.0) as i32, error.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
            let error_text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(250, 100, 100))));
            render.draw_shape(Shape::Text(ShapeAttr(error_text_obj, error_text_draw_attr)));
        }
    }
}

impl Widget for UploadComponent {
    fn render(&self, render: &mut dyn Render) {
        UploadComponent::render(self, render);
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
