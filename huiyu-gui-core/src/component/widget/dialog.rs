//! 通用对话框模块
//! 提供可拖拽的模态对话框组件，支持确认/取消/关闭操作和自定义内容显示

use super::button::Button;
use crate::operation::clickable::Clickable;
use crate::operation::hoverable::Hoverable;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

/// 对话框结果枚举
/// 表示用户操作对话框后返回的结果类型
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DialogResult {
    /// 无结果（对话框刚打开或尚未操作）
    None,
    /// 用户点击确认按钮
    Confirm,
    /// 用户点击取消按钮
    Cancel,
    /// 用户点击关闭按钮
    Close,
}

/// 通用对话框结构体
/// 一个可拖拽的模态对话框，包含标题栏、内容区域和操作按钮
pub struct Dialog {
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
    /// 对话框内容文本
    pub content: String,
    /// 对话框是否可见
    pub is_visible: bool,
    /// 是否为模态对话框
    pub is_modal: bool,
    /// 对话框的操作结果
    pub result: DialogResult,

    /// 对话框是否处于按下状态
    pub is_pressed: bool,
    /// 鼠标是否悬停在对话框上
    pub is_hovered: bool,

    /// 是否正在拖拽对话框
    pub is_dragging: bool,
    /// 拖拽开始时的鼠标x坐标
    pub drag_start_x: f32,
    /// 拖拽开始时的鼠标y坐标
    pub drag_start_y: f32,
    /// 拖拽开始时对话框的x坐标
    pub drag_start_dialog_x: f32,
    /// 拖拽开始时对话框的y坐标
    pub drag_start_dialog_y: f32,

    /// 确认按钮
    pub confirm_btn: Button,
    /// 取消按钮
    pub cancel_btn: Button,
    /// 关闭按钮
    pub close_btn: Button,
}

impl Dialog {
    pub fn new(x: f32, y: f32, width: f32, height: f32, title: &str) -> Self {
        let confirm_btn = Button::new(
            x + width - 160.0, y + height - 50.0, 70.0, 30.0, "Confirm"
        );
        let cancel_btn = Button::new(
            x + width - 80.0, y + height - 50.0, 70.0, 30.0, "Cancel"
        );
        let close_btn = Button::new(
            x + width - 30.0, y + 5.0, 25.0, 25.0, "X"
        );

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
            confirm_btn,
            cancel_btn,
            close_btn,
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
}

impl Clickable for Dialog {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        if !self.is_visible {
            return false;
        }

        self.is_pressed = true;

        if self.confirm_btn.handle_click(mx, my) {
            self.result = DialogResult::Confirm;
            self.hide();
            return true;
        }

        if self.cancel_btn.handle_click(mx, my) {
            self.result = DialogResult::Cancel;
            self.hide();
            return true;
        }

        if self.close_btn.handle_click(mx, my) {
            self.result = DialogResult::Close;
            self.hide();
            return true;
        }

        if mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + 30.0 {
            self.is_dragging = true;
            self.drag_start_x = mx;
            self.drag_start_y = my;
            self.drag_start_dialog_x = self.x;
            self.drag_start_dialog_y = self.y;
            return true;
        }

        if self.is_modal {
            return true;
        }

        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            self.hide();
            return false;
        }

        true
    }

    fn handle_mouse_release(&mut self) {
        self.is_dragging = false;
        self.is_pressed = false;
    }

    fn is_pressed(&self) -> bool {
        self.is_pressed
    }
}

impl Hoverable for Dialog {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        if !self.is_visible {
            return;
        }

        self.is_hovered = mx >= self.x && mx <= self.x + self.width
            && my >= self.y && my <= self.y + self.height;

        self.confirm_btn.handle_hover(mx, my);
        self.cancel_btn.handle_hover(mx, my);
        self.close_btn.handle_hover(mx, my);

        if self.is_dragging {
            let dx = mx - self.drag_start_x;
            let dy = my - self.drag_start_y;
            self.x = self.drag_start_dialog_x + dx;
            self.y = self.drag_start_dialog_y + dy;
            self.confirm_btn.x = self.x + self.width - 160.0;
            self.confirm_btn.y = self.y + self.height - 50.0;
            self.cancel_btn.x = self.x + self.width - 80.0;
            self.cancel_btn.y = self.y + self.height - 50.0;
            self.close_btn.x = self.x + self.width - 30.0;
            self.close_btn.y = self.y + 5.0;
        }
    }

    fn is_hovered(&self) -> bool {
        self.is_hovered
    }
}

impl Dialog {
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
        let title_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(220, 220, 220))));
        render.draw_shape(Shape::Text(ShapeAttr(title_text, title_draw_attr)));

        let content_text = Text::new((self.x + 20.0) as i32, (self.y + 50.0) as i32, self.content.clone())
            .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let content_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(200, 200, 200))));
        render.draw_shape(Shape::Text(ShapeAttr(content_text, content_draw_attr)));

        self.confirm_btn.render(render);
        self.cancel_btn.render(render);
        self.close_btn.render(render);
    }
}
