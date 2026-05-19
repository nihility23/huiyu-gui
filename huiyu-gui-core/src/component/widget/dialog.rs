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

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DialogResult {
    None,
    Confirm,
    Cancel,
    Close,
}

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

    pub confirm_btn: Button,
    pub cancel_btn: Button,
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
